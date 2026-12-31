//! Linux process boundary for private Git snapshots.
use super::git::{GitError, GitErrorCode};
use crate::core::operation::CONTROL_MESSAGE_LIMIT;
use std::{
    io::{self, Read, Write},
    path::{Component, Path},
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

const GIT: &str = "/usr/bin/git";
const POLL: Duration = Duration::from_millis(5);
const QUERY_TIMEOUT: Duration = Duration::from_secs(8);
const REAP_TIMEOUT: Duration = Duration::from_secs(2);
pub(super) const HISTORY_PAGE_SIZE: usize = 50;
pub(super) const HISTORY_COMMIT_LIMIT: usize = 10_000;
pub(super) const HISTORY_OBJECT_BYTES: usize = 64 * 1024;
pub(super) const HISTORY_OBJECT_FRAME_BYTES: usize = 100;

pub(super) enum Query<'a> {
    Head,
    Tree {
        commit: &'a str,
        path: &'a str,
    },
    Index {
        path: &'a str,
    },
    IndexFlags {
        path: &'a str,
    },
    IndexAttributes {
        paths: &'a [String],
    },
    TreeAttributes {
        commit: &'a str,
        paths: &'a [String],
    },
    Blob {
        oid: &'a str,
    },
    StagedStatus,
    HistoryOrder {
        head: &'a str,
    },
    HistoryObjects {
        oids: &'a [&'a str],
    },
    LocalBranches,
    CommitObjectTypes {
        oids: &'a [&'a str],
    },
    CommitChanges {
        left: &'a str,
        right: &'a str,
    },
}

impl Query<'_> {
    fn add_args(self, command: &mut Command) -> Result<(), GitError> {
        match self {
            Self::Head => command.args(["rev-parse", "--verify", "--quiet", "HEAD"]),
            Self::Tree { commit, path } => {
                validate_oid(commit)?;
                validate_path(path)?;
                command.args([
                    "ls-tree",
                    "--full-tree",
                    "-z",
                    &format!("{commit}^{{commit}}"),
                    "--",
                    path,
                ])
            }
            Self::Index { path } => {
                validate_path(path)?;
                command.args(["ls-files", "--stage", "-z", "--", path])
            }
            Self::IndexFlags { path } => {
                validate_path(path)?;
                command.args(["ls-files", "-v", "-z", "--", path])
            }
            Self::IndexAttributes { paths } => {
                validate_attribute_paths(paths)?;
                command
                    .args(["ls-files", "--stage", "-z", "--"])
                    .args(paths)
            }
            Self::TreeAttributes { commit, paths } => {
                validate_oid(commit)?;
                validate_attribute_paths(paths)?;
                command
                    .args(["ls-tree", "-r", "--full-tree", "-z", commit, "--"])
                    .args(paths)
            }
            Self::Blob { oid } => {
                validate_oid(oid)?;
                command.args(["cat-file", "blob", oid])
            }
            Self::StagedStatus => command.args([
                "diff",
                "--cached",
                "--name-status",
                "-z",
                "--find-renames",
                "--find-copies",
                "--no-ext-diff",
                "--no-textconv",
                "--ita-invisible-in-index",
                "--",
            ]),
            Self::HistoryOrder { head } => {
                validate_oid(head)?;
                command.args([
                    "rev-list",
                    "--topo-order",
                    &format!("--max-count={}", HISTORY_COMMIT_LIMIT + 1),
                    "--end-of-options",
                    head,
                    "--",
                ])
            }
            Self::HistoryObjects { oids } => {
                if oids.is_empty() || oids.len() > HISTORY_PAGE_SIZE {
                    return Err(GitError::new(GitErrorCode::InvalidInput));
                }
                let mut input = Vec::with_capacity(oids.len() * 65);
                for oid in oids {
                    validate_oid(oid)?;
                    input.extend_from_slice(oid.as_bytes());
                    input.push(b'\n');
                }
                // This input is below the Linux pipe's minimum capacity of one page.
                // Fill it before spawning and leave only the read end as Git's stdin.
                let (reader, mut writer) =
                    io::pipe().map_err(|_| GitError::new(GitErrorCode::Internal))?;
                writer
                    .write_all(&input)
                    .map_err(|_| GitError::new(GitErrorCode::Internal))?;
                command
                    .stdin(Stdio::from(reader))
                    .args(["cat-file", "--batch"])
            }
            Self::LocalBranches => command.args([
                "for-each-ref",
                "--format=%(refname)%00%(objectname)%00%(HEAD)%00",
                "refs/heads/",
            ]),
            Self::CommitObjectTypes { oids } => {
                if oids.is_empty() || oids.len() > HISTORY_PAGE_SIZE {
                    return Err(GitError::new(GitErrorCode::InvalidInput));
                }
                let mut input = Vec::with_capacity(oids.len() * 65);
                for oid in oids {
                    validate_oid(oid)?;
                    input.extend_from_slice(oid.as_bytes());
                    input.push(b'\n');
                }
                let (reader, mut writer) =
                    io::pipe().map_err(|_| GitError::new(GitErrorCode::Internal))?;
                writer
                    .write_all(&input)
                    .map_err(|_| GitError::new(GitErrorCode::Internal))?;
                command
                    .stdin(Stdio::from(reader))
                    .args(["cat-file", "--batch-check"])
            }
            Self::CommitChanges { left, right } => {
                validate_oid(left)?;
                validate_oid(right)?;
                command.args([
                    "diff",
                    "--name-status",
                    "-z",
                    "--find-renames",
                    "--no-ext-diff",
                    "--no-textconv",
                    "--no-color",
                    left,
                    right,
                    "--",
                ])
            }
        };
        Ok(())
    }
}

fn validate_oid(oid: &str) -> Result<(), GitError> {
    if matches!(oid.len(), 40 | 64) && oid.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(GitError::new(GitErrorCode::InvalidInput))
    }
}

fn validate_attribute_paths(paths: &[String]) -> Result<(), GitError> {
    if paths.is_empty() || paths.len() > 32 {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    for path in paths {
        validate_path(path)?;
        if Path::new(path).file_name().and_then(|name| name.to_str()) != Some(".gitattributes") {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
    }
    Ok(())
}

fn validate_path(path: &str) -> Result<(), GitError> {
    if path.is_empty()
        || path.len() >= 4096
        || path.starts_with(':')
        || path.contains('\0')
        || Path::new(path)
            .components()
            .any(|part| !matches!(part, Component::Normal(name) if name != ".git"))
    {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    Ok(())
}

pub(super) fn run(
    git_dir: &Path,
    query: Query<'_>,
    cancel: &AtomicBool,
    deadline: Instant,
) -> Result<Vec<u8>, GitError> {
    run_inner(git_dir, query, cancel, deadline, |_| {})
}

#[cfg(test)]
fn run_observed(
    git_dir: &Path,
    query: Query<'_>,
    cancel: &AtomicBool,
    deadline: Instant,
    observe: impl FnMut(u32),
) -> Result<Vec<u8>, GitError> {
    run_inner(git_dir, query, cancel, deadline, observe)
}

fn run_inner(
    git_dir: &Path,
    query: Query<'_>,
    cancel: &AtomicBool,
    deadline: Instant,
    mut observe: impl FnMut(u32),
) -> Result<Vec<u8>, GitError> {
    let deadline = deadline.min(Instant::now() + QUERY_TIMEOUT);
    check_cancel(cancel, deadline)?;
    let mut command = Command::new(GIT);
    command
        .args([
            "--no-pager",
            "--literal-pathspecs",
            "--git-dir=.",
            "-c",
            "protocol.allow=never",
            "-c",
            "core.hooksPath=/nonexistent",
            "-c",
            "core.packedGitLimit=32m",
            "-c",
            "diff.renameLimit=1000",
        ])
        .env_clear()
        .env("LANG", "C")
        .env("PATH", "/nonexistent")
        .env("HOME", "/nonexistent")
        .env("XDG_CONFIG_HOME", "/nonexistent")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_ATTR_NOSYSTEM", "1")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ALLOW_PROTOCOL", "")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output_limit = match &query {
        Query::HistoryObjects { oids } => oids
            .len()
            .min(HISTORY_PAGE_SIZE)
            .saturating_mul(HISTORY_OBJECT_BYTES + HISTORY_OBJECT_FRAME_BYTES),
        _ => CONTROL_MESSAGE_LIMIT,
    };
    query.add_args(&mut command)?;

    let mut child = spawn(command, git_dir)?;
    let result = collect_with_limit(&mut child, cancel, deadline, output_limit, &mut observe);
    if result.is_err() {
        reap(&mut child)?;
    }
    result
}

fn check_cancel(cancel: &AtomicBool, deadline: Instant) -> Result<(), GitError> {
    if cancel.load(Ordering::Acquire) {
        Err(GitError::new(GitErrorCode::Cancelled))
    } else if Instant::now() >= deadline {
        Err(GitError::new(GitErrorCode::Timeout))
    } else {
        Ok(())
    }
}

fn isolation_unavailable() -> GitError {
    let mut error = GitError::new(GitErrorCode::ToolFailed);
    error.message = "Não foi possível aplicar o isolamento seguro do Git.".into();
    error.retryable = false;
    error
}

#[cfg(test)]
fn collect(child: &mut Child, cancel: &AtomicBool, deadline: Instant) -> Result<Vec<u8>, GitError> {
    collect_with_limit(child, cancel, deadline, CONTROL_MESSAGE_LIMIT, &mut |_| {})
}

fn collect_with_limit(
    child: &mut Child,
    cancel: &AtomicBool,
    deadline: Instant,
    output_limit: usize,
    observe: &mut impl FnMut(u32),
) -> Result<Vec<u8>, GitError> {
    use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
    use std::{os::fd::AsFd, os::unix::process::ExitStatusExt};

    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
    for pipe in [stdout.as_fd(), stderr.as_fd()] {
        fcntl_getfl(pipe)
            .and_then(|flags| fcntl_setfl(pipe, flags | OFlags::NONBLOCK))
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
    }

    let mut total = 0;
    let mut output = Vec::new();
    let mut has_diagnostic = false;
    loop {
        observe(child.id());
        check_cancel(cancel, deadline)?;
        let stdout_done = read_pipe(&mut stdout, &mut total, output_limit, |chunk| {
            output.extend_from_slice(chunk)
        })?;
        let stderr_done = read_pipe(&mut stderr, &mut total, output_limit, |_| {
            has_diagnostic = true
        })?;
        if stdout_done
            && stderr_done
            && let Some(status) = child
                .try_wait()
                .map_err(|_| GitError::new(GitErrorCode::CleanupFailed))?
        {
            if status.success() && !has_diagnostic {
                return Ok(output);
            }
            let mut error = GitError::new(if status.signal() == Some(libc::SIGXCPU) {
                GitErrorCode::LimitExceeded
            } else {
                GitErrorCode::ToolFailed
            });
            if has_diagnostic {
                error.message = "Git emitiu um diagnóstico e o resultado foi descartado.".into();
            } else {
                error.exit_code = status.code();
            }
            return Err(error);
        }
        thread::sleep(POLL);
    }
}

fn read_pipe(
    reader: &mut impl Read,
    total: &mut usize,
    output_limit: usize,
    mut consume: impl FnMut(&[u8]),
) -> Result<bool, GitError> {
    let mut buffer = [0_u8; 8192];
    for _ in 0..8 {
        match reader.read(&mut buffer) {
            Ok(0) => return Ok(true),
            Ok(count) => {
                *total += count;
                if *total > output_limit {
                    return Err(GitError::new(GitErrorCode::LimitExceeded));
                }
                consume(&buffer[..count]);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(false),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return Err(GitError::new(GitErrorCode::ToolFailed)),
        }
    }
    Ok(false)
}

fn reap(child: &mut Child) -> Result<(), GitError> {
    // Seccomp prevents fork/clone before Git starts, so the exact child is the only process to reap.
    let cleanup_error = || GitError::new(GitErrorCode::CleanupFailed);
    if child.try_wait().map_err(|_| cleanup_error())?.is_some() {
        return Ok(());
    }
    child.kill().map_err(|_| cleanup_error())?;
    let deadline = Instant::now() + REAP_TIMEOUT;
    while Instant::now() < deadline {
        if child.try_wait().map_err(|_| cleanup_error())?.is_some() {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(cleanup_error())
}

#[cfg(not(all(target_arch = "x86_64", target_pointer_width = "64")))]
fn spawn(_command: Command, _git_dir: &Path) -> Result<Child, GitError> {
    Err(isolation_unavailable())
}

#[cfg(all(target_arch = "x86_64", target_pointer_width = "64"))]
fn spawn(mut command: Command, git_dir: &Path) -> Result<Child, GitError> {
    use std::os::unix::process::CommandExt;

    let sandbox = linux_x86_64::Sandbox::new(git_dir)?;
    // SAFETY: the closure runs in the forked auxiliary, using syscalls only and data prepared
    // by the parent. It must not allocate, log, or acquire a Rust lock before exec.
    unsafe { command.pre_exec(move || sandbox.enter()) };
    command.spawn().map_err(|error| {
        if error.raw_os_error() == Some(linux_x86_64::SETUP_FAILED) {
            isolation_unavailable()
        } else {
            GitError::new(GitErrorCode::ToolFailed)
        }
    })
}

#[cfg(all(target_arch = "x86_64", target_pointer_width = "64"))]
mod linux_x86_64 {
    use super::*;
    use rustix::{
        fs::{Mode, OFlags, open},
        process::{
            Resource, Rlimit, Signal, fchdir, getpid, getppid, getrlimit,
            set_parent_process_death_signal, setrlimit,
        },
    };
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

    const MIN_LANDLOCK_ABI: i64 = 5; // Includes REFER, TRUNCATE, and device IOCTL restrictions.
    const LANDLOCK_CREATE_RULESET_VERSION: libc::c_uint = 1;
    const LANDLOCK_RULE_PATH_BENEATH: libc::c_int = 1;
    const EXECUTE: u64 = 1 << 0;
    const WRITE_FILE: u64 = 1 << 1;
    const READ_FILE: u64 = 1 << 2;
    const READ_DIR: u64 = 1 << 3;
    const HANDLED_FS: u64 = (1 << 16) - 1; // All filesystem rights through ABI 5.
    pub(super) const SETUP_FAILED: i32 = libc::ENOTRECOVERABLE;

    // Fedora 45 x86-64 git-core. Paths resolve to exact inodes. Landlock also checks
    // EXECUTE on the ELF interpreter when the kernel starts Git.
    const LOADER: &str = "/lib64/ld-linux-x86-64.so.2";
    const RUNTIME: &[&str] = &[
        "/lib64/libc.so.6",
        "/lib64/libpcre2-8.so.0",
        "/lib64/libz.so.1",
    ];

    #[repr(C, packed)]
    struct PathBeneath {
        rights: u64,
        fd: RawFd,
    }

    pub(super) struct Sandbox {
        snapshot: OwnedFd,
        ruleset: OwnedFd,
        parent: rustix::process::Pid,
        filter: Vec<libc::sock_filter>,
    }

    impl Sandbox {
        pub(super) fn new(git_dir: &Path) -> Result<Self, GitError> {
            let snapshot = open(
                git_dir,
                OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| isolation_unavailable())?;
            let metadata = rustix::fs::fstat(&snapshot).map_err(|_| isolation_unavailable())?;
            if metadata.st_uid != rustix::process::geteuid().as_raw()
                || metadata.st_mode & 0o077 != 0
            {
                return Err(isolation_unavailable());
            }
            let executable = regular_path(GIT).map_err(|error| {
                if error == rustix::io::Errno::NOENT {
                    GitError::new(GitErrorCode::ToolMissing)
                } else {
                    isolation_unavailable()
                }
            })?;
            let ruleset = ruleset()?;
            add_rule(&ruleset, &snapshot, READ_FILE | READ_DIR)?;
            add_rule(&ruleset, &executable, EXECUTE | READ_FILE)?;
            let loader = regular_path(LOADER).map_err(|_| isolation_unavailable())?;
            add_rule(&ruleset, &loader, EXECUTE | READ_FILE)?;
            for path in RUNTIME {
                let file = regular_path(path).map_err(|_| isolation_unavailable())?;
                add_rule(&ruleset, &file, READ_FILE)?;
            }
            // Git opens /dev/null with O_RDWR to sanitize standard fds on every invocation.
            // Verify the kernel null device and permit no ioctl rights on it.
            let null = open(
                "/dev/null",
                OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| isolation_unavailable())?;
            let null_stat = rustix::fs::fstat(&null).map_err(|_| isolation_unavailable())?;
            if rustix::fs::FileType::from_raw_mode(null_stat.st_mode)
                != rustix::fs::FileType::CharacterDevice
                || rustix::fs::major(null_stat.st_rdev) != 1
                || rustix::fs::minor(null_stat.st_rdev) != 3
            {
                return Err(isolation_unavailable());
            }
            add_rule(&ruleset, &null, READ_FILE | WRITE_FILE)?;
            Ok(Self {
                snapshot,
                ruleset,
                parent: getpid(),
                filter: syscall_filter(),
            })
        }

        pub(super) fn enter(&self) -> io::Result<()> {
            let fail = || io::Error::from_raw_os_error(SETUP_FAILED);
            set_parent_process_death_signal(Some(Signal::KILL)).map_err(|_| fail())?;
            if getppid() != Some(self.parent) {
                return Err(fail());
            }
            fchdir(&self.snapshot).map_err(|_| fail())?;
            for (resource, soft, hard) in [
                (Resource::Nofile, 32, 32),
                (Resource::As, 192 * 1024 * 1024, 192 * 1024 * 1024),
                (Resource::Cpu, 4, 5),
                (Resource::Core, 0, 0),
                (Resource::Fsize, 0, 0),
            ] {
                let Rlimit { current, maximum } = getrlimit(resource);
                let hard = maximum.unwrap_or(hard).min(hard);
                let soft = current.unwrap_or(soft).min(soft).min(hard);
                setrlimit(
                    resource,
                    Rlimit {
                        current: Some(soft),
                        maximum: Some(hard),
                    },
                )
                .map_err(|_| fail())?;
            }

            let program = libc::sock_fprog {
                len: self.filter.len() as u16,
                filter: self.filter.as_ptr().cast_mut(),
            };
            // SAFETY: no pointers other than the valid BPF program enter these Linux syscalls.
            // CLOEXEC keeps the standard library's spawn-error pipe usable until exec succeeds.
            let enforced = unsafe {
                libc::syscall(
                    libc::SYS_close_range,
                    3_u32,
                    u32::MAX,
                    libc::CLOSE_RANGE_CLOEXEC,
                ) == 0
                    && libc::prctl(
                        libc::PR_SET_NO_NEW_PRIVS,
                        1_usize,
                        0_usize,
                        0_usize,
                        0_usize,
                    ) == 0
                    && libc::syscall(
                        libc::SYS_landlock_restrict_self,
                        self.ruleset.as_raw_fd(),
                        0_u32,
                    ) == 0
                    && libc::syscall(
                        libc::SYS_seccomp,
                        libc::SECCOMP_SET_MODE_FILTER,
                        0_u32,
                        &program,
                    ) == 0
            };
            if enforced { Ok(()) } else { Err(fail()) }
        }
    }

    fn regular_path(path: &str) -> rustix::io::Result<OwnedFd> {
        let fd = open(path, OFlags::PATH | OFlags::CLOEXEC, Mode::empty())?;
        let stat = rustix::fs::fstat(&fd)?;
        if rustix::fs::FileType::from_raw_mode(stat.st_mode) != rustix::fs::FileType::RegularFile
            || stat.st_uid != 0
            || stat.st_mode & 0o6022 != 0
        {
            return Err(rustix::io::Errno::INVAL);
        }
        Ok(fd)
    }

    fn ruleset() -> Result<OwnedFd, GitError> {
        // SAFETY: the ABI query requires a null attribute and zero length. For the ruleset,
        // a u64 matches the first UAPI member and leaves later fields unset.
        let abi = unsafe {
            libc::syscall(
                libc::SYS_landlock_create_ruleset,
                std::ptr::null::<u64>(),
                0_usize,
                LANDLOCK_CREATE_RULESET_VERSION,
            )
        };
        if !valid_abi(abi) {
            return Err(isolation_unavailable());
        }
        let fd = unsafe {
            libc::syscall(
                libc::SYS_landlock_create_ruleset,
                &HANDLED_FS,
                size_of::<u64>(),
                0_u32,
            )
        };
        if fd < 0 {
            return Err(isolation_unavailable());
        }
        // SAFETY: successful landlock_create_ruleset returns a new owned CLOEXEC descriptor.
        Ok(unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
    }

    fn valid_abi(abi: i64) -> bool {
        abi >= MIN_LANDLOCK_ABI
    }

    fn add_rule(ruleset: &OwnedFd, path: &OwnedFd, rights: u64) -> Result<(), GitError> {
        let rule = PathBeneath {
            rights,
            fd: path.as_raw_fd(),
        };
        // SAFETY: the packed struct matches landlock_path_beneath_attr and both fds are live.
        let result = unsafe {
            libc::syscall(
                libc::SYS_landlock_add_rule,
                ruleset.as_raw_fd(),
                LANDLOCK_RULE_PATH_BENEATH,
                &rule,
                0_u32,
            )
        };
        if result == 0 {
            Ok(())
        } else {
            Err(isolation_unavailable())
        }
    }

    fn instruction(code: u16, jt: u8, jf: u8, k: u32) -> libc::sock_filter {
        libc::sock_filter { code, jt, jf, k }
    }

    fn syscall_filter() -> Vec<libc::sock_filter> {
        const AUDIT_ARCH_X86_64: u32 = 0xc000_003e;
        const LD_WORD_ABS: u16 = (libc::BPF_LD | libc::BPF_W | libc::BPF_ABS) as u16;
        const JUMP_EQ: u16 = (libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K) as u16;
        const RETURN: u16 = (libc::BPF_RET | libc::BPF_K) as u16;
        const ALLOW: u32 = libc::SECCOMP_RET_ALLOW;
        const DENY: u32 = libc::SECCOMP_RET_ERRNO | libc::EPERM as u32;
        let mut filter = vec![
            instruction(
                LD_WORD_ABS,
                0,
                0,
                std::mem::offset_of!(libc::seccomp_data, arch) as u32,
            ),
            instruction(JUMP_EQ, 1, 0, AUDIT_ARCH_X86_64),
            instruction(RETURN, 0, 0, libc::SECCOMP_RET_KILL_PROCESS),
            instruction(
                LD_WORD_ABS,
                0,
                0,
                std::mem::offset_of!(libc::seccomp_data, nr) as u32,
            ),
        ];
        // Git and its dynamic loader need memory, signals, fd I/O and path lookup. Landlock
        // limits opened files and exec targets. Socket, fork/clone, io_uring, ptrace, external
        // process access, and metadata mutation syscalls are absent from this list.
        for number in [
            libc::SYS_access,
            libc::SYS_arch_prctl,
            libc::SYS_brk,
            libc::SYS_clock_gettime,
            libc::SYS_close,
            libc::SYS_execve,
            libc::SYS_exit,
            libc::SYS_exit_group,
            libc::SYS_faccessat,
            libc::SYS_faccessat2,
            libc::SYS_fstat,
            libc::SYS_futex,
            libc::SYS_getcwd,
            libc::SYS_getdents64,
            libc::SYS_getegid,
            libc::SYS_geteuid,
            libc::SYS_getgid,
            libc::SYS_getpid,
            libc::SYS_getrandom,
            libc::SYS_gettid,
            libc::SYS_getuid,
            libc::SYS_lseek,
            libc::SYS_lstat,
            libc::SYS_madvise,
            libc::SYS_mmap,
            libc::SYS_mprotect,
            libc::SYS_mremap,
            libc::SYS_munmap,
            libc::SYS_newfstatat,
            libc::SYS_openat,
            libc::SYS_pread64,
            libc::SYS_read,
            libc::SYS_rseq,
            libc::SYS_rt_sigaction,
            libc::SYS_rt_sigprocmask,
            libc::SYS_rt_sigreturn,
            libc::SYS_set_robust_list,
            libc::SYS_set_tid_address,
            libc::SYS_stat,
            libc::SYS_statx,
            libc::SYS_write,
            libc::SYS_writev,
        ] {
            filter.push(instruction(JUMP_EQ, 0, 1, number as u32));
            filter.push(instruction(RETURN, 0, 0, ALLOW));
        }
        // glibc queries its own stack limit at startup. Do not allow setting limits or accessing
        // other processes via prlimit64. x86-64 stores the argument words little-endian.
        const ARGS: u32 = std::mem::offset_of!(libc::seccomp_data, args) as u32;
        filter.extend([
            instruction(JUMP_EQ, 0, 7, libc::SYS_prlimit64 as u32),
            instruction(LD_WORD_ABS, 0, 0, ARGS),
            instruction(JUMP_EQ, 0, 5, 0),
            instruction(LD_WORD_ABS, 0, 0, ARGS + 2 * 8),
            instruction(JUMP_EQ, 0, 3, 0),
            instruction(LD_WORD_ABS, 0, 0, ARGS + 2 * 8 + 4),
            instruction(JUMP_EQ, 0, 1, 0),
            instruction(RETURN, 0, 0, ALLOW),
            instruction(RETURN, 0, 0, DENY),
        ]);
        filter
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::{
            ffi::CString,
            fs,
            os::{unix::ffi::OsStrExt, unix::process::CommandExt},
        };

        #[test]
        fn insufficient_landlock_abi_is_rejected() {
            assert!(!valid_abi(-1));
            assert!(!valid_abi(0));
            assert!(!valid_abi(MIN_LANDLOCK_ABI - 1));
            assert!(valid_abi(MIN_LANDLOCK_ABI));
        }

        #[test]
        fn boundary_restricts_data_writes_helpers_and_sockets() {
            let fixture = super::super::tests::Fixture::new("sha1");
            let marker = fixture.root.join("outside");
            fs::write(&marker, "outside fixture sentinel").unwrap();
            let marker = CString::new(marker.as_os_str().as_bytes()).unwrap();
            let sandbox = Sandbox::new(&fixture.git_dir).unwrap();
            let mut command = Command::new(GIT);
            command
                .arg("--version")
                .env_clear()
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            // SAFETY: the forked probe uses direct syscalls and precomputed strings only.
            unsafe {
                command.pre_exec(move || {
                    sandbox.enter()?;
                    fn check_open(
                        path: &std::ffi::CStr,
                        flags: i32,
                        expected_errno: Option<i32>,
                    ) -> bool {
                        // SAFETY: path is a valid NUL-terminated string; file mode is only used on create.
                        let fd =
                            unsafe { libc::openat(libc::AT_FDCWD, path.as_ptr(), flags, 0o600) };
                        if fd >= 0 {
                            // SAFETY: fd is exclusively owned by this probe.
                            unsafe { libc::close(fd) };
                            expected_errno.is_none()
                        } else {
                            io::Error::last_os_error().raw_os_error() == expected_errno
                        }
                    }
                    for (i, (path, flags, expected_errno)) in [
                        (c"config", libc::O_RDONLY, None),
                        (c"/lib64/libc.so.6", libc::O_RDONLY, None),
                        (marker.as_c_str(), libc::O_RDONLY, Some(libc::EACCES)),
                        (
                            c"config",
                            libc::O_WRONLY | libc::O_TRUNC,
                            Some(libc::EACCES),
                        ),
                        (c"new", libc::O_WRONLY | libc::O_CREAT, Some(libc::EACCES)),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if !check_open(path, flags, expected_errno) {
                            return Err(io::Error::from_raw_os_error(200 + i as i32));
                        }
                    }
                    for (family, kind) in [
                        (libc::AF_INET, libc::SOCK_STREAM),
                        (libc::AF_INET6, libc::SOCK_DGRAM),
                        (libc::AF_UNIX, libc::SOCK_STREAM),
                    ] {
                        if libc::socket(family, kind, 0) != -1
                            || io::Error::last_os_error().raw_os_error() != Some(libc::EPERM)
                        {
                            return Err(io::Error::from_raw_os_error(libc::ENETUNREACH));
                        }
                    }
                    let program = c"/usr/bin/true";
                    let argv = [program.as_ptr(), std::ptr::null()];
                    let envp = [std::ptr::null()];
                    libc::execve(program.as_ptr(), argv.as_ptr(), envp.as_ptr());
                    if io::Error::last_os_error().raw_os_error() != Some(libc::EACCES) {
                        return Err(io::Error::from_raw_os_error(libc::ENOEXEC));
                    }
                    Ok(())
                });
            }
            assert!(
                command
                    .status()
                    .expect("run isolated boundary probe")
                    .success()
            );
            assert_eq!(
                fs::read(fixture.git_dir.join("config")).unwrap(),
                fixture.config()
            );
            assert!(!fixture.git_dir.join("new").exists());
        }
    }
}

#[cfg(all(test, target_arch = "x86_64", target_pointer_width = "64"))]
mod tests {
    use super::*;
    use std::{
        fs,
        io::Write,
        os::unix::{
            fs::{DirBuilderExt, PermissionsExt},
            net::UnixStream,
        },
        path::PathBuf,
    };

    #[test]
    fn attribute_queries_reject_unrelated_paths_and_excessive_lists() {
        let invalid = vec!["file.txt".to_owned()];
        let mut command = Command::new(GIT);
        assert_eq!(
            Query::IndexAttributes { paths: &invalid }
                .add_args(&mut command)
                .unwrap_err()
                .code,
            GitErrorCode::InvalidInput
        );
        let too_many = vec![".gitattributes".to_owned(); 33];
        let mut command = Command::new(GIT);
        assert_eq!(
            Query::TreeAttributes {
                commit: &"a".repeat(40),
                paths: &too_many
            }
            .add_args(&mut command)
            .unwrap_err()
            .code,
            GitErrorCode::LimitExceeded
        );
    }

    pub(super) struct Fixture {
        pub(super) root: PathBuf,
        pub(super) git_dir: PathBuf,
        format: &'static str,
    }

    impl Fixture {
        pub(super) fn new(format: &'static str) -> Self {
            let root =
                std::env::temp_dir().join(format!("arp-git-boundary-{}", uuid::Uuid::new_v4()));
            fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
            let git_dir = root.join(".git");
            let fixture = Self {
                root,
                git_dir,
                format,
            };
            fixture.git(&[
                "init",
                "--quiet",
                "--bare",
                &format!("--object-format={format}"),
            ]);
            fs::set_permissions(&fixture.git_dir, fs::Permissions::from_mode(0o700)).unwrap();
            fs::write(fixture.git_dir.join("config"), fixture.config()).unwrap();
            fixture
        }

        pub(super) fn config(&self) -> &'static [u8] {
            if self.format == "sha256" {
                b"[core]\nrepositoryformatversion = 1\nbare = true\n[extensions]\nobjectFormat = sha256\n"
            } else {
                b"[core]\nrepositoryformatversion = 0\nbare = true\n"
            }
        }

        fn command(&self) -> Command {
            let mut command = Command::new(GIT);
            command
                .env_clear()
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .args([
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "user.email=fixture@example.invalid",
                ])
                .arg(format!("--git-dir={}", self.git_dir.display()))
                .current_dir(&self.root);
            command
        }

        fn git(&self, args: &[&str]) -> String {
            let output = self.command().args(args).output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).unwrap().trim().to_owned()
        }

        fn blob(&self, data: &[u8]) -> String {
            let mut child = self
                .command()
                .args(["hash-object", "-w", "--stdin"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            child.stdin.take().unwrap().write_all(data).unwrap();
            let output = child.wait_with_output().unwrap();
            assert!(output.status.success());
            String::from_utf8(output.stdout).unwrap().trim().to_owned()
        }

        fn run(&self, query: Query<'_>) -> Result<Vec<u8>, GitError> {
            run(
                &self.git_dir,
                query,
                &AtomicBool::new(false),
                Instant::now() + Duration::from_secs(5),
            )
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.root).expect("remove temporary Git boundary fixture");
        }
    }

    #[test]
    fn structured_queries_support_loose_and_packed_sha1_and_sha256() {
        for format in ["sha1", "sha256"] {
            let fixture = Fixture::new(format);
            let unborn = fixture.run(Query::Head).unwrap_err();
            assert_eq!(unborn.exit_code, Some(1));
            let path = "subdir/ - literal:name\né ";
            let oid = fixture.blob(b"first\r\n");
            fixture.git(&["update-index", "--add", "--cacheinfo", "100644", &oid, path]);
            let tree = fixture.git(&["write-tree"]);
            let commit = fixture.git(&["commit-tree", "-m", "fixture", &tree]);
            fixture.git(&["update-ref", "HEAD", &commit]);
            let renamed = "renamed.txt";
            fixture.git(&["read-tree", "--empty"]);
            fixture.git(&[
                "update-index",
                "--add",
                "--cacheinfo",
                "100644",
                &oid,
                renamed,
            ]);
            for packed in [false, true] {
                if packed {
                    fixture.git(&["gc", "--quiet"]);
                }
                assert_eq!(
                    fixture.run(Query::Head).unwrap(),
                    format!("{commit}\n").into_bytes()
                );
                assert_eq!(
                    fixture
                        .run(Query::Tree {
                            commit: &commit,
                            path
                        })
                        .unwrap(),
                    format!("100644 blob {oid}\t{path}\0").into_bytes()
                );
                assert_eq!(
                    fixture.run(Query::Index { path: renamed }).unwrap(),
                    format!("100644 {oid} 0\t{renamed}\0").into_bytes()
                );
                assert_eq!(
                    fixture.run(Query::Blob { oid: &oid }).unwrap(),
                    b"first\r\n"
                );
                assert_eq!(
                    fixture.run(Query::StagedStatus).unwrap(),
                    format!("R100\0{path}\0{renamed}\0").into_bytes()
                );
            }
            let changed = fixture.blob(b"changed\n");
            fixture.git(&[
                "update-index",
                "--add",
                "--cacheinfo",
                "100644",
                &changed,
                path,
            ]);
            assert_eq!(
                fixture.run(Query::StagedStatus).unwrap(),
                format!("C100\0{path}\0{renamed}\0M\0{path}\0").into_bytes()
            );
            assert_eq!(
                fixture.run(Query::Blob { oid: "HEAD" }).unwrap_err().code,
                GitErrorCode::InvalidInput
            );
        }
    }

    #[test]
    fn output_limit_and_cancellation_reap_the_child_without_leaking_fds() {
        use rustix::io::{FdFlags, fcntl_setfd};
        use rustix::process::{Pid, test_kill_process};
        let fixture = Fixture::new("sha1");
        let bytes = vec![b'x'; CONTROL_MESSAGE_LIMIT + 1];
        let oid = fixture.blob(&bytes);
        assert_eq!(
            fixture.run(Query::Blob { oid: &oid }).unwrap_err().code,
            GitErrorCode::LimitExceeded
        );
        let limited = fixture.blob(&bytes[..CONTROL_MESSAGE_LIMIT]);
        assert_eq!(
            fixture.run(Query::Blob { oid: &limited }).unwrap().len(),
            CONTROL_MESSAGE_LIMIT
        );

        let (mut reader, inherited) = UnixStream::pair().unwrap();
        reader.set_nonblocking(true).unwrap();
        fcntl_setfd(&inherited, FdFlags::empty()).unwrap();
        let mut command = Command::new(GIT);
        command
            .args(["--git-dir=.", "cat-file", "blob", &oid])
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = spawn(command, &fixture.git_dir).unwrap();
        drop(inherited);
        assert_eq!(reader.read(&mut [0_u8; 1]).unwrap(), 0);
        let pid = Pid::from_child(&child);
        assert!(
            child.try_wait().unwrap().is_none(),
            "Git should be blocked on stdout"
        );
        assert_eq!(
            collect(
                &mut child,
                &AtomicBool::new(true),
                Instant::now() + Duration::from_secs(2)
            )
            .unwrap_err()
            .code,
            GitErrorCode::Cancelled
        );
        reap(&mut child).unwrap();
        assert_eq!(test_kill_process(pid), Err(rustix::io::Errno::SRCH));
    }

    #[test]
    fn deadline_discards_and_reaps_a_blocked_git_query() {
        let fixture = Fixture::new("sha1");
        let oid = fixture.blob(&vec![b'x'; CONTROL_MESSAGE_LIMIT * 2]);
        let mut command = Command::new(GIT);
        command
            .args(["--git-dir=.", "cat-file", "blob", &oid])
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = spawn(command, &fixture.git_dir).unwrap();
        assert!(child.try_wait().unwrap().is_none());
        assert_eq!(
            collect(&mut child, &AtomicBool::new(false), Instant::now())
                .unwrap_err()
                .code,
            GitErrorCode::Timeout
        );
        reap(&mut child).unwrap();
        assert!(child.try_wait().unwrap().is_some());
    }

    #[test]
    #[ignore = "exploratory exact-child RSS/PSS measurement without a threshold"]
    fn history_measure_helper_rss_pss() {
        fn source_bytes(directory: &Path) -> u64 {
            fs::read_dir(directory)
                .unwrap()
                .map(|entry| {
                    let entry = entry.unwrap();
                    let metadata = fs::symlink_metadata(entry.path()).unwrap();
                    if metadata.is_dir() {
                        source_bytes(&entry.path())
                    } else {
                        metadata.len()
                    }
                })
                .sum()
        }

        fn kib_value(contents: &str, key: &str) -> Option<u64> {
            contents
                .lines()
                .find(|line| line.starts_with(key))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|value| value.parse::<u64>().ok())
                .map(|value| value * 1024)
        }

        let fixture = Fixture::new("sha1");
        let blob = fixture.blob(b"history measurement\n");
        fixture.git(&[
            "update-index",
            "--add",
            "--cacheinfo",
            "100644",
            &blob,
            "file.txt",
        ]);
        let tree = fixture.git(&["write-tree"]);
        let message = "m".repeat(32 * 1024);
        let mut parent: Option<String> = None;

        for total in [1, 54] {
            let existing = if parent.is_some() { 1 } else { 0 };
            for _ in existing..total {
                let mut args = vec!["commit-tree", &tree];
                if let Some(previous) = parent.as_deref() {
                    args.extend(["-p", previous]);
                }
                args.extend(["-m", &message]);
                parent = Some(fixture.git(&args));
            }

            let head = parent.as_deref().unwrap();
            let order = run(
                &fixture.git_dir,
                Query::HistoryOrder { head },
                &AtomicBool::new(false),
                Instant::now() + Duration::from_secs(5),
            )
            .unwrap();
            let oids = String::from_utf8(order)
                .unwrap()
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            assert_eq!(oids.len(), total);
            let page = oids.iter().take(50).map(String::as_str).collect::<Vec<_>>();
            let mut sampled_max_rss = 0;
            let mut sampled_max_pss = 0;
            let mut rss_samples = 0;
            let mut pss_samples = 0;
            let started = Instant::now();
            let output = run_observed(
                &fixture.git_dir,
                Query::HistoryObjects { oids: &page },
                &AtomicBool::new(false),
                Instant::now() + Duration::from_secs(5),
                |pid| {
                    let process = PathBuf::from(format!("/proc/{pid}"));
                    if let Ok(status) = fs::read_to_string(process.join("status"))
                        && let Some(rss) = kib_value(&status, "VmRSS:")
                    {
                        sampled_max_rss = sampled_max_rss.max(rss);
                        rss_samples += 1;
                    }
                    if let Ok(rollup) = fs::read_to_string(process.join("smaps_rollup"))
                        && let Some(pss) = kib_value(&rollup, "Pss:")
                    {
                        sampled_max_pss = sampled_max_pss.max(pss);
                        pss_samples += 1;
                    }
                },
            )
            .unwrap();
            let elapsed = started.elapsed();
            assert!(!output.is_empty());
            assert!(
                rss_samples > 0,
                "the Git child RSS was never readable through procfs"
            );
            assert!(
                pss_samples > 0,
                "the Git child PSS was never readable through procfs"
            );
            println!(
                "history_helper commits={total} fixture_git_bytes={} returned_commits={} output_bytes={} elapsed_ms={:.3} rss_samples={rss_samples} pss_samples={pss_samples} sampled_max_rss_bytes={sampled_max_rss} sampled_max_pss_bytes={sampled_max_pss}",
                source_bytes(&fixture.git_dir),
                page.len(),
                output.len(),
                elapsed.as_secs_f64() * 1_000.0,
            );
        }
    }
}

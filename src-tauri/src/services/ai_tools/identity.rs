//! Private fs-verity acquisition. Neither the IPC nor the project selects paths/policy.
use super::{
    AiProvider, AiSettings, AppError, ErrorCode, Fingerprint, ToolBlockedReason, ToolPolicy,
    validation,
};
use rustix::fs::{self as rfs, Mode, OFlags};
use std::{
    collections::VecDeque,
    ffi::OsString,
    fs::{self, File},
    io::{Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, RawFd},
        unix::{
            ffi::OsStringExt,
            fs::{MetadataExt, PermissionsExt},
            process::CommandExt,
        },
    },
    path::{Component, Path, PathBuf},
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

const PREPARE_TIMEOUT: Duration = validation::PREPARE_TIMEOUT;
const IDLE_LIFETIME: Duration = validation::IDLE_LIFETIME;
const ENABLE_VERITY: libc::c_ulong = 0x40806685;
const MEASURE_VERITY: libc::c_ulong = 0xc0046686;
static CAPTURE_OCCUPIED: AtomicBool = AtomicBool::new(false);
static CAPTURE_POISONED: AtomicBool = AtomicBool::new(false);

#[derive(Debug)]
pub struct PreparationFailure {
    pub reason: ToolBlockedReason,
    pub error: AppError,
}
impl From<AppError> for PreparationFailure {
    fn from(error: AppError) -> Self {
        let reason = match error.code {
            ErrorCode::ToolMissing => ToolBlockedReason::Missing,
            ErrorCode::LimitExceeded => ToolBlockedReason::ResourceLimit,
            _ => ToolBlockedReason::PreparationFailed,
        };
        Self { reason, error }
    }
}

#[repr(C)]
struct EnableArgs {
    version: u32,
    algorithm: u32,
    block: u32,
    salt_size: u32,
    salt_ptr: u64,
    sig_size: u32,
    reserved: u32,
    sig_ptr: u64,
    reserved2: [u64; 11],
}
#[repr(C)]
struct DigestArgs {
    algorithm: u16,
    size: u16,
    digest: [u8; 32],
}
const _: () = assert!(std::mem::size_of::<EnableArgs>() == 128);
const _: () = assert!(std::mem::size_of::<DigestArgs>() == 36);

fn failure(message: &str) -> AppError {
    AppError::new(ErrorCode::ToolFailed, message, false)
}
fn cleanup_failure() -> AppError {
    AppError::new(
        ErrorCode::CleanupFailed,
        "Não foi possível confirmar a limpeza da preparação da ferramenta.",
        false,
    )
}
fn cancelled() -> AppError {
    AppError::new(ErrorCode::Cancelled, "Preparação cancelada.", false)
}
fn exceeded() -> AppError {
    AppError::new(
        ErrorCode::LimitExceeded,
        "A preparação da ferramenta excedeu o orçamento aprovado.",
        false,
    )
}

struct Lease(bool);
impl Lease {
    fn acquire() -> Result<Self, AppError> {
        if CAPTURE_POISONED.load(Ordering::Acquire) {
            return Err(cleanup_failure());
        }
        CAPTURE_OCCUPIED
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| Self(true))
            .map_err(|_| {
                AppError::new(
                    ErrorCode::LimitExceeded,
                    "Há outra preparação ou geração de IA usando o recurso. Aguarde sua conclusão.",
                    true,
                )
            })
    }
}

/// Idle custody has one interruptible, one-shot timer, never a polling service.
/// Dropping/consuming wakes and joins it, so repeated previews do not accumulate threads.
struct IdleCustody {
    tool: Arc<Mutex<Option<ValidatedTool>>>,
    stop: Option<mpsc::Sender<()>>,
    timer: Option<thread::JoinHandle<Result<(), AppError>>>,
}
impl IdleCustody {
    fn new(tool: ValidatedTool, deadline: Instant) -> Result<Self, AppError> {
        let tool = Arc::new(Mutex::new(Some(tool)));
        let expiring = Arc::clone(&tool);
        let (stop, wake) = mpsc::channel();
        let timer = thread::Builder::new()
            .name("ai-permit-expiry".into())
            .spawn(move || {
                if matches!(
                    wake.recv_timeout(deadline.saturating_duration_since(Instant::now())),
                    Err(mpsc::RecvTimeoutError::Timeout)
                ) && let Some(tool) = expiring.lock().map_err(|_| cleanup_failure())?.take()
                {
                    tool.finish()?;
                }
                Ok(())
            })
            .map_err(|_| AppError::internal())?;
        Ok(Self {
            tool,
            stop: Some(stop),
            timer: Some(timer),
        })
    }
    fn stop_timer(&mut self) -> Result<(), AppError> {
        self.stop.take();
        if let Some(timer) = self.timer.take() {
            timer.join().map_err(|_| cleanup_failure())??;
        }
        Ok(())
    }
    fn take(&mut self) -> Result<ValidatedTool, AppError> {
        self.stop_timer()?;
        self.tool
            .lock()
            .map_err(|_| cleanup_failure())?
            .take()
            .ok_or_else(|| {
                AppError::new(
                    ErrorCode::Conflict,
                    "A autorização expirou. Prepare e revise novamente.",
                    false,
                )
            })
    }
    fn finish(&mut self) -> Result<(), AppError> {
        self.stop_timer()?;
        if let Some(tool) = self.tool.lock().map_err(|_| cleanup_failure())?.take() {
            tool.finish()?;
        }
        Ok(())
    }
}
impl Drop for IdleCustody {
    fn drop(&mut self) {
        if self.finish().is_err() {
            eprintln!("CLEANUP_FAILED while disposing idle AI authorization");
        }
    }
}

pub struct PreparedTool {
    provider: AiProvider,
    model: String,
    version: String,
    revision: &'static str,
    deadline: Instant,
    custody: IdleCustody,
}
impl PreparedTool {
    fn new(tool: ValidatedTool, lifetime: Duration) -> Result<Self, AppError> {
        let deadline = Instant::now() + lifetime;
        Ok(Self {
            provider: tool.provider,
            model: tool.model.clone(),
            version: tool.version.clone(),
            revision: tool.revision,
            deadline,
            custody: IdleCustody::new(tool, deadline)?,
        })
    }
    pub fn provider(&self) -> AiProvider {
        self.provider
    }
    pub fn model(&self) -> &str {
        &self.model
    }
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn policy_revision(&self) -> &str {
        self.revision
    }
    pub fn expires_in_ms(&self) -> u64 {
        self.deadline
            .saturating_duration_since(Instant::now())
            .as_millis() as u64
    }
    pub fn consume(self) -> Result<ValidatedTool, AppError> {
        self.consume_policy(&ToolPolicy::current())
    }
    fn consume_policy(mut self, policy: &ToolPolicy) -> Result<ValidatedTool, AppError> {
        let tool = self.custody.take()?;
        let valid = if Instant::now() >= self.deadline {
            Err(AppError::new(
                ErrorCode::Conflict,
                "A autorização expirou. Prepare e revise novamente.",
                false,
            ))
        } else {
            tool.ensure_policy(policy)
        };
        match valid {
            Ok(()) => Ok(tool),
            Err(error) => {
                tool.finish()?;
                Err(error)
            }
        }
    }
    pub fn finish(mut self) -> Result<(), AppError> {
        self.custody.finish()
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        if self.0 {
            CAPTURE_OCCUPIED.store(false, Ordering::Release);
        }
    }
}

/// Not Clone or serializable. The permit transfers this owner to the running operation.
pub struct ValidatedTool {
    provider: AiProvider,
    model: String,
    version: String,
    revision: &'static str,
    fingerprint: Fingerprint,
    image: Artifact,
    cancel: Arc<AtomicBool>,
}

impl ValidatedTool {
    pub fn provider(&self) -> AiProvider {
        self.provider
    }
    pub fn model(&self) -> &str {
        &self.model
    }
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn policy_revision(&self) -> &str {
        self.revision
    }
    pub fn cancellation_handle(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancel)
    }
    pub(super) fn mark_failed_collection(&self) {
        CAPTURE_POISONED.store(true, Ordering::Release);
    }
    pub(crate) fn bind_cancellation(&mut self, cancel: Arc<AtomicBool>) {
        self.cancel = cancel;
    }
    pub(super) fn cancel_flag(&self) -> &AtomicBool {
        &self.cancel
    }
    pub fn ensure_current(&self) -> Result<(), AppError> {
        self.ensure_policy_current()
    }
    pub fn ensure_policy_current(&self) -> Result<(), AppError> {
        self.ensure_policy(&ToolPolicy::current())
    }
    fn ensure_policy(&self, policy: &ToolPolicy) -> Result<(), AppError> {
        if self.revision != policy.revision()
            || policy.record(self.provider, &self.fingerprint).is_err()
            || policy
                .record(self.provider, &self.fingerprint)
                .is_ok_and(|record| record.version != self.version)
        {
            return Err(AppError::new(
                ErrorCode::Conflict,
                "A autorização da ferramenta expirou ou mudou. Prepare e revise novamente.",
                false,
            ));
        }
        Ok(())
    }
    pub(super) fn command(&self) -> Command {
        descriptor_command(&self.image.file, &[])
    }
    pub fn finish(self) -> Result<(), AppError> {
        self.image.finish()
    }
}

struct Artifact {
    file: File,
    lease: Option<Lease>,
}
impl Artifact {
    fn create(directory: File, lease: Lease) -> Result<(Self, File), AppError> {
        // O_EXCL with O_TMPFILE prevents linking the anonymous inode into a path.
        // Closing the final descriptor releases it, including after parent death.
        let writer = File::from(
            rfs::openat(
                &directory,
                ".",
                OFlags::TMPFILE | OFlags::EXCL | OFlags::RDWR | OFlags::CLOEXEC,
                Mode::RUSR | Mode::WUSR,
            )
            .map_err(|_| failure("Não foi possível criar o cache privado de IA."))?,
        );
        drop(directory);
        let mut image = Self {
            file: writer,
            lease: Some(lease),
        };
        let reader = reopen_readonly(&image.file)?;
        let writer = std::mem::replace(&mut image.file, reader);
        Ok((image, writer))
    }
    fn cleanup(&mut self) -> Result<(), AppError> {
        let Some(_) = self.lease else {
            return Ok(());
        };
        if self.file.metadata().map_err(|_| cleanup_failure())?.nlink() != 0 {
            return Err(cleanup_failure());
        }
        Ok(())
    }
    fn finish(mut self) -> Result<(), AppError> {
        self.cleanup()
    }
    fn preserve_after_failed_collection(mut self) {
        CAPTURE_POISONED.store(true, Ordering::Release);
        if let Some(mut lease) = self.lease.take() {
            lease.0 = false;
        }
        // Keep admission occupied. An uncollected worker
        // may still own descriptors; its resources cannot be called released.
    }
}
impl Drop for Artifact {
    fn drop(&mut self) {
        if self.cleanup().is_err() {
            // Never search for or unlink an unexpected name; keep admission occupied.
            if let Some(mut lease) = self.lease.take() {
                lease.0 = false;
            }
            CAPTURE_POISONED.store(true, Ordering::Release);
            eprintln!("CLEANUP_FAILED while disposing AI executable capture");
        }
    }
}

fn owned_safe(metadata: &fs::Metadata) -> bool {
    (metadata.uid() == 0 || metadata.uid() == rustix::process::geteuid().as_raw())
        && metadata.mode() & 0o022 == 0
}

/// Walk parents by descriptor; a symlink is read through its pinned O_PATH fd.
/// No canonicalize/check/reopen window, magic-link traversal or unbounded link walk.
fn resolve(path: &Path, directory: bool) -> Result<File, AppError> {
    if !path.is_absolute() {
        return Err(failure("A instalação da ferramenta usa caminho inseguro."));
    }
    // Keep only the current directory, not one fd per component. Including an
    // already-open source, directory acquisition never retains more than three fds.
    let mut parent = File::open("/").map_err(|_| AppError::internal())?;
    let mut pending: VecDeque<OsString> = path
        .components()
        .filter_map(|c| match c {
            Component::Normal(name) => Some(name.to_os_string()),
            Component::ParentDir => Some("..".into()),
            _ => None,
        })
        .collect();
    let mut links = 0;
    let mut steps = 0;
    while let Some(name) = pending.pop_front() {
        steps += 1;
        if steps > 256 || pending.len() > 256 {
            return Err(exceeded());
        }
        let file = File::from(
            rfs::openat(
                &parent,
                &name,
                OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| failure("Não foi possível resolver a instalação com segurança."))?,
        );
        let metadata = file.metadata().map_err(|_| AppError::internal())?;
        if metadata.file_type().is_symlink() {
            links += 1;
            if links > 40
                || !(metadata.uid() == 0 || metadata.uid() == rustix::process::geteuid().as_raw())
            {
                return Err(failure("Link de instalação não permitido."));
            }
            let mut target = [0u8; 4096];
            // SAFETY: descriptor is an owned O_PATH symlink; buffer is writable.
            let length = unsafe {
                libc::readlinkat(
                    file.as_raw_fd(),
                    c"".as_ptr(),
                    target.as_mut_ptr().cast(),
                    target.len(),
                )
            };
            if length <= 0 || length as usize == target.len() {
                return Err(failure("Link de instalação inválido."));
            }
            let target = PathBuf::from(OsString::from_vec(target[..length as usize].to_vec()));
            drop(file);
            if target.is_absolute() {
                drop(parent);
                parent = File::open("/").map_err(|_| AppError::internal())?;
            }
            let components: Vec<_> = target
                .components()
                .filter_map(|c| match c {
                    Component::Normal(name) => Some(name.to_os_string()),
                    Component::ParentDir => Some("..".into()),
                    _ => None,
                })
                .collect();
            for component in components.into_iter().rev() {
                pending.push_front(component);
            }
            continue;
        }
        if !owned_safe(&metadata) {
            return Err(failure("Permissões da instalação não são seguras."));
        }
        if !pending.is_empty() || directory {
            if !metadata.is_dir() {
                return Err(failure("Pai da instalação inválido."));
            }
            parent = file;
        } else {
            if !metadata.is_file() || metadata.mode() & 0o111 == 0 {
                return Err(failure("A ferramenta não é um executável regular."));
            }
            return reopen_readonly(&file);
        }
    }
    if directory {
        Ok(parent)
    } else {
        Err(failure("Executável de instalação inválido."))
    }
}

fn reopen_readonly(file: &File) -> Result<File, AppError> {
    let opened = File::open(format!("/proc/self/fd/{}", file.as_raw_fd()))
        .map_err(|_| AppError::internal())?;
    let before = file.metadata().map_err(|_| AppError::internal())?;
    let after = opened.metadata().map_err(|_| AppError::internal())?;
    if (before.dev(), before.ino()) != (after.dev(), after.ino()) {
        return Err(AppError::internal());
    }
    Ok(opened)
}

fn cache_directory(parent: &Path) -> Result<File, AppError> {
    let root = resolve(parent, true)?;
    let metadata = root.metadata().map_err(|_| AppError::internal())?;
    if metadata.uid() != rustix::process::geteuid().as_raw() || metadata.mode() & 0o077 != 0 {
        return Err(failure("O diretório de estado da IA precisa ser privado."));
    }
    match rfs::mkdirat(&root, "ai-tool-cache", Mode::RWXU) {
        Ok(()) | Err(rustix::io::Errno::EXIST) => {}
        Err(_) => return Err(failure("Não foi possível criar o diretório privado da IA.")),
    }
    let dir = File::from(
        rfs::openat(
            &root,
            "ai-tool-cache",
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| failure("Diretório privado de IA inseguro."))?,
    );
    drop(root);
    let metadata = dir.metadata().map_err(|_| AppError::internal())?;
    if metadata.uid() != rustix::process::geteuid().as_raw() || metadata.mode() & 0o077 != 0 {
        return Err(failure("Permissões do cache de IA não são privadas."));
    }
    if fs::read_dir(format!("/proc/self/fd/{}", dir.as_raw_fd()))
        .map_err(|_| cleanup_failure())?
        .next()
        .is_some()
    {
        return Err(AppError::new(
            ErrorCode::CleanupFailed,
            "O cache privado contém uma captura ainda não liberada. A geração permanece bloqueada.",
            false,
        ));
    }
    Ok(dir)
}

fn descriptor_command(file: &File, additional: &[RawFd]) -> Command {
    let executable = file.as_raw_fd();
    let mut descriptors = additional.to_vec();
    descriptors.push(executable);
    let parent = std::process::id() as libc::pid_t;
    let mut command = Command::new(format!("/proc/self/fd/{executable}"));
    // Runtime injection from mutable account files is outside the accepted profile.
    command.env("PATH", "/usr/bin:/bin");
    for name in [
        "LD_PRELOAD",
        "LD_LIBRARY_PATH",
        "LD_AUDIT",
        "NODE_OPTIONS",
        "BUN_OPTIONS",
    ] {
        command.env_remove(name);
    }
    // SAFETY: only async-signal-safe descriptor/prctl operations run after fork.
    unsafe {
        command.pre_exec(move || {
            for fd in &descriptors {
                let flags = libc::fcntl(*fd, libc::F_GETFD);
                if flags < 0 || libc::fcntl(*fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::getppid() != parent {
                libc::_exit(127);
            }
            Ok(())
        });
    }
    command
}

pub fn prepare_tool(
    settings: &AiSettings,
    state_parent: &Path,
    cancel: &AtomicBool,
) -> Result<PreparedTool, PreparationFailure> {
    settings.validate()?;
    if settings.provider == AiProvider::None {
        return Err(AppError::invalid_input().into());
    }
    let policy = ToolPolicy::current();
    #[cfg(test)]
    let source =
        ToolPolicy::fixture_source(settings.provider).or_else(|| super::locate(settings.provider));
    #[cfg(not(test))]
    let source = super::locate(settings.provider);
    let source = source.ok_or_else(|| {
        AppError::new(
            ErrorCode::ToolMissing,
            "A ferramenta de IA não foi encontrada nesta conta.",
            false,
        )
    })?;
    if !policy.has_provider(settings.provider) {
        return Err(PreparationFailure {
            reason: ToolBlockedReason::NotValidated,
            error: validation::blocked(),
        });
    }
    #[cfg(test)]
    let executable = File::open(
        std::env::var_os("ARP_TEST_SUPERVISOR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/proc/self/exe")),
    )
    .map_err(|_| AppError::internal())?;
    #[cfg(not(test))]
    let executable = File::open("/proc/self/exe").map_err(|_| AppError::internal())?;
    prepare_with_policy(
        settings,
        &source,
        state_parent,
        &policy,
        &executable,
        cancel,
    )
}

fn prepare_with_policy(
    settings: &AiSettings,
    source: &Path,
    state_parent: &Path,
    policy: &ToolPolicy,
    executable: &File,
    cancel: &AtomicBool,
) -> Result<PreparedTool, PreparationFailure> {
    if cancel.load(Ordering::Acquire) {
        return Err(cancelled().into());
    }
    if !policy.has_provider(settings.provider) {
        return Err(PreparationFailure {
            reason: ToolBlockedReason::NotValidated,
            error: validation::blocked(),
        });
    }
    let deadline = Instant::now() + PREPARE_TIMEOUT;
    let lease = Lease::acquire().map_err(|error| PreparationFailure {
        reason: if error.code == ErrorCode::LimitExceeded {
            ToolBlockedReason::Busy
        } else {
            ToolBlockedReason::PreparationFailed
        },
        error,
    })?;
    let source = resolve(source, false)?;
    let (image, writer) = Artifact::create(cache_directory(state_parent)?, lease)?;
    let mut command = descriptor_command(executable, &[source.as_raw_fd(), writer.as_raw_fd()]);
    command.args([
        "--internal-ai-capture",
        &source.as_raw_fd().to_string(),
        &writer.as_raw_fd().to_string(),
    ]);
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .ok_or_else(exceeded)?;
    let result = (|| -> Result<_, PreparationFailure> {
        let output = super::run_releasing(
            command,
            Some(vec![1]),
            remaining,
            cancel,
            Path::new("arp-poc"),
            Some(writer),
            None,
        )?;
        if !output.success {
            if output.stderr == b"LIMIT_EXCEEDED\n" {
                return Err(exceeded().into());
            }
            return Err(PreparationFailure {
                reason: if output.stderr == b"UNSUPPORTED\n" {
                    ToolBlockedReason::Unsupported
                } else {
                    ToolBlockedReason::PreparationFailed
                },
                error: failure(if output.stderr == b"UNSUPPORTED\n" {
                    "O filesystem do cache não oferece fs-verity. A geração permanece bloqueada."
                } else {
                    "A aquisição protegida da ferramenta falhou."
                }),
            });
        }
        let fingerprint = measure_file(&image.file)?;
        let allocated = image
            .file
            .metadata()
            .map_err(|_| AppError::internal())?
            .blocks()
            .checked_mul(512)
            .ok_or_else(exceeded)?;
        if allocated > validation::MAX_ALLOCATED_BYTES {
            return Err(exceeded().into());
        }
        let record = policy
            .record(settings.provider, &fingerprint)
            .map_err(|error| PreparationFailure {
                reason: ToolBlockedReason::NotValidated,
                error,
            })?;
        if cancel.load(Ordering::Acquire) {
            return Err(cancelled().into());
        }
        let version_directory = super::Scratch::new()?;
        let mut command = descriptor_command(&image.file, &[]);
        command.arg("--version");
        command.current_dir(&version_directory.0);
        let output = super::run(
            command,
            None,
            super::VERSION_TIMEOUT,
            cancel,
            Path::new("IA"),
        );
        if output
            .as_ref()
            .is_err_and(|error| error.code == ErrorCode::CleanupFailed)
        {
            version_directory.preserve();
        } else {
            version_directory.finish()?;
        }
        let output = output?;
        if !output.success {
            return Err(failure("A ferramenta recusou a consulta de versão.").into());
        }
        let version = validation::parse_version(settings.provider, &output.stdout)?;
        if version != record.version {
            return Err(PreparationFailure {
                reason: ToolBlockedReason::NotValidated,
                error: validation::blocked(),
            });
        }
        Ok((version, fingerprint))
    })();
    match result {
        Ok((version, fingerprint)) => PreparedTool::new(
            ValidatedTool {
                provider: settings.provider,
                model: settings.model.clone(),
                version,
                fingerprint,
                revision: policy.revision(),
                image,
                cancel: Arc::new(AtomicBool::new(false)),
            },
            IDLE_LIFETIME,
        )
        .map_err(PreparationFailure::from),
        Err(error) => {
            if error.error.code == ErrorCode::CleanupFailed {
                image.preserve_after_failed_collection();
            } else {
                image.finish()?;
            }
            Err(error)
        }
    }
}

fn measure_file(file: &File) -> Result<Fingerprint, AppError> {
    let mut value = DigestArgs {
        algorithm: 0,
        size: 32,
        digest: [0; 32],
    };
    // SAFETY: the request uses a writable, correctly laid-out fsverity_digest buffer.
    if unsafe { libc::ioctl(file.as_raw_fd(), MEASURE_VERITY, &mut value) } < 0 {
        return Err(failure("Não foi possível conferir a identidade fs-verity."));
    }
    if value.algorithm != 1 || value.size != 32 {
        return Err(validation::blocked());
    }
    Ok(Fingerprint {
        algorithm: value.algorithm,
        block_bytes: 4096,
        size: file.metadata().map_err(|_| AppError::internal())?.len(),
        digest: value.digest,
    })
}

fn copy_capped(
    source: &mut impl Read,
    destination: &mut impl Write,
    limit: u64,
    cancel: &AtomicBool,
) -> Result<u64, AppError> {
    let mut bytes = vec![0; validation::COPY_BUFFER_BYTES];
    let mut total = 0u64;
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(cancelled());
        }
        let count = source
            .read(&mut bytes)
            .map_err(|_| failure("Falha ao ler a ferramenta candidata."))?;
        if count == 0 {
            break;
        }
        total = total.checked_add(count as u64).ok_or_else(exceeded)?;
        if total > limit.min(validation::MAX_IMAGE_BYTES) {
            return Err(exceeded());
        }
        destination
            .write_all(&bytes[..count])
            .map_err(|_| failure("Falha ao gravar a captura privada da IA."))?;
    }
    if total == 0 {
        return Err(failure("A ferramenta candidata está vazia."));
    }
    Ok(total)
}

/// Internal same-executable mode. Only inherited descriptors, never a pathname/shell.
pub fn run_internal_capture_worker(args: &[OsString]) -> i32 {
    let parse = |value: &OsString| value.to_str()?.parse::<RawFd>().ok().filter(|fd| *fd >= 3);
    let [source, destination] = args else {
        return 2;
    };
    let (Some(source), Some(destination)) = (parse(source), parse(destination)) else {
        return 2;
    };
    if source == destination {
        return 2;
    }
    // SAFETY: fcntl checks descriptors before ownership is taken by this worker.
    if unsafe { libc::fcntl(source, libc::F_GETFD) } < 0
        || unsafe { libc::fcntl(destination, libc::F_GETFD) } < 0
    {
        return 2;
    }
    // SAFETY: unique inherited descriptors are consumed once in this dedicated mode.
    let mut source = unsafe { File::from_raw_fd(source) };
    let mut writer = unsafe { File::from_raw_fd(destination) };
    let work = (|| -> Result<(), AppError> {
        let mut start = [0];
        std::io::stdin()
            .read_exact(&mut start)
            .map_err(|_| cancelled())?;
        if start != [1] {
            return Err(cancelled());
        }
        let metadata = source.metadata().map_err(|_| AppError::internal())?;
        let destination = writer.metadata().map_err(|_| AppError::internal())?;
        if !metadata.is_file()
            || !owned_safe(&metadata)
            || metadata.mode() & 0o111 == 0
            || !destination.is_file()
            || destination.uid() != rustix::process::geteuid().as_raw()
            || destination.nlink() != 0
            || destination.len() != 0
            || destination.mode() & 0o077 != 0
        {
            return Err(failure("Descritores de captura inválidos."));
        }
        if metadata.len() == 0 || metadata.len() > validation::MAX_IMAGE_BYTES {
            return Err(exceeded());
        }
        copy_capped(
            &mut source,
            &mut writer,
            validation::MAX_IMAGE_BYTES,
            &AtomicBool::new(false),
        )?;
        writer
            .set_permissions(fs::Permissions::from_mode(0o700))
            .map_err(|_| AppError::internal())?;
        let mut reader = reopen_readonly(&writer)?;
        drop(writer);
        let mut header = [0; 4];
        reader
            .read_exact(&mut header)
            .map_err(|_| validation::blocked())?;
        if header != *b"\x7fELF" {
            return Err(validation::blocked());
        }
        let argument = EnableArgs {
            version: 1,
            algorithm: 1,
            block: 4096,
            salt_size: 0,
            salt_ptr: 0,
            sig_size: 0,
            reserved: 0,
            sig_ptr: 0,
            reserved2: [0; 11],
        };
        // SAFETY: reader is owned RO and argument has the kernel UAPI layout.
        if unsafe { libc::ioctl(reader.as_raw_fd(), ENABLE_VERITY, &argument) } < 0 {
            let error = std::io::Error::last_os_error();
            if matches!(error.raw_os_error(), Some(libc::ENOTTY | libc::EOPNOTSUPP)) {
                eprintln!("UNSUPPORTED");
            }
            return Err(failure("A proteção fs-verity da captura falhou."));
        }
        reader
            .set_permissions(fs::Permissions::from_mode(0o500))
            .map_err(|_| AppError::internal())?;
        measure_file(&reader)?;
        Ok(())
    })();
    match work {
        Ok(()) => 0,
        Err(error) => {
            if error.code == ErrorCode::LimitExceeded {
                eprintln!("LIMIT_EXCEEDED");
            }
            2
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{Cursor, Error};
    use uuid::Uuid;

    #[test]
    fn bounded_copy_rejects_overflow_cancellation_and_partial_disk_failure() {
        let mut destination = Vec::new();
        assert_eq!(
            copy_capped(
                &mut Cursor::new(b"abcd"),
                &mut destination,
                4,
                &AtomicBool::new(false)
            )
            .unwrap(),
            4
        );
        assert_eq!(destination, b"abcd");
        assert_eq!(
            copy_capped(
                &mut Cursor::new(b"abcde"),
                &mut Vec::new(),
                4,
                &AtomicBool::new(false)
            )
            .unwrap_err()
            .code,
            ErrorCode::LimitExceeded
        );
        let mut untouched = Vec::new();
        assert_eq!(
            copy_capped(
                &mut Cursor::new(b"abcd"),
                &mut untouched,
                4,
                &AtomicBool::new(true)
            )
            .unwrap_err()
            .code,
            ErrorCode::Cancelled
        );
        assert!(untouched.is_empty());
        struct DiskFull(usize);
        impl Write for DiskFull {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                if self.0 > 0 {
                    return Err(Error::from_raw_os_error(libc::ENOSPC));
                }
                self.0 += 1;
                Ok(bytes.len().min(2))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        assert_eq!(
            copy_capped(
                &mut Cursor::new(b"abcd"),
                &mut DiskFull(0),
                4,
                &AtomicBool::new(false)
            )
            .unwrap_err()
            .code,
            ErrorCode::ToolFailed
        );
    }

    #[test]
    fn copy_read_error_is_not_silently_treated_as_eof() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(Error::other("fixture"))
            }
        }
        assert_eq!(
            copy_capped(&mut Broken, &mut Vec::new(), 4, &AtomicBool::new(false))
                .unwrap_err()
                .code,
            ErrorCode::ToolFailed
        );
    }

    #[test]
    fn worker_refuses_paths_stdio_duplicate_and_invalid_descriptors() {
        for args in [
            vec![],
            vec!["/tmp/tool"],
            vec!["0", "1"],
            vec!["3", "3"],
            vec!["2147483647", "2147483646"],
            vec!["3", "4", "extra"],
        ] {
            assert_eq!(
                run_internal_capture_worker(
                    &args.into_iter().map(OsString::from).collect::<Vec<_>>()
                ),
                2
            );
        }
    }

    #[test]
    fn unsafe_shared_parent_and_non_absolute_paths_are_refused() {
        assert!(resolve(Path::new("relative/codex"), false).is_err());
        // /tmp is a shared writable parent even when the leaf is user-owned.
        let file = std::env::temp_dir().join(format!("arp-ai-unsafe-{}", Uuid::new_v4()));
        fs::write(&file, b"fixture").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(resolve(&file, false).is_err());
        fs::remove_file(file).unwrap();
    }

    pub(crate) struct PrivateFixture(pub(crate) PathBuf);
    impl Drop for PrivateFixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("private fixture cleanup failed");
        }
    }
    impl PrivateFixture {
        pub(crate) fn new() -> Self {
            use std::os::unix::fs::DirBuilderExt;
            let parent = std::env::var_os("ARP_TEST_PRIVATE_FS")
                .expect("set an existing private fs-verity fixture parent");
            let root = PathBuf::from(parent).join(format!("arp-ai-rust-{}", Uuid::new_v4()));
            fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
            Self(root)
        }
        pub(crate) fn native(&self, name: &str, answer: &str, version_behavior: &str) -> PathBuf {
            let answer = serde_json::to_string(answer).unwrap();
            self.native_behavior(name, version_behavior, &format!("puts({answer});"))
        }
        pub(crate) fn native_behavior(
            &self,
            name: &str,
            version_behavior: &str,
            draft_behavior: &str,
        ) -> PathBuf {
            let binary = self.0.join(name);
            let marker =
                serde_json::to_string(&self.0.join("version-executed").to_string_lossy()).unwrap();
            let generated =
                serde_json::to_string(&self.0.join("generation-executed").to_string_lossy())
                    .unwrap();
            let source = format!(
                r#"#include <stdio.h>
#include <string.h>
#include <unistd.h>
int main(int argc,char **argv) {{
 if(argc>1 && !strcmp(argv[1],"--version")) {{
  FILE *f=fopen({marker},"w"); if(f) {{fprintf(f,"%d",getpid());fclose(f);}}
  {version_behavior}
 }} else {{
  FILE *f=fopen({generated},"w"); if(f) {{fprintf(f,"%d",getpid());fclose(f);}}
  while(getchar()!=EOF) {{}}
  {draft_behavior}
 }} return 0;
}}"#
            );
            let mut child = Command::new("/usr/bin/cc")
                .args(["-O2", "-x", "c", "-", "-o"])
                .arg(&binary)
                .stdin(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(source.as_bytes())
                .unwrap();
            assert!(child.wait().unwrap().success());
            binary
        }
        pub(crate) fn policy(&self, source: &Path) -> ToolPolicy {
            self.policy_version(source, "1.2.3")
        }
        fn policy_version(&self, source: &Path, version: &'static str) -> ToolPolicy {
            self.policy_for(source, version, AiProvider::Codex)
        }
        pub(crate) fn policy_for(
            &self,
            source: &Path,
            version: &'static str,
            provider: AiProvider,
        ) -> ToolPolicy {
            let approved = self.0.join("approved-fixture");
            fs::copy(source, &approved).unwrap();
            let reader = File::open(&approved).unwrap();
            let argument = EnableArgs {
                version: 1,
                algorithm: 1,
                block: 4096,
                salt_size: 0,
                salt_ptr: 0,
                sig_size: 0,
                reserved: 0,
                sig_ptr: 0,
                reserved2: [0; 11],
            };
            // SAFETY: enables verity only on this new, private synthetic fixture.
            assert_eq!(
                unsafe { libc::ioctl(reader.as_raw_fd(), ENABLE_VERITY, &argument) },
                0,
                "private fixture filesystem must support fs-verity: {}",
                std::io::Error::last_os_error()
            );
            let fingerprint = measure_file(&reader).unwrap();
            drop(reader);
            fs::remove_file(approved).unwrap();
            ToolPolicy::fixture(
                "fixture-policy",
                vec![super::super::ToolRecord {
                    provider,
                    version,
                    fingerprint,
                    origin: "synthetic fixture",
                    runtime_profile: "native-elf-system-v1",
                    argument_profile: match provider {
                        AiProvider::Claude => "claude-commit-v1",
                        _ => "codex-commit-v1",
                    },
                    evidence: "G1 private synthetic unit fixture",
                }],
            )
        }
    }

    #[test]
    #[ignore = "G1 opt-in private fs-verity filesystem and freshly built internal supervisor required"]
    fn private_filesystem_identity_and_worker_pipeline() {
        let fixture = PrivateFixture::new();
        let source = fixture.native("codex", "trusted", "puts(\"codex-cli 1.2.3\");");
        let policy = fixture.policy(&source);
        let settings = AiSettings {
            provider: AiProvider::Codex,
            model: String::new(),
        };
        let supervisor =
            File::open(std::env::var_os("ARP_TEST_SUPERVISOR").expect("fresh supervisor required"))
                .unwrap();
        let cancel = AtomicBool::new(false);
        let prepared = prepare_with_policy(
            &settings,
            &source,
            &fixture.0,
            &policy,
            &supervisor,
            &cancel,
        )
        .unwrap();
        let tool = prepared.consume_policy(&policy).unwrap();
        assert_eq!(tool.version(), "1.2.3");
        assert!(fixture.0.join("version-executed").exists());
        assert!(tool.ensure_policy(&policy).is_ok());
        assert!(
            tool.ensure_current().is_err(),
            "synthetic policy must not become production policy"
        );
        let second = prepare_with_policy(
            &settings,
            &source,
            &fixture.0,
            &policy,
            &supervisor,
            &cancel,
        );
        assert_eq!(second.err().unwrap().error.code, ErrorCode::LimitExceeded);
        fs::remove_file(&source).unwrap();
        fixture.native("codex", "tampered", "puts(\"codex-cli 1.2.3\");");
        let mut command = tool.command();
        command.arg("--draft");
        let result = super::super::run(
            command,
            None,
            Duration::from_secs(3),
            &cancel,
            Path::new("fixture"),
        )
        .unwrap();
        assert_eq!(result.stdout, b"trusted\n");
        tool.image
            .file
            .set_permissions(fs::Permissions::from_mode(0o700))
            .unwrap();
        let attempt = fs::OpenOptions::new()
            .write(true)
            .open(format!("/proc/self/fd/{}", tool.image.file.as_raw_fd()));
        assert!(
            attempt.is_err(),
            "fs-verity must reject mutation despite chmod"
        );
        tool.finish().unwrap();
        assert!(!CAPTURE_OCCUPIED.load(Ordering::Acquire));
        fs::remove_file(fixture.0.join("version-executed")).unwrap();
        assert!(
            prepare_with_policy(
                &settings,
                &source,
                &fixture.0,
                &policy,
                &supervisor,
                &cancel
            )
            .is_err()
        );
        assert!(
            !fixture.0.join("version-executed").exists(),
            "different artifact must be refused before --version"
        );
        assert_eq!(
            fs::read_dir(fixture.0.join("ai-tool-cache"))
                .unwrap()
                .count(),
            0
        );
        assert!(!CAPTURE_OCCUPIED.load(Ordering::Acquire));
        let link = fixture.0.join("codex-link");
        std::os::unix::fs::symlink("codex", &link).unwrap();
        let opened = resolve(&link, false).unwrap();
        assert_eq!(
            opened.metadata().unwrap().ino(),
            fs::metadata(&source).unwrap().ino()
        );
        drop(opened);
        let absolute = fixture.0.join("absolute-link");
        std::os::unix::fs::symlink(&source, &absolute).unwrap();
        assert_eq!(
            resolve(&absolute, false).unwrap().metadata().unwrap().ino(),
            fs::metadata(&source).unwrap().ino()
        );
        let subdir = fixture.0.join("subdir");
        fs::create_dir(&subdir).unwrap();
        let parent_link = fixture.0.join("parent-link");
        std::os::unix::fs::symlink("subdir/../codex", &parent_link).unwrap();
        assert_eq!(
            resolve(&parent_link, false)
                .unwrap()
                .metadata()
                .unwrap()
                .ino(),
            fs::metadata(&source).unwrap().ino()
        );
        let loop_link = fixture.0.join("loop-link");
        std::os::unix::fs::symlink("loop-link", &loop_link).unwrap();
        assert!(resolve(&loop_link, false).is_err());
        fs::set_permissions(&source, fs::Permissions::from_mode(0o720)).unwrap();
        assert!(resolve(&link, false).is_err());
        fs::set_permissions(&source, fs::Permissions::from_mode(0o700)).unwrap();
        let new_policy = fixture.policy(&source);
        let prepared = prepare_with_policy(
            &settings,
            &source,
            &fixture.0,
            &new_policy,
            &supervisor,
            &cancel,
        )
        .unwrap();
        let active = prepared.consume_policy(&new_policy).unwrap();
        let expiring = PreparedTool::new(active, Duration::from_millis(25)).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while CAPTURE_OCCUPIED.load(Ordering::Acquire) {
            assert!(
                Instant::now() < deadline,
                "expiry failed to release the image"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(expiring.consume_policy(&new_policy).is_err());
        assert_eq!(
            fs::read_dir(fixture.0.join("ai-tool-cache"))
                .unwrap()
                .count(),
            0
        );
        let huge_path = fixture.0.join("too-large");
        let mut huge = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&huge_path)
            .unwrap();
        huge.write_all(b"\x7fELF").unwrap();
        huge.set_len(validation::MAX_IMAGE_BYTES + 1).unwrap();
        huge.set_permissions(fs::Permissions::from_mode(0o700))
            .unwrap();
        drop(huge);
        let error = prepare_with_policy(
            &settings,
            &huge_path,
            &fixture.0,
            &new_policy,
            &supervisor,
            &cancel,
        )
        .err()
        .unwrap();
        assert_eq!(error.error.code, ErrorCode::LimitExceeded);
        assert!(!CAPTURE_OCCUPIED.load(Ordering::Acquire));
        let runtime = PathBuf::from(
            std::env::var_os("XDG_RUNTIME_DIR").expect("private tmpfs runtime directory required"),
        );
        let unsupported =
            PrivateFixture(runtime.join(format!("arp-ai-unsupported-{}", Uuid::new_v4())));
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&unsupported.0)
            .unwrap();
        fs::remove_file(fixture.0.join("version-executed")).unwrap();
        let error = prepare_with_policy(
            &settings,
            &source,
            &unsupported.0,
            &new_policy,
            &supervisor,
            &cancel,
        )
        .err()
        .unwrap();
        assert_eq!(error.reason, ToolBlockedReason::Unsupported);
        assert!(!fixture.0.join("version-executed").exists());
        assert!(!CAPTURE_OCCUPIED.load(Ordering::Acquire));
    }

    #[test]
    #[ignore = "G1 opt-in private fs-verity filesystem and freshly built internal supervisor required"]
    fn private_filesystem_version_failures_and_budget_release() {
        let fixture = PrivateFixture::new();
        let settings = AiSettings {
            provider: AiProvider::Codex,
            model: String::new(),
        };
        let supervisor = File::open(std::env::var_os("ARP_TEST_SUPERVISOR").unwrap()).unwrap();
        for (name, behavior, expected) in [
            ("nonzero", "return 9;", ErrorCode::ToolFailed),
            (
                "malformed",
                "puts(\"1.2.3 unexpected\");",
                ErrorCode::ToolFailed,
            ),
            (
                "flood",
                "for(int i=0;i<300000;i++) putchar('x');",
                ErrorCode::LimitExceeded,
            ),
            ("timeout", "for(;;) pause();", ErrorCode::ToolFailed),
        ] {
            let source = fixture.native(name, "unused", behavior);
            let policy = fixture.policy(&source);
            let error = prepare_with_policy(
                &settings,
                &source,
                &fixture.0,
                &policy,
                &supervisor,
                &AtomicBool::new(false),
            )
            .err()
            .expect("version must fail");
            assert_eq!(
                error.error.code, expected,
                "{name}: {}",
                error.error.message
            );
            let marker = fixture.0.join("version-executed");
            let pid: u32 = fs::read_to_string(&marker).unwrap().parse().unwrap();
            assert!(
                !PathBuf::from(format!("/proc/{pid}")).exists(),
                "{name}: child not collected"
            );
            fs::remove_file(marker).unwrap();
            assert!(!CAPTURE_OCCUPIED.load(Ordering::Acquire));
            assert_eq!(
                fs::read_dir(fixture.0.join("ai-tool-cache"))
                    .unwrap()
                    .count(),
                0
            );
        }
        let source = fixture.native("cancel", "unused", "for(;;) pause();");
        let policy = fixture.policy(&source);
        let cancel = AtomicBool::new(false);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let deadline = Instant::now() + Duration::from_secs(4);
                while !fixture.0.join("version-executed").exists() {
                    assert!(Instant::now() < deadline);
                    std::thread::sleep(Duration::from_millis(5));
                }
                cancel.store(true, Ordering::Release);
            });
            let error = prepare_with_policy(
                &settings,
                &source,
                &fixture.0,
                &policy,
                &supervisor,
                &cancel,
            )
            .err()
            .expect("version must cancel");
            assert_eq!(error.error.code, ErrorCode::Cancelled);
        });
        assert!(!CAPTURE_OCCUPIED.load(Ordering::Acquire));
        fs::remove_file(fixture.0.join("version-executed")).unwrap();
        let source = fixture.native("wrong-version", "unused", "puts(\"codex-cli 1.2.3\");");
        let policy = fixture.policy_version(&source, "1.2.4");
        assert!(
            prepare_with_policy(
                &settings,
                &source,
                &fixture.0,
                &policy,
                &supervisor,
                &AtomicBool::new(false)
            )
            .is_err()
        );
        assert!(!CAPTURE_OCCUPIED.load(Ordering::Acquire));
    }
}

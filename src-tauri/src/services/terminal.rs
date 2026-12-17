use std::{
    collections::{HashMap, HashSet},
    fmt,
    io::{Read, Write},
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use rustix::process::{Pid, Signal, kill_process};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::core::{
    operation::STREAM_CHUNK_LIMIT,
    workspace::{WorkspaceId, WorkspaceRegistry, WorkspaceTrust},
};

const OUTPUT_QUEUE_CHUNKS: usize = 64;
const MAX_TERMINAL_DIMENSION: u16 = 500;
const GRACEFUL_SHUTDOWN: Duration = Duration::from_secs(2);
const FORCED_SHUTDOWN: Duration = Duration::from_secs(3);
const REAPER_POLL: Duration = Duration::from_millis(20);
const PROCESS_SCAN_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct TerminalId(Uuid);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "type", content = "data")]
pub enum TerminalOutput {
    Folder,
    Data(Vec<u8>),
    Exited { code: Option<u32> },
    Closed,
    Failed,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalFrame {
    pub id: TerminalId,
    pub sequence: u64,
    pub event: TerminalOutput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<Option<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalError {
    Unauthorized,
    Untrusted,
    InvalidInput,
    LimitExceeded,
    ConfirmFallback,
    MissingShell,
    ProcessUnavailable,
    CleanupFailed,
    StateUnavailable,
}

impl fmt::Display for TerminalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unauthorized => "A sessão não pertence a esta janela e workspace.",
            Self::Untrusted => "Confie no workspace antes de abrir um terminal.",
            Self::InvalidInput => "Os parâmetros do terminal são inválidos.",
            Self::LimitExceeded => "O limite do terminal foi excedido.",
            Self::ConfirmFallback => "Confirme o uso de /bin/sh como alternativa para esta sessão.",
            Self::MissingShell => {
                "Nenhum shell executável disponível. Verifique a configuração da conta."
            }
            Self::ProcessUnavailable => "Não foi possível iniciar o shell configurado.",
            Self::CleanupFailed => "Não foi possível confirmar o encerramento do terminal.",
            Self::StateUnavailable => "O estado dos terminais está indisponível.",
        })
    }
}

impl std::error::Error for TerminalError {}

struct ExitState {
    code: Option<u32>,
    exited: bool,
    failed: bool,
}

struct Session {
    closing: AtomicBool,
    next_sequence: AtomicU64,
    owner_window: String,
    workspace_id: WorkspaceId,
    leader: ProcessIdentity,
    folder: Mutex<FolderSample>,
    master: Mutex<Box<dyn MasterPty + Send>>,
    writer: Mutex<Box<dyn Write + Send>>,
    output: Mutex<Option<Receiver<TerminalOutput>>>,
    exit: Arc<(Mutex<ExitState>, Condvar)>,
    process_members: Arc<Mutex<HashSet<ProcessIdentity>>>,
    output_thread: Mutex<Option<JoinHandle<()>>>,
    reaper_thread: Mutex<Option<JoinHandle<()>>>,
    shutdown_complete: Mutex<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ProcessIdentity {
    pid: i32,
    start_ticks: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ShellOrigin {
    Account,
    Environment,
    Fallback,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ShellInfo {
    pub name: String,
    pub origin: ShellOrigin,
}

struct ResolvedShell {
    path: PathBuf,
    origin: ShellOrigin,
}

struct FolderSample {
    previous: Option<String>,
    sampled: Instant,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalInfo {
    pub id: TerminalId,
    pub rows: u16,
    pub columns: u16,
    pub shell: ShellInfo,
    pub folder: String,
}

#[derive(Default)]
pub struct TerminalService {
    sessions: Mutex<HashMap<TerminalId, Arc<Session>>>,
}

impl TerminalService {
    /// One pull yields one chunk; the next pull is issued after frontend rendering.
    pub fn next_output(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: TerminalId,
    ) -> Result<Option<TerminalFrame>, TerminalError> {
        self.deliver_output(window, workspace_id, id, |frame| frame)
    }

    /// Keep the output lock through delivery. Closing waits for this lock before
    /// dismantling the session, including when a channel send is already in flight.
    pub fn deliver_output<T>(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: TerminalId,
        deliver: impl FnOnce(TerminalFrame) -> T,
    ) -> Result<Option<T>, TerminalError> {
        let session = self.session_for(window, workspace_id, id)?;
        let output = session
            .output
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?;
        let Some(receiver) = output.as_ref() else {
            return Err(TerminalError::Unauthorized);
        };
        let event = match receiver.recv_timeout(Duration::from_millis(500)) {
            Ok(event) => Some(event),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => Some(TerminalOutput::Closed),
        };
        if session.closing.load(Ordering::Acquire) {
            return Err(TerminalError::Unauthorized);
        }
        let mut sample = session
            .folder
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?;
        let mut folder = None;
        if sample.sampled.elapsed() >= Duration::from_millis(500) {
            sample.sampled = Instant::now();
            let current = leader_folder(session.leader);
            if sample.previous != current {
                sample.previous.clone_from(&current);
                folder = Some(current);
            }
        }
        let Some(event) = event.or_else(|| folder.as_ref().map(|_| TerminalOutput::Folder)) else {
            return Ok(None);
        };
        Ok(Some(deliver(TerminalFrame {
            id,
            sequence: session.next_sequence.fetch_add(1, Ordering::Relaxed),
            event,
            folder,
        })))
    }
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_account(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        confirmed: bool,
        rows: u16,
        columns: u16,
    ) -> Result<TerminalInfo, TerminalError> {
        if workspaces
            .get(window, workspace_id)
            .map_err(|_| TerminalError::Unauthorized)?
            .trust()
            != WorkspaceTrust::Trusted
        {
            return Err(TerminalError::Untrusted);
        }
        let account = account_shell();
        let environment = std::env::var_os("SHELL").map(PathBuf::from);
        let shell = resolve_shell(account.as_deref(), environment.as_deref(), confirmed)?;
        let mut info = self.open(workspaces, window, workspace_id, &shell.path, rows, columns)?;
        info.shell.origin = shell.origin;
        Ok(info)
    }

    pub fn open(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        shell: &Path,
        rows: u16,
        columns: u16,
    ) -> Result<TerminalInfo, TerminalError> {
        let workspace = workspaces
            .get(window, workspace_id)
            .map_err(|_| TerminalError::Unauthorized)?;
        if workspace.trust() != WorkspaceTrust::Trusted {
            return Err(TerminalError::Untrusted);
        }
        validate_shell(shell)?;
        validate_dimensions(rows, columns)?;

        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?;
        if workspaces
            .get(window, workspace_id)
            .map_err(|_| TerminalError::Unauthorized)?
            .trust()
            != WorkspaceTrust::Trusted
        {
            return Err(TerminalError::Untrusted);
        }
        if sessions
            .values()
            .filter(|session| session.workspace_id == workspace_id)
            .count()
            >= 4
        {
            return Err(TerminalError::LimitExceeded);
        }

        let system = native_pty_system();
        let pair = system
            .openpty(PtySize {
                rows,
                cols: columns,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|_| TerminalError::ProcessUnavailable)?;
        let shell_str = shell.to_str().ok_or(TerminalError::InvalidInput)?;
        let mut command = CommandBuilder::new(shell_str);
        command.arg("-i");
        let directory = workspace
            .directory_handle()
            .map_err(|_| TerminalError::ProcessUnavailable)?;
        command.cwd(format!("/proc/self/fd/{}", directory.as_raw_fd()));
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");
        let mut child = pair
            .slave
            .spawn_command(command)
            .map_err(|_| TerminalError::ProcessUnavailable)?;
        let child_pid = child
            .process_id()
            .and_then(|pid| i32::try_from(pid).ok())
            .filter(|pid| *pid > 0)
            .ok_or(TerminalError::ProcessUnavailable)?;
        let Some(foreground_group) = pair.master.process_group_leader() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(TerminalError::ProcessUnavailable);
        };
        if foreground_group != child_pid {
            let _ = child.kill();
            let _ = child.wait();
            return Err(TerminalError::ProcessUnavailable);
        }
        let Some(leader) = process_identity(child_pid) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(TerminalError::ProcessUnavailable);
        };

        let reader = match pair.master.try_clone_reader() {
            Ok(reader) => reader,
            Err(_) => {
                terminate_child(&mut *child, leader)?;
                return Err(TerminalError::ProcessUnavailable);
            }
        };
        let writer = match pair.master.take_writer() {
            Ok(writer) => writer,
            Err(_) => {
                terminate_child(&mut *child, leader)?;
                return Err(TerminalError::ProcessUnavailable);
            }
        };
        let (output_tx, output_rx) = mpsc::sync_channel(OUTPUT_QUEUE_CHUNKS);
        let exit = Arc::new((
            Mutex::new(ExitState {
                code: None,
                exited: false,
                failed: false,
            }),
            Condvar::new(),
        ));
        let process_members = Arc::new(Mutex::new(HashSet::from([leader])));
        let output_thread = match spawn_output_reader(reader, output_tx.clone()) {
            Ok(thread) => thread,
            Err(_) => {
                terminate_child(&mut *child, leader)?;
                return Err(TerminalError::ProcessUnavailable);
            }
        };
        let reaper_exit = Arc::clone(&exit);
        let reaper_members = Arc::clone(&process_members);
        let reaper_output = output_tx;
        let child_slot = Arc::new(Mutex::new(Some(child)));
        let reaper_child_slot = Arc::clone(&child_slot);
        let reaper_thread = match thread::Builder::new()
            .name("arp-terminal-reaper".to_owned())
            .spawn(move || {
                let child = reaper_child_slot
                    .lock()
                    .ok()
                    .and_then(|mut child| child.take());
                if let Some(child) = child {
                    reap_child(child, leader, reaper_members, reaper_exit, reaper_output);
                }
            }) {
            Ok(thread) => thread,
            Err(_) => {
                let mut child = child_slot
                    .lock()
                    .map_err(|_| TerminalError::StateUnavailable)?
                    .take()
                    .ok_or(TerminalError::CleanupFailed)?;
                terminate_child(&mut *child, leader)?;
                terminate_session(leader, &process_members, GRACEFUL_SHUTDOWN, FORCED_SHUTDOWN)?;
                drop(output_rx);
                output_thread
                    .join()
                    .map_err(|_| TerminalError::CleanupFailed)?;
                return Err(TerminalError::ProcessUnavailable);
            }
        };

        let id = TerminalId(Uuid::new_v4());
        let session = Arc::new(Session {
            closing: AtomicBool::new(false),
            next_sequence: AtomicU64::new(0),
            owner_window: window.to_owned(),
            workspace_id,
            leader,
            folder: Mutex::new(FolderSample {
                previous: Some(workspace.label().to_owned()),
                sampled: Instant::now(),
            }),
            master: Mutex::new(pair.master),
            writer: Mutex::new(writer),
            output: Mutex::new(Some(output_rx)),
            exit,
            process_members,
            output_thread: Mutex::new(Some(output_thread)),
            reaper_thread: Mutex::new(Some(reaper_thread)),
            shutdown_complete: Mutex::new(false),
        });
        sessions.insert(id, session);
        Ok(TerminalInfo {
            id,
            rows,
            columns,
            shell: ShellInfo {
                name: display_name(shell).unwrap_or_else(|| "Shell".into()),
                origin: ShellOrigin::Environment,
            },
            folder: workspace.label().to_owned(),
        })
    }

    pub fn write(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: TerminalId,
        bytes: &[u8],
    ) -> Result<(), TerminalError> {
        if bytes.is_empty() || bytes.len() > STREAM_CHUNK_LIMIT {
            return Err(if bytes.len() > STREAM_CHUNK_LIMIT {
                TerminalError::LimitExceeded
            } else {
                TerminalError::InvalidInput
            });
        }
        let session = self.session_for(window, workspace_id, id)?;
        let mut writer = session
            .writer
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?;
        writer
            .write_all(bytes)
            .and_then(|()| writer.flush())
            .map_err(|_| TerminalError::ProcessUnavailable)
    }

    pub fn resize(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: TerminalId,
        rows: u16,
        columns: u16,
    ) -> Result<(), TerminalError> {
        validate_dimensions(rows, columns)?;
        self.session_for(window, workspace_id, id)?
            .master
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?
            .resize(PtySize {
                rows,
                cols: columns,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|_| TerminalError::ProcessUnavailable)
    }

    pub fn read_output(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: TerminalId,
    ) -> Result<Vec<TerminalOutput>, TerminalError> {
        let session = self.session_for(window, workspace_id, id)?;
        let output = session
            .output
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?;
        let Some(receiver) = output.as_ref() else {
            return Ok(Vec::new());
        };
        let mut events = Vec::new();
        let mut bytes = 0usize;
        while events.len() < OUTPUT_QUEUE_CHUNKS {
            match receiver.try_recv() {
                Ok(TerminalOutput::Data(chunk)) => {
                    bytes = bytes.saturating_add(chunk.len());
                    events.push(TerminalOutput::Data(chunk));
                    if bytes >= STREAM_CHUNK_LIMIT * OUTPUT_QUEUE_CHUNKS {
                        break;
                    }
                }
                Ok(event) => events.push(event),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            }
        }
        Ok(events)
    }

    pub fn close(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: TerminalId,
    ) -> Result<(), TerminalError> {
        let session = self
            .sessions
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?
            .get(&id)
            .cloned()
            .ok_or(TerminalError::Unauthorized)?;
        authorize(&session, window, workspace_id)?;
        self.finish_close(id, &session)
    }

    fn finish_close(&self, id: TerminalId, session: &Arc<Session>) -> Result<(), TerminalError> {
        shutdown_session(session)?;
        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?;
        if sessions
            .get(&id)
            .is_some_and(|current| Arc::ptr_eq(current, session))
        {
            sessions.remove(&id);
        }
        Ok(())
    }

    pub fn close_workspace(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
    ) -> Result<(), TerminalError> {
        // A tab can complete its own close while the workspace is waiting for another PTY.
        let owned = self
            .sessions
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?
            .iter()
            .filter(|(_, session)| {
                session.owner_window == window && session.workspace_id == workspace_id
            })
            .map(|(id, session)| (*id, Arc::clone(session)))
            .collect::<Vec<_>>();
        for (id, session) in owned {
            self.finish_close(id, &session)?;
        }
        Ok(())
    }

    fn session_for(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: TerminalId,
    ) -> Result<Arc<Session>, TerminalError> {
        let session = self
            .sessions
            .lock()
            .map_err(|_| TerminalError::StateUnavailable)?
            .get(&id)
            .cloned()
            .ok_or(TerminalError::Unauthorized)?;
        authorize(&session, window, workspace_id)?;
        if session.closing.load(Ordering::Acquire) {
            return Err(TerminalError::Unauthorized);
        }
        Ok(session)
    }
}

fn authorize(
    session: &Session,
    window: &str,
    workspace_id: WorkspaceId,
) -> Result<(), TerminalError> {
    if session.owner_window != window || session.workspace_id != workspace_id {
        return Err(TerminalError::Unauthorized);
    }
    Ok(())
}

fn account_shell() -> Option<PathBuf> {
    use std::{
        ffi::{CStr, OsStr},
        os::unix::ffi::OsStrExt,
    };
    // getpwuid_r writes into entry and buffer. The shell is copied before either is dropped.
    let mut buffer = vec![0u8; 16384];
    loop {
        let mut entry = std::mem::MaybeUninit::<libc::passwd>::uninit();
        let mut result = std::ptr::null_mut();
        let status = unsafe {
            libc::getpwuid_r(
                libc::getuid(),
                entry.as_mut_ptr(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut result,
            )
        };
        if status == libc::ERANGE && buffer.len() < 1024 * 1024 {
            buffer.resize(buffer.len() * 2, 0);
            continue;
        }
        if status != 0 || result.is_null() {
            return None;
        }
        let shell = unsafe { (*result).pw_shell };
        if shell.is_null() {
            return None;
        }
        return Some(OsStr::from_bytes(unsafe { CStr::from_ptr(shell) }.to_bytes()).into());
    }
}

fn resolve_shell(
    account: Option<&Path>,
    environment: Option<&Path>,
    confirmed: bool,
) -> Result<ResolvedShell, TerminalError> {
    for (candidate, origin) in [
        (account, ShellOrigin::Account),
        (environment, ShellOrigin::Environment),
    ] {
        if let Some(path) = candidate
            && validate_shell(path).is_ok()
        {
            return Ok(ResolvedShell {
                path: path.into(),
                origin,
            });
        }
    }
    let path = Path::new("/bin/sh");
    validate_shell(path).map_err(|_| TerminalError::MissingShell)?;
    if !confirmed {
        return Err(TerminalError::ConfirmFallback);
    }
    Ok(ResolvedShell {
        path: path.into(),
        origin: ShellOrigin::Fallback,
    })
}

fn display_name(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    if name.chars().count() > 128
        || name.chars().any(|c| {
            c.is_control()
                || matches!(c as u32, 0x61c | 0x200e..=0x200f | 0x202a..=0x202e | 0x2066..=0x2069)
                || c == '\\'
        })
    {
        return None;
    }
    Some(name.into())
}

fn leader_folder(leader: ProcessIdentity) -> Option<String> {
    if process_identity(leader.pid)? != leader {
        return None;
    }
    let folder = std::fs::read_link(format!("/proc/{}/cwd", leader.pid)).ok()?;
    if process_identity(leader.pid)? != leader {
        return None;
    }
    display_name(&folder)
}

#[cfg(test)]
mod identity_tests;

fn validate_shell(shell: &Path) -> Result<(), TerminalError> {
    if !shell.is_absolute() || shell.to_str().is_none_or(|value| value.contains('\0')) {
        return Err(TerminalError::InvalidInput);
    }
    let metadata = std::fs::metadata(shell).map_err(|_| TerminalError::ProcessUnavailable)?;
    if !metadata.is_file() {
        return Err(TerminalError::InvalidInput);
    }
    use rustix::fs::{Access, AtFlags, CWD, accessat};
    accessat(CWD, shell, Access::EXEC_OK, AtFlags::EACCESS)
        .map_err(|_| TerminalError::InvalidInput)?;
    Ok(())
}

fn validate_dimensions(rows: u16, columns: u16) -> Result<(), TerminalError> {
    if rows == 0
        || columns == 0
        || rows > MAX_TERMINAL_DIMENSION
        || columns > MAX_TERMINAL_DIMENSION
    {
        return Err(TerminalError::InvalidInput);
    }
    Ok(())
}

fn spawn_output_reader(
    mut reader: Box<dyn Read + Send>,
    sender: SyncSender<TerminalOutput>,
) -> std::io::Result<JoinHandle<()>> {
    thread::Builder::new()
        .name("arp-terminal-output".to_owned())
        .spawn(move || {
            let mut buffer = vec![0; STREAM_CHUNK_LIMIT];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => {
                        let _ = sender.send(TerminalOutput::Closed);
                        return;
                    }
                    Ok(length) => {
                        if sender
                            .send(TerminalOutput::Data(buffer[..length].to_vec()))
                            .is_err()
                        {
                            return;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => {
                        let _ = sender.send(TerminalOutput::Failed);
                        return;
                    }
                }
            }
        })
}

fn reap_child(
    mut child: Box<dyn Child + Send + Sync>,
    leader: ProcessIdentity,
    members: Arc<Mutex<HashSet<ProcessIdentity>>>,
    exit: Arc<(Mutex<ExitState>, Condvar)>,
    output: SyncSender<TerminalOutput>,
) {
    let mut next_scan = Instant::now();
    loop {
        if Instant::now() >= next_scan
            && process_identity(leader.pid) == Some(leader)
            && let Ok(found) = session_members(leader.pid)
            && let Ok(mut known) = members.lock()
        {
            known.extend(found);
            next_scan = Instant::now() + PROCESS_SCAN_INTERVAL;
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if let Ok(mut state) = exit.0.lock() {
                    state.code = Some(status.exit_code());
                    state.exited = true;
                    exit.1.notify_all();
                }
                let _ = output.send(TerminalOutput::Exited {
                    code: Some(status.exit_code()),
                });
                return;
            }
            Ok(None) => thread::sleep(REAPER_POLL),
            Err(_) => {
                if let Ok(mut state) = exit.0.lock() {
                    state.exited = true;
                    state.failed = true;
                    exit.1.notify_all();
                }
                let _ = output.send(TerminalOutput::Failed);
                return;
            }
        }
    }
}

fn shutdown_session(session: &Session) -> Result<(), TerminalError> {
    session.closing.store(true, Ordering::Release);
    let mut complete = session
        .shutdown_complete
        .lock()
        .map_err(|_| TerminalError::StateUnavailable)?;
    if *complete {
        return Ok(());
    }
    let deadline = Instant::now() + GRACEFUL_SHUTDOWN + FORCED_SHUTDOWN;
    session
        .output
        .lock()
        .map_err(|_| TerminalError::StateUnavailable)?
        .take();
    terminate_session(
        session.leader,
        &session.process_members,
        GRACEFUL_SHUTDOWN,
        FORCED_SHUTDOWN,
    )?;
    wait_for_exit(
        &session.exit,
        deadline.saturating_duration_since(Instant::now()),
    )?;
    join_thread(&session.output_thread, deadline)?;
    join_thread(&session.reaper_thread, deadline)?;
    *complete = true;
    Ok(())
}

impl Drop for TerminalService {
    fn drop(&mut self) {
        let sessions = match self.sessions.lock() {
            Ok(mut sessions) => sessions
                .drain()
                .map(|(_, session)| session)
                .collect::<Vec<_>>(),
            Err(_) => return,
        };
        for session in sessions {
            if let Err(error) = shutdown_session(&session) {
                eprintln!("terminal cleanup failed during service drop: {error}");
            }
        }
    }
}

fn wait_for_exit(
    exit: &Arc<(Mutex<ExitState>, Condvar)>,
    timeout: Duration,
) -> Result<(), TerminalError> {
    let state = exit.0.lock().map_err(|_| TerminalError::StateUnavailable)?;
    let (state, timed) = exit
        .1
        .wait_timeout_while(state, timeout, |state| !state.exited)
        .map_err(|_| TerminalError::StateUnavailable)?;
    if timed.timed_out() && !state.exited {
        return Err(TerminalError::CleanupFailed);
    }
    if state.failed {
        return Err(TerminalError::CleanupFailed);
    }
    Ok(())
}

fn terminate_child(child: &mut dyn Child, leader: ProcessIdentity) -> Result<(), TerminalError> {
    let members = Arc::new(Mutex::new(session_identities(leader)?));
    signal_session(leader, &members, Signal::TERM)?;
    let graceful_deadline = Instant::now() + GRACEFUL_SHUTDOWN;
    let mut reaped = false;
    while Instant::now() < graceful_deadline {
        if !reaped {
            reaped = child
                .try_wait()
                .map_err(|_| TerminalError::CleanupFailed)?
                .is_some();
        }
        if reaped && session_is_gone(leader, &members)? {
            return Ok(());
        }
        thread::sleep(REAPER_POLL);
    }
    signal_session(leader, &members, Signal::KILL)?;
    let forced_deadline = Instant::now() + FORCED_SHUTDOWN;
    while Instant::now() < forced_deadline {
        if !reaped {
            reaped = child
                .try_wait()
                .map_err(|_| TerminalError::CleanupFailed)?
                .is_some();
        }
        if reaped && session_is_gone(leader, &members)? {
            return Ok(());
        }
        thread::sleep(REAPER_POLL);
    }
    Err(TerminalError::CleanupFailed)
}

fn terminate_session(
    leader: ProcessIdentity,
    members: &Arc<Mutex<HashSet<ProcessIdentity>>>,
    graceful: Duration,
    forced: Duration,
) -> Result<(), TerminalError> {
    signal_session(leader, members, Signal::TERM)?;
    let deadline = Instant::now() + graceful;
    while Instant::now() < deadline {
        if session_is_gone(leader, members)? {
            return Ok(());
        }
        thread::sleep(REAPER_POLL);
    }
    signal_session(leader, members, Signal::KILL)?;
    let forced_deadline = Instant::now() + forced;
    while Instant::now() < forced_deadline {
        if session_is_gone(leader, members)? {
            return Ok(());
        }
        thread::sleep(REAPER_POLL);
    }
    if session_is_gone(leader, members)? {
        Ok(())
    } else {
        Err(TerminalError::CleanupFailed)
    }
}

fn signal_session(
    leader: ProcessIdentity,
    members: &Arc<Mutex<HashSet<ProcessIdentity>>>,
    signal: Signal,
) -> Result<(), TerminalError> {
    let mut members = members
        .lock()
        .map_err(|_| TerminalError::StateUnavailable)?;
    if process_identity(leader.pid) == Some(leader) {
        members.extend(session_members(leader.pid)?);
        members.insert(leader);
    }
    for member in members.iter().copied() {
        if process_identity(member.pid) == Some(member)
            && let Some(pid) = Pid::from_raw(member.pid)
        {
            match kill_process(pid, signal) {
                Ok(()) | Err(rustix::io::Errno::SRCH) => {}
                Err(_) => return Err(TerminalError::CleanupFailed),
            }
        }
    }
    Ok(())
}

fn session_is_gone(
    leader: ProcessIdentity,
    members: &Arc<Mutex<HashSet<ProcessIdentity>>>,
) -> Result<bool, TerminalError> {
    let mut members = members
        .lock()
        .map_err(|_| TerminalError::StateUnavailable)?;
    if process_identity(leader.pid) == Some(leader) {
        members.extend(session_members(leader.pid)?);
    }
    members.retain(|member| process_identity(member.pid) == Some(*member));
    Ok(members.is_empty())
}

fn session_identities(leader: ProcessIdentity) -> Result<HashSet<ProcessIdentity>, TerminalError> {
    let mut members = HashSet::new();
    if process_identity(leader.pid) == Some(leader) {
        members.extend(session_members(leader.pid)?);
        members.insert(leader);
    }
    if members.is_empty() {
        return Err(TerminalError::CleanupFailed);
    }
    Ok(members)
}

fn session_members(session_id: i32) -> Result<Vec<ProcessIdentity>, TerminalError> {
    let entries = std::fs::read_dir("/proc").map_err(|_| TerminalError::CleanupFailed)?;
    let mut members = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else { continue };
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|value| value.parse::<i32>().ok())
        else {
            continue;
        };
        let Ok(stat) = std::fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        if let Some(identity) = parse_process_stat(pid, &stat)
            && process_session_id(&stat) == Some(session_id)
        {
            members.push(identity);
        }
    }
    Ok(members)
}

fn process_identity(pid: i32) -> Option<ProcessIdentity> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    parse_process_stat(pid, &stat)
}

fn parse_process_stat(pid: i32, stat: &str) -> Option<ProcessIdentity> {
    let close = stat.rfind(')')?;
    let fields = stat
        .get(close + 2..)?
        .split_whitespace()
        .collect::<Vec<_>>();
    let start_ticks = fields.get(19)?.parse().ok()?;
    Some(ProcessIdentity { pid, start_ticks })
}

fn process_session_id(stat: &str) -> Option<i32> {
    let close = stat.rfind(')')?;
    let fields = stat
        .get(close + 2..)?
        .split_whitespace()
        .collect::<Vec<_>>();
    fields.get(3)?.parse().ok()
}

fn join_thread(
    thread: &Mutex<Option<JoinHandle<()>>>,
    deadline: Instant,
) -> Result<(), TerminalError> {
    let mut slot = thread.lock().map_err(|_| TerminalError::StateUnavailable)?;
    if let Some(handle) = slot.as_ref() {
        while !handle.is_finished() {
            if Instant::now() >= deadline {
                return Err(TerminalError::CleanupFailed);
            }
            thread::sleep(REAPER_POLL);
        }
    }
    if let Some(handle) = slot.take() {
        handle.join().map_err(|_| TerminalError::CleanupFailed)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FailedReader;

    impl Read for FailedReader {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("controlled reader failure"))
        }
    }

    #[test]
    fn output_read_failure_is_distinct_from_normal_eof() {
        let (sender, receiver) = mpsc::sync_channel(1);
        let reader = spawn_output_reader(Box::new(FailedReader), sender).unwrap();
        assert_eq!(
            receiver.recv_timeout(Duration::from_secs(1)).unwrap(),
            TerminalOutput::Failed
        );
        reader.join().unwrap();
    }

    #[test]
    fn failed_child_wait_does_not_report_successful_cleanup() {
        let state = Arc::new((
            Mutex::new(ExitState {
                code: None,
                exited: true,
                failed: true,
            }),
            Condvar::new(),
        ));
        assert_eq!(
            wait_for_exit(&state, Duration::ZERO),
            Err(TerminalError::CleanupFailed)
        );
    }
}

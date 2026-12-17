use std::{
    collections::HashMap,
    env, fmt,
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::core::{
    error::{AppError, ErrorCode},
    operation::{CONTROL_MESSAGE_LIMIT, OperationBudget, OperationKind},
    workspace::{Workspace, WorkspaceId, WorkspaceRegistry, WorkspaceTarget, WorkspaceTrust},
};

const PHP_ACTOR_VERSION: &str = "2026.11.22.0";
const PHP_ACTOR_FRAME_LIMIT: usize = CONTROL_MESSAGE_LIMIT;
const PHP_ACTOR_HEADER_LIMIT: usize = 8 * 1024;

#[derive(Clone, Debug)]
pub struct AnalyzerConfig {
    /// PHP used to execute Phpactor; it is independent of the project's PHP target.
    pub php_runtime: PathBuf,
    /// A pinned, isolated Phpactor PHAR path. Installation is managed separately from projects.
    pub phpactor_phar: PathBuf,
    /// Explicit supervisor binary for Rust integration tests; absent in production builds.
    #[cfg(debug_assertions)]
    pub test_supervisor_executable: Option<PathBuf>,
}

impl AnalyzerConfig {
    pub fn from_environment() -> Self {
        let php_runtime = env::var_os("ARP_PHP_RUNTIME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("php"));
        let phpactor_phar = env::var_os("ARP_PHP_ACTOR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let data_home = env::var_os("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .or_else(|| {
                        env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
                    })
                    .unwrap_or_else(|| PathBuf::from("."));
                data_home
                    .join("arp/tools/phpactor")
                    .join(PHP_ACTOR_VERSION)
                    .join("phpactor.phar")
            });
        Self {
            php_runtime,
            phpactor_phar,
            #[cfg(debug_assertions)]
            test_supervisor_executable: None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageSessionInfo {
    pub id: String,
    pub php_target: String,
    pub laravel_major: Option<u32>,
    pub position_encoding: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageNotification {
    pub workspace_id: WorkspaceId,
    pub method: String,
    pub params: Value,
}

type NotificationHandler = Arc<dyn Fn(LanguageNotification) + Send + Sync>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LanguageError {
    Unauthorized,
    Untrusted,
    InvalidInput,
    ToolMissing,
    ToolFailed,
    LimitExceeded,
    Conflict,
    CleanupFailed,
}

impl fmt::Display for LanguageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unauthorized => "O workspace não está autorizado para esta janela.",
            Self::Untrusted => {
                "Confirme a confiança no workspace antes de iniciar o analisador PHP."
            }
            Self::InvalidInput => "A URI, o método ou os parâmetros LSP são inválidos.",
            Self::ToolMissing => "Phpactor ou o runtime PHP configurado não está disponível.",
            Self::ToolFailed => "A comunicação com o analisador PHP falhou.",
            Self::LimitExceeded => "A mensagem ou o tempo limite LSP foi excedido.",
            Self::Conflict => "Já existe uma sessão de linguagem para este workspace.",
            Self::CleanupFailed => "Não foi possível encerrar completamente o analisador PHP.",
        })
    }
}

impl std::error::Error for LanguageError {}

impl From<LanguageError> for AppError {
    fn from(error: LanguageError) -> Self {
        let (code, retryable) = match error {
            LanguageError::Unauthorized => (ErrorCode::Unauthorized, false),
            LanguageError::Untrusted => (ErrorCode::Untrusted, false),
            LanguageError::InvalidInput => (ErrorCode::InvalidInput, false),
            LanguageError::ToolMissing => (ErrorCode::ToolMissing, true),
            LanguageError::ToolFailed => (ErrorCode::ToolFailed, true),
            LanguageError::LimitExceeded => (ErrorCode::LimitExceeded, true),
            LanguageError::Conflict => (ErrorCode::Conflict, false),
            LanguageError::CleanupFailed => (ErrorCode::CleanupFailed, false),
        };
        AppError::new(code, error.to_string(), retryable)
    }
}

#[derive(Clone)]
struct SessionKey {
    window: String,
    workspace: WorkspaceId,
}

impl PartialEq for SessionKey {
    fn eq(&self, other: &Self) -> bool {
        self.window == other.window && self.workspace == other.workspace
    }
}

impl Eq for SessionKey {}

impl std::hash::Hash for SessionKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.window.hash(state);
        self.workspace.hash(state);
    }
}

pub struct LanguageService {
    config: AnalyzerConfig,
    sessions: Mutex<HashMap<SessionKey, Arc<LanguageSession>>>,
}

impl Default for LanguageService {
    fn default() -> Self {
        Self::new(AnalyzerConfig::from_environment())
    }
}

impl LanguageService {
    pub fn new(config: AnalyzerConfig) -> Self {
        Self {
            config,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    pub fn start(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
    ) -> Result<LanguageSessionInfo, LanguageError> {
        self.start_with_notifications(workspaces, window, workspace_id, |_| {})
    }

    pub fn start_with_notifications(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        on_notification: impl Fn(LanguageNotification) + Send + Sync + 'static,
    ) -> Result<LanguageSessionInfo, LanguageError> {
        let key = SessionKey {
            window: window.to_owned(),
            workspace: workspace_id,
        };
        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| LanguageError::ToolFailed)?;
        if sessions.contains_key(&key) {
            return Err(LanguageError::Conflict);
        }
        let workspace = workspaces
            .get(window, workspace_id)
            .map_err(|_| LanguageError::Unauthorized)?;
        if workspace.trust() != WorkspaceTrust::Trusted {
            return Err(LanguageError::Untrusted);
        }
        let target = workspace.target().ok_or(LanguageError::InvalidInput)?;
        validate_php_target(&target.php_target)?;
        let session = Arc::new(LanguageSession::spawn(
            &self.config,
            workspace.root(),
            target,
            workspace_id,
            Arc::new(on_notification),
        )?);
        sessions.insert(key.clone(), Arc::clone(&session));
        drop(sessions);
        let initialized = session.initialize(target).and_then(|()| {
            let current = workspaces
                .get(window, workspace_id)
                .map_err(|_| LanguageError::Unauthorized)?;
            if current.trust() != WorkspaceTrust::Trusted
                || current.generation() != workspace.generation()
                || session.client.stopped.load(Ordering::Acquire)
            {
                return Err(LanguageError::Untrusted);
            }
            Ok(())
        });
        if let Err(error) = initialized {
            session.stop()?;
            let mut sessions = self
                .sessions
                .lock()
                .map_err(|_| LanguageError::ToolFailed)?;
            if sessions
                .get(&key)
                .is_some_and(|current| Arc::ptr_eq(current, &session))
            {
                sessions.remove(&key);
            }
            return Err(error);
        }
        Ok(session.info.clone())
    }

    pub fn set_target(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        id: WorkspaceId,
        generation: u64,
        target: WorkspaceTarget,
    ) -> Result<Workspace, LanguageError> {
        // Start registers the child under this lock before initializing it.
        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| LanguageError::ToolFailed)?;
        let workspace = workspaces
            .get(window, id)
            .map_err(|_| LanguageError::Unauthorized)?;
        if workspace.generation() != generation {
            return Err(LanguageError::Conflict);
        }
        workspaces
            .validate_target(&target)
            .map_err(|_| LanguageError::InvalidInput)?;
        let key = SessionKey {
            window: window.into(),
            workspace: id,
        };
        if let Some(session) = sessions.get(&key) {
            session.stop()?;
            sessions.remove(&key);
        }
        workspaces
            .set_target(window, id, generation, target)
            .map_err(|_| LanguageError::Unauthorized)
    }

    pub fn notify(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        method: &str,
        params: Value,
    ) -> Result<(), LanguageError> {
        let session = self.session(workspaces, window, workspace_id)?;
        let params = normalize_notification(method, params, &session.root, workspace_id)?;
        session.client.notify(method, params)
    }

    pub fn request(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        request_id: &str,
        method: &str,
        params: Value,
    ) -> Result<Value, LanguageError> {
        if request_id.is_empty() || request_id.len() > 128 || !request_id.is_ascii() {
            return Err(LanguageError::InvalidInput);
        }
        let session = self.session(workspaces, window, workspace_id)?;
        let params = normalize_request(method, params, &session.root, workspace_id)?;
        let result =
            session
                .client
                .request(method, params, OperationKind::Point, Some(request_id))?;
        if matches!(
            method,
            "textDocument/definition" | "textDocument/references"
        ) {
            normalize_locations(result, &session.root, workspace_id)
        } else {
            Ok(result)
        }
    }

    pub fn cancel_request(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        request_id: &str,
    ) -> Result<(), LanguageError> {
        if request_id.is_empty() || request_id.len() > 128 || !request_id.is_ascii() {
            return Err(LanguageError::InvalidInput);
        }
        let session = self.session(workspaces, window, workspace_id)?;
        session.client.cancel_request(request_id)
    }

    pub fn stop(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
    ) -> Result<(), LanguageError> {
        workspaces
            .get(window, workspace_id)
            .map_err(|_| LanguageError::Unauthorized)?;
        self.stop_owned(window, workspace_id)
    }

    pub fn stop_workspace(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
    ) -> Result<(), LanguageError> {
        self.stop_owned(window, workspace_id)
    }

    fn session(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
    ) -> Result<Arc<LanguageSession>, LanguageError> {
        workspaces
            .get(window, workspace_id)
            .map_err(|_| LanguageError::Unauthorized)?;
        self.sessions
            .lock()
            .map_err(|_| LanguageError::ToolFailed)?
            .get(&SessionKey {
                window: window.to_owned(),
                workspace: workspace_id,
            })
            .cloned()
            .ok_or(LanguageError::ToolFailed)
    }

    fn stop_owned(&self, window: &str, workspace_id: WorkspaceId) -> Result<(), LanguageError> {
        let key = SessionKey {
            window: window.to_owned(),
            workspace: workspace_id,
        };
        let session = self
            .sessions
            .lock()
            .map_err(|_| LanguageError::ToolFailed)?
            .get(&key)
            .cloned();
        if let Some(session) = session {
            session.stop()?;
            let mut sessions = self
                .sessions
                .lock()
                .map_err(|_| LanguageError::ToolFailed)?;
            if sessions
                .get(&key)
                .is_some_and(|current| Arc::ptr_eq(current, &session))
            {
                sessions.remove(&key);
            }
        }
        Ok(())
    }
}

impl Drop for LanguageService {
    fn drop(&mut self) {
        let sessions = self
            .sessions
            .get_mut()
            .map(std::mem::take)
            .unwrap_or_default();
        for session in sessions.into_values() {
            if session.stop().is_err() {
                eprintln!("CLEANUP_FAILED while dropping LSP service");
            }
        }
    }
}

struct LanguageSession {
    info: LanguageSessionInfo,
    root: PathBuf,
    client: LspClient,
}

impl LanguageSession {
    fn spawn(
        config: &AnalyzerConfig,
        root: &Path,
        target: &crate::core::workspace::WorkspaceTarget,
        workspace_id: WorkspaceId,
        on_notification: NotificationHandler,
    ) -> Result<Self, LanguageError> {
        let phar = config
            .phpactor_phar
            .canonicalize()
            .map_err(|_| LanguageError::ToolMissing)?;
        if !phar.is_file() {
            return Err(LanguageError::ToolMissing);
        }
        let root = root.canonicalize().map_err(|_| LanguageError::ToolFailed)?;
        #[cfg(all(target_os = "linux", not(test)))]
        let (child, _analyzer_lifetime) = { spawn_supervised_analyzer(config, &phar, &root)? };
        #[cfg(any(not(target_os = "linux"), test))]
        let (child, _analyzer_lifetime) = {
            let mut command = Command::new(&config.php_runtime);
            command
                .arg(&phar)
                .arg("language-server")
                .current_dir(&root)
                .env_clear()
                .env("PATH", "/usr/local/bin:/usr/bin:/bin")
                .env("HOME", configured_home())
                .env("XDG_CONFIG_HOME", phpactor_state_dir("config"))
                .env("XDG_CACHE_HOME", phpactor_state_dir("cache"))
                .env("LANG", "C.UTF-8")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                command.process_group(0);
            }
            let child = command.spawn().map_err(|error| {
                if error.kind() == io::ErrorKind::NotFound {
                    LanguageError::ToolMissing
                } else {
                    LanguageError::ToolFailed
                }
            })?;
            (child, None)
        };
        let client = LspClient::new(
            child,
            Arc::clone(&on_notification),
            root.clone(),
            workspace_id,
            #[cfg(target_os = "linux")]
            _analyzer_lifetime,
        )?;
        Ok(Self {
            info: LanguageSessionInfo {
                id: Uuid::new_v4().to_string(),
                php_target: target.php_target.clone(),
                laravel_major: target.laravel_major,
                position_encoding: "utf-16".into(),
            },
            root,
            client,
        })
    }
    fn initialize(
        &self,
        target: &crate::core::workspace::WorkspaceTarget,
    ) -> Result<(), LanguageError> {
        let root_uri = path_to_file_uri(&self.root)?;
        let init_params = json!({
            "processId": std::process::id(),
            "rootUri": root_uri,
            "workspaceFolders": [{ "uri": root_uri, "name": "workspace" }],
            "capabilities": {
                "general": { "positionEncodings": ["utf-16"] },
                "textDocument": {
                    "completion": { "completionItem": { "snippetSupport": true } },
                    "definition": {}, "references": {},
                    "publishDiagnostics": { "relatedInformation": true, "versionSupport": true }
                }
            },
            "initializationOptions": { "php.version": target.php_target }
        });
        let initialized =
            self.client
                .request("initialize", init_params, OperationKind::Startup, None)?;
        let encoding = initialized["capabilities"]["positionEncoding"]
            .as_str()
            .unwrap_or("utf-16");
        if encoding != "utf-16" {
            let _ = self.client.stop();
            return Err(LanguageError::ToolFailed);
        }
        self.client.notify("initialized", json!({}))?;
        Ok(())
    }

    fn stop(&self) -> Result<(), LanguageError> {
        self.client.stop()
    }
}

#[cfg(target_os = "linux")]
const ANALYZER_LIFETIME_FD: i32 = 198;

#[cfg(all(target_os = "linux", not(test)))]
fn spawn_supervised_analyzer(
    config: &AnalyzerConfig,
    phar: &Path,
    root: &Path,
) -> Result<(Child, Option<std::os::unix::net::UnixStream>), LanguageError> {
    use std::os::fd::AsRawFd;
    use std::os::unix::{net::UnixStream, process::CommandExt};

    let (app_lifetime, helper_lifetime) =
        UnixStream::pair().map_err(|_| LanguageError::ToolFailed)?;
    let inherited_fd = helper_lifetime.as_raw_fd();
    #[cfg(debug_assertions)]
    let executable = match &config.test_supervisor_executable {
        Some(path) => path.clone(),
        None => env::current_exe().map_err(|_| LanguageError::ToolFailed)?,
    };
    #[cfg(not(debug_assertions))]
    let executable = env::current_exe().map_err(|_| LanguageError::ToolFailed)?;
    let mut command = Command::new(executable);
    command
        .arg("--internal-analyzer-supervisor")
        .arg(&config.php_runtime)
        .arg(phar)
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0);
    // SAFETY: dup2 is async-signal-safe and only installs this private lifetime socket at
    // the fixed helper descriptor before exec; no Rust allocation or locking occurs here.
    unsafe {
        command.pre_exec(move || {
            unsafe extern "C" {
                fn dup2(oldfd: i32, newfd: i32) -> i32;
            }
            if dup2(inherited_fd, ANALYZER_LIFETIME_FD) < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            LanguageError::ToolMissing
        } else {
            LanguageError::ToolFailed
        }
    })?;
    drop(helper_lifetime);
    Ok((child, Some(app_lifetime)))
}

/// Runs only when the ArP executable is re-entered through its private helper argument.
#[cfg(target_os = "linux")]
pub fn run_internal_analyzer_supervisor(args: &[std::ffi::OsString]) -> i32 {
    use std::os::{fd::FromRawFd, unix::net::UnixStream};

    if args.len() != 3 {
        return 2;
    }
    let runtime = PathBuf::from(&args[0]);
    let phar = PathBuf::from(&args[1]);
    let root = PathBuf::from(&args[2]);
    const F_SETFD: i32 = 2;
    const FD_CLOEXEC: i32 = 1;
    // SAFETY: descriptor 198 is installed by spawn_supervised_analyzer and owned by this
    // helper process. The helper is private and rejects invocation without exact arguments.
    let lifetime = unsafe { UnixStream::from_raw_fd(ANALYZER_LIFETIME_FD) };
    unsafe extern "C" {
        fn fcntl(fd: i32, command: i32, value: i32) -> i32;
    }
    // SAFETY: F_SETFD only changes this helper-owned descriptor's close-on-exec bit.
    if unsafe { fcntl(ANALYZER_LIFETIME_FD, F_SETFD, FD_CLOEXEC) } < 0 {
        return 2;
    }
    supervise_analyzer(lifetime, &runtime, &phar, &root)
}

#[cfg(target_os = "linux")]
fn supervise_analyzer(
    mut lifetime: std::os::unix::net::UnixStream,
    runtime: &Path,
    phar: &Path,
    root: &Path,
) -> i32 {
    if lifetime
        .set_read_timeout(Some(Duration::from_millis(100)))
        .is_err()
    {
        return 2;
    }
    let mut command = Command::new(runtime);
    command
        .arg(phar)
        .arg("language-server")
        .current_dir(root)
        .env_clear()
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .env("HOME", configured_home())
        .env("XDG_CONFIG_HOME", phpactor_state_dir("config"))
        .env("XDG_CACHE_HOME", phpactor_state_dir("cache"))
        .env("LANG", "C.UTF-8")
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut analyzer = match command.spawn() {
        Ok(child) => child,
        Err(_) => return 127,
    };
    let mut byte = [0_u8; 1];
    loop {
        use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
        match waitid(
            WaitId::Pid(Pid::from_child(&analyzer)),
            WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
        ) {
            // Keep the leader unreaped until after the group has been signaled. Otherwise
            // its PID/group identity can be reused before the cleanup signal is sent.
            Ok(Some(_)) => return cleanup_supervised_analyzer(&mut analyzer),
            Err(_) => return 1,
            Ok(None) => {}
        }
        match lifetime.read(&mut byte) {
            Ok(0) => return cleanup_supervised_analyzer(&mut analyzer),
            Ok(_) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return cleanup_supervised_analyzer(&mut analyzer),
        }
        thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(target_os = "linux")]
fn cleanup_supervised_analyzer(analyzer: &mut Child) -> i32 {
    use rustix::io::Errno;
    use rustix::process::{Pid, Signal, kill_process_group, test_kill_process_group};

    let group = Pid::from_child(analyzer);
    if !matches!(
        kill_process_group(group, Signal::TERM),
        Ok(()) | Err(Errno::SRCH)
    ) {
        return 1;
    }
    // Do not reap the leader until the final signal: its PID reserves the group identity.
    thread::sleep(Duration::from_millis(500));
    if !matches!(
        kill_process_group(group, Signal::KILL),
        Ok(()) | Err(Errno::SRCH)
    ) {
        return 1;
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut reaped = false;
    while Instant::now() < deadline {
        if !reaped {
            match analyzer.try_wait() {
                Ok(Some(_)) => reaped = true,
                Ok(None) => {}
                Err(_) => return 1,
            }
        }
        if reaped {
            match test_kill_process_group(group) {
                Err(Errno::SRCH) => return 0,
                Ok(()) => {}
                Err(_) => return 1,
            }
        }
        thread::sleep(Duration::from_millis(10));
    }
    1
}

struct LspClient {
    child: Mutex<Child>,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    #[cfg(target_os = "linux")]
    analyzer_lifetime: Mutex<Option<std::os::unix::net::UnixStream>>,
    #[cfg(target_os = "linux")]
    supervised: bool,
    responses: Mutex<Receiver<Value>>,
    request_lock: Mutex<()>,
    next_id: AtomicU64,
    active_request_id: AtomicU64,
    active_external_request_id: Mutex<Option<String>>,
    reader: Mutex<Option<JoinHandle<()>>>,
    server_request_writer: Mutex<Option<JoinHandle<()>>>,
    stopped: std::sync::atomic::AtomicBool,
    broken: std::sync::atomic::AtomicBool,
    cleanup_failed: std::sync::atomic::AtomicBool,
    shutdown: Mutex<()>,
}

impl LspClient {
    fn new(
        mut child: Child,
        on_notification: NotificationHandler,
        root: PathBuf,
        workspace_id: WorkspaceId,
        #[cfg(target_os = "linux")] mut analyzer_lifetime: Option<std::os::unix::net::UnixStream>,
    ) -> Result<Self, LanguageError> {
        let Some(stdin) = child.stdin.take() else {
            #[cfg(target_os = "linux")]
            cleanup_startup_child(&mut child, &mut analyzer_lifetime)?;
            #[cfg(not(target_os = "linux"))]
            terminate_child_group(&mut child)?;
            return Err(LanguageError::ToolFailed);
        };
        let Some(stdout) = child.stdout.take() else {
            drop(stdin);
            #[cfg(target_os = "linux")]
            cleanup_startup_child(&mut child, &mut analyzer_lifetime)?;
            #[cfg(not(target_os = "linux"))]
            terminate_child_group(&mut child)?;
            return Err(LanguageError::ToolFailed);
        };
        #[cfg(target_os = "linux")]
        if rustix::fs::fcntl_getfl(&stdin)
            .and_then(|flags| rustix::fs::fcntl_setfl(&stdin, flags | rustix::fs::OFlags::NONBLOCK))
            .is_err()
        {
            cleanup_startup_child(&mut child, &mut analyzer_lifetime)?;
            return Err(LanguageError::ToolFailed);
        }
        let (sender, responses) = mpsc::sync_channel(4);
        let (server_request_sender, server_request_receiver) = mpsc::sync_channel(4);
        let stdin = Arc::new(Mutex::new(Some(stdin)));
        let writer = Arc::clone(&stdin);
        let server_root = root.clone();
        let server_request_writer = match thread::Builder::new()
            .name("arp-phpactor-lsp-server-requests".to_owned())
            .spawn(move || {
                while let Ok(request) = server_request_receiver.recv() {
                    let response = server_request_response(&request, &server_root);
                    if write_server_response(&writer, &response).is_err() {
                        eprintln!("TOOL_FAILED while answering LSP server request");
                        break;
                    }
                }
            }) {
            Ok(writer) => writer,
            Err(_) => {
                #[cfg(target_os = "linux")]
                cleanup_startup_child(&mut child, &mut analyzer_lifetime)?;
                #[cfg(not(target_os = "linux"))]
                terminate_child_group(&mut child)?;
                return Err(LanguageError::ToolFailed);
            }
        };
        let reader = match thread::Builder::new()
            .name("arp-phpactor-lsp-reader".to_owned())
            .spawn(move || {
                read_responses(
                    stdout,
                    sender,
                    server_request_sender,
                    on_notification,
                    root,
                    workspace_id,
                )
            }) {
            Ok(reader) => reader,
            Err(_) => {
                drop(stdin);
                let writer_stopped = server_request_writer.join().is_ok();
                #[cfg(target_os = "linux")]
                cleanup_startup_child(&mut child, &mut analyzer_lifetime)?;
                #[cfg(not(target_os = "linux"))]
                terminate_child_group(&mut child)?;
                if !writer_stopped {
                    return Err(LanguageError::CleanupFailed);
                }
                return Err(LanguageError::ToolFailed);
            }
        };
        Ok(Self {
            child: Mutex::new(child),
            stdin,
            #[cfg(target_os = "linux")]
            supervised: analyzer_lifetime.is_some(),
            #[cfg(target_os = "linux")]
            analyzer_lifetime: Mutex::new(analyzer_lifetime),
            responses: Mutex::new(responses),
            request_lock: Mutex::new(()),
            next_id: AtomicU64::new(1),
            active_request_id: AtomicU64::new(0),
            active_external_request_id: Mutex::new(None),
            reader: Mutex::new(Some(reader)),
            server_request_writer: Mutex::new(Some(server_request_writer)),
            stopped: std::sync::atomic::AtomicBool::new(false),
            broken: std::sync::atomic::AtomicBool::new(false),
            cleanup_failed: std::sync::atomic::AtomicBool::new(false),
            shutdown: Mutex::new(()),
        })
    }

    fn request(
        &self,
        method: &str,
        params: Value,
        kind: OperationKind,
        external_request_id: Option<&str>,
    ) -> Result<Value, LanguageError> {
        let _serial = self
            .request_lock
            .lock()
            .map_err(|_| LanguageError::ToolFailed)?;
        if self.stopped.load(Ordering::Acquire) || self.broken.load(Ordering::Acquire) {
            return Err(LanguageError::ToolFailed);
        }
        self.request_inner(method, params, kind, external_request_id)
    }

    fn request_inner(
        &self,
        method: &str,
        params: Value,
        kind: OperationKind,
        external_request_id: Option<&str>,
    ) -> Result<Value, LanguageError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let response_id = Value::from(id);
        let timeout = if method == "shutdown" {
            Duration::from_millis(
                OperationBudget::for_kind(OperationKind::Persistent).graceful_shutdown_ms,
            )
        } else {
            OperationBudget::for_kind(kind)
                .timeout_ms
                .map(Duration::from_millis)
                .unwrap_or(Duration::from_secs(60))
        };
        let deadline = Instant::now() + timeout;
        self.send_until(
            &json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params}),
            deadline,
        )?;
        if let Some(external_request_id) = external_request_id {
            let mut active = self
                .active_external_request_id
                .lock()
                .map_err(|_| LanguageError::ToolFailed)?;
            *active = Some(external_request_id.to_owned());
        }
        self.active_request_id.store(id, Ordering::Release);
        let result = loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                let _ = self.send(
                    &json!({"jsonrpc":"2.0", "method":"$/cancelRequest", "params":{"id":id}}),
                );
                break Err(LanguageError::LimitExceeded);
            }
            let received = self
                .responses
                .lock()
                .map_err(|_| LanguageError::ToolFailed)?
                .recv_timeout(remaining);
            let message = match received {
                Ok(message) => message,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    let _ = self.send(
                        &json!({"jsonrpc":"2.0", "method":"$/cancelRequest", "params":{"id":id}}),
                    );
                    break Err(LanguageError::LimitExceeded);
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break Err(LanguageError::ToolFailed),
            };
            if message.get("id") != Some(&response_id) {
                continue;
            }
            if message.get("error").is_some() {
                break Err(LanguageError::ToolFailed);
            }
            break Ok(message.get("result").cloned().unwrap_or(Value::Null));
        };
        self.active_request_id.store(0, Ordering::Release);
        if let Ok(mut active) = self.active_external_request_id.lock() {
            *active = None;
        }
        result
    }

    fn cancel_request(&self, external_request_id: &str) -> Result<(), LanguageError> {
        let active = self
            .active_external_request_id
            .lock()
            .map_err(|_| LanguageError::ToolFailed)?;
        if active.as_deref() != Some(external_request_id) {
            return Ok(());
        }
        let id = self.active_request_id.load(Ordering::Acquire);
        if id != 0 {
            self.send(&json!({"jsonrpc":"2.0", "method":"$/cancelRequest", "params":{"id":id}}))?;
        }
        Ok(())
    }

    fn notify(&self, method: &str, params: Value) -> Result<(), LanguageError> {
        let _serial = self
            .request_lock
            .lock()
            .map_err(|_| LanguageError::ToolFailed)?;
        if self.stopped.load(Ordering::Acquire) || self.broken.load(Ordering::Acquire) {
            return Err(LanguageError::ToolFailed);
        }
        self.notify_inner(method, params)
    }

    fn notify_inner(&self, method: &str, params: Value) -> Result<(), LanguageError> {
        self.send(&json!({"jsonrpc":"2.0", "method":method, "params":params}))
    }

    fn send(&self, message: &Value) -> Result<(), LanguageError> {
        let control = matches!(
            message["method"].as_str(),
            Some("shutdown" | "exit" | "$/cancelRequest")
        );
        self.send_until(
            message,
            Instant::now()
                + if control {
                    Duration::from_millis(50)
                } else {
                    Duration::from_secs(60)
                },
        )
    }
    fn send_until(&self, message: &Value, deadline: Instant) -> Result<(), LanguageError> {
        let bytes = serde_json::to_vec(message).map_err(|_| LanguageError::InvalidInput)?;
        if bytes.len() > PHP_ACTOR_FRAME_LIMIT {
            return Err(LanguageError::LimitExceeded);
        }
        let mut stdin = loop {
            match self.stdin.try_lock() {
                Ok(guard) => break guard,
                Err(std::sync::TryLockError::Poisoned(_)) => return Err(LanguageError::ToolFailed),
                Err(std::sync::TryLockError::WouldBlock) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(std::sync::TryLockError::WouldBlock) => {
                    return Err(LanguageError::LimitExceeded);
                }
            }
        };
        let writer = stdin.as_mut().ok_or(LanguageError::ToolFailed)?;
        let mut frame = format!("Content-Length: {}\r\n\r\n", bytes.len()).into_bytes();
        frame.extend_from_slice(&bytes);
        let control = matches!(
            message["method"].as_str(),
            Some("shutdown" | "exit" | "$/cancelRequest")
        );
        let mut offset = 0;
        while offset < frame.len() {
            if Instant::now() >= deadline || (!control && self.stopped.load(Ordering::Acquire)) {
                self.broken.store(true, Ordering::Release);
                return Err(LanguageError::ToolFailed);
            }
            match writer.write(&frame[offset..]) {
                Ok(0) => {
                    self.broken.store(true, Ordering::Release);
                    return Err(LanguageError::ToolFailed);
                }
                Ok(length) => offset += length,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    self.broken.store(true, Ordering::Release);
                    return Err(LanguageError::ToolFailed);
                }
            }
        }
        if writer.flush().is_err() {
            self.broken.store(true, Ordering::Release);
            return Err(LanguageError::ToolFailed);
        }
        Ok(())
    }

    fn stop(&self) -> Result<(), LanguageError> {
        let _shutdown = self
            .shutdown
            .lock()
            .map_err(|_| LanguageError::CleanupFailed)?;
        if self.stopped.swap(true, Ordering::AcqRel) && !self.cleanup_failed.load(Ordering::Acquire)
        {
            return Ok(());
        }
        let result = self.stop_inner();
        self.cleanup_failed
            .store(result.is_err(), Ordering::Release);
        if result.is_err() {
            self.broken.store(true, Ordering::Release);
        }
        result
    }
    fn stop_inner(&self) -> Result<(), LanguageError> {
        let budget = OperationBudget::for_kind(OperationKind::Persistent);
        let started = Instant::now();
        let graceful_deadline = started + Duration::from_millis(budget.graceful_shutdown_ms);
        let deadline = graceful_deadline + Duration::from_millis(budget.forced_shutdown_ms);
        // An active/initializing request is interrupted by collecting its process group.
        if let Ok(_serial) = self.request_lock.try_lock()
            && !self.broken.load(Ordering::Acquire)
        {
            let shutdown =
                self.request_inner("shutdown", Value::Null, OperationKind::Startup, None);
            let exit = self.send_until(
                &json!({"jsonrpc":"2.0", "method":"exit", "params":null}),
                graceful_deadline,
            );
            if shutdown.is_err() || exit.is_err() {
                eprintln!(
                    "TOOL_FAILED during graceful LSP protocol shutdown; collecting process group"
                );
            }
        }
        #[cfg(target_os = "linux")]
        self.analyzer_lifetime
            .lock()
            .map_err(|_| LanguageError::CleanupFailed)?
            .take();
        self.stdin
            .lock()
            .map_err(|_| LanguageError::CleanupFailed)?
            .take();
        let mut child = self
            .child
            .lock()
            .map_err(|_| LanguageError::CleanupFailed)?;
        #[cfg(target_os = "linux")]
        {
            if self.supervised {
                // EOF asks the supervisor to collect the analyzer group. Killing the helper
                // here would bypass that cleanup, because it owns a different process group.
                loop {
                    match child.try_wait() {
                        Ok(Some(status)) if status.success() => break,
                        Ok(Some(_)) | Err(_) => return Err(LanguageError::CleanupFailed),
                        Ok(None) if Instant::now() >= deadline => {
                            return Err(LanguageError::CleanupFailed);
                        }
                        Ok(None) => thread::sleep(Duration::from_millis(10)),
                    }
                }
            } else {
                let graceful = graceful_deadline.saturating_duration_since(Instant::now());
                let remaining = deadline.saturating_duration_since(Instant::now());
                crate::core::operation::terminate_process_group_with_budget(
                    &mut child,
                    graceful,
                    remaining.saturating_sub(graceful),
                )
                .map_err(|_| LanguageError::CleanupFailed)?;
            }
        }
        #[cfg(not(target_os = "linux"))]
        terminate_child_group(&mut child)?;
        drop(child);
        let mut reader = self
            .reader
            .lock()
            .map_err(|_| LanguageError::CleanupFailed)?;
        if let Some(handle) = reader.as_ref() {
            while !handle.is_finished() {
                if Instant::now() >= deadline {
                    return Err(LanguageError::CleanupFailed);
                }
                thread::sleep(Duration::from_millis(10));
            }
        }
        if let Some(handle) = reader.take() {
            handle.join().map_err(|_| LanguageError::CleanupFailed)?;
        }
        if let Some(handle) = self
            .server_request_writer
            .lock()
            .map_err(|_| LanguageError::CleanupFailed)?
            .take()
        {
            while !handle.is_finished() {
                if Instant::now() >= deadline {
                    return Err(LanguageError::CleanupFailed);
                }
                thread::sleep(Duration::from_millis(10));
            }
            handle.join().map_err(|_| LanguageError::CleanupFailed)?;
        }
        Ok(())
    }
}

impl Drop for LspClient {
    fn drop(&mut self) {
        if self.stop().is_err() {
            eprintln!("CLEANUP_FAILED while dropping LSP client");
        }
    }
}

fn read_responses(
    stdout: impl Read,
    sender: SyncSender<Value>,
    server_requests: SyncSender<Value>,
    on_notification: NotificationHandler,
    root: PathBuf,
    workspace_id: WorkspaceId,
) {
    let mut reader = BufReader::new(stdout);
    loop {
        match read_frame(&mut reader) {
            Ok(Some(bytes)) => match serde_json::from_slice::<Value>(&bytes) {
                Ok(value) => {
                    if value.get("method").and_then(Value::as_str).is_some()
                        && value.get("id").is_some()
                    {
                        if server_requests.try_send(value).is_err() {
                            eprintln!("LIMIT_EXCEEDED or disconnected LSP server request queue");
                            return;
                        }
                    } else if value.get("id").is_some() {
                        if sender.try_send(value).is_err() {
                            eprintln!("LIMIT_EXCEEDED or disconnected LSP response queue");
                            return;
                        }
                    } else {
                        publish_notification(value, &root, workspace_id, &on_notification);
                    }
                }
                Err(_) => return,
            },
            Ok(None) | Err(_) => return,
        }
    }
}

fn server_request_response(request: &Value, root: &Path) -> Value {
    let id = request.get("id").cloned().unwrap_or(Value::Null);
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    let params = request.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "window/showMessageRequest"
        | "client/registerCapability"
        | "client/unregisterCapability" => Some(Value::Null),
        "workspace/configuration" => match params.get("items").and_then(Value::as_array) {
            Some(items) => Some(Value::Array(vec![Value::Null; items.len()])),
            None => {
                return json!({"jsonrpc":"2.0", "id":id, "error":{"code":-32602,"message":"Invalid params"}});
            }
        },
        "workspace/workspaceFolders" => {
            let folder = path_to_file_uri(root).ok().map(|uri| {
                json!({"uri":uri, "name":root.file_name().and_then(|name| name.to_str()).unwrap_or("workspace")})
            });
            Some(Value::Array(folder.into_iter().collect()))
        }
        _ => None,
    };
    match result {
        Some(result) => json!({"jsonrpc":"2.0", "id":id, "result":result}),
        None => {
            json!({"jsonrpc":"2.0", "id":id, "error":{"code":-32601,"message":"Method not found"}})
        }
    }
}

fn write_server_response(
    stdin: &Arc<Mutex<Option<ChildStdin>>>,
    response: &Value,
) -> Result<(), LanguageError> {
    let bytes = serde_json::to_vec(response).map_err(|_| LanguageError::InvalidInput)?;
    if bytes.len() > PHP_ACTOR_FRAME_LIMIT {
        return Err(LanguageError::LimitExceeded);
    }
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut writer = loop {
        match stdin.try_lock() {
            Ok(writer) => break writer,
            Err(std::sync::TryLockError::Poisoned(_)) => {
                return Err(LanguageError::ToolFailed);
            }
            Err(std::sync::TryLockError::WouldBlock) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(std::sync::TryLockError::WouldBlock) => {
                return Err(LanguageError::LimitExceeded);
            }
        }
    };
    let writer = writer.as_mut().ok_or(LanguageError::ToolFailed)?;
    let mut frame = format!("Content-Length: {}\r\n\r\n", bytes.len()).into_bytes();
    frame.extend_from_slice(&bytes);
    let mut offset = 0;
    while offset < frame.len() {
        if Instant::now() >= deadline {
            return Err(LanguageError::LimitExceeded);
        }
        match writer.write(&frame[offset..]) {
            Ok(0) => return Err(LanguageError::ToolFailed),
            Ok(length) => offset += length,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5))
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(LanguageError::ToolFailed),
        }
    }
    writer.flush().map_err(|_| LanguageError::ToolFailed)
}

fn publish_notification(
    message: Value,
    root: &Path,
    workspace_id: WorkspaceId,
    handler: &NotificationHandler,
) {
    if message.get("method").and_then(Value::as_str) != Some("textDocument/publishDiagnostics") {
        return;
    }
    let Some(mut params) = message.get("params").cloned() else {
        return;
    };
    let Some(uri) = params.get("uri").and_then(Value::as_str) else {
        return;
    };
    let Ok(path) = resolve_document_uri(uri, root, workspace_id) else {
        return;
    };
    let Ok(relative) = path.strip_prefix(root) else {
        return;
    };
    let Some(relative) = relative.to_str() else {
        return;
    };
    let Ok(uri) = path_to_arp_uri(workspace_id, relative) else {
        return;
    };
    params["uri"] = Value::String(uri);
    handler(LanguageNotification {
        workspace_id,
        method: "textDocument/publishDiagnostics".to_owned(),
        params,
    });
}

fn read_frame(reader: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut content_length = None;
    let mut total_header = 0;
    loop {
        let mut line = Vec::new();
        let count = reader
            .take(PHP_ACTOR_HEADER_LIMIT as u64)
            .read_until(b'\n', &mut line)?;
        if count == 0 {
            return if total_header == 0 {
                Ok(None)
            } else {
                Err(io::ErrorKind::UnexpectedEof.into())
            };
        }
        total_header += count;
        if total_header > PHP_ACTOR_HEADER_LIMIT || !line.ends_with(b"\n") {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if line == b"\r\n" || line == b"\n" {
            break;
        }
        let separator = line.iter().position(|byte| *byte == b':');
        if let Some(separator) = separator
            && line[..separator].eq_ignore_ascii_case(b"Content-Length")
        {
            if content_length.is_some() {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let value = std::str::from_utf8(&line[separator + 1..])
                .map_err(|_| io::ErrorKind::InvalidData)?
                .trim();
            content_length = Some(
                value
                    .parse::<usize>()
                    .map_err(|_| io::ErrorKind::InvalidData)?,
            );
        }
    }
    let length = content_length.ok_or(io::ErrorKind::InvalidData)?;
    if length > PHP_ACTOR_FRAME_LIMIT {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    Ok(Some(body))
}

fn configured_home() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
}

fn phpactor_state_dir(kind: &str) -> PathBuf {
    let (variable, fallback) = match kind {
        "config" => ("XDG_CONFIG_HOME", ".config"),
        _ => ("XDG_CACHE_HOME", ".cache"),
    };
    let base = env::var_os(variable)
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(fallback)))
        .unwrap_or_else(env::temp_dir);
    base.join("arp/phpactor")
}

fn normalize_request(
    method: &str,
    params: Value,
    root: &Path,
    workspace_id: WorkspaceId,
) -> Result<Value, LanguageError> {
    if !matches!(
        method,
        "textDocument/completion" | "textDocument/definition" | "textDocument/references"
    ) {
        return Err(LanguageError::InvalidInput);
    }
    normalize_document_params(params, root, workspace_id)
}

fn normalize_notification(
    method: &str,
    params: Value,
    root: &Path,
    workspace_id: WorkspaceId,
) -> Result<Value, LanguageError> {
    if !matches!(
        method,
        "textDocument/didOpen"
            | "textDocument/didChange"
            | "textDocument/didSave"
            | "textDocument/didClose"
    ) {
        return Err(LanguageError::InvalidInput);
    }
    normalize_document_params(params, root, workspace_id)
}

fn normalize_document_params(
    mut params: Value,
    root: &Path,
    workspace_id: WorkspaceId,
) -> Result<Value, LanguageError> {
    let uri = params
        .get("textDocument")
        .and_then(|document| document.get("uri"))
        .and_then(Value::as_str)
        .ok_or(LanguageError::InvalidInput)?;
    let path = resolve_document_uri(uri, root, workspace_id)?;
    let normalized_uri = path_to_file_uri(&path)?;
    params["textDocument"]["uri"] = Value::String(normalized_uri);
    Ok(params)
}

fn resolve_document_uri(
    uri: &str,
    root: &Path,
    workspace_id: WorkspaceId,
) -> Result<PathBuf, LanguageError> {
    if let Some(encoded) = uri.strip_prefix("file://") {
        let path = if encoded.starts_with('/') {
            encoded
        } else if let Some(path) = encoded.strip_prefix("localhost/") {
            return validate_decoded_path(&format!("/{path}"), root);
        } else {
            return Err(LanguageError::InvalidInput);
        };
        return validate_decoded_path(path, root);
    }
    let encoded_relative = uri
        .strip_prefix("arp://")
        .ok_or(LanguageError::InvalidInput)?;
    let (owner, encoded_path) = encoded_relative
        .split_once('/')
        .ok_or(LanguageError::InvalidInput)?;
    let expected_owner = serde_json::to_value(workspace_id)
        .map_err(|_| LanguageError::ToolFailed)?
        .as_str()
        .ok_or(LanguageError::ToolFailed)?
        .to_owned();
    if owner != expected_owner {
        return Err(LanguageError::InvalidInput);
    }
    let decoded = decode_uri_path(encoded_path)?;
    let relative = PathBuf::from(decoded);
    if relative.as_os_str().is_empty()
        || relative.is_absolute()
        || relative
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
    {
        return Err(LanguageError::InvalidInput);
    }
    validate_workspace_path(&root.join(relative), root)
}

fn normalize_locations(
    mut result: Value,
    root: &Path,
    workspace_id: WorkspaceId,
) -> Result<Value, LanguageError> {
    fn location(
        value: &mut Value,
        root: &Path,
        workspace_id: WorkspaceId,
    ) -> Result<(), LanguageError> {
        let object = value.as_object_mut().ok_or(LanguageError::ToolFailed)?;
        if object.contains_key("uri") && object.contains_key("targetUri") {
            return Err(LanguageError::ToolFailed);
        }
        let field = if object.contains_key("uri") {
            "uri"
        } else {
            "targetUri"
        };
        let uri = object
            .get(field)
            .and_then(Value::as_str)
            .ok_or(LanguageError::ToolFailed)?;
        let path =
            resolve_document_uri(uri, root, workspace_id).map_err(|_| LanguageError::ToolFailed)?;
        let canonical_root = root.canonicalize().map_err(|_| LanguageError::ToolFailed)?;
        let relative = path
            .strip_prefix(canonical_root)
            .map_err(|_| LanguageError::ToolFailed)?;
        let relative = relative.to_str().ok_or(LanguageError::ToolFailed)?;
        object.insert(
            field.to_owned(),
            Value::String(path_to_arp_uri(workspace_id, relative)?),
        );
        Ok(())
    }
    match &mut result {
        Value::Null => (),
        Value::Array(items) => {
            for item in items {
                location(item, root, workspace_id)?;
            }
        }
        Value::Object(_) => location(&mut result, root, workspace_id)?,
        _ => return Err(LanguageError::ToolFailed),
    }
    Ok(result)
}

fn validate_decoded_path(encoded: &str, root: &Path) -> Result<PathBuf, LanguageError> {
    let decoded = decode_uri_path(encoded)?;
    validate_workspace_path(Path::new(&decoded), root)
}

fn decode_uri_path(encoded: &str) -> Result<String, LanguageError> {
    let bytes = encoded.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = bytes
                .get(index + 1..index + 3)
                .ok_or(LanguageError::InvalidInput)?;
            let hex = std::str::from_utf8(hex).map_err(|_| LanguageError::InvalidInput)?;
            decoded.push(u8::from_str_radix(hex, 16).map_err(|_| LanguageError::InvalidInput)?);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    let decoded = String::from_utf8(decoded).map_err(|_| LanguageError::InvalidInput)?;
    if decoded.contains('\0') {
        return Err(LanguageError::InvalidInput);
    }
    Ok(decoded)
}

fn validate_workspace_path(path: &Path, root: &Path) -> Result<PathBuf, LanguageError> {
    let canonical = path
        .canonicalize()
        .map_err(|_| LanguageError::InvalidInput)?;
    let root = root
        .canonicalize()
        .map_err(|_| LanguageError::InvalidInput)?;
    if !canonical.starts_with(root) || !canonical.is_file() {
        return Err(LanguageError::InvalidInput);
    }
    Ok(canonical)
}

fn path_to_arp_uri(
    workspace_id: WorkspaceId,
    relative_path: &str,
) -> Result<String, LanguageError> {
    let id = serde_json::to_value(workspace_id)
        .map_err(|_| LanguageError::ToolFailed)?
        .as_str()
        .ok_or(LanguageError::ToolFailed)?
        .to_owned();
    let mut uri = format!("arp://{id}/");
    for (index, component) in Path::new(relative_path).components().enumerate() {
        let component = component
            .as_os_str()
            .to_str()
            .ok_or(LanguageError::InvalidInput)?;
        if index > 0 {
            uri.push('/');
        }
        for byte in component.as_bytes() {
            if byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~') {
                uri.push(*byte as char);
            } else {
                use fmt::Write as _;
                write!(uri, "%{byte:02X}").map_err(|_| LanguageError::InvalidInput)?;
            }
        }
    }
    Ok(uri)
}

fn validate_php_target(target: &str) -> Result<(), LanguageError> {
    let mut parts = target.split('.');
    let major = parts.next().and_then(|part| part.parse::<u8>().ok());
    let minor = parts.next().and_then(|part| part.parse::<u8>().ok());
    if parts.next().is_some() || major.is_none() || minor.is_none() || !target.contains('.') {
        return Err(LanguageError::InvalidInput);
    }
    Ok(())
}

fn path_to_file_uri(path: &Path) -> Result<String, LanguageError> {
    if !path.is_absolute() {
        return Err(LanguageError::InvalidInput);
    }
    let mut uri = String::from("file://");
    for byte in path.as_os_str().as_encoded_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(*byte, b'/' | b'-' | b'_' | b'.' | b'~') {
            uri.push(*byte as char);
        } else {
            use fmt::Write as _;
            write!(uri, "%{byte:02X}").map_err(|_| LanguageError::InvalidInput)?;
        }
    }
    Ok(uri)
}

#[cfg(target_os = "linux")]
fn cleanup_startup_child(
    child: &mut Child,
    analyzer_lifetime: &mut Option<std::os::unix::net::UnixStream>,
) -> Result<(), LanguageError> {
    if analyzer_lifetime.take().is_none() {
        return terminate_child_group(child);
    }
    let budget = OperationBudget::for_kind(OperationKind::Persistent);
    let deadline = Instant::now()
        + Duration::from_millis(budget.graceful_shutdown_ms + budget.forced_shutdown_ms);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(_)) | Err(_) => return Err(LanguageError::CleanupFailed),
            Ok(None) if Instant::now() >= deadline => return Err(LanguageError::CleanupFailed),
            Ok(None) => thread::sleep(Duration::from_millis(10)),
        }
    }
}

#[cfg(target_os = "linux")]
fn terminate_child_group(child: &mut Child) -> Result<(), LanguageError> {
    use rustix::io::Errno;
    use rustix::process::{Pid, Signal, kill_process_group, test_kill_process_group};

    let group = Pid::from_child(child);
    let _ = kill_process_group(group, Signal::TERM);
    let grace = Instant::now()
        + Duration::from_millis(
            OperationBudget::for_kind(OperationKind::Persistent).graceful_shutdown_ms,
        );
    while Instant::now() < grace {
        let _ = child.try_wait().map_err(|_| LanguageError::CleanupFailed)?;
        if matches!(test_kill_process_group(group), Err(Errno::SRCH)) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(20));
    }
    let _ = kill_process_group(group, Signal::KILL);
    let forced = Instant::now()
        + Duration::from_millis(
            OperationBudget::for_kind(OperationKind::Persistent).forced_shutdown_ms,
        );
    loop {
        let _ = child.try_wait().map_err(|_| LanguageError::CleanupFailed)?;
        if matches!(test_kill_process_group(group), Err(Errno::SRCH)) {
            return Ok(());
        }
        if Instant::now() >= forced {
            return Err(LanguageError::CleanupFailed);
        }
        thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(not(target_os = "linux"))]
fn terminate_child_group(child: &mut Child) -> Result<(), LanguageError> {
    child.kill().map_err(|_| LanguageError::CleanupFailed)?;
    child.wait().map_err(|_| LanguageError::CleanupFailed)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        AnalyzerConfig, LanguageError, LanguageService, PHP_ACTOR_FRAME_LIMIT, normalize_locations,
        path_to_arp_uri, path_to_file_uri, read_frame, resolve_document_uri,
        server_request_response, validate_php_target,
    };
    use crate::core::workspace::{WorkspaceRegistry, WorkspaceTarget, WorkspaceTrust};
    use serde_json::json;
    use std::{fs, io::Cursor, path::PathBuf, process::Command, thread, time::Duration};
    use uuid::Uuid;

    #[test]
    fn server_initiated_requests_get_protocol_valid_responses() {
        let dialog = server_request_response(
            &json!({
                "jsonrpc": "2.0", "id": 7, "method": "window/showMessageRequest", "params": {}
            }),
            std::path::Path::new("/tmp/demo"),
        );
        assert_eq!(dialog, json!({"jsonrpc":"2.0", "id":7, "result":null}));
        let configuration = server_request_response(
            &json!({
                "jsonrpc": "2.0", "id": "cfg", "method": "workspace/configuration",
                "params": {"items": [{"section":"php"}, {"section":"files"}]}
            }),
            std::path::Path::new("/tmp/demo"),
        );
        assert_eq!(
            configuration,
            json!({"jsonrpc":"2.0", "id":"cfg", "result":[null,null]})
        );
        let unknown = server_request_response(
            &json!({
                "jsonrpc": "2.0", "id": 9, "method": "unknown/method"
            }),
            std::path::Path::new("/tmp/demo"),
        );
        assert_eq!(unknown["error"]["code"], -32601);
    }

    #[test]
    fn server_request_with_same_id_does_not_satisfy_client_request() {
        let root = std::env::temp_dir().join(format!("arp-lsp-request-{}", Uuid::new_v4()));
        fs::create_dir_all(root.join("src")).unwrap();
        let file = root.join("src/demo.php");
        fs::write(&file, "<?php function demo() {}\n").unwrap();
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/lsp-server-request.py")
            .canonicalize()
            .unwrap();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open(
                "main",
                root.clone(),
                WorkspaceTarget {
                    php_target: "8.3".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        registry
            .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
            .unwrap();
        let service = LanguageService::new(AnalyzerConfig {
            php_runtime: PathBuf::from("python3"),
            phpactor_phar: fixture,
            #[cfg(debug_assertions)]
            test_supervisor_executable: None,
        });
        service.start(&registry, "main", workspace.id()).unwrap();
        let uri = path_to_file_uri(&file.canonicalize().unwrap()).unwrap();
        let result = service
            .request(
                &registry,
                "main",
                workspace.id(),
                "request-collision",
                "textDocument/definition",
                json!({"textDocument":{"uri":uri},"position":{"line":0,"character":20}}),
            )
            .unwrap();
        assert_eq!(result.as_array().map(Vec::len), Some(1));
        service.stop(&registry, "main", workspace.id()).unwrap();
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn analyzer_supervisor_reaps_process_group_when_lifetime_closes() {
        use super::supervise_analyzer;
        use std::os::unix::net::UnixStream;

        let root = std::env::temp_dir().join(format!("arp-supervisor-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        let analyzer = root.join("fake-analyzer.py");
        fs::write(
            &analyzer,
            "import pathlib, subprocess, sys, time\nchild=subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\npathlib.Path('pids').write_text(f'{__import__(\"os\").getpid()} {child.pid}')\nwhile True: time.sleep(1)\n",
        )
        .unwrap();
        let (app_lifetime, supervisor_lifetime) = UnixStream::pair().unwrap();
        let supervisor_root = root.clone();
        let supervisor = thread::spawn(move || {
            supervise_analyzer(
                supervisor_lifetime,
                std::path::Path::new("python3"),
                &analyzer,
                &supervisor_root,
            )
        });
        let pids_file = root.join("pids");
        let mut unrelated = Command::new("sleep").arg("30").spawn().unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !pids_file.exists() && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(pids_file.is_file(), "supervised analyzer did not start");
        let pids = fs::read_to_string(&pids_file).unwrap();
        drop(app_lifetime);
        assert_eq!(supervisor.join().unwrap(), 0);
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while pids
            .split_whitespace()
            .any(|pid| PathBuf::from("/proc").join(pid).exists())
            && std::time::Instant::now() < deadline
        {
            thread::sleep(Duration::from_millis(10));
        }
        let group_reaped = !pids
            .split_whitespace()
            .any(|pid| PathBuf::from("/proc").join(pid).exists());
        let unrelated_survived = unrelated.try_wait().unwrap().is_none();
        let _ = unrelated.kill();
        let _ = unrelated.wait();
        assert!(
            group_reaped,
            "analyzer process group remained after lifetime EOF: {pids}"
        );
        assert!(
            unrelated_survived,
            "supervisor signaled an unrelated process"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn analyzer_supervisor_reaps_descendant_when_leader_exits_first() {
        use super::supervise_analyzer;
        use std::os::unix::net::UnixStream;

        let root = std::env::temp_dir().join(format!("arp-supervisor-exit-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        let analyzer = root.join("fake-analyzer.py");
        fs::write(
            &analyzer,
            "import pathlib, subprocess, sys\nchild=subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\npathlib.Path('child.pid').write_text(str(child.pid))\n",
        )
        .unwrap();
        let (app_lifetime, supervisor_lifetime) = UnixStream::pair().unwrap();
        let supervisor_root = root.clone();
        let supervisor = thread::spawn(move || {
            supervise_analyzer(
                supervisor_lifetime,
                std::path::Path::new("python3"),
                &analyzer,
                &supervisor_root,
            )
        });
        assert_eq!(supervisor.join().unwrap(), 0);
        let pid = fs::read_to_string(root.join("child.pid")).unwrap();
        assert!(!PathBuf::from("/proc").join(pid).exists());
        drop(app_lifetime);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn startup_missing_stdin_closes_supervisor_lifetime_and_waits_for_exit() {
        use super::LspClient;
        use std::{io::Read, os::unix::net::UnixStream, process::Stdio, sync::Arc};

        let (app_lifetime, mut supervisor_lifetime) = UnixStream::pair().unwrap();
        let observed_eof = thread::spawn(move || {
            let mut byte = [0u8; 1];
            supervisor_lifetime.read(&mut byte).unwrap() == 0
        });
        let child = Command::new("/usr/bin/sleep")
            .arg("0.1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        let result = LspClient::new(
            child,
            Arc::new(|_| {}),
            PathBuf::from("/tmp"),
            serde_json::from_value(json!(Uuid::new_v4())).unwrap(),
            Some(app_lifetime),
        );
        assert!(matches!(result, Err(LanguageError::ToolFailed)));
        assert!(observed_eof.join().unwrap());
        assert!(!PathBuf::from(format!("/proc/{pid}")).exists());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn startup_missing_stdout_reports_supervisor_cleanup_failure() {
        use super::LspClient;
        use std::{os::unix::net::UnixStream, process::Stdio, sync::Arc};

        let (app_lifetime, _supervisor_lifetime) = UnixStream::pair().unwrap();
        let child = Command::new("/usr/bin/false")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let result = LspClient::new(
            child,
            Arc::new(|_| {}),
            PathBuf::from("/tmp"),
            serde_json::from_value(json!(Uuid::new_v4())).unwrap(),
            Some(app_lifetime),
        );
        assert!(matches!(result, Err(LanguageError::CleanupFailed)));
    }

    #[test]
    fn uri_validation_accepts_workspace_files_and_rejects_escape_and_other_schemes() {
        let root = std::env::temp_dir().join(format!("arp-lang-unit-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let file = root.join("A B.php");
        fs::write(&file, "<?php").unwrap();
        let uri = path_to_file_uri(&file.canonicalize().unwrap()).unwrap();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let workspace = workspaces
            .open(
                "main",
                root.clone(),
                WorkspaceTarget {
                    php_target: "7.0".to_owned(),
                    laravel_major: None,
                },
            )
            .unwrap();
        assert_eq!(
            resolve_document_uri(&uri, &root, workspace.id()).unwrap(),
            file.canonicalize().unwrap()
        );
        assert_eq!(
            resolve_document_uri("https://example.test/file.php", &root, workspace.id()),
            Err(LanguageError::InvalidInput)
        );
        let outside = root
            .parent()
            .unwrap()
            .join(format!("{}.php", Uuid::new_v4()));
        fs::write(&outside, "<?php").unwrap();
        let outside_uri = path_to_file_uri(&outside.canonicalize().unwrap()).unwrap();
        assert_eq!(
            resolve_document_uri(&outside_uri, &root, workspace.id()),
            Err(LanguageError::InvalidInput)
        );
        let virtual_uri = path_to_arp_uri(workspace.id(), "A B.php").unwrap();
        let translated = normalize_locations(
            json!([{"uri": uri, "range": {}}, {"targetUri": uri, "targetRange": {}}]),
            &root,
            workspace.id(),
        )
        .unwrap();
        assert_eq!(translated[0]["uri"], virtual_uri);
        assert_eq!(translated[1]["targetUri"], virtual_uri);
        assert_eq!(
            normalize_locations(
                json!({"uri": outside_uri, "range": {}}),
                &root,
                workspace.id()
            ),
            Err(LanguageError::ToolFailed)
        );
        assert_eq!(
            resolve_document_uri(&virtual_uri, &root, workspace.id()).unwrap(),
            file.canonicalize().unwrap()
        );
        assert_eq!(
            resolve_document_uri(
                &virtual_uri,
                &root,
                WorkspaceRegistry::new()
                    .unwrap()
                    .open(
                        "other",
                        root.clone(),
                        WorkspaceTarget {
                            php_target: "7.0".to_owned(),
                            laravel_major: None
                        }
                    )
                    .unwrap()
                    .id()
            ),
            Err(LanguageError::InvalidInput)
        );
        fs::remove_file(outside).unwrap();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn php_target_is_parsed_as_a_major_minor_pair() {
        assert!(validate_php_target("7.0").is_ok());
        assert!(validate_php_target("8.6").is_ok());
        assert_eq!(validate_php_target("7"), Err(LanguageError::InvalidInput));
        assert_eq!(
            validate_php_target("8.4.1"),
            Err(LanguageError::InvalidInput)
        );
    }

    #[test]
    fn stdio_frames_accept_case_insensitive_headers_and_reject_oversized_or_duplicate_lengths() {
        let mut valid = Cursor::new(b"content-length: 0\r\n\r\n".to_vec());
        assert_eq!(read_frame(&mut valid).unwrap(), Some(Vec::new()));

        let oversized = format!("Content-Length: {}\r\n\r\n", PHP_ACTOR_FRAME_LIMIT + 1);
        let mut oversized = Cursor::new(oversized.into_bytes());
        assert!(read_frame(&mut oversized).is_err());

        let mut duplicate = Cursor::new(b"Content-Length: 0\r\ncontent-length: 0\r\n\r\n".to_vec());
        assert!(read_frame(&mut duplicate).is_err());
    }

    #[test]
    fn untrusted_workspaces_do_not_start_analyzer_processes() {
        let root = std::env::temp_dir().join(format!("arp-lang-untrusted-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open(
                "main",
                root.clone(),
                WorkspaceTarget {
                    php_target: "7.0".to_owned(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let service = LanguageService::new(AnalyzerConfig {
            php_runtime: PathBuf::from("php"),
            phpactor_phar: root.join("missing.phar"),
            #[cfg(debug_assertions)]
            test_supervisor_executable: None,
        });
        assert_eq!(
            service.start(&registry, "main", workspace.id()),
            Err(LanguageError::Untrusted)
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn stdio_session_initializes_routes_allowed_requests_and_stops_cleanly() {
        let root = std::env::temp_dir().join(format!("arp-lang-session-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let php_file = root.join("Example.php");
        fs::write(&php_file, "<?php class Example {}\n").unwrap();
        let fake_analyzer = root.join("fake-phpactor.py");
        fs::write(
            &fake_analyzer,
            r#"import json, sys
def read_message():
    length = None
    while True:
        line = sys.stdin.buffer.readline()
        if not line: return None
        if line in (b'\r\n', b'\n'): break
        if line.lower().startswith(b'content-length:'):
            length = int(line.split(b':', 1)[1].strip())
    return json.loads(sys.stdin.buffer.read(length))
def send(message):
    data = json.dumps(message).encode()
    sys.stdout.buffer.write(('Content-Length: %d\r\n\r\n' % len(data)).encode() + data)
    sys.stdout.buffer.flush()
while True:
    message = read_message()
    if message is None: break
    method = message.get('method')
    if method == 'exit': break
    if method == '$/cancelRequest':
        send({'jsonrpc': '2.0', 'id': message['params']['id'], 'error': {'code': -32800, 'message': 'Request cancelled'}})
        continue
    if method == 'textDocument/definition':
        open('request-received', 'w').close()
        continue
    if 'id' in message:
        result = {'capabilities': {'positionEncoding': 'utf-16'}} if method == 'initialize' else None
        send({'jsonrpc': '2.0', 'id': message['id'], 'result': result})
"#,
        )
        .unwrap();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open(
                "main",
                root.clone(),
                WorkspaceTarget {
                    php_target: "7.0".to_owned(),
                    laravel_major: None,
                },
            )
            .unwrap();
        registry
            .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
            .unwrap();
        let python = Command::new("python3").arg("--version").output().unwrap();
        assert!(
            python.status.success(),
            "python3 is required for the fake LSP test process"
        );
        let service = LanguageService::new(AnalyzerConfig {
            php_runtime: PathBuf::from("python3"),
            phpactor_phar: fake_analyzer,
            #[cfg(debug_assertions)]
            test_supervisor_executable: None,
        });
        let info = service.start(&registry, "main", workspace.id()).unwrap();
        assert_eq!(info.php_target, "7.0");
        assert_eq!(info.position_encoding, "utf-16");
        assert_eq!(
            service.start(&registry, "main", workspace.id()),
            Err(LanguageError::Conflict)
        );
        let uri = path_to_file_uri(&php_file.canonicalize().unwrap()).unwrap();
        service.notify(&registry, "main", workspace.id(), "textDocument/didOpen", json!({ "textDocument": { "uri": uri, "languageId": "php", "version": 1, "text": "x".repeat(128 * 1024) } })).unwrap();
        assert_eq!(
            service
                .request(
                    &registry,
                    "main",
                    workspace.id(),
                    "request-1",
                    "textDocument/completion",
                    json!({
                        "textDocument": {"uri": uri}, "position": {"line": 0, "character": 12}
                    })
                )
                .unwrap(),
            serde_json::Value::Null
        );
        assert_eq!(
            service.request(
                &registry,
                "main",
                workspace.id(),
                "request-2",
                "workspace/executeCommand",
                json!({})
            ),
            Err(LanguageError::InvalidInput)
        );
        let root_for_request = root.clone();
        thread::scope(|scope| {
            let request = scope.spawn(|| {
                service.request(
                    &registry,
                    "main",
                    workspace.id(),
                    "slow-request",
                    "textDocument/definition",
                    json!({
                        "textDocument": {"uri": path_to_file_uri(&php_file.canonicalize().unwrap()).unwrap()},
                        "position": {"line": 0, "character": 12}
                    }),
                )
            });
            let marker = root_for_request.join("request-received");
            for _ in 0..100 {
                if marker.exists() {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }
            assert!(marker.exists(), "fake language server received the request");
            service
                .cancel_request(&registry, "main", workspace.id(), "slow-request")
                .unwrap();
            assert_eq!(request.join().unwrap(), Err(LanguageError::ToolFailed));
        });
        service.stop(&registry, "main", workspace.id()).unwrap();
        assert_eq!(
            service.request(
                &registry,
                "main",
                workspace.id(),
                "request-3",
                "textDocument/definition",
                json!({})
            ),
            Err(LanguageError::ToolFailed)
        );
        fs::remove_dir_all(root).unwrap();
    }
}

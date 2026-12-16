//! Linux project discovery, text search streams and explicit watches for open documents.
use crate::{
    core::{
        operation::{
            FILE_LIMIT, OPERATION_QUEUE_LIMIT, SEARCH_RESULT_LIMIT, STREAM_CHUNK_LIMIT,
            terminate_process_group,
        },
        workspace::{Workspace, WorkspaceId, WorkspaceRegistry},
    },
    security::redaction::redact_text,
};
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use rustix::fs::{Mode, OFlags, ResolveFlags, fcntl_getfl, fcntl_setfl, openat2};
use rustix::io::Errno;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{self, Read},
    os::fd::AsRawFd,
    os::unix::process::CommandExt,
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use uuid::Uuid;
const QUEUE: usize = OPERATION_QUEUE_LIMIT / STREAM_CHUNK_LIMIT;
const POLL: Duration = Duration::from_millis(10);
const DEADLINE: Duration = Duration::from_secs(60);
const FILE_NAME_DEADLINE: Duration = Duration::from_secs(10);
const FILE_NAME_QUERY_LIMIT: usize = 256;
const FILE_NAME_RESULT_LIMIT: usize = 200;
const FILE_NAME_RESPONSE_LIMIT: usize = 1024 * 1024;
// Safe upper bound for the serialized event fields outside the array of paths.
const FILE_NAME_EVENT_OVERHEAD: usize = 256;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct SearchId(Uuid);
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SearchQuery {
    pub pattern: String,
    pub regex: bool,
    pub extensions: Vec<String>,
    pub excludes: Vec<String>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchMatch {
    pub path: String,
    pub line: u64,
    pub text: String,
    pub ranges: Vec<ByteRange>,
}
#[derive(Clone, Debug, Serialize)]
pub struct ByteRange {
    pub start: usize,
    pub end: usize,
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EndStatus {
    Succeeded,
    Cancelled,
    Failed,
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SearchError {
    Unauthorized,
    InvalidInput,
    LimitExceeded,
    ToolMissing,
    ToolFailed,
    Cancelled,
    Timeout,
    CleanupFailed,
    WatchFailed,
    RescanRequired,
    Internal,
}
impl std::fmt::Display for SearchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Falha no serviço de busca: {self:?}")
    }
}
impl std::error::Error for SearchError {}
impl From<SearchError> for crate::core::error::AppError {
    fn from(error: SearchError) -> Self {
        use crate::core::error::{AppError, ErrorCode};
        let (code, message) = match error {
            SearchError::Unauthorized => (
                ErrorCode::Unauthorized,
                "A sessão de busca não está autorizada.",
            ),
            SearchError::InvalidInput => (
                ErrorCode::InvalidInput,
                "Confira a consulta, extensões e filtros de busca.",
            ),
            SearchError::LimitExceeded => (
                ErrorCode::LimitExceeded,
                "O limite de busca ou monitoramento foi excedido.",
            ),
            SearchError::ToolMissing => (
                ErrorCode::ToolMissing,
                "ripgrep não está disponível no caminho configurado.",
            ),
            SearchError::ToolFailed => (ErrorCode::ToolFailed, "ripgrep não concluiu a busca."),
            SearchError::Cancelled => (ErrorCode::Cancelled, "Busca cancelada."),
            SearchError::Timeout => (
                ErrorCode::ToolFailed,
                "A busca excedeu o prazo de 60 segundos.",
            ),
            SearchError::CleanupFailed => (
                ErrorCode::CleanupFailed,
                "Não foi possível confirmar o encerramento da busca.",
            ),
            SearchError::WatchFailed => (
                ErrorCode::ToolFailed,
                "Monitoramento de arquivos indisponível.",
            ),
            SearchError::RescanRequired => (
                ErrorCode::Conflict,
                "O monitoramento perdeu eventos; verifique o arquivo e reative a observação.",
            ),
            SearchError::Internal => (ErrorCode::Internal, "O estado da busca está indisponível."),
        };
        AppError::new(code, message, false)
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum StreamPayload {
    Match {
        result: SearchMatch,
    },
    FileNames {
        paths: Vec<String>,
        truncated: bool,
    },
    ExternalChange {
        path: String,
    },
    Finished {
        status: EndStatus,
        count: usize,
        error: Option<SearchError>,
        diagnostic: Option<String>,
    },
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamEvent {
    pub id: SearchId,
    pub sequence: u64,
    pub payload: StreamPayload,
}
struct Session {
    window: String,
    workspace: WorkspaceId,
    cancel: Arc<AtomicBool>,
    cleanup_failed: Arc<AtomicBool>,
    output: Mutex<Receiver<StreamEvent>>,
    end: Arc<Mutex<Option<StreamEvent>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}
pub struct SearchService {
    rg: PathBuf,
    sessions: Mutex<HashMap<SearchId, Arc<Session>>>,
}
struct Stream {
    id: SearchId,
    next: u64,
    count: usize,
    sender: SyncSender<StreamEvent>,
    cancel: Arc<AtomicBool>,
    cleanup_failed: Arc<AtomicBool>,
    end: Arc<Mutex<Option<StreamEvent>>>,
    deadline: Option<Instant>,
    diagnostic: Option<String>,
}
impl Stream {
    fn check(&self) -> Result<(), SearchError> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(SearchError::Cancelled);
        }
        if self
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            return Err(SearchError::Timeout);
        }
        Ok(())
    }
    fn emit(&mut self, payload: StreamPayload) -> Result<(), SearchError> {
        let mut event = StreamEvent {
            id: self.id,
            sequence: self.next,
            payload,
        };
        if serde_json::to_vec(&event)
            .map_err(|_| SearchError::Internal)?
            .len()
            > STREAM_CHUNK_LIMIT
        {
            return Err(SearchError::LimitExceeded);
        }
        loop {
            self.check()?;
            match self.sender.try_send(event) {
                Ok(()) => {
                    self.next += 1;
                    return Ok(());
                }
                Err(TrySendError::Full(returned)) => {
                    event = returned;
                    thread::sleep(POLL);
                }
                Err(TrySendError::Disconnected(_)) => return Err(SearchError::Cancelled),
            }
        }
    }
    fn finish(&self, result: Result<(), SearchError>) {
        if result == Err(SearchError::CleanupFailed) {
            self.cleanup_failed.store(true, Ordering::Release);
        }
        let (status, error) = match result {
            Ok(()) => (EndStatus::Succeeded, None),
            Err(SearchError::Cancelled) => (EndStatus::Cancelled, Some(SearchError::Cancelled)),
            Err(error) => (EndStatus::Failed, Some(error)),
        };
        if let Ok(mut end) = self.end.lock() {
            *end = Some(StreamEvent {
                id: self.id,
                sequence: self.next,
                payload: StreamPayload::Finished {
                    status,
                    count: self.count,
                    error,
                    diagnostic: self.diagnostic.clone(),
                },
            });
        }
    }
}
impl SearchService {
    pub fn detect() -> Self {
        let configured = std::env::var_os("ARP_RIPGREP")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute());
        let path = configured
            .or_else(|| {
                std::env::var_os("PATH").and_then(|paths| {
                    std::env::split_paths(&paths)
                        .filter(|p| p.is_absolute())
                        .map(|p| p.join("rg"))
                        .find(|p| p.is_file())
                })
            })
            .unwrap_or_else(|| PathBuf::from("/usr/bin/rg"));
        Self {
            rg: path,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    pub fn next_output(
        &self,
        window: &str,
        workspace: WorkspaceId,
        id: SearchId,
    ) -> Result<Option<StreamEvent>, SearchError> {
        let session = self.session(window, workspace, id)?;
        let receiver = session.output.lock().map_err(|_| SearchError::Internal)?;
        match receiver.recv_timeout(Duration::from_millis(500)) {
            Ok(event) => Ok(Some(event)),
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
            Err(mpsc::RecvTimeoutError::Disconnected) => Ok(session
                .end
                .lock()
                .map_err(|_| SearchError::Internal)?
                .take()),
        }
    }
    /// Absolute executable path selected in Rust; no executable/argv accepted over IPC.
    pub fn new(rg: PathBuf) -> Result<Self, SearchError> {
        if !rg.is_absolute() || rg.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(SearchError::InvalidInput);
        }
        if !rg.is_file() {
            return Err(SearchError::ToolMissing);
        }
        Ok(Self {
            rg,
            sessions: Mutex::new(HashMap::new()),
        })
    }
    pub fn start(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        query: SearchQuery,
    ) -> Result<SearchId, SearchError> {
        validate_query(&query)?;
        let workspace = workspaces
            .get(window, workspace_id)
            .map_err(|_| SearchError::Unauthorized)?;
        let rg = self.rg.clone();
        self.spawn(
            workspaces,
            window,
            workspace_id,
            Some(Instant::now() + DEADLINE),
            move |stream| search(&rg, &workspace, &query, stream),
        )
    }
    pub fn find_files(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        query: String,
    ) -> Result<SearchId, SearchError> {
        if query.len() > FILE_NAME_QUERY_LIMIT || query.contains('\0') || query.trim().is_empty() {
            return Err(SearchError::InvalidInput);
        }
        let workspace = workspaces
            .get(window, workspace_id)
            .map_err(|_| SearchError::Unauthorized)?;
        let rg = self.rg.clone();
        let query = query.trim().to_lowercase();
        self.spawn(
            workspaces,
            window,
            workspace_id,
            Some(Instant::now() + FILE_NAME_DEADLINE),
            move |stream| find_file_names(&rg, &workspace, &query, stream),
        )
    }
    pub fn watch(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        paths: Vec<String>,
    ) -> Result<SearchId, SearchError> {
        let workspace = workspaces
            .get(window, workspace_id)
            .map_err(|_| SearchError::Unauthorized)?;
        let watch = WatchState::new(&workspace, paths)?;
        self.spawn(workspaces, window, workspace_id, None, move |stream| {
            watch.run(stream)
        })
    }
    /// Fixed internal metadata watch; generic frontend paths still reject .git.
    pub fn watch_git_index(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
    ) -> Result<SearchId, SearchError> {
        let workspace = workspaces
            .get(window, workspace_id)
            .map_err(|_| SearchError::Unauthorized)?;
        if workspace.trust() != crate::core::workspace::WorkspaceTrust::Trusted {
            return Err(SearchError::Unauthorized);
        }
        let watch = WatchState::new_inner(&workspace, vec![".git/index".into()], true)?;
        self.spawn(workspaces, window, workspace_id, None, move |stream| {
            watch.run(stream)
        })
    }
    fn spawn(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace: WorkspaceId,
        deadline: Option<Instant>,
        run: impl FnOnce(&mut Stream) -> Result<(), SearchError> + Send + 'static,
    ) -> Result<SearchId, SearchError> {
        let mut sessions = self.sessions.lock().map_err(|_| SearchError::Internal)?;
        workspaces
            .get(window, workspace)
            .map_err(|_| SearchError::Unauthorized)?;
        if sessions
            .values()
            .filter(|s| s.workspace == workspace)
            .count()
            >= 4
        {
            return Err(SearchError::LimitExceeded);
        }
        let id = SearchId(Uuid::new_v4());
        let cancel = Arc::new(AtomicBool::new(false));
        let cleanup_failed = Arc::new(AtomicBool::new(false));
        let end = Arc::new(Mutex::new(None));
        let (sender, receiver) = mpsc::sync_channel(QUEUE);
        let mut stream = Stream {
            id,
            next: 0,
            count: 0,
            sender,
            cancel: Arc::clone(&cancel),
            cleanup_failed: Arc::clone(&cleanup_failed),
            end: Arc::clone(&end),
            deadline,
            diagnostic: None,
        };
        let worker = thread::Builder::new()
            .name("arp-search".into())
            .spawn(move || {
                let result = run(&mut stream);
                stream.finish(result);
            })
            .map_err(|_| SearchError::Internal)?;
        sessions.insert(
            id,
            Arc::new(Session {
                window: window.into(),
                workspace,
                cancel,
                cleanup_failed,
                end,
                output: Mutex::new(receiver),
                worker: Mutex::new(Some(worker)),
            }),
        );
        Ok(id)
    }
    fn session(
        &self,
        window: &str,
        workspace: WorkspaceId,
        id: SearchId,
    ) -> Result<Arc<Session>, SearchError> {
        let session = self
            .sessions
            .lock()
            .map_err(|_| SearchError::Internal)?
            .get(&id)
            .cloned()
            .ok_or(SearchError::Unauthorized)?;
        if session.window != window || session.workspace != workspace {
            return Err(SearchError::Unauthorized);
        }
        Ok(session)
    }
    pub fn read_output(
        &self,
        window: &str,
        workspace: WorkspaceId,
        id: SearchId,
    ) -> Result<Vec<StreamEvent>, SearchError> {
        let session = self.session(window, workspace, id)?;
        let receiver = session.output.lock().map_err(|_| SearchError::Internal)?;
        let mut events = Vec::new();
        for _ in 0..QUEUE {
            match receiver.try_recv() {
                Ok(event) => events.push(event),
                Err(TryRecvError::Disconnected) => {
                    // Only deliver the end after all queued data, exactly once.
                    if let Some(end) = session
                        .end
                        .lock()
                        .map_err(|_| SearchError::Internal)?
                        .take()
                    {
                        events.push(end);
                    }
                    break;
                }
                Err(TryRecvError::Empty) => break,
            }
        }
        Ok(events)
    }
    pub fn cancel(
        &self,
        window: &str,
        workspace: WorkspaceId,
        id: SearchId,
    ) -> Result<(), SearchError> {
        let session = self.session(window, workspace, id)?;
        shutdown(&session)
    }
    pub fn close(
        &self,
        window: &str,
        workspace: WorkspaceId,
        id: SearchId,
    ) -> Result<(), SearchError> {
        let session = self.session(window, workspace, id)?;
        self.close_session(id, &session)
    }
    fn close_session(&self, id: SearchId, session: &Session) -> Result<(), SearchError> {
        shutdown(session)?;
        self.sessions
            .lock()
            .map_err(|_| SearchError::Internal)?
            .remove(&id);
        Ok(())
    }
    pub fn close_workspace(&self, window: &str, workspace: WorkspaceId) -> Result<(), SearchError> {
        let sessions = self
            .sessions
            .lock()
            .map_err(|_| SearchError::Internal)?
            .iter()
            .filter(|(_, session)| session.window == window && session.workspace == workspace)
            .map(|(id, session)| (*id, Arc::clone(session)))
            .collect::<Vec<_>>();
        for (id, session) in sessions {
            self.close_session(id, &session)?;
        }
        Ok(())
    }
}
fn shutdown(session: &Session) -> Result<(), SearchError> {
    session.cancel.store(true, Ordering::Release);
    let mut worker = session.worker.lock().map_err(|_| SearchError::Internal)?;
    let deadline = Instant::now() + Duration::from_secs(5);
    if let Some(handle) = worker.as_ref() {
        while !handle.is_finished() {
            if Instant::now() >= deadline {
                return Err(SearchError::CleanupFailed);
            }
            thread::sleep(POLL);
        }
    }
    if let Some(handle) = worker.take() {
        handle.join().map_err(|_| SearchError::CleanupFailed)?;
    }
    if session.cleanup_failed.load(Ordering::Acquire) {
        return Err(SearchError::CleanupFailed);
    }
    Ok(())
}
impl Drop for SearchService {
    fn drop(&mut self) {
        if let Ok(sessions) = self.sessions.get_mut() {
            for session in sessions.values() {
                if let Err(error) = shutdown(session) {
                    eprintln!("search cleanup failed: {error}");
                }
            }
        }
    }
}
fn validate_query(query: &SearchQuery) -> Result<(), SearchError> {
    if query.pattern.is_empty()
        || query.pattern.len() > 4096
        || query.pattern.contains('\0')
        || query.extensions.len() > 32
        || query.excludes.len() > 32
        || query
            .extensions
            .iter()
            .any(|s| s.is_empty() || s.len() > 32 || !s.chars().all(|c| c.is_ascii_alphanumeric()))
        || query
            .excludes
            .iter()
            .any(|s| s.is_empty() || s.len() > 1024 || s.contains(['\0', '\n']))
    {
        return Err(SearchError::InvalidInput);
    }
    Ok(())
}
fn relative(path: &str) -> Result<&Path, SearchError> {
    relative_inner(path, false)
}
fn relative_inner(path: &str, allow_git: bool) -> Result<&Path, SearchError> {
    let path = Path::new(path);
    if path.as_os_str().is_empty()
        || path.as_os_str().as_encoded_bytes().contains(&0)
        || path.as_os_str().len() > 4096
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        || (!allow_git && path.components().any(|c| c.as_os_str() == ".git"))
    {
        return Err(SearchError::InvalidInput);
    }
    Ok(path)
}
fn command(rg: &Path, root: &File) -> Command {
    let mut command = Command::new(rg);
    command
        .current_dir(format!("/proc/self/fd/{}", root.as_raw_fd()))
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LANG", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    command.arg("--no-config");
    command
}

fn discover(
    rg: &Path,
    root: &File,
    excludes: &[String],
    stream: &mut Stream,
) -> Result<(Vec<u8>, bool), SearchError> {
    let mut list = command(rg, root);
    list.args([
        "--files",
        "--null",
        "--no-ignore-parent",
        "--no-ignore-global",
        "--no-follow",
        "--one-file-system",
    ]);
    for exclude in excludes {
        list.arg("--glob").arg(format!("!{exclude}"));
    }
    list.args(["--glob", "!**/.git", "."]);
    let mut names = Vec::new();
    let mut truncated = false;
    let result = run_rg(&mut list, stream, |bytes, _| {
        let remaining = OPERATION_QUEUE_LIMIT - names.len();
        if bytes.len() > remaining {
            names.extend_from_slice(&bytes[..remaining]);
            truncated = true;
            return Err(SearchError::LimitExceeded);
        }
        names.extend_from_slice(bytes);
        Ok(())
    });
    match result {
        Ok(()) => Ok((names, false)),
        Err(SearchError::LimitExceeded) if truncated => Ok((names, true)),
        Err(error) => Err(error),
    }
}

fn find_file_names(
    rg: &Path,
    workspace: &Workspace,
    query: &str,
    stream: &mut Stream,
) -> Result<(), SearchError> {
    let root = workspace
        .directory_handle()
        .map_err(|_| SearchError::Unauthorized)?;
    let (names, mut truncated) = discover(rg, &root, &[], stream)?;

    let mut chunk = Vec::new();
    let mut chunk_size = FILE_NAME_EVENT_OVERHEAD;
    // Allow for the final status event as well as the path chunks.
    let mut response_size = STREAM_CHUNK_LIMIT + chunk_size;
    for record in names.split_inclusive(|byte| *byte == 0) {
        stream.check()?;
        // Discovery can be cut in the middle of a name.
        let Some(bytes) = record.strip_suffix(&[0]) else {
            break;
        };
        let Ok(path) = std::str::from_utf8(bytes) else {
            continue;
        };
        let path = path.strip_prefix("./").unwrap_or(path);
        let Ok(relative) = relative(path) else {
            continue;
        };
        if !path.to_lowercase().contains(query) || !is_project_file(&root, relative)? {
            continue;
        }

        let path_size = serde_json::to_vec(path)
            .map_err(|_| SearchError::Internal)?
            .len()
            + 1;
        let needs_chunk = chunk_size + path_size > STREAM_CHUNK_LIMIT;
        let chunk_overhead = if needs_chunk {
            FILE_NAME_EVENT_OVERHEAD
        } else {
            0
        };
        if stream.count == FILE_NAME_RESULT_LIMIT
            || response_size + chunk_overhead + path_size > FILE_NAME_RESPONSE_LIMIT
        {
            truncated = true;
            break;
        }
        if needs_chunk {
            stream.emit(StreamPayload::FileNames {
                paths: std::mem::take(&mut chunk),
                truncated: false,
            })?;
            chunk_size = FILE_NAME_EVENT_OVERHEAD;
        }
        chunk.push(path.to_owned());
        stream.count += 1;
        chunk_size += path_size;
        response_size += chunk_overhead + path_size;
    }
    stream.emit(StreamPayload::FileNames {
        paths: chunk,
        truncated,
    })
}

fn is_project_file(root: &File, relative: &Path) -> Result<bool, SearchError> {
    let handle = match openat2(
        root,
        relative,
        OFlags::PATH | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
    ) {
        Ok(handle) => File::from(handle),
        Err(
            Errno::NOENT
            | Errno::NOTDIR
            | Errno::LOOP
            | Errno::XDEV
            | Errno::ACCESS
            | Errno::PERM
            | Errno::AGAIN,
        ) => return Ok(false),
        Err(_) => return Err(SearchError::Internal),
    };
    handle
        .metadata()
        .map(|metadata| metadata.is_file())
        .map_err(|_| SearchError::Internal)
}

fn search(
    rg: &Path,
    workspace: &Workspace,
    query: &SearchQuery,
    stream: &mut Stream,
) -> Result<(), SearchError> {
    let root = workspace
        .directory_handle()
        .map_err(|_| SearchError::Unauthorized)?;
    // Compile even when discovery finds no eligible file. Stdin is a closed /dev/null.
    let mut validate = command(rg, &root);
    validate
        .args(["--regex-size-limit=10M", "--regexp"])
        .arg(&query.pattern);
    if !query.regex {
        validate.arg("--fixed-strings");
    }
    validate.args(["--", "-"]);
    run_rg(&mut validate, stream, |_, _| Ok(()))?;
    let (names, truncated) = discover(rg, &root, &query.excludes, stream)?;
    if truncated {
        return Err(SearchError::LimitExceeded);
    }
    let paths = names
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|bytes| {
            let text = std::str::from_utf8(bytes).map_err(|_| SearchError::InvalidInput)?;
            let text = text.strip_prefix("./").unwrap_or(text);
            relative(text)?;
            Ok(text.to_owned())
        })
        .collect::<Result<Vec<_>, SearchError>>()?;
    for batch in paths.chunks(32) {
        stream.check()?;
        let mut handles = Vec::new();
        let mut aliases = HashMap::new();
        for path in batch {
            if !query.extensions.is_empty()
                && !Path::new(path)
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| query.extensions.iter().any(|x| x == e))
            {
                continue;
            }
            let handle = workspace
                .open_file(Path::new(path))
                .map_err(|_| SearchError::Unauthorized)?;
            if handle
                .metadata()
                .map_err(|_| SearchError::ToolFailed)?
                .len()
                > FILE_LIMIT as u64
            {
                return Err(SearchError::LimitExceeded);
            }
            let alias = format!("/proc/{}/fd/{}", std::process::id(), handle.as_raw_fd());
            aliases.insert(alias, path.clone());
            handles.push(handle);
        }
        if handles.is_empty() {
            continue;
        }
        let mut search = command(rg, &root);
        search.args([
            "--json",
            "--line-buffered",
            "--no-mmap",
            "--no-heading",
            "--color=never",
            "--regex-size-limit=10M",
        ]);
        if !query.regex {
            search.arg("--fixed-strings");
        }
        search.arg("--regexp").arg(&query.pattern).arg("--");
        for alias in aliases.keys() {
            search.arg(alias);
        }
        let mut pending = Vec::new();
        run_rg(&mut search, stream, |bytes, stream| {
            for byte in bytes {
                if *byte == b'\n' {
                    parse_match(&pending, &aliases, stream)?;
                    pending.clear();
                } else {
                    if pending.len() >= STREAM_CHUNK_LIMIT {
                        return Err(SearchError::LimitExceeded);
                    }
                    pending.push(*byte);
                }
            }
            Ok(())
        })?;
        if !pending.is_empty() {
            return Err(SearchError::ToolFailed);
        }
    }
    Ok(())
}
fn parse_match(
    line: &[u8],
    aliases: &HashMap<String, String>,
    stream: &mut Stream,
) -> Result<(), SearchError> {
    let value: serde_json::Value =
        serde_json::from_slice(line).map_err(|_| SearchError::ToolFailed)?;
    if value["type"] != "match" {
        return Ok(());
    }
    let data = &value["data"];
    let alias = data["path"]["text"]
        .as_str()
        .ok_or(SearchError::InvalidInput)?;
    let path = aliases.get(alias).ok_or(SearchError::Unauthorized)?.clone();
    let text = data["lines"]["text"]
        .as_str()
        .ok_or(SearchError::InvalidInput)?
        .to_owned();
    let line = data["line_number"]
        .as_u64()
        .ok_or(SearchError::ToolFailed)?;
    let ranges = data["submatches"]
        .as_array()
        .ok_or(SearchError::ToolFailed)?
        .iter()
        .map(|range| {
            let start = usize::try_from(range["start"].as_u64().ok_or(SearchError::ToolFailed)?)
                .map_err(|_| SearchError::ToolFailed)?;
            let end = usize::try_from(range["end"].as_u64().ok_or(SearchError::ToolFailed)?)
                .map_err(|_| SearchError::ToolFailed)?;
            if start > end || end > text.len() {
                return Err(SearchError::ToolFailed);
            }
            Ok(ByteRange { start, end })
        })
        .collect::<Result<Vec<_>, SearchError>>()?;
    if stream.count + ranges.len() > SEARCH_RESULT_LIMIT {
        return Err(SearchError::LimitExceeded);
    }
    let count = ranges.len();
    stream.emit(StreamPayload::Match {
        result: SearchMatch {
            path,
            line,
            text,
            ranges,
        },
    })?;
    stream.count += count;
    Ok(())
}
fn run_rg(
    command: &mut Command,
    stream: &mut Stream,
    mut consume: impl FnMut(&[u8], &mut Stream) -> Result<(), SearchError>,
) -> Result<(), SearchError> {
    stream.check()?;
    let mut child = command.spawn().map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            SearchError::ToolMissing
        } else {
            SearchError::ToolFailed
        }
    })?;
    let result = (|| {
        let mut out = child.stdout.take().ok_or(SearchError::Internal)?;
        let mut err = child.stderr.take().ok_or(SearchError::Internal)?;
        fcntl_setfl(
            &out,
            fcntl_getfl(&out).map_err(|_| SearchError::Internal)? | OFlags::NONBLOCK,
        )
        .map_err(|_| SearchError::Internal)?;
        fcntl_setfl(
            &err,
            fcntl_getfl(&err).map_err(|_| SearchError::Internal)? | OFlags::NONBLOCK,
        )
        .map_err(|_| SearchError::Internal)?;
        let mut errors = Vec::new();
        let (mut out_end, mut err_end) = (false, false);
        let mut status = None;
        loop {
            stream.check()?;
            for _ in 0..8 {
                let mut bytes = [0; 8192];
                match out.read(&mut bytes) {
                    Ok(0) => {
                        out_end = true;
                        break;
                    }
                    Ok(n) => consume(&bytes[..n], stream)?,
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => return Err(SearchError::ToolFailed),
                }
            }
            for _ in 0..8 {
                let mut bytes = [0; 8192];
                match err.read(&mut bytes) {
                    Ok(0) => {
                        err_end = true;
                        break;
                    }
                    Ok(n) => {
                        if errors.len() + n > STREAM_CHUNK_LIMIT {
                            return Err(SearchError::LimitExceeded);
                        }
                        errors.extend_from_slice(&bytes[..n]);
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => return Err(SearchError::ToolFailed),
                }
            }
            if status.is_none() {
                status = child.try_wait().map_err(|_| SearchError::ToolFailed)?;
            }
            if let Some(status) = status
                && out_end
                && err_end
            {
                if !errors.is_empty() {
                    let text = redact_text(&String::from_utf8_lossy(&errors));
                    let mut chars = text.chars();
                    let mut excerpt: String = chars.by_ref().take(8192).collect();
                    if chars.next().is_some() {
                        excerpt.push_str("\n[diagnóstico limitado a 8192 caracteres]");
                    }
                    stream.diagnostic = Some(excerpt);
                }
                return if matches!(status.code(), Some(0 | 1)) {
                    Ok(())
                } else {
                    Err(SearchError::ToolFailed)
                };
            }
            thread::sleep(POLL);
        }
    })();
    terminate_process_group(&mut child).map_err(|_| SearchError::CleanupFailed)?;
    result
}

struct HandlerDrop(Arc<AtomicBool>);
impl Drop for HandlerDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}
struct WatchState {
    watcher: RecommendedWatcher,
    handles: Vec<File>,
    targets: HashMap<PathBuf, String>,
    receiver: Receiver<notify::Result<Event>>,
    overflow: Arc<AtomicBool>,
    handler_dropped: Arc<AtomicBool>,
}
impl WatchState {
    fn new(workspace: &Workspace, paths: Vec<String>) -> Result<Self, SearchError> {
        Self::new_inner(workspace, paths, false)
    }
    fn new_inner(
        workspace: &Workspace,
        paths: Vec<String>,
        allow_git: bool,
    ) -> Result<Self, SearchError> {
        if paths.is_empty() || paths.len() > 128 {
            return Err(SearchError::InvalidInput);
        }
        let root = workspace
            .directory_handle()
            .map_err(|_| SearchError::Unauthorized)?;
        let mut parents: HashMap<PathBuf, File> = HashMap::new();
        let mut targets = HashMap::new();
        for path in paths {
            let relative = relative_inner(&path, allow_git)?;
            workspace
                .open_file(relative)
                .map_err(|_| SearchError::Unauthorized)?;
            let parent = relative
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            if !parents.contains_key(parent) {
                let handle = openat2(
                    &root,
                    parent,
                    OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
                    Mode::empty(),
                    ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
                )
                .map(File::from)
                .map_err(|_| SearchError::Unauthorized)?;
                parents.insert(parent.to_owned(), handle);
            }
            let handle = parents.get(parent).ok_or(SearchError::Internal)?;
            let alias = PathBuf::from(format!("/proc/self/fd/{}", handle.as_raw_fd()));
            targets.insert(
                alias.join(relative.file_name().ok_or(SearchError::InvalidInput)?),
                path,
            );
        }
        let (sender, receiver) = mpsc::sync_channel(QUEUE);
        let overflow = Arc::new(AtomicBool::new(false));
        let callback_overflow = Arc::clone(&overflow);
        let handler_dropped = Arc::new(AtomicBool::new(false));
        let guard = HandlerDrop(Arc::clone(&handler_dropped));
        let mut watcher = RecommendedWatcher::new(
            move |event: notify::Result<Event>| {
                let _guard = &guard;
                if event
                    .as_ref()
                    .is_ok_and(|event| matches!(event.kind, EventKind::Access(_)))
                {
                    return;
                }
                if event.as_ref().is_ok_and(|event| {
                    event
                        .paths
                        .iter()
                        .map(|p| p.as_os_str().len())
                        .sum::<usize>()
                        > STREAM_CHUNK_LIMIT
                }) {
                    callback_overflow.store(true, Ordering::Release);
                    return;
                }
                if sender.try_send(event).is_err() {
                    callback_overflow.store(true, Ordering::Release);
                }
            },
            Config::default().with_follow_symlinks(false),
        )
        .map_err(|_| SearchError::WatchFailed)?;
        for handle in parents.values() {
            // This intentional procfs link refers to our already validated, pinned directory.
            watcher
                .watch(
                    Path::new(&format!("/proc/self/fd/{}", handle.as_raw_fd())),
                    RecursiveMode::NonRecursive,
                )
                .map_err(|_| SearchError::WatchFailed)?;
        }
        Ok(Self {
            watcher,
            handles: parents.into_values().collect(),
            targets,
            receiver,
            overflow,
            handler_dropped,
        })
    }
    fn run(self, stream: &mut Stream) -> Result<(), SearchError> {
        let Self {
            watcher,
            handles,
            targets,
            receiver,
            overflow,
            handler_dropped,
        } = self;
        let result = (|| {
            loop {
                stream.check()?;
                if overflow.load(Ordering::Acquire) {
                    return Err(SearchError::RescanRequired);
                }
                let event = match receiver.recv_timeout(POLL) {
                    Ok(Ok(event)) => event,
                    Ok(Err(_)) => return Err(SearchError::WatchFailed),
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(_) => return Err(SearchError::WatchFailed),
                };
                if event.need_rescan() {
                    return Err(SearchError::RescanRequired);
                }
                if matches!(event.kind, EventKind::Access(_)) {
                    continue;
                }
                let mut emitted = HashSet::new();
                for path in event.paths {
                    if let Some(relative) = targets.get(&path) {
                        if emitted.insert(relative) {
                            stream.emit(StreamPayload::ExternalChange {
                                path: relative.clone(),
                            })?;
                        }
                    } else if targets
                        .keys()
                        .any(|target| target.parent() == Some(path.as_path()))
                    {
                        return Err(SearchError::RescanRequired);
                    }
                }
            }
        })();
        drop(watcher);
        let deadline = Instant::now() + Duration::from_secs(2);
        while !handler_dropped.load(Ordering::Acquire) {
            if Instant::now() >= deadline {
                return Err(SearchError::CleanupFailed);
            }
            thread::sleep(POLL);
        }
        drop(handles);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::workspace::WorkspaceTarget;

    #[test]
    fn watcher_overflow_requires_rescan_and_confirms_handler_release() {
        let path = std::env::temp_dir().join(format!("arp-watch-overflow-{}", Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("tracked.php"), "original\n").unwrap();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let workspace = workspaces
            .open(
                "main",
                path.clone(),
                WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let watch = WatchState::new(&workspace, vec!["tracked.php".into()]).unwrap();
        let dropped = Arc::clone(&watch.handler_dropped);
        watch.overflow.store(true, Ordering::Release);
        let (sender, _receiver) = mpsc::sync_channel(QUEUE);
        let mut stream = Stream {
            id: SearchId(Uuid::new_v4()),
            next: 0,
            count: 0,
            sender,
            cancel: Arc::new(AtomicBool::new(false)),
            cleanup_failed: Arc::new(AtomicBool::new(false)),
            end: Arc::new(Mutex::new(None)),
            deadline: None,
            diagnostic: None,
        };
        let result = watch.run(&mut stream);
        assert_eq!(result, Err(SearchError::RescanRequired));
        assert!(dropped.load(Ordering::Acquire));
        stream.finish(result);
        assert!(matches!(
            stream.end.lock().unwrap().as_ref().unwrap().payload,
            StreamPayload::Finished {
                status: EndStatus::Failed,
                error: Some(SearchError::RescanRequired),
                ..
            }
        ));
        std::fs::remove_dir_all(path).unwrap();
    }
}

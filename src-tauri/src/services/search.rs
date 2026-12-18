//! Linux project discovery, text search streams and explicit watches for open documents.
use crate::core::{
    operation::{FILE_LIMIT, OPERATION_QUEUE_LIMIT, SEARCH_RESULT_LIMIT, STREAM_CHUNK_LIMIT},
    workspace::{Workspace, WorkspaceId, WorkspaceRegistry},
};
use ignore::{WalkBuilder, overrides::OverrideBuilder};
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use regex::{Regex, RegexBuilder};
use rustix::fs::{Mode, OFlags, ResolveFlags, openat2};
use rustix::io::Errno;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
    os::fd::AsRawFd,
    path::{Component, Path, PathBuf},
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
const REGEX_LIMIT: usize = 10 * 1024 * 1024;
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
            SearchError::ToolFailed => (
                ErrorCode::ToolFailed,
                "A busca não conseguiu ler um arquivo do projeto.",
            ),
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
#[derive(Default)]
pub struct SearchService {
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
    pub fn new() -> Self {
        Self::default()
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
        self.spawn(
            workspaces,
            window,
            workspace_id,
            Some(Instant::now() + DEADLINE),
            move |stream| search(&workspace, &query, stream),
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
        let query = query.trim().to_lowercase();
        self.spawn(
            workspaces,
            window,
            workspace_id,
            Some(Instant::now() + FILE_NAME_DEADLINE),
            move |stream| find_file_names(&workspace, &query, stream),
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
        // HEAD moves on branch switches that leave the index untouched.
        let watch = WatchState::new_inner(
            &workspace,
            vec![".git/index".into(), ".git/HEAD".into()],
            true,
        )?;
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
/// The `rg --files` rules (ADR 024): ignore files inside the project only, no hidden entries,
/// no links followed and no other file system. It yields names; reads use the workspace handles.
pub(crate) fn project_walker(base: &Path) -> WalkBuilder {
    let mut walker = WalkBuilder::new(base);
    walker
        .parents(false)
        .git_global(false)
        .follow_links(false)
        .same_file_system(true)
        .filter_entry(|entry| entry.file_name() != ".git");
    walker
}

/// The pinned root as a path the walker can open without resolving the selected path again.
pub(crate) fn pinned_base(root: &File) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", root.as_raw_fd()))
}

fn discover(
    root: &File,
    excludes: &[String],
    stream: &mut Stream,
) -> Result<(Vec<String>, bool), SearchError> {
    let base = pinned_base(root);
    let mut overrides = OverrideBuilder::new(&base);
    for exclude in excludes {
        overrides
            .add(&format!("!{exclude}"))
            .map_err(|_| SearchError::InvalidInput)?;
    }
    let overrides = overrides.build().map_err(|_| SearchError::InvalidInput)?;
    let mut names = Vec::new();
    let mut size = 0;
    for entry in project_walker(&base).overrides(overrides).build() {
        stream.check()?;
        // Like `rg`, an unreadable entry is skipped and the walk goes on.
        let Ok(entry) = entry else {
            continue;
        };
        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            continue;
        }
        let Some(path) = entry
            .path()
            .strip_prefix(&base)
            .ok()
            .and_then(Path::to_str)
            .filter(|path| relative(path).is_ok())
        else {
            continue;
        };
        size += path.len() + 1;
        if size > OPERATION_QUEUE_LIMIT {
            return Ok((names, true));
        }
        names.push(path.to_owned());
    }
    Ok((names, false))
}

fn find_file_names(
    workspace: &Workspace,
    query: &str,
    stream: &mut Stream,
) -> Result<(), SearchError> {
    let root = workspace
        .directory_handle()
        .map_err(|_| SearchError::Unauthorized)?;
    let (names, mut truncated) = discover(&root, &[], stream)?;

    let mut chunk = Vec::new();
    let mut chunk_size = FILE_NAME_EVENT_OVERHEAD;
    // Allow for the final status event as well as the path chunks.
    let mut response_size = STREAM_CHUNK_LIMIT + chunk_size;
    for path in names {
        stream.check()?;
        if !path.to_lowercase().contains(query) || !is_project_file(&root, Path::new(&path))? {
            continue;
        }

        let path_size = serde_json::to_vec(&path)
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
        chunk.push(path);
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
    workspace: &Workspace,
    query: &SearchQuery,
    stream: &mut Stream,
) -> Result<(), SearchError> {
    // Compile before discovery, so an invalid pattern fails even without eligible files.
    let pattern = if query.regex {
        query.pattern.clone()
    } else {
        regex::escape(&query.pattern)
    };
    let matcher = match RegexBuilder::new(&pattern).size_limit(REGEX_LIMIT).build() {
        Ok(matcher) => matcher,
        Err(error) => {
            let text: String = error.to_string().chars().take(8192).collect();
            stream.diagnostic = Some(text);
            return Err(SearchError::InvalidInput);
        }
    };
    let root = workspace
        .directory_handle()
        .map_err(|_| SearchError::Unauthorized)?;
    let (paths, truncated) = discover(&root, &query.excludes, stream)?;
    if truncated {
        return Err(SearchError::LimitExceeded);
    }
    for path in paths {
        stream.check()?;
        if !query.extensions.is_empty()
            && !Path::new(&path)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| query.extensions.iter().any(|x| x == e))
        {
            continue;
        }
        let handle = workspace
            .open_file(Path::new(&path))
            .map_err(|_| SearchError::Unauthorized)?;
        let mut bytes = Vec::new();
        handle
            .take(FILE_LIMIT as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| SearchError::ToolFailed)?;
        if bytes.len() > FILE_LIMIT {
            return Err(SearchError::LimitExceeded);
        }
        // Like `rg`, files with a NUL byte are binary. Byte ranges need UTF-8 text.
        if bytes.contains(&0) {
            continue;
        }
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        search_text(&matcher, &path, text, stream)?;
    }
    Ok(())
}

fn search_text(
    matcher: &Regex,
    path: &str,
    text: &str,
    stream: &mut Stream,
) -> Result<(), SearchError> {
    for (index, line) in text.split_inclusive('\n').enumerate() {
        if index % 1024 == 0 {
            stream.check()?;
        }
        // Match without the terminator, as `rg` does; the event keeps the whole line.
        let ranges: Vec<_> = matcher
            .find_iter(line.strip_suffix('\n').unwrap_or(line))
            .filter(|found| !found.is_empty())
            .map(|found| ByteRange {
                start: found.start(),
                end: found.end(),
            })
            .collect();
        if ranges.is_empty() {
            continue;
        }
        if stream.count + ranges.len() > SEARCH_RESULT_LIMIT {
            return Err(SearchError::LimitExceeded);
        }
        let count = ranges.len();
        stream.emit(StreamPayload::Match {
            result: SearchMatch {
                path: path.to_owned(),
                line: index as u64 + 1,
                text: line.to_owned(),
                ranges,
            },
        })?;
        stream.count += count;
    }
    Ok(())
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

    #[test]
    fn discovery_and_text_search_stop_on_cancel_and_deadline() {
        let path = std::env::temp_dir().join(format!("arp-search-cancel-{}", Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("a.php"), "needle\n".repeat(4096)).unwrap();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let target = WorkspaceTarget {
            php_target: "7.0".into(),
            laravel_major: None,
        };
        let workspace = workspaces.open("main", path.clone(), target).unwrap();
        let (sender, _receiver) = mpsc::sync_channel(QUEUE);
        let mut stream = Stream {
            id: SearchId(Uuid::new_v4()),
            next: 0,
            count: 0,
            sender,
            cancel: Arc::new(AtomicBool::new(true)),
            cleanup_failed: Arc::new(AtomicBool::new(false)),
            end: Arc::new(Mutex::new(None)),
            deadline: None,
            diagnostic: None,
        };
        let query = SearchQuery {
            pattern: "needle".into(),
            regex: false,
            extensions: vec![],
            excludes: vec![],
        };
        assert_eq!(
            search(&workspace, &query, &mut stream),
            Err(SearchError::Cancelled)
        );
        assert_eq!(
            find_file_names(&workspace, "a", &mut stream),
            Err(SearchError::Cancelled)
        );
        let matcher = Regex::new("needle").unwrap();
        let text = "needle\n".repeat(4096);
        assert_eq!(
            search_text(&matcher, "a.php", &text, &mut stream),
            Err(SearchError::Cancelled)
        );
        stream.cancel.store(false, Ordering::Release);
        stream.deadline = Some(Instant::now());
        assert_eq!(
            search(&workspace, &query, &mut stream),
            Err(SearchError::Timeout)
        );
        assert_eq!(stream.next, 0, "nothing is emitted after a stop");
        std::fs::remove_dir_all(path).unwrap();
    }
}

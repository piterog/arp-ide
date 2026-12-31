use std::{
    collections::HashMap,
    fmt,
    process::{Child, Command, ExitStatus},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::workspace::{WorkspaceId, WorkspaceRegistry};

pub const CONTROL_MESSAGE_LIMIT: usize = 1024 * 1024;
pub const FILE_LIMIT: usize = 16 * 1024 * 1024;
pub const STREAM_CHUNK_LIMIT: usize = 64 * 1024;
pub const OPERATION_QUEUE_LIMIT: usize = 4 * 1024 * 1024;
pub const SEARCH_RESULT_LIMIT: usize = 10_000;
pub const LONG_OPERATION_LIMIT: usize = 4;
const GRACEFUL_SHUTDOWN: Duration = Duration::from_secs(2);
const FORCED_SHUTDOWN: Duration = Duration::from_secs(3);
const PROCESS_POLL: Duration = Duration::from_millis(20);

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct OperationId(Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationState {
    Running,
    Cancelling,
    Succeeded,
    Failed,
    Cancelled,
}

impl OperationState {
    fn is_terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    Point,
    Startup,
    Indexing,
    Persistent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationBudget {
    pub control_message_bytes: usize,
    pub file_bytes: usize,
    pub stream_chunk_bytes: usize,
    pub queued_bytes: usize,
    pub search_results: usize,
    pub timeout_ms: Option<u64>,
    pub graceful_shutdown_ms: u64,
    pub forced_shutdown_ms: u64,
}

impl OperationBudget {
    pub fn for_kind(kind: OperationKind) -> Self {
        let timeout = match kind {
            OperationKind::Point => Some(Duration::from_secs(60)),
            OperationKind::Startup => Some(Duration::from_secs(120)),
            OperationKind::Indexing => Some(Duration::from_secs(300)),
            OperationKind::Persistent => None,
        };
        Self {
            control_message_bytes: CONTROL_MESSAGE_LIMIT,
            file_bytes: FILE_LIMIT,
            stream_chunk_bytes: STREAM_CHUNK_LIMIT,
            queued_bytes: OPERATION_QUEUE_LIMIT,
            search_results: SEARCH_RESULT_LIMIT,
            timeout_ms: timeout.map(|duration| duration.as_millis() as u64),
            graceful_shutdown_ms: GRACEFUL_SHUTDOWN.as_millis() as u64,
            forced_shutdown_ms: FORCED_SHUTDOWN.as_millis() as u64,
        }
    }

    pub fn check_control_message(&self, bytes: usize) -> Result<(), OperationError> {
        check_limit(bytes, self.control_message_bytes)
    }

    pub fn check_file(&self, bytes: usize) -> Result<(), OperationError> {
        check_limit(bytes, self.file_bytes)
    }

    pub fn check_chunk(&self, bytes: usize) -> Result<(), OperationError> {
        check_limit(bytes, self.stream_chunk_bytes)
    }

    pub fn check_queue(&self, bytes: usize) -> Result<(), OperationError> {
        check_limit(bytes, self.queued_bytes)
    }

    pub fn check_search_results(&self, count: usize) -> Result<(), OperationError> {
        check_limit(count, self.search_results)
    }
}

fn check_limit(actual: usize, limit: usize) -> Result<(), OperationError> {
    if actual > limit {
        Err(OperationError::LimitExceeded)
    } else {
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    pub id: OperationId,
    pub workspace_id: WorkspaceId,
    pub state: OperationState,
    pub budget: OperationBudget,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationError {
    Unauthorized,
    LimitExceeded,
    InvalidState,
    ProcessUnavailable,
    CleanupFailed,
    StateUnavailable,
}

impl fmt::Display for OperationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unauthorized => "A operação não pertence a esta janela e workspace.",
            Self::LimitExceeded => "O limite da operação foi excedido.",
            Self::InvalidState => "A operação já foi encerrada.",
            Self::ProcessUnavailable => "Não foi possível iniciar ou acompanhar o processo.",
            Self::CleanupFailed => "Não foi possível confirmar o encerramento dos processos.",
            Self::StateUnavailable => "O estado das operações está indisponível.",
        })
    }
}

impl std::error::Error for OperationError {}

struct Entry {
    owner_window: String,
    operation: Mutex<Operation>,
    changed: Condvar,
    cancel_requested: Arc<AtomicBool>,
    process_running: AtomicBool,
    started: Instant,
}

pub struct OperationRegistry {
    entries: Mutex<HashMap<OperationId, Arc<Entry>>>,
}

impl Default for OperationRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationRegistry {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }

    pub fn start(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        kind: OperationKind,
    ) -> Result<Operation, OperationError> {
        self.start_inner(workspaces, window, workspace_id, kind, true)
    }

    fn start_inner(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        kind: OperationKind,
        should_watch_deadline: bool,
    ) -> Result<Operation, OperationError> {
        workspaces
            .get(window, workspace_id)
            .map_err(|_| OperationError::Unauthorized)?;

        let mut entries = self
            .entries
            .lock()
            .map_err(|_| OperationError::StateUnavailable)?;
        let mut active_for_workspace = 0;
        for entry in entries.values() {
            let operation = entry
                .operation
                .lock()
                .map_err(|_| OperationError::StateUnavailable)?;
            if operation.workspace_id == workspace_id && !operation.state.is_terminal() {
                active_for_workspace += 1;
            }
        }
        if active_for_workspace >= LONG_OPERATION_LIMIT {
            return Err(OperationError::LimitExceeded);
        }

        let operation = Operation {
            id: OperationId(Uuid::new_v4()),
            workspace_id,
            state: OperationState::Running,
            budget: OperationBudget::for_kind(kind),
        };
        let entry = Arc::new(Entry {
            owner_window: window.to_owned(),
            operation: Mutex::new(operation.clone()),
            changed: Condvar::new(),
            cancel_requested: Arc::new(AtomicBool::new(false)),
            process_running: AtomicBool::new(false),
            started: Instant::now(),
        });
        entries.insert(operation.id, Arc::clone(&entry));
        drop(entries);
        if should_watch_deadline && let Some(timeout_ms) = operation.budget.timeout_ms {
            let deadline_entry = Arc::clone(&entry);
            if thread::Builder::new()
                .name("arp-operation-deadline".to_owned())
                .spawn(move || watch_deadline(deadline_entry, Duration::from_millis(timeout_ms)))
                .is_err()
            {
                self.finish(window, workspace_id, operation.id, OperationState::Failed)?;
                return Err(OperationError::StateUnavailable);
            }
        }
        Ok(operation)
    }

    /// Start a child in its own process group. This API is Rust-only; it is not an IPC shell.
    pub fn spawn_process(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        kind: OperationKind,
        command: &mut Command,
    ) -> Result<Operation, OperationError> {
        let operation = self.start_inner(workspaces, window, workspace_id, kind, false)?;
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let child = match command.spawn() {
            Ok(child) => child,
            Err(_) => {
                self.finish(window, workspace_id, operation.id, OperationState::Failed)?;
                return Err(OperationError::ProcessUnavailable);
            }
        };
        let entry = self.entry_for(window, workspace_id, operation.id)?;
        entry.process_running.store(true, Ordering::Release);
        let child_slot = Arc::new(Mutex::new(Some(child)));
        let worker_child = Arc::clone(&child_slot);
        let worker_entry = Arc::clone(&entry);
        if thread::Builder::new()
            .name("arp-operation-reaper".to_owned())
            .spawn(move || {
                let child = worker_child.lock().ok().and_then(|mut child| child.take());
                if let Some(child) = child {
                    monitor_child(child, worker_entry, kind);
                } else {
                    finish_child(&worker_entry, OperationState::Failed);
                }
            })
            .is_err()
        {
            let child = child_slot
                .lock()
                .map_err(|_| OperationError::StateUnavailable)?
                .take()
                .ok_or(OperationError::CleanupFailed)?;
            let mut child = child;
            let _ = terminate_process_group(&mut child);
            finish_child(&entry, OperationState::Failed);
            return Err(OperationError::CleanupFailed);
        }
        Ok(operation)
    }

    pub fn get(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: OperationId,
    ) -> Result<Operation, OperationError> {
        let entry = self.entry_for(window, workspace_id, id)?;
        entry
            .operation
            .lock()
            .map(|operation| operation.clone())
            .map_err(|_| OperationError::StateUnavailable)
    }

    /// A blocking service owns its children and honors this cancellation token.
    /// Completion is published only after the service has returned from cleanup.
    pub fn spawn_task<T: Send + 'static>(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        task: impl FnOnce(&AtomicBool) -> (OperationState, T) + Send + 'static,
        complete: impl FnOnce(OperationId, Option<T>) + Send + 'static,
    ) -> Result<Operation, OperationError> {
        self.spawn_task_for(
            OperationKind::Point,
            workspaces,
            window,
            workspace_id,
            task,
            complete,
        )
    }

    /// Like `spawn_task`, with the deadline of `kind` (remote Git and AI tools need 120 s).
    pub fn spawn_task_for<T: Send + 'static>(
        &self,
        kind: OperationKind,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        task: impl FnOnce(&AtomicBool) -> (OperationState, T) + Send + 'static,
        complete: impl FnOnce(OperationId, Option<T>) + Send + 'static,
    ) -> Result<Operation, OperationError> {
        self.spawn_task_for_shared_cancel(
            kind,
            workspaces,
            window,
            workspace_id,
            move |cancel| task(&cancel),
            complete,
        )
    }

    /// Share the operation flag with its context owner, including Git/CLI stages.
    pub fn spawn_task_for_shared_cancel<T: Send + 'static>(
        &self,
        kind: OperationKind,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        task: impl FnOnce(Arc<AtomicBool>) -> (OperationState, T) + Send + 'static,
        complete: impl FnOnce(OperationId, Option<T>) + Send + 'static,
    ) -> Result<Operation, OperationError> {
        let operation = self.start_inner(workspaces, window, workspace_id, kind, true)?;
        let entry = self.entry_for(window, workspace_id, operation.id)?;
        entry.process_running.store(true, Ordering::Release);
        let worker_entry = Arc::clone(&entry);
        let id = operation.id;
        if thread::Builder::new()
            .name("arp-service-operation".into())
            .spawn(move || {
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    task(Arc::clone(&worker_entry.cancel_requested))
                })) {
                    Ok((state, value)) => {
                        let state = if state.is_terminal() {
                            state
                        } else {
                            OperationState::Failed
                        };
                        finish_child(&worker_entry, state);
                        complete(id, Some(value));
                    }
                    Err(_) => {
                        finish_child(&worker_entry, OperationState::Failed);
                        complete(id, None);
                    }
                }
            })
            .is_err()
        {
            finish_child(&entry, OperationState::Failed);
            return Err(OperationError::ProcessUnavailable);
        }
        Ok(operation)
    }

    pub fn finish(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: OperationId,
        state: OperationState,
    ) -> Result<Operation, OperationError> {
        if !matches!(state, OperationState::Succeeded | OperationState::Failed) {
            return Err(OperationError::InvalidState);
        }
        let entry = self.entry_for(window, workspace_id, id)?;
        let mut operation = entry
            .operation
            .lock()
            .map_err(|_| OperationError::StateUnavailable)?;
        if operation.state != OperationState::Running {
            return Err(OperationError::InvalidState);
        }
        operation.state = state;
        entry.changed.notify_all();
        Ok(operation.clone())
    }

    /// Repeated cancellation is safe and returns only after the operation is terminal.
    pub fn cancel(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: OperationId,
    ) -> Result<Operation, OperationError> {
        let entry = self.entry_for(window, workspace_id, id)?;
        {
            let mut operation = entry
                .operation
                .lock()
                .map_err(|_| OperationError::StateUnavailable)?;
            match operation.state {
                OperationState::Running => {
                    operation.state = OperationState::Cancelling;
                    entry.cancel_requested.store(true, Ordering::Release);
                    if !entry.process_running.load(Ordering::Acquire) {
                        operation.state = OperationState::Cancelled;
                    }
                    entry.changed.notify_all();
                }
                OperationState::Cancelling => {
                    entry.cancel_requested.store(true, Ordering::Release);
                }
                terminal if terminal.is_terminal() => return Ok(operation.clone()),
                _ => return Err(OperationError::InvalidState),
            }
        }

        let operation = entry
            .operation
            .lock()
            .map_err(|_| OperationError::StateUnavailable)?;
        let (operation, timeout) = entry
            .changed
            .wait_timeout_while(
                operation,
                GRACEFUL_SHUTDOWN + FORCED_SHUTDOWN,
                |operation| !operation.state.is_terminal(),
            )
            .map_err(|_| OperationError::StateUnavailable)?;
        if timeout.timed_out() && !operation.state.is_terminal() {
            return Err(OperationError::CleanupFailed);
        }
        Ok(operation.clone())
    }

    /// Called by workspace teardown before the workspace authorization is revoked.
    pub fn cancel_workspace(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
    ) -> Result<(), OperationError> {
        let ids: Vec<_> = self
            .entries
            .lock()
            .map_err(|_| OperationError::StateUnavailable)?
            .iter()
            .filter_map(|(id, entry)| {
                entry.operation.lock().ok().and_then(|operation| {
                    (operation.workspace_id == workspace_id && !operation.state.is_terminal())
                        .then_some(*id)
                })
            })
            .collect();
        for id in ids {
            self.cancel(window, workspace_id, id)?;
        }
        Ok(())
    }

    fn entry_for(
        &self,
        window: &str,
        workspace_id: WorkspaceId,
        id: OperationId,
    ) -> Result<Arc<Entry>, OperationError> {
        let entry = self
            .entries
            .lock()
            .map_err(|_| OperationError::StateUnavailable)?
            .get(&id)
            .cloned()
            .ok_or(OperationError::Unauthorized)?;
        let operation = entry
            .operation
            .lock()
            .map_err(|_| OperationError::StateUnavailable)?;
        if operation.workspace_id != workspace_id {
            return Err(OperationError::Unauthorized);
        }
        drop(operation);
        if entry.owner_window != window {
            return Err(OperationError::Unauthorized);
        }
        Ok(entry)
    }
}

fn monitor_child(mut child: Child, entry: Arc<Entry>, kind: OperationKind) {
    let started = entry.started;
    let timeout = OperationBudget::for_kind(kind)
        .timeout_ms
        .map(Duration::from_millis);
    loop {
        if entry.cancel_requested.load(Ordering::Acquire)
            || timeout.is_some_and(|limit| started.elapsed() >= limit)
        {
            set_cancelling(&entry);
            let cleanup = terminate_process_group(&mut child);
            finish_child(
                &entry,
                if cleanup.is_ok() {
                    OperationState::Cancelled
                } else {
                    OperationState::Failed
                },
            );
            return;
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let state = if status.success() {
                    OperationState::Succeeded
                } else {
                    OperationState::Failed
                };
                finish_child(&entry, state);
                return;
            }
            Ok(None) => thread::sleep(PROCESS_POLL),
            Err(_) => {
                let _ = terminate_process_group(&mut child);
                finish_child(&entry, OperationState::Failed);
                return;
            }
        }
    }
}

fn set_cancelling(entry: &Entry) {
    if let Ok(mut operation) = entry.operation.lock()
        && operation.state == OperationState::Running
    {
        operation.state = OperationState::Cancelling;
    }
}

fn watch_deadline(entry: Arc<Entry>, timeout: Duration) {
    let operation = match entry.operation.lock() {
        Ok(operation) => operation,
        Err(_) => return,
    };
    let (mut operation, _) =
        match entry
            .changed
            .wait_timeout_while(operation, timeout, |operation| {
                operation.state == OperationState::Running
            }) {
            Ok(result) => result,
            Err(_) => return,
        };
    if operation.state == OperationState::Running {
        operation.state = OperationState::Cancelling;
        entry.cancel_requested.store(true, Ordering::Release);
        if !entry.process_running.load(Ordering::Acquire) {
            operation.state = OperationState::Failed;
        }
        entry.changed.notify_all();
    }
}

fn finish_child(entry: &Entry, state: OperationState) {
    entry.process_running.store(false, Ordering::Release);
    if let Ok(mut operation) = entry.operation.lock() {
        if !operation.state.is_terminal() {
            operation.state = state;
        }
        entry.changed.notify_all();
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn terminate_process_group(child: &mut Child) -> Result<ExitStatus, OperationError> {
    terminate_process_group_with_budget(child, GRACEFUL_SHUTDOWN, FORCED_SHUTDOWN)
}

#[cfg(target_os = "linux")]
pub(crate) fn terminate_process_group_with_budget(
    child: &mut Child,
    graceful: Duration,
    forced: Duration,
) -> Result<ExitStatus, OperationError> {
    use rustix::process::{Pid, Signal, kill_process_group};

    let group = Pid::from_child(child);
    let _ = kill_process_group(group, Signal::TERM);
    let grace_deadline = Instant::now() + graceful;
    let mut child_status = None;
    while Instant::now() < grace_deadline {
        if child_status.is_none() {
            child_status = child
                .try_wait()
                .map_err(|_| OperationError::CleanupFailed)?;
        }
        if child_status.is_some() && process_group_is_gone(group)? {
            return child_status.ok_or(OperationError::CleanupFailed);
        }
        thread::sleep(PROCESS_POLL);
    }
    let _ = kill_process_group(group, Signal::KILL);
    let forced_deadline = Instant::now() + forced;
    loop {
        if child_status.is_none() {
            child_status = child
                .try_wait()
                .map_err(|_| OperationError::CleanupFailed)?;
        }
        if child_status.is_some() && process_group_is_gone(group)? {
            return child_status.ok_or(OperationError::CleanupFailed);
        }
        if Instant::now() >= forced_deadline {
            return Err(OperationError::CleanupFailed);
        }
        thread::sleep(PROCESS_POLL);
    }
}

#[cfg(target_os = "linux")]
fn process_group_is_gone(group: rustix::process::Pid) -> Result<bool, OperationError> {
    use rustix::io::Errno;

    match rustix::process::test_kill_process_group(group) {
        Ok(()) => Ok(false),
        Err(Errno::SRCH) => Ok(true),
        Err(_) => Err(OperationError::CleanupFailed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};
    use uuid::Uuid;

    use crate::core::workspace::WorkspaceTarget;

    struct DemoProject(PathBuf);

    impl DemoProject {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("arp-operation-{}", Uuid::new_v4()));
            fs::create_dir(&path).expect("create demonstration project");
            Self(path)
        }
    }

    impl Drop for DemoProject {
        fn drop(&mut self) {
            if let Err(error) = fs::remove_dir_all(&self.0) {
                eprintln!("could not remove demonstration project: {error}");
            }
        }
    }

    fn workspace(
        registry: &WorkspaceRegistry,
        project: &DemoProject,
    ) -> super::super::workspace::Workspace {
        registry
            .open(
                "main",
                project.0.clone(),
                WorkspaceTarget {
                    php_target: "7.0".to_owned(),
                    laravel_major: None,
                },
            )
            .expect("open demonstration workspace")
    }

    #[test]
    fn budgets_enforce_boundaries_and_kind_timeouts() {
        let point = OperationBudget::for_kind(OperationKind::Point);
        assert!(point.check_control_message(CONTROL_MESSAGE_LIMIT).is_ok());
        assert_eq!(
            point.check_control_message(CONTROL_MESSAGE_LIMIT + 1),
            Err(OperationError::LimitExceeded)
        );
        assert_eq!(point.timeout_ms, Some(60_000));
        assert_eq!(
            OperationBudget::for_kind(OperationKind::Startup).timeout_ms,
            Some(120_000)
        );
        assert_eq!(
            OperationBudget::for_kind(OperationKind::Indexing).timeout_ms,
            Some(300_000)
        );
        assert_eq!(
            OperationBudget::for_kind(OperationKind::Persistent).timeout_ms,
            None
        );
        assert!(point.check_file(FILE_LIMIT).is_ok());
        assert!(point.check_chunk(STREAM_CHUNK_LIMIT).is_ok());
        assert!(point.check_queue(OPERATION_QUEUE_LIMIT).is_ok());
        assert!(point.check_search_results(SEARCH_RESULT_LIMIT).is_ok());
    }

    #[test]
    fn shared_cancellation_uses_the_registry_flag_and_collects_task_completion() {
        let project = DemoProject::new();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let workspace = workspace(&workspaces, &project);
        let operations = OperationRegistry::new();
        let (send, receive) = std::sync::mpsc::channel();
        let (done, completed) = std::sync::mpsc::channel();
        let operation = operations
            .spawn_task_for_shared_cancel(
                OperationKind::Point,
                &workspaces,
                "main",
                workspace.id(),
                move |cancel| {
                    send.send(Arc::clone(&cancel)).unwrap();
                    while !cancel.load(Ordering::Acquire) {
                        thread::sleep(Duration::from_millis(1));
                    }
                    (OperationState::Cancelled, ())
                },
                move |_, result| {
                    done.send(result.is_some()).unwrap();
                },
            )
            .unwrap();
        let shared = receive.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(Arc::ptr_eq(
            &shared,
            &operations
                .entry_for("main", workspace.id(), operation.id)
                .unwrap()
                .cancel_requested
        ));
        shared.store(true, Ordering::Release);
        assert!(completed.recv_timeout(Duration::from_secs(2)).unwrap());
        assert_eq!(
            operations
                .get("main", workspace.id(), operation.id)
                .unwrap()
                .state,
            OperationState::Cancelled
        );
    }

    #[test]
    fn registry_scopes_ids_and_caps_active_work_per_workspace() {
        let project = DemoProject::new();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let workspace = workspace(&workspaces, &project);
        let other_workspace = workspaces
            .open(
                "other",
                project.0.clone(),
                WorkspaceTarget {
                    php_target: "7.4".to_owned(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let operations = OperationRegistry::new();
        let mut active = Vec::new();
        for _ in 0..LONG_OPERATION_LIMIT {
            active.push(
                operations
                    .start(&workspaces, "main", workspace.id(), OperationKind::Point)
                    .unwrap(),
            );
        }
        assert_eq!(
            operations.start(&workspaces, "main", workspace.id(), OperationKind::Point),
            Err(OperationError::LimitExceeded)
        );
        assert_eq!(
            operations.get("other", workspace.id(), active[0].id),
            Err(OperationError::Unauthorized)
        );
        assert_eq!(
            operations.get("main", other_workspace.id(), active[0].id),
            Err(OperationError::Unauthorized)
        );
        operations
            .finish(
                "main",
                workspace.id(),
                active[0].id,
                OperationState::Succeeded,
            )
            .unwrap();
        assert!(
            operations
                .start(&workspaces, "main", workspace.id(), OperationKind::Point)
                .is_ok()
        );
    }

    #[test]
    fn cancellation_is_idempotent_and_terminal_callbacks_cannot_reopen_operation() {
        let project = DemoProject::new();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let workspace = workspace(&workspaces, &project);
        let operations = OperationRegistry::new();
        let operation = operations
            .start(
                &workspaces,
                "main",
                workspace.id(),
                OperationKind::Persistent,
            )
            .unwrap();
        let cancelled = operations
            .cancel("main", workspace.id(), operation.id)
            .unwrap();
        assert_eq!(cancelled.state, OperationState::Cancelled);
        assert_eq!(
            operations
                .cancel("main", workspace.id(), operation.id)
                .unwrap()
                .state,
            OperationState::Cancelled
        );
        assert_eq!(
            operations.finish(
                "main",
                workspace.id(),
                operation.id,
                OperationState::Succeeded
            ),
            Err(OperationError::InvalidState)
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cancellation_terminates_and_reaps_the_child_process_group() {
        let project = DemoProject::new();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let workspace = workspace(&workspaces, &project);
        let operations = OperationRegistry::new();
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 30 & wait"]);
        let operation = operations
            .spawn_process(
                &workspaces,
                "main",
                workspace.id(),
                OperationKind::Persistent,
                &mut command,
            )
            .unwrap();
        thread::sleep(Duration::from_millis(100));
        let cancelled = operations
            .cancel("main", workspace.id(), operation.id)
            .unwrap();
        assert_eq!(cancelled.state, OperationState::Cancelled);
    }
}

#[cfg(not(target_os = "linux"))]
fn terminate_process_group(child: &mut Child) -> Result<ExitStatus, OperationError> {
    child.kill().map_err(|_| OperationError::CleanupFailed)?;
    child.wait().map_err(|_| OperationError::CleanupFailed)
}

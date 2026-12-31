//! Blocking, Rust-only Git service. IPC callers must run it off the UI thread and
//! retain the cancellation token until cleanup completes. Cancellation is not rollback.
use crate::{
    core::{
        operation::{CONTROL_MESSAGE_LIMIT, OPERATION_QUEUE_LIMIT, terminate_process_group},
        workspace::{WorkspaceId, WorkspaceRegistry, WorkspaceTrust},
    },
    security::redaction::redact_text,
};
use rustix::fs::{
    AtFlags, Mode, OFlags, ResolveFlags, fchmod, fcntl_getfl, fcntl_setfl, fsync, openat2,
    renameat, unlinkat,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{self, Read, Write},
    os::{
        fd::{AsFd, AsRawFd},
        unix::{fs::MetadataExt, process::CommandExt},
    },
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex, TryLockError, Weak,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[cfg(test)]
use std::sync::Barrier;

const TIMEOUT: Duration = Duration::from_secs(60);
/// Network pull/push with the branch upstream (ADR 022).
const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(10);
const HISTORY_SESSION_LIMIT: usize = 16;
const HISTORY_CURSOR_TTL: Duration = Duration::from_secs(10 * 60);
const BRANCH_SESSION_LIMIT: usize = 16;
const BRANCH_PAGE_SIZE: usize = 50;
const BRANCH_LIMIT: usize = 200;
const BRANCH_FILE_LIMIT: usize = 4096;
const CONFLICT_TEXT_LIMIT: usize = CONTROL_MESSAGE_LIMIT - 8192;
const CONFLICT_INDEX_LIMIT: usize = 16 * 1024 * 1024;
const CONFLICT_COUNT_LIMIT: usize = 256;
const CONFLICT_RECOVERY_LIMIT: usize = 128;
const CONFLICT_ENUMERATION_BUDGET: usize = 16 * 1024 * 1024;
const CONFLICT_MERGE_BASE_LIMIT: usize = 64;
const CONFLICT_CLEANUP_SUFFIX: &str = "deadbeef";
const CONFLICT_JOURNAL_COUNT_LIMIT: usize = 8;

type RepoLocks = HashMap<(u64, u64), Weak<Mutex<()>>>;
type UnmergedEntries = Vec<(String, [Option<ConflictIndexEntry>; 3])>;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum GitRequest {
    #[serde(skip_deserializing)]
    StagedSnapshot {},
    Status {},
    Diff {
        staged: bool,
    },
    FileComparison {
        path: String,
        scope: GitComparisonScope,
    },
    /// Internal preview prototype; no WebView or IPC deserialization.
    #[serde(skip_deserializing)]
    PrepareSelectionInternal {
        path: String,
        scope: GitComparisonScope,
    },
    #[serde(skip_deserializing)]
    PreviewSelectionInternal {
        session: String,
        selected: Vec<String>,
    },
    History {
        cursor: Option<String>,
    },
    HistoryDismiss {
        cursor: String,
    },
    LocalBranches {},
    CompareBranches {
        session: String,
        left_branch_id: String,
        right_branch_id: String,
    },
    CompareBranchesNext {
        session: String,
        comparison_id: String,
        cursor: String,
    },
    CompareBranchFile {
        session: String,
        comparison_id: String,
        file_id: String,
    },
    PreviewBranchCreate {
        session: String,
        name: String,
        base_branch_id: String,
    },
    PreviewBranchSwitch {
        session: String,
        target_branch_id: String,
    },
    ConfirmBranchMutation {
        session: String,
        confirmation_id: String,
    },
    LocalConflicts {
        session: String,
    },
    ReadConflictSide {
        session: String,
        conflict_id: String,
        side: ConflictSide,
    },
    PreviewConflictResolution {
        session: String,
        conflict_id: String,
        resolved_text: String,
    },
    ConfirmConflictResolution {
        session: String,
        confirmation_id: String,
    },
    ListConflictRecoveries {},
    RecoverConflict {
        recovery_id: String,
    },
    #[serde(skip_deserializing)]
    Stage {
        paths: Vec<String>,
    },
    #[serde(skip_deserializing)]
    Unstage {
        paths: Vec<String>,
    },
    StageObserved {
        paths: Vec<String>,
        revision: String,
    },
    UnstageObserved {
        paths: Vec<String>,
        revision: String,
    },
    Commit {
        message: String,
        push: bool,
    },
    Pull {},
    Push {},
    Head {},
    FetchUpstream {},
    PullUpstream {},
    PushUpstream {},
}

#[derive(Debug, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "type"
)]
pub enum GitResponse {
    FetchCompleted {
        forced: bool,
    },
    #[serde(rename_all = "camelCase")]
    StagedSnapshot {
        files: Vec<GitContextFile>,
    },
    Status {
        entries: Vec<GitStatusEntry>,
        revision: Option<String>,
        revision_error: Option<String>,
    },
    Diff {
        text: String,
    },
    FileComparison {
        path: String,
        scope: GitComparisonScope,
        left: GitComparisonSide,
        right: GitComparisonSide,
    },
    #[serde(skip_serializing)]
    SelectionCandidateInternal {
        candidate: Box<InternalSelectionCandidate>,
    },
    #[serde(skip_serializing)]
    SelectionPreviewInternal {
        preview: Box<InternalSelectionPreview>,
    },
    History {
        head_oid: Option<String>,
        commits: Vec<GitHistoryCommit>,
        next_cursor: Option<String>,
        limit_reached: bool,
    },
    LocalBranches {
        session: String,
        branches: Vec<GitBranch>,
    },
    BranchComparison {
        session: String,
        comparison_id: String,
        left_branch: String,
        right_branch: String,
        files: Vec<GitCommitFile>,
        next_cursor: Option<String>,
    },
    CommitFileComparison {
        path: String,
        original_path: Option<String>,
        left: GitComparisonSide,
        right: GitComparisonSide,
    },
    BranchMutationPreview {
        session: String,
        confirmation_id: String,
        kind: BranchMutationKind,
        branch_name: String,
        base_branch: Option<String>,
        current_branch: Option<String>,
        worktree_change_count: usize,
    },
    BranchMutationResult {
        kind: BranchMutationKind,
        branch_name: String,
        head_changed: bool,
    },
    LocalConflicts {
        session: String,
        conflicts: Vec<GitConflict>,
    },
    ConflictSide {
        conflict_id: String,
        side: ConflictSide,
        text: String,
    },
    ConflictResolutionPreview {
        session: String,
        confirmation_id: String,
        path: String,
        byte_count: usize,
    },
    ConflictResolutionResult {
        path: String,
    },
    ConflictRecoveries {
        recoveries: Vec<GitConflictRecovery>,
    },
    Completed,
    Commit {
        oid: String,
        push_error: Option<GitError>,
    },
    Head {
        branch: Option<String>,
        upstream: Option<String>,
    },
}

#[derive(Debug)]
pub struct InternalSelectionCandidate {
    pub session: String,
    pub owner: super::git_selection::SelectionOwner,
    pub view: super::git_selection::SelectionView,
    pub edits: Vec<super::git_selection::SelectionEdit>,
}

pub struct InternalSelectionPreview {
    pub token: String,
    pub bytes: Vec<u8>,
}

impl std::fmt::Debug for InternalSelectionPreview {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("InternalSelectionPreview")
            .field("byte_count", &self.bytes.len())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GitComparisonScope {
    Staged,
    Unstaged,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitComparisonSide {
    pub state: &'static str,
    pub text: Option<String>,
    pub revision: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHistoryCommit {
    pub oid: String,
    pub parents: Vec<String>,
    pub author: String,
    pub authored_at: i64,
    pub subject: String,
    pub shallow_boundary: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitBranch {
    pub id: String,
    pub name: String,
    pub is_head: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BranchMutationKind {
    Create,
    Switch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictSide {
    Base,
    Ours,
    Theirs,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitConflict {
    pub id: String,
    pub path: String,
    pub byte_count: usize,
    pub supported: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitConflictRecovery {
    pub id: String,
    pub path: String,
    pub committed: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCommitFile {
    pub id: String,
    pub status: String,
    pub path: String,
    pub original_path: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GitContextFile {
    pub path: String,
    pub patch: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitStatusEntry {
    pub index: char,
    pub worktree: char,
    pub path: String,
    pub original_path: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GitErrorCode {
    Unauthorized,
    Untrusted,
    InvalidInput,
    HistoryStale,
    Stale,
    NotRepository,
    ToolMissing,
    ToolFailed,
    LimitExceeded,
    Cancelled,
    Timeout,
    CleanupFailed,
    Internal,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitError {
    pub code: GitErrorCode,
    pub exit_code: Option<i32>,
    pub message: String,
    pub retryable: bool,
    /// A failed/cancelled mutation may already have changed the index, refs or files.
    pub may_have_changed: bool,
}

impl GitError {
    pub(crate) fn new(code: GitErrorCode) -> Self {
        Self {
            code,
            retryable: matches!(
                code,
                GitErrorCode::ToolFailed
                    | GitErrorCode::ToolMissing
                    | GitErrorCode::LimitExceeded
                    | GitErrorCode::Stale
            ),
            exit_code: None,
            message: match code {
                GitErrorCode::Unauthorized => "Workspace não autorizado.",
                GitErrorCode::Untrusted => "Confie no workspace antes de usar Git.",
                GitErrorCode::InvalidInput => "Parâmetros Git inválidos ou caminho não permitido.",
                GitErrorCode::HistoryStale => {
                    "A sessão de histórico perdeu a validade. Atualize o histórico."
                }
                GitErrorCode::Stale => {
                    "A autorização do workspace mudou. Atualize a comparação Git."
                }
                GitErrorCode::NotRepository => {
                    "A PoC exige abrir a raiz de um repositório com diretório .git próprio."
                }
                GitErrorCode::ToolMissing => "Git não está disponível.",
                GitErrorCode::ToolFailed => "O comando Git falhou.",
                GitErrorCode::LimitExceeded => "O limite de saída ou entrada Git foi excedido.",
                GitErrorCode::Cancelled => "Operação Git cancelada; não há rollback automático.",
                GitErrorCode::Timeout => "O prazo da operação Git foi excedido.",
                GitErrorCode::CleanupFailed => {
                    "Não foi possível confirmar a coleta dos processos Git."
                }
                GitErrorCode::Internal => "O estado do serviço Git está indisponível.",
            }
            .into(),
            may_have_changed: false,
        }
    }
}
impl std::fmt::Display for GitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for GitError {}

fn selection_session_error(error: super::git_selection::SelectionSessionError) -> GitError {
    use super::git_selection::{SelectionError, SelectionSessionError};
    GitError::new(match error {
        SelectionSessionError::Unauthorized => GitErrorCode::Unauthorized,
        SelectionSessionError::Stale => GitErrorCode::Stale,
        SelectionSessionError::LimitExceeded
        | SelectionSessionError::InvalidSelection(SelectionError::LimitExceeded) => {
            GitErrorCode::LimitExceeded
        }
        SelectionSessionError::IdentifierUnavailable
        | SelectionSessionError::InvalidSelection(SelectionError::IdentifierUnavailable) => {
            GitErrorCode::Internal
        }
        _ => GitErrorCode::InvalidInput,
    })
}

#[derive(Default)]
pub struct GitService {
    observed: Mutex<HashMap<WorkspaceId, ObservedView>>,
    locks: Mutex<RepoLocks>,
    local_remote: Option<PathBuf>,
    remote_by_workspace: Mutex<HashMap<WorkspaceId, PathBuf>>,
    history: Mutex<HistorySessions>,
    branches: Mutex<BranchSessions>,
    selections: Mutex<super::git_selection::SelectionRegistry>,
    recovery_dir: Option<PathBuf>,
    #[cfg(test)]
    conflict_failpoint: Mutex<Option<ConflictFailpoint>>,
    #[cfg(test)]
    conflict_crashpoint: Mutex<Option<ConflictFailpoint>>,
    #[cfg(test)]
    conflict_pause: Mutex<Option<(ConflictFailpoint, Arc<ConflictPause>)>>,
}

struct ObservedView {
    token: String,
    owner: String,
    trust: u64,
    expires: Instant,
    fingerprint: [u8; 32],
    paths: HashSet<String>,
}

#[cfg(test)]
struct ConflictPause {
    entered: Barrier,
    resume: Barrier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConflictFailpoint {
    PreparedIndexWritten,
    JournalPersisted,
    IndexLockCreated,
    WorktreeReplaced,
    IndexCommitted,
    JournalCommitted,
    JournalCleanupRenamed,
    JournalCleanupRemoved,
}

#[derive(Default)]
struct BranchSessions {
    sessions: HashMap<WorkspaceId, BranchSession>,
}

struct BranchSession {
    token: String,
    owner: String,
    trust_generation: u64,
    expires: Instant,
    branches: HashMap<String, BranchRef>,
    head_oid: Option<String>,
    head_branch_name: Option<String>,
    mutation_previews: HashMap<String, BranchMutationPreviewState>,
    comparisons: HashMap<String, BranchComparisonState>,
    conflicts: HashMap<String, ConflictRecord>,
    conflict_previews: HashMap<String, ConflictPreviewState>,
}

#[derive(Clone)]
struct ConflictRecord {
    path: String,
    stages: [Option<ConflictIndexEntry>; 3],
    worktree_digest: [u8; 32],
    worktree_mode: u32,
    supported: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ConflictIndexEntry {
    mode: u32,
    oid: String,
}

struct ConflictPreviewState {
    conflict_id: String,
    resolved: Vec<u8>,
    expected_head: Option<String>,
    expected_index_digest: [u8; 32],
    expected_worktree_digest: [u8; 32],
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ConflictJournal {
    id: String,
    root_device: u64,
    root_inode: u64,
    path: String,
    mode: u32,
    index_mode: u32,
    before_worktree: [u8; 32],
    after_worktree: [u8; 32],
    before_index: [u8; 32],
    after_index: [u8; 32],
    committed: bool,
}

#[derive(Clone)]
struct BranchRef {
    id: String,
    name: String,
    full_name: String,
    oid: String,
    is_head: bool,
}

#[derive(Clone)]
struct BranchMutationPreviewState {
    kind: BranchMutationKind,
    branch_name: String,
    base_oid: Option<String>,
    expected_refs: HashMap<String, String>,
    expected_head_oid: Option<String>,
    expected_head_branch_name: Option<String>,
    expected_status: [u8; 32],
}

struct BranchRepositoryState {
    refs: HashMap<String, String>,
    head_oid: Option<String>,
    head_branch: Option<String>,
}

struct BranchComparisonState {
    left_branch_id: String,
    right_branch_id: String,
    left_oid: String,
    right_oid: String,
    files: Vec<BranchChange>,
    next_offset: usize,
    cursor: Option<String>,
}

#[derive(Clone)]
struct BranchChange {
    id: String,
    status: String,
    path: String,
    original_path: Option<String>,
}

#[derive(Default)]
struct HistorySessions {
    cursors: HashMap<WorkspaceId, HistoryCursor>,
    loading: HashSet<WorkspaceId>,
}

struct HistoryCursor {
    token: String,
    owner: String,
    trust_generation: u64,
    expires: Instant,
    offset: usize,
    head_oid: String,
    order: [u8; 32],
}

impl GitService {
    fn conflict_failpoint(&self, point: ConflictFailpoint) -> Result<(), GitError> {
        #[cfg(test)]
        {
            let mut configured = self
                .conflict_failpoint
                .lock()
                .map_err(|_| GitError::new(GitErrorCode::Internal))?;
            if *configured == Some(point) {
                configured.take();
                return Err(GitError::new(GitErrorCode::ToolFailed));
            }
            let pause = self
                .conflict_pause
                .lock()
                .map_err(|_| GitError::new(GitErrorCode::Internal))?
                .take_if(|(configured, _)| *configured == point)
                .map(|(_, pause)| pause);
            if let Some(pause) = pause {
                pause.entered.wait();
                pause.resume.wait();
            }
            let mut crashpoint = self
                .conflict_crashpoint
                .lock()
                .map_err(|_| GitError::new(GitErrorCode::Internal))?;
            if *crashpoint == Some(point) {
                crashpoint.take();
                std::process::exit(86);
            }
        }
        #[cfg(not(test))]
        let _ = point;
        Ok(())
    }

    pub fn with_recovery_dir(path: PathBuf) -> Result<Self, GitError> {
        if !path.is_absolute() {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        fs::create_dir_all(&path).map_err(|_| GitError::new(GitErrorCode::Internal))?;
        let metadata =
            fs::symlink_metadata(&path).map_err(|_| GitError::new(GitErrorCode::Internal))?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
                .map_err(|_| GitError::new(GitErrorCode::Internal))?;
        }
        let metadata =
            fs::symlink_metadata(&path).map_err(|_| GitError::new(GitErrorCode::Internal))?;
        if metadata.uid() != rustix::process::getuid().as_raw() || metadata.mode() & 0o777 != 0o700
        {
            return Err(GitError::new(GitErrorCode::Unauthorized));
        }
        Ok(Self {
            recovery_dir: Some(path),
            ..Self::default()
        })
    }

    /// Local bare fixture remote, configured by Rust, never a URL/argv from a WebView.
    pub fn new(local_remote: Option<PathBuf>) -> Result<Self, GitError> {
        let local_remote = local_remote
            .map(|path| {
                if !path.is_absolute() {
                    return Err(GitError::new(GitErrorCode::InvalidInput));
                }
                let path = fs::canonicalize(path)
                    .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?;
                if !path.join("HEAD").is_file() || !path.join("objects").is_dir() {
                    return Err(GitError::new(GitErrorCode::InvalidInput));
                }
                Ok(path)
            })
            .transpose()?;
        Ok(Self {
            local_remote,
            ..Self::default()
        })
    }

    pub fn configure_local_remote(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        path: PathBuf,
    ) -> Result<(), GitError> {
        let workspace = workspaces
            .get(window, workspace_id)
            .map_err(|_| GitError::new(GitErrorCode::Unauthorized))?;
        if workspace.trust() != WorkspaceTrust::Trusted {
            return Err(GitError::new(GitErrorCode::Untrusted));
        }
        let validated = Self::new(Some(path))?
            .local_remote
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        self.remote_by_workspace
            .lock()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?
            .insert(workspace_id, validated);
        Ok(())
    }
    pub fn forget_workspace(&self, workspace_id: WorkspaceId) -> Result<(), GitError> {
        self.observed
            .lock()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?
            .remove(&workspace_id);
        self.forget_selections(workspace_id)?;
        self.remote_by_workspace
            .lock()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?
            .remove(&workspace_id);
        self.forget_history(workspace_id)?;
        let mut branches = self.branch_sessions()?;
        branches.sessions.remove(&workspace_id);
        Ok(())
    }

    pub(crate) fn forget_selections(&self, workspace_id: WorkspaceId) -> Result<(), GitError> {
        self.selections
            .lock()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?
            .forget_workspace(workspace_id);
        Ok(())
    }

    pub(crate) fn forget_history(&self, workspace_id: WorkspaceId) -> Result<(), GitError> {
        let mut history = self.history_sessions()?;
        history.cursors.remove(&workspace_id);
        history.loading.remove(&workspace_id);
        Ok(())
    }

    /// Builds a read-only candidate for backend tests. It is deliberately not
    /// deserializable over IPC and cannot be confirmed without a verified policy.
    fn prepare_selection_internal(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        selection: (&str, GitComparisonScope),
        trust_generation: u64,
    ) -> Result<GitResponse, GitError> {
        use super::git_selection::{SelectionOwner, SelectionPlan};

        let (path, scope) = selection;
        validate_path(context.root, path)?;
        authorize_comparison(workspaces, window, workspace_id, trust_generation)?;
        let (view, source, target) = capture_selection_internal(context, path, scope)?;
        let plan = SelectionPlan::new(&source, &target).map_err(|error| {
            use super::git_selection::SelectionError;
            GitError::new(match error {
                SelectionError::LimitExceeded => GitErrorCode::LimitExceeded,
                SelectionError::IdentifierUnavailable => GitErrorCode::Internal,
                _ => GitErrorCode::InvalidInput,
            })
        })?;
        check_cancel(context.cancel, context.deadline)?;
        authorize_comparison(workspaces, window, workspace_id, trust_generation)?;
        let owner = SelectionOwner {
            window: window.to_owned(),
            workspace: workspace_id,
            trust_generation,
        };
        let edits = plan.edits().to_vec();
        let mut sessions = self
            .selections
            .lock()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
        let session = sessions
            .create_bound(owner.clone(), view.clone(), path.to_owned(), plan)
            .map_err(selection_session_error)?;
        if let Err(error) = check_cancel(context.cancel, context.deadline)
            .and_then(|()| authorize_comparison(workspaces, window, workspace_id, trust_generation))
        {
            sessions
                .discard(&session, &owner)
                .map_err(|_| GitError::new(GitErrorCode::Internal))?;
            return Err(error);
        }
        Ok(GitResponse::SelectionCandidateInternal {
            candidate: Box::new(InternalSelectionCandidate {
                session,
                owner,
                view,
                edits,
            }),
        })
    }

    /// Revalidates an internal preview against fresh backend-captured revisions.
    fn preview_selection_internal(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        selection: (&str, &[String]),
        trust_generation: u64,
    ) -> Result<GitResponse, GitError> {
        use super::git_selection::SelectionOwner;

        let (session, selected) = selection;
        let owner = SelectionOwner {
            window: window.to_owned(),
            workspace: workspace_id,
            trust_generation,
        };
        authorize_comparison(workspaces, window, workspace_id, trust_generation)?;
        let (path, scope) = self
            .selections
            .lock()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?
            .begin_preview(session, &owner)
            .map_err(selection_session_error)?;
        let captured = capture_selection_internal(context, &path, scope);
        let (view, _, _) = match captured {
            Ok(captured) => captured,
            Err(error) => {
                self.selections
                    .lock()
                    .map_err(|_| GitError::new(GitErrorCode::Internal))?
                    .discard(session, &owner)
                    .map_err(selection_session_error)?;
                return Err(
                    if matches!(
                        error.code,
                        GitErrorCode::InvalidInput | GitErrorCode::NotRepository
                    ) {
                        GitError::new(GitErrorCode::Stale)
                    } else {
                        error
                    },
                );
            }
        };
        let mut sessions = self
            .selections
            .lock()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
        if let Err(error) = check_cancel(context.cancel, context.deadline)
            .and_then(|()| authorize_comparison(workspaces, window, workspace_id, trust_generation))
        {
            sessions
                .discard(session, &owner)
                .map_err(selection_session_error)?;
            return Err(error);
        }
        let (token, bytes) = sessions
            .prepare(session, &owner, &view, selected)
            .map_err(selection_session_error)?;
        if let Err(error) = check_cancel(context.cancel, context.deadline)
            .and_then(|()| authorize_comparison(workspaces, window, workspace_id, trust_generation))
        {
            sessions
                .discard(session, &owner)
                .map_err(selection_session_error)?;
            return Err(error);
        }
        Ok(GitResponse::SelectionPreviewInternal {
            preview: Box::new(InternalSelectionPreview { token, bytes }),
        })
    }

    fn branch_sessions(&self) -> Result<std::sync::MutexGuard<'_, BranchSessions>, GitError> {
        let mut sessions = self
            .branches
            .lock()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
        let now = Instant::now();
        sessions.sessions.retain(|_, session| session.expires > now);
        Ok(sessions)
    }

    pub fn execute(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        request: GitRequest,
        cancel: &AtomicBool,
    ) -> Result<GitResponse, GitError> {
        self.execute_with_generation(workspaces, window, workspace_id, request, cancel, None)
    }

    pub(crate) fn execute_with_generation(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        request: GitRequest,
        cancel: &AtomicBool,
        expected_generation: Option<u64>,
    ) -> Result<GitResponse, GitError> {
        let deadline = Instant::now()
            + if is_upstream_sync(&request) {
                UPSTREAM_TIMEOUT
            } else {
                TIMEOUT
            };
        let workspace = workspaces
            .get(window, workspace_id)
            .map_err(|_| GitError::new(GitErrorCode::Unauthorized))?;
        if workspace.trust() != WorkspaceTrust::Trusted {
            return Err(GitError::new(GitErrorCode::Untrusted));
        }
        let trust_generation = expected_generation.unwrap_or(workspace.trust_generation());
        if workspace.trust_generation() != trust_generation {
            if matches!(&request, GitRequest::History { .. }) {
                return Err(GitError::new(GitErrorCode::HistoryStale));
            }
            if matches!(
                &request,
                GitRequest::FileComparison { .. }
                    | GitRequest::PrepareSelectionInternal { .. }
                    | GitRequest::PreviewSelectionInternal { .. }
            ) {
                return Err(GitError::new(GitErrorCode::Stale));
            }
            if is_branch_request(&request) {
                return Err(GitError::new(GitErrorCode::Stale));
            }
            return Err(GitError::new(GitErrorCode::Stale));
        }
        let root = workspace
            .directory_handle()
            .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
        let metadata = root
            .metadata()
            .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
        let key = (metadata.dev(), metadata.ino());
        let lock = {
            let mut locks = self
                .locks
                .lock()
                .map_err(|_| GitError::new(GitErrorCode::Internal))?;
            locks.retain(|_, lock| lock.strong_count() > 0);
            match locks.get(&key).and_then(Weak::upgrade) {
                Some(lock) => lock,
                None => {
                    let lock = Arc::new(Mutex::new(()));
                    locks.insert(key, Arc::downgrade(&lock));
                    lock
                }
            }
        };
        let _guard = loop {
            check_cancel(cancel, deadline)?;
            match lock.try_lock() {
                Ok(guard) => break guard,
                Err(TryLockError::WouldBlock) => thread::sleep(POLL),
                Err(_) => return Err(GitError::new(GitErrorCode::Internal)),
            }
        };
        // Authorization may have been revoked while waiting for this repository.
        let current = workspaces
            .get(window, workspace_id)
            .map_err(|_| GitError::new(GitErrorCode::Unauthorized))?;
        if current.trust() != WorkspaceTrust::Trusted {
            return Err(GitError::new(GitErrorCode::Untrusted));
        }
        if current.trust_generation() != trust_generation {
            return Err(GitError::new(GitErrorCode::Stale));
        }
        if let GitRequest::HistoryDismiss { cursor } = &request {
            check_cancel(cancel, deadline)?;
            validate_history_token(cursor)?;
            let mut sessions = self.history_sessions()?;
            if sessions
                .cursors
                .get(&workspace_id)
                .is_some_and(|session| session.owner == window && session.token == *cursor)
            {
                sessions.cursors.remove(&workspace_id);
            }
            return Ok(GitResponse::Completed);
        }
        workspaces
            .open_file(window, workspace_id, Path::new(".git/config"))
            .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
        let context = Context {
            root: &root,
            cancel,
            deadline,
            remote: self
                .remote_by_workspace
                .lock()
                .map_err(|_| GitError::new(GitErrorCode::Internal))?
                .get(&workspace_id)
                .cloned()
                .or_else(|| self.local_remote.clone()),
        };
        if git_request_mutates(&request)
            && !matches!(request, GitRequest::RecoverConflict { .. })
            && self.has_pending_conflict_journal(context.root)?
        {
            let mut error = GitError::new(GitErrorCode::InvalidInput);
            error.message =
                "Há uma recuperação Git pendente. Resolva-a antes de alterar o repositório.".into();
            return Err(error);
        }
        if let GitRequest::History { cursor } = &request {
            return self.history(
                workspaces,
                window,
                workspace_id,
                &context,
                cursor.as_deref(),
                trust_generation,
            );
        }
        if let GitRequest::PrepareSelectionInternal { path, scope } = &request {
            return self.prepare_selection_internal(
                workspaces,
                window,
                workspace_id,
                &context,
                (path, *scope),
                trust_generation,
            );
        }
        if let GitRequest::PreviewSelectionInternal { session, selected } = &request {
            return self.preview_selection_internal(
                workspaces,
                window,
                workspace_id,
                &context,
                (session, selected),
                trust_generation,
            );
        }
        if is_branch_request(&request) {
            return self.execute_branch_request(
                workspaces,
                window,
                workspace_id,
                &context,
                request,
                trust_generation,
            );
        }
        if matches!(request, GitRequest::FetchUpstream {}) {
            return fetch_upstream(&context, || {
                authorize_branch_access(workspaces, window, workspace_id, trust_generation)
            })
            .map(|forced| GitResponse::FetchCompleted { forced });
        }
        if matches!(request, GitRequest::Status {}) {
            let (entries, shown) = status_snapshot(&context)?;
            let captured = observed_fingerprint(&context).and_then(|first| {
                if shown != status_snapshot(&context)?.1 || first != observed_fingerprint(&context)?
                {
                    return Err(GitError::new(GitErrorCode::Stale));
                }
                Ok(first)
            });
            authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
            let captured = match captured {
                Err(error)
                    if matches!(
                        error.code,
                        GitErrorCode::Cancelled
                            | GitErrorCode::Timeout
                            | GitErrorCode::CleanupFailed
                    ) =>
                {
                    return Err(error);
                }
                other => other,
            };
            let mut views = self
                .observed
                .lock()
                .map_err(|_| GitError::new(GitErrorCode::Internal))?;
            views.retain(|_, view| view.expires > Instant::now());
            views.remove(&workspace_id);
            let (revision, revision_error) = match captured {
                Ok(fingerprint) if views.len() < 16 => {
                    let token = uuid::Uuid::new_v4().to_string();
                    views.insert(
                        workspace_id,
                        ObservedView {
                            token: token.clone(),
                            owner: window.into(),
                            trust: trust_generation,
                            expires: Instant::now() + Duration::from_secs(600),
                            fingerprint,
                            paths: entries.iter().map(|entry| entry.path.clone()).collect(),
                        },
                    );
                    (Some(token), None)
                }
                Ok(_) => (
                    None,
                    Some("Limite de revisões Git atingido. Atualize o status depois.".into()),
                ),
                Err(error) => (
                    None,
                    Some(format!(
                        "Não foi possível preparar seleção segura: {}",
                        error.message
                    )),
                ),
            };
            return Ok(GitResponse::Status {
                entries,
                revision,
                revision_error,
            });
        }
        if let GitRequest::StageObserved { paths, revision }
        | GitRequest::UnstageObserved { paths, revision } = &request
        {
            let view = self
                .observed
                .lock()
                .map_err(|_| GitError::new(GitErrorCode::Internal))?
                .remove(&workspace_id)
                .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
            if view.token != *revision
                || paths.iter().any(|path| !view.paths.contains(path))
                || view.owner != window
                || view.trust != trust_generation
                || view.expires <= Instant::now()
                || view.fingerprint != observed_fingerprint(&context)?
                || view.fingerprint != observed_fingerprint(&context)?
            {
                return Err(GitError::new(GitErrorCode::Stale));
            }
            authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
            return self
                .stage_paths(
                    &context,
                    paths,
                    matches!(request, GitRequest::UnstageObserved { .. }),
                )
                .map_err(|mut error| {
                    error.may_have_changed = true;
                    error
                });
        }
        let mutation = !matches!(
            request,
            GitRequest::Status {}
                | GitRequest::Head {}
                | GitRequest::Diff { .. }
                | GitRequest::StagedSnapshot {}
                | GitRequest::FileComparison { .. }
                | GitRequest::PrepareSelectionInternal { .. }
                | GitRequest::PreviewSelectionInternal { .. }
                | GitRequest::LocalBranches {}
                | GitRequest::CompareBranches { .. }
                | GitRequest::CompareBranchesNext { .. }
                | GitRequest::CompareBranchFile { .. }
                | GitRequest::LocalConflicts { .. }
                | GitRequest::ReadConflictSide { .. }
                | GitRequest::PreviewConflictResolution { .. }
                | GitRequest::ListConflictRecoveries {}
        );
        let comparison = matches!(request, GitRequest::FileComparison { .. });
        let result = self
            .execute_locked(&context, request)
            .map_err(|mut error| {
                error.may_have_changed = mutation;
                error
            })?;
        if comparison {
            authorize_comparison(workspaces, window, workspace_id, trust_generation)?;
        }
        Ok(result)
    }

    fn history_sessions(&self) -> Result<std::sync::MutexGuard<'_, HistorySessions>, GitError> {
        let mut sessions = self
            .history
            .lock()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
        let now = Instant::now();
        sessions.cursors.retain(|_, session| session.expires > now);
        Ok(sessions)
    }

    fn history(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        requested_token: Option<&str>,
        trust_generation: u64,
    ) -> Result<GitResponse, GitError> {
        let stale = || GitError::new(GitErrorCode::HistoryStale);
        let previous = {
            let mut sessions = self.history_sessions()?;
            authorize_history(workspaces, window, workspace_id, trust_generation)?;
            if let Some(token) = requested_token {
                validate_history_token(token)?;
                if !sessions.cursors.get(&workspace_id).is_some_and(|session| {
                    session.owner == window
                        && session.token == token
                        && session.trust_generation == trust_generation
                }) {
                    return Err(stale());
                }
            }
            // First-page refresh replaces the session. Continuations are single use.
            let previous = sessions
                .cursors
                .remove(&workspace_id)
                .filter(|_| requested_token.is_some());
            if sessions.cursors.len() + sessions.loading.len() >= HISTORY_SESSION_LIMIT {
                return Err(GitError::new(GitErrorCode::LimitExceeded));
            }
            // The repository lock allows one history request per workspace. Revocation
            // can remove this marker while a page is being read.
            if !sessions.loading.insert(workspace_id) {
                return Err(GitError::new(GitErrorCode::Internal));
            }
            previous
        };
        let page = read_history_page(context, previous.as_ref());
        let mut sessions = self.history_sessions()?;
        let active = sessions.loading.remove(&workspace_id);
        check_cancel(context.cancel, context.deadline)?;
        authorize_history(workspaces, window, workspace_id, trust_generation)?;
        if !active {
            return Err(stale());
        }
        let page = page?;
        let expires = previous.as_ref().map_or_else(
            || Instant::now() + HISTORY_CURSOR_TTL,
            |cursor| cursor.expires,
        );
        if expires <= Instant::now() {
            return Err(stale());
        }
        let cursor = if let (Some(offset), Some(head_oid)) = (page.next_offset, &page.head_oid) {
            Some(HistoryCursor {
                token: uuid::Uuid::new_v4().simple().to_string(),
                owner: window.to_owned(),
                trust_generation,
                expires,
                offset,
                head_oid: head_oid.clone(),
                order: page.order,
            })
        } else {
            None
        };
        let response = GitResponse::History {
            head_oid: page.head_oid,
            commits: page.commits,
            next_cursor: cursor.as_ref().map(|cursor| cursor.token.clone()),
            limit_reached: page.limit_reached,
        };
        if serde_json::to_vec(&response)
            .map_err(|_| GitError::new(GitErrorCode::Internal))?
            .len()
            > CONTROL_MESSAGE_LIMIT - 4096
        {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        check_cancel(context.cancel, context.deadline)?;
        if let Some(cursor) = cursor {
            sessions.cursors.insert(workspace_id, cursor);
        }
        Ok(response)
    }

    fn execute_branch_request(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        request: GitRequest,
        trust_generation: u64,
    ) -> Result<GitResponse, GitError> {
        match request {
            GitRequest::LocalBranches {} => {
                self.local_branches(workspaces, window, workspace_id, context, trust_generation)
            }
            GitRequest::CompareBranches {
                session,
                left_branch_id,
                right_branch_id,
            } => self.compare_branches(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
                &left_branch_id,
                &right_branch_id,
            ),
            GitRequest::CompareBranchesNext {
                session,
                comparison_id,
                cursor,
            } => self.compare_branches_next(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
                &comparison_id,
                &cursor,
            ),
            GitRequest::CompareBranchFile {
                session,
                comparison_id,
                file_id,
            } => self.compare_branch_file(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
                &comparison_id,
                &file_id,
            ),
            GitRequest::PreviewBranchCreate {
                session,
                name,
                base_branch_id,
            } => self.preview_branch_create(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
                &name,
                &base_branch_id,
            ),
            GitRequest::PreviewBranchSwitch {
                session,
                target_branch_id,
            } => self.preview_branch_switch(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
                &target_branch_id,
            ),
            GitRequest::ConfirmBranchMutation {
                session,
                confirmation_id,
            } => self.confirm_branch_mutation(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
                &confirmation_id,
            ),
            GitRequest::LocalConflicts { session } => self.local_conflicts(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
            ),
            GitRequest::ReadConflictSide {
                session,
                conflict_id,
                side,
            } => self.read_conflict_side(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
                &conflict_id,
                side,
            ),
            GitRequest::PreviewConflictResolution {
                session,
                conflict_id,
                resolved_text,
            } => self.preview_conflict_resolution(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
                &conflict_id,
                resolved_text,
            ),
            GitRequest::ConfirmConflictResolution {
                session,
                confirmation_id,
            } => self.confirm_conflict_resolution(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &session,
                &confirmation_id,
            ),
            GitRequest::ListConflictRecoveries {} => self.list_conflict_recoveries(context),
            GitRequest::RecoverConflict { recovery_id } => self.recover_conflict(
                workspaces,
                window,
                workspace_id,
                context,
                trust_generation,
                &recovery_id,
            ),
            _ => Err(GitError::new(GitErrorCode::Internal)),
        }
    }

    fn local_branches(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
    ) -> Result<GitResponse, GitError> {
        let (snapshot, branches) = snapshot_branches(context)?;
        let head_oid = match snapshot_head_oid(&snapshot, context) {
            Ok(head_oid) => head_oid,
            Err(error) => {
                snapshot.close()?;
                return Err(error);
            }
        };
        snapshot.verify(context.root, context.cancel, context.deadline)?;
        snapshot.close()?;
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;

        let token = uuid::Uuid::new_v4().simple().to_string();
        let mut entries = HashMap::with_capacity(branches.len());
        let mut response = Vec::with_capacity(branches.len());
        for mut branch in branches {
            let id = uuid::Uuid::new_v4().simple().to_string();
            response.push(GitBranch {
                id: id.clone(),
                name: branch.name.clone(),
                is_head: branch.is_head,
            });
            branch.id = id.clone();
            entries.insert(id, branch);
        }
        let mut sessions = self.branch_sessions()?;
        if !sessions.sessions.contains_key(&workspace_id)
            && sessions.sessions.len() >= BRANCH_SESSION_LIMIT
        {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        sessions.sessions.insert(
            workspace_id,
            BranchSession {
                token: token.clone(),
                owner: window.to_owned(),
                trust_generation,
                expires: Instant::now() + HISTORY_CURSOR_TTL,
                branches: entries,
                head_oid,
                head_branch_name: response
                    .iter()
                    .find(|branch| branch.is_head)
                    .map(|branch| branch.name.clone()),
                mutation_previews: HashMap::new(),
                comparisons: HashMap::new(),
                conflicts: HashMap::new(),
                conflict_previews: HashMap::new(),
            },
        );
        Ok(GitResponse::LocalBranches {
            session: token,
            branches: response,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn compare_branches(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
        left_id: &str,
        right_id: &str,
    ) -> Result<GitResponse, GitError> {
        use super::git_isolation;
        let (left, right) = {
            let sessions = self.branch_sessions()?;
            let session = branch_session(&sessions, workspace_id, window, trust_generation, token)?;
            let left = session
                .branches
                .get(left_id)
                .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
            let right = session
                .branches
                .get(right_id)
                .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
            if left_id == right_id {
                return Err(GitError::new(GitErrorCode::InvalidInput));
            }
            (left.clone(), right.clone())
        };

        let (snapshot, refs) = snapshot_branches(context)?;
        if refs_fingerprint(&refs)
            != session_fingerprint(self, workspace_id, window, trust_generation, token)?
        {
            snapshot.close()?;
            return Err(GitError::new(GitErrorCode::Stale));
        }
        let result = (|| {
            let bytes = git_isolation::run(
                snapshot.git_dir(),
                git_isolation::Query::CommitChanges {
                    left: &left.oid,
                    right: &right.oid,
                },
                context.cancel,
                context.deadline,
            )?;
            let files = parse_commit_changes(&bytes)?;
            snapshot.verify(context.root, context.cancel, context.deadline)?;
            check_cancel(context.cancel, context.deadline)?;
            authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
            let comparison_id = uuid::Uuid::new_v4().simple().to_string();
            let files = files
                .into_iter()
                .map(|mut file| {
                    file.id = uuid::Uuid::new_v4().simple().to_string();
                    file
                })
                .collect::<Vec<_>>();
            if files.len() > BRANCH_FILE_LIMIT {
                return Err(GitError::new(GitErrorCode::LimitExceeded));
            }
            let cursor =
                (files.len() > BRANCH_PAGE_SIZE).then(|| uuid::Uuid::new_v4().simple().to_string());
            let page_len = files.len().min(BRANCH_PAGE_SIZE);
            let page = files
                .iter()
                .take(page_len)
                .map(commit_file_response)
                .collect::<Vec<_>>();
            let mut sessions = self.branch_sessions()?;
            let session =
                branch_session_mut(&mut sessions, workspace_id, window, trust_generation, token)?;
            session.comparisons.clear();
            session.comparisons.insert(
                comparison_id.clone(),
                BranchComparisonState {
                    left_branch_id: left.id,
                    right_branch_id: right.id,
                    left_oid: left.oid,
                    right_oid: right.oid,
                    files,
                    next_offset: page_len,
                    cursor: cursor.clone(),
                },
            );
            let response = GitResponse::BranchComparison {
                session: token.to_owned(),
                comparison_id,
                left_branch: left.name,
                right_branch: right.name,
                files: page,
                next_cursor: cursor,
            };
            ensure_git_response_size(&response)?;
            Ok(response)
        })();
        snapshot.close()?;
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn compare_branches_next(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
        comparison_id: &str,
        cursor: &str,
    ) -> Result<GitResponse, GitError> {
        let (left, right, start) = {
            let sessions = self.branch_sessions()?;
            let session = branch_session(&sessions, workspace_id, window, trust_generation, token)?;
            let comparison = session
                .comparisons
                .get(comparison_id)
                .filter(|comparison| comparison.cursor.as_deref() == Some(cursor))
                .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
            (
                comparison.left_branch_id.clone(),
                comparison.right_branch_id.clone(),
                comparison.next_offset,
            )
        };
        let (snapshot, refs) = snapshot_branches(context)?;
        if refs_fingerprint(&refs)
            != session_fingerprint(self, workspace_id, window, trust_generation, token)?
        {
            snapshot.close()?;
            return Err(GitError::new(GitErrorCode::Stale));
        }
        snapshot.verify(context.root, context.cancel, context.deadline)?;
        snapshot.close()?;
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        let mut sessions = self.branch_sessions()?;
        let session =
            branch_session_mut(&mut sessions, workspace_id, window, trust_generation, token)?;
        let left = session
            .branches
            .get(&left)
            .ok_or_else(|| GitError::new(GitErrorCode::Stale))?
            .name
            .clone();
        let right = session
            .branches
            .get(&right)
            .ok_or_else(|| GitError::new(GitErrorCode::Stale))?
            .name
            .clone();
        let comparison = session
            .comparisons
            .get_mut(comparison_id)
            .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
        let page_end = (start + BRANCH_PAGE_SIZE).min(comparison.files.len());
        let files = comparison.files[start..page_end]
            .iter()
            .map(commit_file_response)
            .collect::<Vec<_>>();
        comparison.next_offset = page_end;
        comparison.cursor =
            (page_end < comparison.files.len()).then(|| uuid::Uuid::new_v4().simple().to_string());
        let response = GitResponse::BranchComparison {
            session: token.to_owned(),
            comparison_id: comparison_id.to_owned(),
            left_branch: left,
            right_branch: right,
            files,
            next_cursor: comparison.cursor.clone(),
        };
        ensure_git_response_size(&response)?;
        Ok(response)
    }

    #[allow(clippy::too_many_arguments)]
    fn compare_branch_file(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
        comparison_id: &str,
        file_id: &str,
    ) -> Result<GitResponse, GitError> {
        let (left, right, file) = {
            let sessions = self.branch_sessions()?;
            let session = branch_session(&sessions, workspace_id, window, trust_generation, token)?;
            let comparison = session
                .comparisons
                .get(comparison_id)
                .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
            let file = comparison
                .files
                .iter()
                .find(|file| file.id == file_id)
                .cloned()
                .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
            (
                comparison.left_oid.clone(),
                comparison.right_oid.clone(),
                file,
            )
        };
        let (snapshot, refs) = snapshot_branches(context)?;
        if refs_fingerprint(&refs)
            != session_fingerprint(self, workspace_id, window, trust_generation, token)?
        {
            snapshot.close()?;
            return Err(GitError::new(GitErrorCode::Stale));
        }
        let result = (|| {
            let left_path = file.original_path.as_deref().unwrap_or(&file.path);
            let left = commit_tree_side(&snapshot, context, &left, left_path)?;
            let right = commit_tree_side(&snapshot, context, &right, &file.path)?;
            snapshot.verify(context.root, context.cancel, context.deadline)?;
            authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
            let response = GitResponse::CommitFileComparison {
                path: file.path,
                original_path: file.original_path,
                left,
                right,
            };
            ensure_git_response_size(&response)?;
            Ok(response)
        })();
        snapshot.close()?;
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn preview_branch_create(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
        name: &str,
        base_branch_id: &str,
    ) -> Result<GitResponse, GitError> {
        validate_branch_name(name)?;
        let (base, expected_refs, session_head, session_head_branch) = {
            let sessions = self.branch_sessions()?;
            let session = branch_session(&sessions, workspace_id, window, trust_generation, token)?;
            let base = session
                .branches
                .get(base_branch_id)
                .cloned()
                .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
            if session.branches.values().any(|branch| branch.name == name) {
                let mut error = GitError::new(GitErrorCode::InvalidInput);
                error.message = "Já existe uma branch local com esse nome.".into();
                return Err(error);
            }
            (
                base,
                refs_fingerprint(&session.branches.values().cloned().collect::<Vec<_>>()),
                session.head_oid.clone(),
                session.head_branch_name.clone(),
            )
        };
        check_cancel(context.cancel, context.deadline)?;
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        if git_operation_in_progress(context.root)? {
            let mut error = GitError::new(GitErrorCode::InvalidInput);
            error.message = "Conclua a operação Git em andamento antes de criar uma branch.".into();
            return Err(error);
        }
        let repository_state = live_branch_state(context)?;
        if repository_state.refs != expected_refs
            || repository_state.head_oid != session_head
            || repository_state.head_branch != session_head_branch
        {
            return Err(branch_stale());
        }
        let (status, status_digest) = status_snapshot(context)?;
        if branch_is_conflicted(&status) {
            let mut error = GitError::new(GitErrorCode::InvalidInput);
            error.message = "Não é possível criar branch durante um conflito Git.".into();
            return Err(error);
        }
        if git_operation_in_progress(context.root)? {
            let mut error = GitError::new(GitErrorCode::InvalidInput);
            error.message = "Conclua a operação Git em andamento antes de criar uma branch.".into();
            return Err(error);
        }
        let confirmation_id = uuid::Uuid::new_v4().simple().to_string();
        let state = BranchMutationPreviewState {
            kind: BranchMutationKind::Create,
            branch_name: name.to_owned(),
            base_oid: Some(base.oid),
            expected_refs: repository_state.refs.clone(),
            expected_head_oid: repository_state.head_oid.clone(),
            expected_head_branch_name: repository_state.head_branch.clone(),
            expected_status: status_digest,
        };
        self.store_branch_preview(
            workspace_id,
            window,
            trust_generation,
            token,
            &confirmation_id,
            state,
        )?;
        let response = GitResponse::BranchMutationPreview {
            session: token.to_owned(),
            confirmation_id,
            kind: BranchMutationKind::Create,
            branch_name: name.to_owned(),
            base_branch: Some(base.name),
            current_branch: repository_state.head_branch,
            worktree_change_count: status.len(),
        };
        ensure_git_response_size(&response)?;
        Ok(response)
    }

    #[allow(clippy::too_many_arguments)]
    fn preview_branch_switch(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
        target_branch_id: &str,
    ) -> Result<GitResponse, GitError> {
        let (target, expected_refs, session_head, session_head_branch) = {
            let sessions = self.branch_sessions()?;
            let session = branch_session(&sessions, workspace_id, window, trust_generation, token)?;
            let target = session
                .branches
                .get(target_branch_id)
                .cloned()
                .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
            (
                target,
                refs_fingerprint(&session.branches.values().cloned().collect::<Vec<_>>()),
                session.head_oid.clone(),
                session.head_branch_name.clone(),
            )
        };
        check_cancel(context.cancel, context.deadline)?;
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        if git_operation_in_progress(context.root)? {
            let mut error = GitError::new(GitErrorCode::InvalidInput);
            error.message = "Conclua a operação Git em andamento antes de trocar de branch.".into();
            return Err(error);
        }
        let repository_state = live_branch_state(context)?;
        if repository_state.refs != expected_refs
            || repository_state.head_oid != session_head
            || repository_state.head_branch != session_head_branch
        {
            return Err(branch_stale());
        }
        if repository_state.head_branch.as_deref() == Some(target.name.as_str()) {
            let mut error = GitError::new(GitErrorCode::InvalidInput);
            error.message = "Essa branch já está ativa.".into();
            return Err(error);
        }
        let (status, status_digest) = status_snapshot(context)?;
        if !status.is_empty() {
            let mut error = GitError::new(GitErrorCode::InvalidInput);
            error.message =
                "Para trocar de branch, primeiro deixe o worktree limpo e resolva conflitos."
                    .into();
            return Err(error);
        }
        if git_operation_in_progress(context.root)? {
            let mut error = GitError::new(GitErrorCode::InvalidInput);
            error.message = "Conclua a operação Git em andamento antes de trocar de branch.".into();
            return Err(error);
        }
        let confirmation_id = uuid::Uuid::new_v4().simple().to_string();
        let state = BranchMutationPreviewState {
            kind: BranchMutationKind::Switch,
            branch_name: target.name.clone(),
            base_oid: Some(target.oid.clone()),
            expected_refs: repository_state.refs.clone(),
            expected_head_oid: repository_state.head_oid.clone(),
            expected_head_branch_name: repository_state.head_branch.clone(),
            expected_status: status_digest,
        };
        self.store_branch_preview(
            workspace_id,
            window,
            trust_generation,
            token,
            &confirmation_id,
            state,
        )?;
        let response = GitResponse::BranchMutationPreview {
            session: token.to_owned(),
            confirmation_id,
            kind: BranchMutationKind::Switch,
            branch_name: target.name,
            base_branch: None,
            current_branch: repository_state.head_branch,
            worktree_change_count: 0,
        };
        ensure_git_response_size(&response)?;
        Ok(response)
    }

    fn store_branch_preview(
        &self,
        workspace_id: WorkspaceId,
        window: &str,
        trust_generation: u64,
        token: &str,
        confirmation_id: &str,
        state: BranchMutationPreviewState,
    ) -> Result<(), GitError> {
        let mut sessions = self.branch_sessions()?;
        let session =
            branch_session_mut(&mut sessions, workspace_id, window, trust_generation, token)?;
        if session.mutation_previews.len() >= 8 {
            session.mutation_previews.clear();
        }
        session
            .mutation_previews
            .insert(confirmation_id.to_owned(), state);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn confirm_branch_mutation(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
        confirmation_id: &str,
    ) -> Result<GitResponse, GitError> {
        let plan = {
            let mut sessions = self.branch_sessions()?;
            let session =
                branch_session_mut(&mut sessions, workspace_id, window, trust_generation, token)?;
            session
                .mutation_previews
                .remove(confirmation_id)
                .ok_or_else(branch_stale)?
        };
        check_cancel(context.cancel, context.deadline)?;
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        if git_operation_in_progress(context.root)? {
            return Err(branch_stale());
        }
        let state = live_branch_state(context)?;
        let (status, status_digest) = status_snapshot(context)?;
        if state.refs != plan.expected_refs
            || state.head_oid != plan.expected_head_oid
            || state.head_branch != plan.expected_head_branch_name
            || status_digest != plan.expected_status
            || git_operation_in_progress(context.root)?
        {
            return Err(branch_stale());
        }
        match plan.kind {
            BranchMutationKind::Create => {
                if branch_is_conflicted(&status) {
                    let mut error = GitError::new(GitErrorCode::InvalidInput);
                    error.message = "Resolva os conflitos antes de criar uma branch.".into();
                    return Err(error);
                }
                if plan
                    .expected_refs
                    .keys()
                    .any(|name| name.strip_prefix("refs/heads/") == Some(plan.branch_name.as_str()))
                {
                    return Err(branch_stale());
                }
            }
            BranchMutationKind::Switch => {
                if !status.is_empty() {
                    let mut error = GitError::new(GitErrorCode::InvalidInput);
                    error.message =
                        "Para trocar de branch, primeiro deixe o worktree limpo.".into();
                    return Err(error);
                }
            }
        }

        check_cancel(context.cancel, context.deadline)?;
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        let mutation = match plan.kind {
            BranchMutationKind::Create => {
                let base_oid = plan
                    .base_oid
                    .as_deref()
                    .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
                context.run(&["branch", "--", &plan.branch_name, base_oid])
            }
            BranchMutationKind::Switch => {
                context.run_with_hooks_disabled(&["switch", "--quiet", &plan.branch_name])
            }
        };
        if let Err(mut error) = mutation {
            error.may_have_changed = true;
            self.invalidate_branch_state(workspace_id)?;
            return Err(error);
        }

        let verified = (|| {
            authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
            let after = live_branch_state(context)?;
            let (after_status, after_status_digest) = status_snapshot(context)?;
            match plan.kind {
                BranchMutationKind::Create => {
                    let expected_oid = plan
                        .base_oid
                        .as_deref()
                        .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
                    let mut expected_refs = plan.expected_refs.clone();
                    expected_refs.insert(
                        format!("refs/heads/{}", plan.branch_name),
                        expected_oid.to_owned(),
                    );
                    if after.refs != expected_refs
                        || after.head_oid != plan.expected_head_oid
                        || after.head_branch != plan.expected_head_branch_name
                        || after_status_digest != plan.expected_status
                    {
                        return Err(branch_stale());
                    }
                }
                BranchMutationKind::Switch => {
                    let target = plan.base_oid.as_deref().ok_or_else(branch_stale)?;
                    if after.refs != plan.expected_refs
                        || after.head_oid.as_deref() != Some(target)
                        || after.head_branch.as_deref() != Some(plan.branch_name.as_str())
                        || !after_status.is_empty()
                        || after_status_digest != plan.expected_status
                    {
                        return Err(branch_stale());
                    }
                }
            }
            Ok(())
        })();
        self.invalidate_branch_state(workspace_id)?;
        if let Err(mut error) = verified {
            error.may_have_changed = true;
            return Err(error);
        }
        let response = GitResponse::BranchMutationResult {
            kind: plan.kind,
            branch_name: plan.branch_name,
            head_changed: plan.kind == BranchMutationKind::Switch,
        };
        ensure_git_response_size(&response)?;
        Ok(response)
    }

    fn local_conflicts(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
    ) -> Result<GitResponse, GitError> {
        let parsed = parse_unmerged_entries(&context.run(&["ls-files", "--unmerged", "-z"])?)?;
        if parsed.len() > CONFLICT_COUNT_LIMIT {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        let index = read_workspace_file(workspaces, window, workspace_id, Path::new(".git/index"))?;
        if index.len() > CONFLICT_INDEX_LIMIT {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        let head = live_branch_state(context)?.head_oid;
        let renamed_paths = if parsed
            .iter()
            .any(|(_, stages)| stages.iter().all(Option::is_some))
        {
            let conflict_paths = parsed
                .iter()
                .map(|(path, _)| path.as_bytes().to_vec())
                .collect::<HashSet<_>>();
            detect_renamed_conflict_paths(context, head.as_deref(), &conflict_paths)?
        } else {
            HashSet::new()
        };
        let mut entries = HashMap::new();
        let mut response = Vec::with_capacity(parsed.len());
        let mut inspected_bytes = 0usize;
        for (path, stages) in parsed {
            let id = uuid::Uuid::new_v4().simple().to_string();
            let (worktree, worktree_mode, reason) = match read_workspace_file_with_mode(
                workspaces,
                window,
                workspace_id,
                Path::new(&path),
            ) {
                Ok((bytes, mode)) if bytes.len() <= CONFLICT_TEXT_LIMIT && is_utf8_text(&bytes) => {
                    (bytes, mode, None)
                }
                Ok(_) => (
                    Vec::new(),
                    0,
                    Some("O arquivo não é texto UTF-8 ou excede o limite de 1 MiB.".to_owned()),
                ),
                Err(_) => (
                    Vec::new(),
                    0,
                    Some("O caminho não é um arquivo regular acessível no workspace.".to_owned()),
                ),
            };
            let complete_stages = stages.iter().all(Option::is_some);
            let regular = stages
                .iter()
                .flatten()
                .all(|entry| matches!(entry.mode, 0o100644 | 0o100755));
            let mut reason = reason.or_else(|| {
                if !complete_stages {
                    Some("Este tipo de conflito não contém base, ours e theirs.".to_owned())
                } else if !regular {
                    Some("Somente conflitos em arquivos regulares são suportados.".to_owned())
                } else {
                    None
                }
            });
            if reason.is_none() && renamed_paths.contains(path.as_bytes()) {
                reason = Some("Conflitos que envolvem renomeação não são suportados.".into());
            }
            if reason.is_none() {
                for entry in stages.iter().flatten() {
                    let content = match context.run(&["cat-file", "blob", &entry.oid]) {
                        Ok(content) => content,
                        Err(_) => {
                            reason =
                                Some("Uma das versões não é um objeto de texto acessível.".into());
                            break;
                        }
                    };
                    inspected_bytes = inspected_bytes.saturating_add(content.len());
                    if inspected_bytes > CONFLICT_ENUMERATION_BUDGET {
                        return Err(GitError::new(GitErrorCode::LimitExceeded));
                    }
                    if content.len() > CONFLICT_TEXT_LIMIT || !is_utf8_text(&content) {
                        reason =
                            Some("Uma das versões é binária ou excede o limite de 1 MiB.".into());
                        break;
                    }
                }
            }
            let supported = reason.is_none();
            let digest = sha256(&worktree);
            let byte_count = worktree.len();
            entries.insert(
                id.clone(),
                ConflictRecord {
                    path: path.clone(),
                    stages,
                    worktree_digest: digest,
                    worktree_mode,
                    supported,
                },
            );
            response.push(GitConflict {
                id,
                path,
                byte_count,
                supported,
                reason,
            });
        }
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        let mut sessions = self.branch_sessions()?;
        let session =
            branch_session_mut(&mut sessions, workspace_id, window, trust_generation, token)?;
        session.conflicts = entries;
        session.conflict_previews.clear();
        session.head_oid = head;
        let response = GitResponse::LocalConflicts {
            session: token.to_owned(),
            conflicts: response,
        };
        ensure_git_response_size(&response)?;
        Ok(response)
    }

    #[allow(clippy::too_many_arguments)]
    fn read_conflict_side(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
        conflict_id: &str,
        side: ConflictSide,
    ) -> Result<GitResponse, GitError> {
        let entry = {
            let sessions = self.branch_sessions()?;
            let session = branch_session(&sessions, workspace_id, window, trust_generation, token)?;
            let conflict = session
                .conflicts
                .get(conflict_id)
                .ok_or_else(branch_stale)?;
            if !conflict.supported {
                return Err(unsupported_conflict());
            }
            conflict.stages[side.index()]
                .clone()
                .ok_or_else(unsupported_conflict)?
        };
        if !matches!(entry.mode, 0o100644 | 0o100755) {
            return Err(unsupported_conflict());
        }
        let text = context.run(&["cat-file", "blob", &entry.oid])?;
        if text.len() > CONFLICT_TEXT_LIMIT || !is_utf8_text(&text) {
            return Err(unsupported_conflict());
        }
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        let response = GitResponse::ConflictSide {
            conflict_id: conflict_id.to_owned(),
            side,
            text: String::from_utf8(text).map_err(|_| unsupported_conflict())?,
        };
        ensure_git_response_size(&response)?;
        Ok(response)
    }

    #[allow(clippy::too_many_arguments)]
    fn preview_conflict_resolution(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
        conflict_id: &str,
        resolved_text: String,
    ) -> Result<GitResponse, GitError> {
        let resolved = resolved_text.into_bytes();
        if resolved.len() > CONFLICT_TEXT_LIMIT || !is_utf8_text(&resolved) {
            return Err(unsupported_conflict());
        }
        let conflict = {
            let sessions = self.branch_sessions()?;
            let session = branch_session(&sessions, workspace_id, window, trust_generation, token)?;
            session
                .conflicts
                .get(conflict_id)
                .cloned()
                .ok_or_else(branch_stale)?
        };
        if !conflict.supported {
            return Err(unsupported_conflict());
        }
        if conflict.stages.iter().any(Option::is_none) {
            return Err(unsupported_conflict());
        }
        let current_entries =
            parse_unmerged_entries(&context.run(&["ls-files", "--unmerged", "-z"])?)?;
        let current = current_entries
            .iter()
            .find(|(path, _)| path == &conflict.path)
            .ok_or_else(branch_stale)?;
        if current.1 != conflict.stages {
            return Err(branch_stale());
        }
        let now = read_workspace_file(workspaces, window, workspace_id, Path::new(&conflict.path))?;
        if sha256(&now) != conflict.worktree_digest {
            return Err(branch_stale());
        }
        let index = read_workspace_file(workspaces, window, workspace_id, Path::new(".git/index"))?;
        if index.len() > CONFLICT_INDEX_LIMIT {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        let head = live_branch_state(context)?.head_oid;
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        let confirmation_id = uuid::Uuid::new_v4().simple().to_string();
        let state = ConflictPreviewState {
            conflict_id: conflict_id.to_owned(),
            resolved: resolved.clone(),
            expected_head: head,
            expected_index_digest: sha256(&index),
            expected_worktree_digest: conflict.worktree_digest,
        };
        let mut sessions = self.branch_sessions()?;
        let session =
            branch_session_mut(&mut sessions, workspace_id, window, trust_generation, token)?;
        if session.conflict_previews.len() >= 4 {
            session.conflict_previews.clear();
        }
        session
            .conflict_previews
            .insert(confirmation_id.clone(), state);
        let response = GitResponse::ConflictResolutionPreview {
            session: token.to_owned(),
            confirmation_id,
            path: conflict.path,
            byte_count: resolved.len(),
        };
        ensure_git_response_size(&response)?;
        Ok(response)
    }

    #[allow(clippy::too_many_arguments)]
    fn confirm_conflict_resolution(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        token: &str,
        confirmation_id: &str,
    ) -> Result<GitResponse, GitError> {
        let plan = {
            let mut sessions = self.branch_sessions()?;
            let session =
                branch_session_mut(&mut sessions, workspace_id, window, trust_generation, token)?;
            session
                .conflict_previews
                .remove(confirmation_id)
                .ok_or_else(branch_stale)?
        };
        let recovery_dir = self
            .recovery_dir
            .as_ref()
            .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        let conflict = {
            let sessions = self.branch_sessions()?;
            let session = branch_session(&sessions, workspace_id, window, trust_generation, token)?;
            session
                .conflicts
                .get(&plan.conflict_id)
                .cloned()
                .ok_or_else(branch_stale)?
        };
        let (current_index, index_mode) = read_workspace_file_with_mode(
            workspaces,
            window,
            workspace_id,
            Path::new(".git/index"),
        )?;
        let current_file =
            read_workspace_file(workspaces, window, workspace_id, Path::new(&conflict.path))?;
        let live = live_branch_state(context)?;
        if sha256(&current_index) != plan.expected_index_digest
            || sha256(&current_file) != plan.expected_worktree_digest
            || live.head_oid != plan.expected_head
        {
            return Err(branch_stale());
        }
        let entries = parse_unmerged_entries(&context.run(&["ls-files", "--unmerged", "-z"])?)?;
        if !entries
            .iter()
            .any(|(path, stages)| path == &conflict.path && stages == &conflict.stages)
        {
            return Err(branch_stale());
        }
        ensure_conflict_journal_capacity(
            recovery_dir,
            current_index
                .len()
                .saturating_mul(3)
                .saturating_add(current_file.len())
                .saturating_add(plan.resolved.len()),
        )?;
        let (_, worktree_mode) = read_workspace_file_with_mode(
            workspaces,
            window,
            workspace_id,
            Path::new(&conflict.path),
        )?;
        if worktree_mode != conflict.worktree_mode {
            return Err(branch_stale());
        }
        let mode = conflict.stages[1]
            .as_ref()
            .ok_or_else(unsupported_conflict)?
            .mode;
        let resolved_oid = String::from_utf8(
            context.run_with_input(&["hash-object", "-w", "--stdin"], &plan.resolved)?,
        )
        .map_err(|_| GitError::new(GitErrorCode::Internal))?
        .trim()
        .to_owned();
        if !valid_oid(&resolved_oid) {
            return Err(GitError::new(GitErrorCode::Internal));
        }
        let (root_device, root_inode) = {
            let metadata = context
                .root
                .metadata()
                .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
            (metadata.dev(), metadata.ino())
        };
        let transaction_id = uuid::Uuid::new_v4().simple().to_string();
        let transaction_dir = recovery_dir.join(&transaction_id);
        create_private_dir(&transaction_dir)?;
        sync_directory(recovery_dir)?;
        let mut journal_ready = false;
        let result = (|| {
            let index_path = transaction_dir.join("prepared-index");
            write_private_file(&index_path, &current_index)?;
            let mut index_info =
                format!("{mode:o} {resolved_oid} 0\t{}\0", conflict.path).into_bytes();
            context.run_with_index_and_input(
                &["update-index", "-z", "--index-info"],
                &index_path,
                &index_info,
            )?;
            index_info.fill(0);
            self.conflict_failpoint(ConflictFailpoint::PreparedIndexWritten)?;
            let new_index =
                fs::read(&index_path).map_err(|_| GitError::new(GitErrorCode::Internal))?;
            if new_index.is_empty() || new_index.len() > CONFLICT_INDEX_LIMIT {
                return Err(GitError::new(GitErrorCode::LimitExceeded));
            }
            let manifest = ConflictJournal {
                id: transaction_id.clone(),
                root_device,
                root_inode,
                path: conflict.path.clone(),
                mode,
                index_mode,
                before_worktree: sha256(&current_file),
                after_worktree: sha256(&plan.resolved),
                before_index: sha256(&current_index),
                after_index: sha256(&new_index),
                committed: false,
            };
            persist_conflict_journal(
                &transaction_dir,
                &manifest,
                &current_file,
                &plan.resolved,
                &current_index,
                &new_index,
            )?;
            journal_ready = true;
            self.conflict_failpoint(ConflictFailpoint::JournalPersisted)?;
            let lock = create_index_lock(context.root, &new_index, index_mode)?;
            self.conflict_failpoint(ConflictFailpoint::IndexLockCreated)?;
            if let Err(error) =
                authorize_branch_access(workspaces, window, workspace_id, trust_generation)
            {
                drop(lock);
                remove_matching_index_lock(context.root, &current_index, &new_index)?;
                return Err(error);
            }
            let locked_index =
                read_workspace_file(workspaces, window, workspace_id, Path::new(".git/index"))?;
            let locked_file =
                read_workspace_file(workspaces, window, workspace_id, Path::new(&conflict.path))?;
            let locked_head = live_branch_state(context)?.head_oid;
            if sha256(&locked_index) != plan.expected_index_digest
                || sha256(&locked_file) != plan.expected_worktree_digest
                || locked_head != plan.expected_head
            {
                drop(lock);
                remove_matching_index_lock(context.root, &current_index, &new_index)?;
                return Err(branch_stale());
            }
            conflict_io_checkpoint().map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
            workspaces
                .replace_file_atomically(
                    window,
                    workspace_id,
                    Path::new(&conflict.path),
                    &plan.resolved,
                    mode,
                )
                .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
            self.conflict_failpoint(ConflictFailpoint::WorktreeReplaced)?;
            commit_index_lock(context.root, lock)?;
            self.conflict_failpoint(ConflictFailpoint::IndexCommitted)?;
            let final_index =
                read_workspace_file(workspaces, window, workspace_id, Path::new(".git/index"))?;
            let final_file =
                read_workspace_file(workspaces, window, workspace_id, Path::new(&conflict.path))?;
            if sha256(&final_index) != manifest.after_index
                || sha256(&final_file) != manifest.after_worktree
            {
                return Err(branch_stale());
            }
            let mut committed = manifest;
            committed.committed = true;
            write_journal_manifest(&transaction_dir, &committed)?;
            self.conflict_failpoint(ConflictFailpoint::JournalCommitted)?;
            remove_conflict_journal_with_checkpoint(&transaction_dir, |point| {
                self.conflict_failpoint(point)
            })?;
            Ok(())
        })();
        if let Err(mut error) = result {
            journal_ready |= transaction_dir.join("manifest.json").is_file();
            error.may_have_changed = journal_ready;
            let cleanup_tombstone =
                recovery_dir.join(format!("{transaction_id}{CONFLICT_CLEANUP_SUFFIX}"));
            if transaction_dir.join("manifest.json").is_file() {
                error.message = format!(
                    "{} A recuperação foi preservada no journal privado {}.",
                    error.message, transaction_id
                );
            } else if cleanup_tombstone.is_dir() {
                error.message = format!(
                    "{} A limpeza do journal privado ficou pendente e será retomada automaticamente.",
                    error.message
                );
            } else if journal_ready {
                error.message = format!(
                    "{} A resolução pode ter sido aplicada; atualize o estado do Git.",
                    error.message
                );
            } else {
                let _ = fs::remove_dir_all(&transaction_dir);
            }
            return Err(error);
        }
        self.invalidate_branch_state(workspace_id)?;
        Ok(GitResponse::ConflictResolutionResult {
            path: conflict.path,
        })
    }

    fn list_conflict_recoveries(&self, context: &Context<'_>) -> Result<GitResponse, GitError> {
        let recovery_dir = self
            .recovery_dir
            .as_ref()
            .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
        let metadata = context
            .root
            .metadata()
            .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
        let mut recoveries = Vec::new();
        for manifest in read_conflict_journals(recovery_dir)? {
            if manifest.root_device == metadata.dev() && manifest.root_inode == metadata.ino() {
                recoveries.push(GitConflictRecovery {
                    id: manifest.id,
                    path: manifest.path,
                    committed: manifest.committed,
                });
                if recoveries.len() > CONFLICT_RECOVERY_LIMIT {
                    return Err(GitError::new(GitErrorCode::LimitExceeded));
                }
            }
        }
        Ok(GitResponse::ConflictRecoveries { recoveries })
    }

    fn has_pending_conflict_journal(&self, root: &File) -> Result<bool, GitError> {
        let Some(recovery_dir) = &self.recovery_dir else {
            return Ok(false);
        };
        let metadata = root
            .metadata()
            .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
        Ok(read_conflict_journals(recovery_dir)?
            .iter()
            .any(|manifest| {
                manifest.root_device == metadata.dev() && manifest.root_inode == metadata.ino()
            }))
    }

    fn recover_conflict(
        &self,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace_id: WorkspaceId,
        context: &Context<'_>,
        trust_generation: u64,
        recovery_id: &str,
    ) -> Result<GitResponse, GitError> {
        authorize_branch_access(workspaces, window, workspace_id, trust_generation)?;
        if !is_simple_token(recovery_id) {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        let recovery_dir = self
            .recovery_dir
            .as_ref()
            .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
        let directory = recovery_dir.join(recovery_id);
        let manifest = read_conflict_journal(&directory)?;
        let metadata = context
            .root
            .metadata()
            .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
        if manifest.id != recovery_id
            || manifest.root_device != metadata.dev()
            || manifest.root_inode != metadata.ino()
        {
            return Err(GitError::new(GitErrorCode::Unauthorized));
        }
        let old_file = read_journal_file(&directory, "old-file")?;
        let new_file = read_journal_file(&directory, "new-file")?;
        let old_index = read_journal_file(&directory, "old-index")?;
        let new_index = read_journal_file(&directory, "new-index")?;
        let current_file =
            read_workspace_file(workspaces, window, workspace_id, Path::new(&manifest.path))?;
        let current_index =
            read_workspace_file(workspaces, window, workspace_id, Path::new(".git/index"))?;
        if sha256(&old_file) != manifest.before_worktree
            || sha256(&new_file) != manifest.after_worktree
            || sha256(&old_index) != manifest.before_index
            || sha256(&new_index) != manifest.after_index
        {
            return Err(GitError::new(GitErrorCode::Internal));
        }
        let current_file_digest = sha256(&current_file);
        let current_index_digest = sha256(&current_index);
        if manifest.committed {
            if current_file_digest != manifest.after_worktree
                || current_index_digest != manifest.after_index
            {
                return Err(branch_stale());
            }
            remove_conflict_journal(&directory)?;
            return Ok(GitResponse::Completed);
        }
        if ![manifest.before_worktree, manifest.after_worktree].contains(&current_file_digest)
            || ![manifest.before_index, manifest.after_index].contains(&current_index_digest)
        {
            return Err(branch_stale());
        }
        remove_matching_index_lock(context.root, &old_index, &new_index)?;
        let index_lock = create_index_lock(context.root, &old_index, manifest.index_mode)?;
        if let Err(error) =
            authorize_branch_access(workspaces, window, workspace_id, trust_generation)
        {
            drop(index_lock);
            remove_matching_index_lock(context.root, &old_index, &new_index)?;
            return Err(error);
        }
        let locked_index =
            read_workspace_file(workspaces, window, workspace_id, Path::new(".git/index"))?;
        if sha256(&locked_index) != current_index_digest {
            drop(index_lock);
            remove_matching_index_lock(context.root, &old_index, &new_index)?;
            return Err(branch_stale());
        }
        let mut mutation_started = false;
        let rollback = (|| {
            if current_file_digest != manifest.before_worktree {
                mutation_started = true;
                workspaces
                    .replace_file_atomically(
                        window,
                        workspace_id,
                        Path::new(&manifest.path),
                        &old_file,
                        manifest.mode,
                    )
                    .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
            }
            mutation_started = true;
            commit_index_lock(context.root, index_lock)?;
            let restored_file =
                read_workspace_file(workspaces, window, workspace_id, Path::new(&manifest.path))?;
            let restored_index =
                read_workspace_file(workspaces, window, workspace_id, Path::new(".git/index"))?;
            if sha256(&restored_file) != manifest.before_worktree
                || sha256(&restored_index) != manifest.before_index
            {
                return Err(branch_stale());
            }
            remove_conflict_journal(&directory)?;
            Ok(())
        })();
        if let Err(mut error) = rollback {
            error.may_have_changed = mutation_started;
            return Err(error);
        }
        Ok(GitResponse::Completed)
    }

    fn invalidate_branch_state(&self, workspace_id: WorkspaceId) -> Result<(), GitError> {
        self.forget_history(workspace_id)?;
        self.branch_sessions()?.sessions.remove(&workspace_id);
        Ok(())
    }

    fn execute_locked(
        &self,
        context: &Context<'_>,
        request: GitRequest,
    ) -> Result<GitResponse, GitError> {
        match request {
            GitRequest::StagedSnapshot {} => {
                let names = context.run(&[
                    "diff",
                    "--cached",
                    "--no-renames",
                    "--name-only",
                    "-z",
                    "--",
                ])?;
                let mut files = Vec::new();
                let mut total = 0;
                for name in names.split(|b| *b == 0).filter(|name| !name.is_empty()) {
                    if files.len() >= 1000 {
                        return Err(GitError::new(GitErrorCode::LimitExceeded));
                    }
                    let path = utf8(name.to_vec())?;
                    let parsed = Path::new(&path);
                    if parsed.as_os_str().is_empty()
                        || path.contains('\0')
                        || parsed
                            .components()
                            .any(|c| !matches!(c, Component::Normal(_)) || c.as_os_str() == ".git")
                    {
                        return Err(GitError::new(GitErrorCode::InvalidInput));
                    }
                    let patch = utf8(context.run(&[
                        "diff",
                        "--cached",
                        "--no-renames",
                        "--no-ext-diff",
                        "--no-textconv",
                        "--no-color",
                        "--",
                        &path,
                    ])?)?;
                    total += patch.len();
                    if total > OPERATION_QUEUE_LIMIT {
                        return Err(GitError::new(GitErrorCode::LimitExceeded));
                    }
                    files.push(GitContextFile { path, patch });
                }
                Ok(GitResponse::StagedSnapshot { files })
            }
            GitRequest::Status {} => {
                let bytes = context.run(&[
                    "status",
                    "--porcelain=v1",
                    "-z",
                    "--untracked-files=all",
                    "--ignore-submodules=all",
                ])?;
                Ok(GitResponse::Status {
                    entries: parse_status(&bytes)?,
                    revision: None,
                    revision_error: None,
                })
            }
            GitRequest::Diff { staged } => {
                let mut args = vec![
                    "diff",
                    "--no-ext-diff",
                    "--no-textconv",
                    "--no-color",
                    "--ignore-submodules=all",
                ];
                if staged {
                    args.push("--cached");
                }
                args.push("--");
                Ok(GitResponse::Diff {
                    text: utf8(context.run(&args)?)?,
                })
            }
            GitRequest::FileComparison { path, scope } => compare_file(context, path, scope),
            GitRequest::PrepareSelectionInternal { .. }
            | GitRequest::PreviewSelectionInternal { .. } => {
                Err(GitError::new(GitErrorCode::Internal))
            }
            GitRequest::History { .. } | GitRequest::HistoryDismiss { .. } => {
                Err(GitError::new(GitErrorCode::Internal))
            }
            GitRequest::LocalBranches {}
            | GitRequest::CompareBranches { .. }
            | GitRequest::CompareBranchesNext { .. }
            | GitRequest::CompareBranchFile { .. }
            | GitRequest::PreviewBranchCreate { .. }
            | GitRequest::PreviewBranchSwitch { .. }
            | GitRequest::ConfirmBranchMutation { .. } => {
                Err(GitError::new(GitErrorCode::Internal))
            }
            GitRequest::LocalConflicts { .. }
            | GitRequest::ReadConflictSide { .. }
            | GitRequest::PreviewConflictResolution { .. }
            | GitRequest::ConfirmConflictResolution { .. }
            | GitRequest::ListConflictRecoveries {}
            | GitRequest::RecoverConflict { .. } => Err(GitError::new(GitErrorCode::Internal)),
            GitRequest::StageObserved { .. } | GitRequest::UnstageObserved { .. } => {
                Err(GitError::new(GitErrorCode::Internal))
            }
            GitRequest::Stage { paths } => self.stage_paths(context, &paths, false),
            GitRequest::Unstage { paths } => self.stage_paths(context, &paths, true),
            GitRequest::Commit { message, push } => {
                if message.trim().is_empty()
                    || message.len() > CONTROL_MESSAGE_LIMIT
                    || message.contains('\0')
                {
                    return Err(GitError::new(GitErrorCode::InvalidInput));
                }
                context.run_commit(&message)?;
                let oid = utf8(context.run(&["rev-parse", "--verify", "HEAD"])?)?
                    .trim()
                    .to_owned();
                let push_error = if push {
                    self.sync(context, false).err().map(|mut error| {
                        error.may_have_changed = true;
                        error
                    })
                } else {
                    None
                };
                Ok(GitResponse::Commit { oid, push_error })
            }
            GitRequest::Pull {} => {
                self.sync(context, true)?;
                Ok(GitResponse::Completed)
            }
            GitRequest::Push {} => {
                self.sync(context, false)?;
                Ok(GitResponse::Completed)
            }
            GitRequest::Head {} => head(context),
            GitRequest::FetchUpstream {} => Err(GitError::new(GitErrorCode::Internal)),
            GitRequest::PullUpstream {} => {
                sync_upstream(context, true)?;
                Ok(GitResponse::Completed)
            }
            GitRequest::PushUpstream {} => {
                sync_upstream(context, false)?;
                Ok(GitResponse::Completed)
            }
        }
    }

    fn stage_paths(
        &self,
        context: &Context<'_>,
        paths: &[String],
        unstage: bool,
    ) -> Result<GitResponse, GitError> {
        if paths.is_empty()
            || paths.len() > 1000
            || paths.iter().map(String::len).sum::<usize>() > CONTROL_MESSAGE_LIMIT
        {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        for path in paths {
            validate_path(context.root, path)?;
        }
        let mut args = if unstage {
            vec!["reset", "--quiet", "--"]
        } else {
            vec!["add", "--"]
        };
        args.extend(paths.iter().map(String::as_str));
        context.run(&args)?;
        Ok(GitResponse::Completed)
    }

    fn sync(&self, context: &Context<'_>, pull: bool) -> Result<(), GitError> {
        let remote = context
            .remote
            .as_ref()
            .and_then(|path| path.to_str())
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        // Refuse URL rewriting, even to another local path. No configured network remote is used.
        let config = context.run(&["config", "--local", "--includes", "--null", "--list"])?;
        for item in config.split(|byte| *byte == 0) {
            let key = item.split(|byte| *byte == b'\n').next().unwrap_or_default();
            let key = String::from_utf8_lossy(key).to_ascii_lowercase();
            if key.starts_with("url.")
                && (key.ends_with(".insteadof") || key.ends_with(".pushinsteadof"))
            {
                return Err(GitError::new(GitErrorCode::InvalidInput));
            }
        }
        let branch = utf8(context.run(&["symbolic-ref", "--quiet", "HEAD"])?)?
            .trim()
            .to_owned();
        if !branch.starts_with("refs/heads/") || branch.contains(['\n', '\0']) {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        if pull {
            context.run(&[
                "pull",
                "--no-rebase",
                "--no-edit",
                "--no-recurse-submodules",
                remote,
                &branch,
            ])?;
        } else {
            context.run(&[
                "push",
                "--no-recurse-submodules",
                remote,
                &format!("HEAD:{branch}"),
            ])?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Network {
    strict_ssh: bool,
}

fn is_upstream_sync(request: &GitRequest) -> bool {
    matches!(
        request,
        GitRequest::FetchUpstream {} | GitRequest::PullUpstream {} | GitRequest::PushUpstream {}
    )
}

fn remote_error(message: String) -> GitError {
    let mut error = GitError::new(GitErrorCode::InvalidInput);
    error.message = message;
    error
}

/// Reads `format` for exactly `reference`; for-each-ref also matches longer refs below it.
fn upstream_of(context: &Context<'_>, reference: &str, format: &str) -> Result<String, GitError> {
    let output = utf8(context.run(&[
        "for-each-ref",
        "--count=1",
        &format!("--format=%(refname)%00{format}"),
        reference,
    ])?)?;
    Ok(output
        .trim_end_matches('\n')
        .strip_prefix(reference)
        .and_then(|rest| rest.strip_prefix('\0'))
        .unwrap_or_default()
        .to_owned())
}

fn head(context: &Context<'_>) -> Result<GitResponse, GitError> {
    let reference = utf8(context.run_allow_exit_code(&["symbolic-ref", "--quiet", "HEAD"], 1)?)?;
    let reference = reference.trim();
    let Some(branch) = reference.strip_prefix("refs/heads/") else {
        return Ok(GitResponse::Head {
            branch: None,
            upstream: None,
        });
    };
    let upstream = upstream_of(context, reference, "%(upstream:short)")?;
    Ok(GitResponse::Head {
        branch: Some(branch.to_owned()),
        upstream: (!upstream.is_empty()).then_some(upstream),
    })
}

/// Repository config may not choose commands, credentials or URLs for network sync (ADR 022).
fn refused_remote_key(key: &str) -> bool {
    key == "core.sshcommand"
        || key == "core.askpass"
        || key.starts_with("credential.")
        || key.starts_with("http.")
        || (key.starts_with("url.")
            && (key.ends_with(".insteadof") || key.ends_with(".pushinsteadof")))
        || (key.starts_with("remote.")
            && (key.ends_with(".uploadpack") || key.ends_with(".receivepack")))
}

/// Historical parser retained for regression research; Fetch no longer uses it
/// to reject trusted repository configuration (ADR 045).
#[cfg(test)]
fn validate_fetch_local_config(config: &[u8]) -> Result<(), GitError> {
    if config.last().is_some() && config.last() != Some(&0) {
        return Err(remote_error(
            "A configuração local para fetch está incompleta.".into(),
        ));
    }
    if config.is_empty() {
        return Ok(());
    }
    for item in config[..config.len() - 1].split(|byte| *byte == 0) {
        let key = item.split(|byte| *byte == b'\n').next().unwrap_or_default();
        if key.is_empty() || key.iter().any(u8::is_ascii_control) {
            return Err(remote_error(
                "A configuração local para fetch contém uma chave inválida.".into(),
            ));
        }
        let key = key.to_ascii_lowercase();
        let key_text = std::str::from_utf8(&key).map_err(|_| {
            remote_error("A configuração local para fetch contém uma chave inválida.".into())
        })?;
        let fetch_remote_key = key.starts_with(b"remote.")
            && [
                b".proxy".as_slice(),
                b".proxyauthmethod",
                b".vcs",
                b".serveroption",
                b".promisor",
                b".partialclonefilter",
            ]
            .iter()
            .any(|suffix| key.ends_with(suffix));
        let fetch_execution_key = [
            b"core.alternaterefscommand".as_slice(),
            b"core.gitproxy",
            b"fetch.bundleuri",
            b"transfer.bundleuri",
        ]
        .contains(&key.as_slice())
            || key.starts_with(b"promisor.");
        if key == b"include.path"
            || key.starts_with(b"includeif.")
            || refused_remote_key(key_text)
            || fetch_remote_key
            || fetch_execution_key
        {
            return Err(remote_error(
                "A configuração deste repositório contém uma chave não aceita para fetch.".into(),
            ));
        }
    }
    Ok(())
}

/// Restrict the single requested destination reported by Git before fetch.
/// This does not pin the URL or account routing configuration (ADRs 029/043).
fn validate_fetch_requested_url(output: &[u8]) -> Result<(), GitError> {
    let invalid = || remote_error("O destino do fetch não é suportado.".into());
    let value = output.strip_suffix(b"\n").unwrap_or(output);
    if value.is_empty() || value.iter().any(u8::is_ascii_control) {
        return Err(invalid());
    }
    let value = std::str::from_utf8(value).map_err(|_| invalid())?;
    let scheme = value.split_once(':').map(|(scheme, _)| scheme);
    if !scheme.is_some_and(|scheme| {
        scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("ssh")
    }) {
        return Ok(());
    }
    let (raw_scheme, rest) = value.split_once("://").ok_or_else(invalid)?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let url = tauri::Url::parse(value).map_err(|_| invalid())?;
    if !raw_scheme.eq_ignore_ascii_case(url.scheme())
        || authority.is_empty()
        || url.host_str().is_none()
        || value
            .bytes()
            .any(|byte| byte.is_ascii_whitespace() || byte == b'\\')
    {
        return Err(invalid());
    }
    if url.scheme() == "https" {
        // Checking the raw authority also rejects empty userinfo (`https://@host`),
        // which is not represented by Url::username() or Url::password().
        if authority.contains('@') || url.query().is_some() || url.fragment().is_some() {
            return Err(invalid());
        }
    } else if url.password().is_some()
        || authority
            .rsplit_once('@')
            .is_some_and(|(userinfo, _)| userinfo.contains(':'))
        || url.username().contains('%')
        || (authority.contains('@') && url.username().is_empty())
    {
        // A percent-encoded SSH user is ambiguous to review and may hide a
        // password separator. Plain `ssh://git@host` remains supported.
        return Err(invalid());
    }
    Ok(())
}

fn fetch_upstream(
    context: &Context<'_>,
    authorize: impl Fn() -> Result<(), GitError>,
) -> Result<bool, GitError> {
    // A trusted workspace authorizes Git configuration, including includes (ADR 045).
    // This comparison detects some local changes; it is not a pinned snapshot.
    let config = context.run(&["config", "--local", "--no-includes", "--null", "--list"])?;
    let resolve = || -> Result<(String, String, String), GitError> {
        let reference =
            utf8(context.run_allow_exit_code(&["symbolic-ref", "--quiet", "HEAD"], 1)?)?;
        let reference = reference.trim().to_owned();
        if !reference.starts_with("refs/heads/") {
            return Err(remote_error(
                "HEAD destacado. Troque para uma branch antes de buscar.".into(),
            ));
        }
        let upstream = upstream_of(
            context,
            &reference,
            "%(upstream:remotename)%00%(upstream:remoteref)",
        )?;
        let (remote, remote_ref) = upstream.split_once('\0').unwrap_or_default();
        if remote.is_empty() || remote_ref.is_empty() {
            return Err(remote_error("A branch atual não tem upstream.".into()));
        }
        if !remote
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
            || !remote
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
            || remote.contains("..")
            || remote.ends_with('.')
            || remote.ends_with(".lock")
            || !remote_ref.starts_with("refs/heads/")
            || remote_ref.chars().any(char::is_control)
        {
            return Err(remote_error(
                "O remoto upstream não é um nome de remoto suportado.".into(),
            ));
        }
        context.run(&[
            "check-ref-format",
            &format!("refs/remotes/{remote}/arp-validation"),
        ])?;
        validate_fetch_requested_url(&context.run(&["remote", "get-url", remote])?)?;
        Ok((reference, remote.to_owned(), remote_ref.to_owned()))
    };
    let observed = resolve()?;
    authorize()?;
    if context.run(&["config", "--local", "--no-includes", "--null", "--list"])? != config {
        return Err(GitError::new(GitErrorCode::Stale));
    }
    let refreshed = resolve().map_err(|error| {
        if error.code == GitErrorCode::InvalidInput {
            GitError::new(GitErrorCode::Stale)
        } else {
            error
        }
    })?;
    if refreshed != observed
        || context.run(&["config", "--local", "--no-includes", "--null", "--list"])? != config
    {
        return Err(GitError::new(GitErrorCode::Stale));
    }
    authorize()?;
    let mapping = format!("+refs/heads/*:refs/remotes/{}/*", observed.1);
    context
        .run_network(
            &[
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.alternateRefsCommand=/bin/false",
                "fetch",
                "--porcelain",
                "--atomic",
                "--no-tags",
                "--no-prune",
                "--no-prune-tags",
                "--no-recurse-submodules",
                "--no-write-fetch-head",
                "--no-auto-maintenance",
                "--no-write-commit-graph",
                "--refmap=",
                "--",
                &observed.1,
                &mapping,
            ],
            Network { strict_ssh: false },
            None,
        )
        .and_then(|bytes| {
            let output = utf8(bytes)?;
            let mut forced = false;
            for line in output.lines() {
                let mut fields = line.split_ascii_whitespace();
                let flag = line.as_bytes().first().copied().unwrap_or_default();
                if !matches!(flag, b' ' | b'+' | b'*' | b'=' | b'!' | b'-' | b't') {
                    return Err(GitError::new(GitErrorCode::ToolFailed));
                }
                if flag != b' ' {
                    fields.next();
                }
                if fields.count() != 3 {
                    return Err(GitError::new(GitErrorCode::ToolFailed));
                }
                forced |= flag == b'+';
            }
            Ok(forced)
        })
        .map_err(|error| {
            let mut error = explain_remote_failure(error);
            error.may_have_changed = true;
            error
        })
}

fn sync_upstream(context: &Context<'_>, pull: bool) -> Result<(), GitError> {
    let config = context.run(&["config", "--local", "--includes", "--null", "--list"])?;
    for item in config.split(|byte| *byte == 0) {
        let key = item.split(|byte| *byte == b'\n').next().unwrap_or_default();
        let key = String::from_utf8_lossy(key).to_ascii_lowercase();
        if refused_remote_key(&key) {
            return Err(remote_error(format!(
                "A configuração deste repositório define {key}, que o ArP não aceita ao sincronizar. Remova a chave ou use o terminal."
            )));
        }
    }
    let reference = utf8(context.run_allow_exit_code(&["symbolic-ref", "--quiet", "HEAD"], 1)?)?;
    let reference = reference.trim();
    if !reference.starts_with("refs/heads/") {
        return Err(remote_error(
            "HEAD destacado. Troque para uma branch antes de sincronizar.".into(),
        ));
    }
    let upstream = upstream_of(
        context,
        reference,
        "%(upstream:remotename)%00%(upstream:remoteref)",
    )?;
    let (remote, remote_ref) = upstream.split_once('\0').unwrap_or_default();
    if remote.is_empty() || remote_ref.is_empty() {
        return Err(remote_error(
            "A branch atual não tem upstream. Configure pelo terminal, por exemplo com git push -u origin <branch>.".into(),
        ));
    }
    if remote.starts_with('-')
        || remote.chars().any(char::is_control)
        || !remote_ref.starts_with("refs/heads/")
        || remote_ref.chars().any(char::is_control)
    {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    // A custom SSH command in the account config wins; otherwise never trust new host keys.
    let custom_ssh = context.run_network(
        &[
            "config",
            "--global",
            "--includes",
            "--get",
            "core.sshCommand",
        ],
        Network { strict_ssh: false },
        Some(1),
    )?;
    let network = Network {
        strict_ssh: custom_ssh.iter().all(u8::is_ascii_whitespace),
    };
    let result = if pull {
        context.run_network(
            &[
                "pull",
                "--no-rebase",
                "--no-edit",
                "--no-recurse-submodules",
                remote,
                remote_ref,
            ],
            network,
            None,
        )
    } else {
        context.run_network(
            &[
                "push",
                "--no-recurse-submodules",
                remote,
                &format!("HEAD:{remote_ref}"),
            ],
            network,
            None,
        )
    };
    result.map(|_| ()).map_err(explain_remote_failure)
}

fn explain_remote_failure(mut error: GitError) -> GitError {
    if error.code != GitErrorCode::ToolFailed {
        return error;
    }
    let lower = error.message.to_ascii_lowercase();
    let hint = if lower.contains("host key verification failed") {
        "Host SSH ainda não confirmado. Conecte uma vez pelo terminal para conferir a chave do servidor."
    } else if lower.contains("permission denied")
        || lower.contains("authentication failed")
        || lower.contains("could not read username")
        || lower.contains("could not read password")
    {
        "O remoto recusou a autenticação. Verifique o agente SSH ou o helper de credenciais do sistema."
    } else if lower.contains("[rejected]") || lower.contains("non-fast-forward") {
        "Push rejeitado: o remoto tem commits que você ainda não tem. Faça Pull antes; nada foi forçado."
    } else if lower.contains("conflict") {
        "O Pull terminou com conflitos. Resolva-os no painel Git."
    } else if lower.contains("transport") && lower.contains("not allowed") {
        "O remoto usa um transporte não permitido. O ArP aceita só SSH, HTTPS e arquivo local."
    } else {
        "A sincronização com o remoto falhou."
    };
    error.message = format!("{hint}\n{}", error.message);
    error
}

struct Context<'a> {
    root: &'a File,
    cancel: &'a AtomicBool,
    deadline: Instant,
    remote: Option<PathBuf>,
}

struct HistoryPage {
    head_oid: Option<String>,
    commits: Vec<GitHistoryCommit>,
    next_offset: Option<usize>,
    order: [u8; 32],
    limit_reached: bool,
}

pub(crate) fn authorize_history(
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    trust_generation: u64,
) -> Result<(), GitError> {
    let workspace = workspaces
        .get(window, workspace_id)
        .map_err(|_| GitError::new(GitErrorCode::Unauthorized))?;
    if workspace.trust() != WorkspaceTrust::Trusted {
        return Err(GitError::new(GitErrorCode::Untrusted));
    }
    if workspace.trust_generation() != trust_generation {
        return Err(GitError::new(GitErrorCode::HistoryStale));
    }
    Ok(())
}

pub(crate) fn authorize_comparison(
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    trust_generation: u64,
) -> Result<(), GitError> {
    let workspace = workspaces
        .get(window, workspace_id)
        .map_err(|_| GitError::new(GitErrorCode::Unauthorized))?;
    if workspace.trust() != WorkspaceTrust::Trusted {
        return Err(GitError::new(GitErrorCode::Untrusted));
    }
    if workspace.trust_generation() != trust_generation {
        return Err(GitError::new(GitErrorCode::Stale));
    }
    Ok(())
}

pub(crate) fn authorize_branch_access(
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    trust_generation: u64,
) -> Result<(), GitError> {
    let workspace = workspaces
        .get(window, workspace_id)
        .map_err(|_| GitError::new(GitErrorCode::Unauthorized))?;
    if workspace.trust() != WorkspaceTrust::Trusted {
        return Err(GitError::new(GitErrorCode::Untrusted));
    }
    if workspace.trust_generation() != trust_generation {
        return Err(GitError::new(GitErrorCode::Stale));
    }
    Ok(())
}

fn branch_session<'a>(
    sessions: &'a BranchSessions,
    workspace_id: WorkspaceId,
    owner: &str,
    trust_generation: u64,
    token: &str,
) -> Result<&'a BranchSession, GitError> {
    validate_history_token(token).map_err(|_| GitError::new(GitErrorCode::Stale))?;
    sessions
        .sessions
        .get(&workspace_id)
        .filter(|session| {
            session.owner == owner
                && session.trust_generation == trust_generation
                && session.token == token
                && session.expires > Instant::now()
        })
        .ok_or_else(|| GitError::new(GitErrorCode::Stale))
}

fn branch_session_mut<'a>(
    sessions: &'a mut BranchSessions,
    workspace_id: WorkspaceId,
    owner: &str,
    trust_generation: u64,
    token: &str,
) -> Result<&'a mut BranchSession, GitError> {
    validate_history_token(token).map_err(|_| GitError::new(GitErrorCode::Stale))?;
    sessions
        .sessions
        .get_mut(&workspace_id)
        .filter(|session| {
            session.owner == owner
                && session.trust_generation == trust_generation
                && session.token == token
                && session.expires > Instant::now()
        })
        .ok_or_else(|| GitError::new(GitErrorCode::Stale))
}

fn session_fingerprint(
    service: &GitService,
    workspace_id: WorkspaceId,
    owner: &str,
    trust_generation: u64,
    token: &str,
) -> Result<HashMap<String, String>, GitError> {
    let sessions = service.branch_sessions()?;
    let session = branch_session(&sessions, workspace_id, owner, trust_generation, token)?;
    Ok(session
        .branches
        .values()
        .map(|branch| (branch.full_name.clone(), branch.oid.clone()))
        .collect())
}

fn refs_fingerprint(branches: &[BranchRef]) -> HashMap<String, String> {
    branches
        .iter()
        .map(|branch| (branch.full_name.clone(), branch.oid.clone()))
        .collect()
}

fn snapshot_branches(
    context: &Context<'_>,
) -> Result<(super::git_snapshot::GitSnapshot, Vec<BranchRef>), GitError> {
    use super::{git_isolation, git_snapshot::GitSnapshot};

    let snapshot = GitSnapshot::create(
        context.root,
        &git_snapshot_scratch(),
        context.cancel,
        context.deadline,
    )?;
    let result = (|| {
        let output = git_isolation::run(
            snapshot.git_dir(),
            git_isolation::Query::LocalBranches,
            context.cancel,
            context.deadline,
        )?;
        let branches = parse_local_branches(&output, snapshot.oid_len())?;
        validate_branch_tips(&snapshot, context, &branches)?;
        Ok(branches)
    })();
    match result {
        Ok(branches) => Ok((snapshot, branches)),
        Err(error) => {
            snapshot.close()?;
            Err(error)
        }
    }
}

fn snapshot_head_oid(
    snapshot: &super::git_snapshot::GitSnapshot,
    context: &Context<'_>,
) -> Result<Option<String>, GitError> {
    if snapshot.head_unborn() {
        return Ok(None);
    }
    let bytes = super::git_isolation::run(
        snapshot.git_dir(),
        super::git_isolation::Query::Head,
        context.cancel,
        context.deadline,
    )?;
    let oid = utf8(bytes)?.trim().to_owned();
    validate_comparison_oid(&oid, snapshot.oid_len())?;
    Ok(Some(oid))
}

fn live_branch_state(context: &Context<'_>) -> Result<BranchRepositoryState, GitError> {
    let (snapshot, branches) = snapshot_branches(context)?;
    let result = (|| {
        let head_oid = snapshot_head_oid(&snapshot, context)?;
        snapshot.verify(context.root, context.cancel, context.deadline)?;
        let head_branch = branches
            .iter()
            .find(|branch| branch.is_head)
            .map(|branch| branch.name.clone());
        Ok(BranchRepositoryState {
            refs: refs_fingerprint(&branches),
            head_oid,
            head_branch,
        })
    })();
    snapshot.close()?;
    result
}

fn branch_stale() -> GitError {
    let mut error = GitError::new(GitErrorCode::Stale);
    error.message =
        "O estado do repositório mudou. Atualize branches e revise a confirmação.".into();
    error
}

// Bounded, read-only recapture. This detects divergence before mutation, not races
// caused by external writers after the last check.
fn observed_fingerprint(context: &Context<'_>) -> Result<[u8; 32], GitError> {
    use sha2::{Digest, Sha256};
    let (entries, status) = status_snapshot(context)?;
    if entries.len() > 1000 {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    let mut digest = Sha256::new();
    let root = context
        .root
        .metadata()
        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
    digest.update(root.dev().to_le_bytes());
    digest.update(root.ino().to_le_bytes());
    digest.update(status);
    for bytes in [
        context.run_allow_exit_code(&["symbolic-ref", "--quiet", "HEAD"], 1)?,
        context.run_allow_exit_code(&["rev-parse", "--verify", "HEAD"], 128)?,
        context.run(&["ls-files", "--stage", "-z"])?,
    ] {
        digest.update((bytes.len() as u64).to_le_bytes());
        digest.update(bytes);
    }
    let mut total = 0usize;
    for entry in entries {
        check_cancel(context.cancel, context.deadline)?;
        digest.update((entry.path.len() as u64).to_le_bytes());
        digest.update(entry.path.as_bytes());
        match read_comparison_worktree(context.root, &entry.path)? {
            None => digest.update([0]),
            Some(file) => {
                total += file.bytes.len();
                if file.bytes.len() > CONTROL_MESSAGE_LIMIT || total > 16 * 1024 * 1024 {
                    return Err(GitError::new(GitErrorCode::LimitExceeded));
                }
                digest.update([1]);
                digest.update(file.digest);
                digest.update(file.mode.to_le_bytes());
                digest.update(file.dev.to_le_bytes());
                digest.update(file.ino.to_le_bytes());
            }
        }
    }
    Ok(digest.finalize().into())
}

fn status_snapshot(context: &Context<'_>) -> Result<(Vec<GitStatusEntry>, [u8; 32]), GitError> {
    use sha2::{Digest, Sha256};
    let bytes = context.run(&[
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=all",
        "--ignore-submodules=all",
    ])?;
    let entries = parse_status(&bytes)?;
    Ok((entries, Sha256::digest(bytes).into()))
}

fn git_operation_in_progress(root: &File) -> Result<bool, GitError> {
    for path in [
        ".git/MERGE_HEAD",
        ".git/CHERRY_PICK_HEAD",
        ".git/REVERT_HEAD",
        ".git/BISECT_LOG",
        ".git/rebase-apply",
        ".git/rebase-merge",
        ".git/sequencer",
    ] {
        match openat2(
            root,
            path,
            OFlags::PATH | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
        ) {
            Ok(_) => return Ok(true),
            Err(rustix::io::Errno::NOENT) => {}
            Err(_) => return Err(GitError::new(GitErrorCode::InvalidInput)),
        }
    }
    Ok(false)
}

fn branch_is_conflicted(status: &[GitStatusEntry]) -> bool {
    status.iter().any(|entry| {
        matches!(
            (entry.index, entry.worktree),
            ('D', 'D')
                | ('A', 'U')
                | ('U', 'D')
                | ('U', 'A')
                | ('D', 'U')
                | ('A', 'A')
                | ('U', 'U')
        )
    })
}

fn validate_branch_name(name: &str) -> Result<(), GitError> {
    let invalid = name.is_empty()
        || name.len() > 128
        || name.starts_with('-')
        || name == "@"
        || name.contains("..")
        || name.contains("@{")
        || name.bytes().any(|byte| {
            !(byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'.' | b'_' | b'-'))
        })
        || name.split('/').any(|component| {
            component.is_empty()
                || component.starts_with('.')
                || component.ends_with('.')
                || component.ends_with(".lock")
        });
    if invalid {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    Ok(())
}

fn validate_branch_tips(
    snapshot: &super::git_snapshot::GitSnapshot,
    context: &Context<'_>,
    branches: &[BranchRef],
) -> Result<(), GitError> {
    use super::git_isolation::{self, HISTORY_OBJECT_BYTES, HISTORY_PAGE_SIZE, Query};
    for group in branches.chunks(HISTORY_PAGE_SIZE) {
        let oids = group
            .iter()
            .map(|branch| branch.oid.as_str())
            .collect::<Vec<_>>();
        let output = git_isolation::run(
            snapshot.git_dir(),
            Query::CommitObjectTypes { oids: &oids },
            context.cancel,
            context.deadline,
        )?;
        let lines = output
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.is_empty());
        let mut lines = lines;
        for branch in group {
            let line = lines
                .next()
                .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
            let fields = std::str::from_utf8(line)
                .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?
                .split_ascii_whitespace()
                .collect::<Vec<_>>();
            if fields.len() != 3 || fields[0] != branch.oid || fields[1] != "commit" {
                return Err(GitError::new(GitErrorCode::InvalidInput));
            }
            let size = fields[2]
                .parse::<usize>()
                .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?;
            if size > HISTORY_OBJECT_BYTES {
                return Err(GitError::new(GitErrorCode::LimitExceeded));
            }
        }
        if lines.next().is_some() {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
    }
    Ok(())
}

fn parse_local_branches(bytes: &[u8], oid_len: usize) -> Result<Vec<BranchRef>, GitError> {
    let mut branches = Vec::new();
    for record in bytes
        .split(|byte| *byte == b'\n')
        .filter(|record| !record.is_empty())
    {
        let record = record
            .strip_suffix(b"\0")
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        let mut fields = record.split(|byte| *byte == 0);
        let full_name = fields
            .next()
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        let oid = fields
            .next()
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        let head = fields
            .next()
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        let is_head = match head {
            b"*" => true,
            b" " => false,
            _ => return Err(GitError::new(GitErrorCode::InvalidInput)),
        };
        if fields.next().is_some() || !full_name.starts_with(b"refs/heads/") {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        let full_name = String::from_utf8(full_name.to_vec())
            .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?;
        let name = full_name
            .strip_prefix("refs/heads/")
            .filter(|name| !name.is_empty() && name.len() <= 1024)
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?
            .to_owned();
        if name.chars().any(char::is_control) {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        let oid = std::str::from_utf8(oid)
            .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?
            .to_owned();
        validate_comparison_oid(&oid, oid_len)?;
        branches.push(BranchRef {
            id: String::new(),
            name,
            full_name,
            oid,
            is_head,
        });
        if branches.len() > BRANCH_LIMIT {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
    }
    Ok(branches)
}

fn parse_commit_changes(bytes: &[u8]) -> Result<Vec<BranchChange>, GitError> {
    let mut records = bytes
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty());
    let mut changes = Vec::new();
    while let Some(status_bytes) = records.next() {
        let status = std::str::from_utf8(status_bytes)
            .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?;
        let first = status
            .as_bytes()
            .first()
            .copied()
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        let (path, original_path) = if first == b'R' {
            if status.len() < 2
                || !status[1..].bytes().all(|byte| byte.is_ascii_digit())
                || status[1..].parse::<u8>().map_or(true, |score| score > 100)
            {
                return Err(GitError::new(GitErrorCode::InvalidInput));
            }
            let old = records
                .next()
                .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
            let new = records
                .next()
                .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
            (new, Some(old))
        } else {
            if status.len() != 1 || !matches!(first, b'A' | b'D' | b'M' | b'T') {
                return Err(GitError::new(GitErrorCode::InvalidInput));
            }
            let path = records
                .next()
                .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
            (path, None)
        };
        let path = commit_tree_path(path)?;
        let original_path = original_path.map(commit_tree_path).transpose()?;
        changes.push(BranchChange {
            id: String::new(),
            status: status.to_owned(),
            path,
            original_path,
        });
        if changes.len() > BRANCH_FILE_LIMIT {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
    }
    Ok(changes)
}

fn commit_tree_path(bytes: &[u8]) -> Result<String, GitError> {
    let path = std::str::from_utf8(bytes).map_err(|_| GitError::new(GitErrorCode::InvalidInput))?;
    let parsed = Path::new(path);
    if path.is_empty()
        || path.len() > 1024
        || path.starts_with(':')
        || parsed
            .components()
            .any(|component| !matches!(component, Component::Normal(name) if name != ".git"))
    {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    Ok(path.to_owned())
}

fn commit_file_response(change: &BranchChange) -> GitCommitFile {
    GitCommitFile {
        id: change.id.clone(),
        status: change.status.clone(),
        path: change.path.clone(),
        original_path: change.original_path.clone(),
    }
}

fn commit_tree_side(
    snapshot: &super::git_snapshot::GitSnapshot,
    context: &Context<'_>,
    commit: &str,
    path: &str,
) -> Result<GitComparisonSide, GitError> {
    use super::git_isolation::{self, Query};
    let tree = git_isolation::run(
        snapshot.git_dir(),
        Query::Tree { commit, path },
        context.cancel,
        context.deadline,
    )?;
    match comparison_entry(&tree, path, snapshot.oid_len())? {
        None => Ok(GitComparisonSide {
            state: "absent",
            text: None,
            revision: None,
        }),
        Some(oid) => {
            let bytes = git_isolation::run(
                snapshot.git_dir(),
                Query::Blob { oid: &oid },
                context.cancel,
                context.deadline,
            )?;
            comparison_side(bytes, Some(oid))
        }
    }
}

fn ensure_git_response_size(response: &GitResponse) -> Result<(), GitError> {
    if serde_json::to_vec(response)
        .map_err(|_| GitError::new(GitErrorCode::Internal))?
        .len()
        > CONTROL_MESSAGE_LIMIT.saturating_sub(4096)
    {
        Err(GitError::new(GitErrorCode::LimitExceeded))
    } else {
        Ok(())
    }
}

fn is_branch_request(request: &GitRequest) -> bool {
    matches!(
        request,
        GitRequest::LocalBranches {}
            | GitRequest::CompareBranches { .. }
            | GitRequest::CompareBranchesNext { .. }
            | GitRequest::CompareBranchFile { .. }
            | GitRequest::PreviewBranchCreate { .. }
            | GitRequest::PreviewBranchSwitch { .. }
            | GitRequest::ConfirmBranchMutation { .. }
            | GitRequest::LocalConflicts { .. }
            | GitRequest::ReadConflictSide { .. }
            | GitRequest::PreviewConflictResolution { .. }
            | GitRequest::ConfirmConflictResolution { .. }
            | GitRequest::ListConflictRecoveries {}
            | GitRequest::RecoverConflict { .. }
    )
}

fn git_request_mutates(request: &GitRequest) -> bool {
    matches!(
        request,
        GitRequest::StageObserved { .. }
            | GitRequest::UnstageObserved { .. }
            | GitRequest::Stage { .. }
            | GitRequest::Unstage { .. }
            | GitRequest::Commit { .. }
            | GitRequest::Pull {}
            | GitRequest::Push {}
            | GitRequest::FetchUpstream {}
            | GitRequest::PullUpstream {}
            | GitRequest::PushUpstream {}
            | GitRequest::ConfirmBranchMutation { .. }
            | GitRequest::ConfirmConflictResolution { .. }
            | GitRequest::RecoverConflict { .. }
    )
}

impl ConflictSide {
    fn index(self) -> usize {
        match self {
            Self::Base => 0,
            Self::Ours => 1,
            Self::Theirs => 2,
        }
    }
}

fn unsupported_conflict() -> GitError {
    let mut error = GitError::new(GitErrorCode::InvalidInput);
    error.message = "Este conflito não é um arquivo de texto UTF-8 simples suportado.".into();
    error
}

fn is_utf8_text(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).into()
}

fn valid_oid(oid: &str) -> bool {
    matches!(oid.len(), 40 | 64) && oid.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn is_simple_token(token: &str) -> bool {
    token.len() == 32 && token.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn parse_unmerged_entries(bytes: &[u8]) -> Result<UnmergedEntries, GitError> {
    let mut paths = HashMap::<String, [Option<ConflictIndexEntry>; 3]>::new();
    for record in bytes
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty())
    {
        let tab = record
            .iter()
            .position(|byte| *byte == b'\t')
            .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
        let metadata = std::str::from_utf8(&record[..tab])
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
        let path = std::str::from_utf8(&record[tab + 1..])
            .map_err(|_| unsupported_conflict())?
            .to_owned();
        validate_conflict_path(&path)?;
        let mut fields = metadata.split_ascii_whitespace();
        let mode = fields
            .next()
            .and_then(|value| u32::from_str_radix(value, 8).ok())
            .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
        let oid = fields
            .next()
            .filter(|value| valid_oid(value))
            .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
        let stage = fields
            .next()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|stage| (1..=3).contains(stage))
            .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
        if fields.next().is_some() {
            return Err(GitError::new(GitErrorCode::Internal));
        }
        let entries = paths
            .entry(path)
            .or_insert_with(|| std::array::from_fn(|_| None));
        let slot = &mut entries[stage - 1];
        if slot.is_some() {
            return Err(GitError::new(GitErrorCode::Internal));
        }
        *slot = Some(ConflictIndexEntry {
            mode,
            oid: oid.to_owned(),
        });
    }
    Ok(paths.into_iter().collect())
}

fn detect_renamed_conflict_paths(
    context: &Context<'_>,
    head: Option<&str>,
    conflict_paths: &HashSet<Vec<u8>>,
) -> Result<HashSet<Vec<u8>>, GitError> {
    let Some(head) = head else {
        return Ok(HashSet::new());
    };
    let merge_head =
        context.run_allow_exit_code(&["rev-parse", "--verify", "-q", "MERGE_HEAD"], 1)?;
    if merge_head.is_empty() {
        return Ok(HashSet::new());
    }
    let merge_head = std::str::from_utf8(&merge_head)
        .map_err(|_| GitError::new(GitErrorCode::Internal))?
        .trim();
    if !valid_oid(merge_head) {
        return Err(GitError::new(GitErrorCode::Internal));
    }
    let bases = context.run(&["merge-base", "--all", head, merge_head])?;
    let bases = std::str::from_utf8(&bases)
        .map_err(|_| GitError::new(GitErrorCode::Internal))?
        .split_ascii_whitespace()
        .collect::<Vec<_>>();
    if bases.is_empty() || bases.len() > CONFLICT_MERGE_BASE_LIMIT {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    if bases.iter().any(|base| !valid_oid(base)) {
        return Err(GitError::new(GitErrorCode::Internal));
    }
    let mut renamed_conflicts = HashSet::new();
    for base in bases {
        for tip in [head, merge_head] {
            let changes = context.run(&[
                "diff-tree",
                "--no-commit-id",
                "--name-status",
                "-r",
                "-M",
                "-z",
                base,
                tip,
            ])?;
            renamed_conflicts.extend(parse_renamed_paths(&changes, conflict_paths)?);
            if renamed_conflicts.len() == conflict_paths.len() {
                return Ok(renamed_conflicts);
            }
        }
    }
    Ok(renamed_conflicts)
}

fn parse_renamed_paths(
    bytes: &[u8],
    conflict_paths: &HashSet<Vec<u8>>,
) -> Result<HashSet<Vec<u8>>, GitError> {
    let mut fields = bytes.split(|byte| *byte == 0);
    let mut renamed = HashSet::new();
    while let Some(status) = fields.next().filter(|field| !field.is_empty()) {
        let first = status
            .first()
            .copied()
            .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
        if first == b'R' || first == b'C' {
            if status[1..].is_empty() || !status[1..].iter().all(u8::is_ascii_digit) {
                return Err(GitError::new(GitErrorCode::Internal));
            }
            let old = fields
                .next()
                .filter(|field| !field.is_empty())
                .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
            let new = fields
                .next()
                .filter(|field| !field.is_empty())
                .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
            if conflict_paths.contains(old) {
                renamed.insert(old.to_vec());
            }
            if conflict_paths.contains(new) {
                renamed.insert(new.to_vec());
            }
        } else {
            fields
                .next()
                .filter(|field| !field.is_empty())
                .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
        }
    }
    Ok(renamed)
}

fn validate_conflict_path(path: &str) -> Result<(), GitError> {
    let path = Path::new(path);
    if path.as_os_str().is_empty()
        || path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
        || path
            .components()
            .next()
            .is_some_and(|component| component.as_os_str() == ".git")
    {
        return Err(unsupported_conflict());
    }
    Ok(())
}

fn read_workspace_file(
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    path: &Path,
) -> Result<Vec<u8>, GitError> {
    read_workspace_file_with_limit(workspaces, window, workspace_id, path, CONFLICT_INDEX_LIMIT)
        .map(|(bytes, _)| bytes)
}

fn read_workspace_file_with_mode(
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    path: &Path,
) -> Result<(Vec<u8>, u32), GitError> {
    read_workspace_file_with_limit(workspaces, window, workspace_id, path, CONFLICT_TEXT_LIMIT)
}

fn read_workspace_file_with_limit(
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    path: &Path,
    limit: usize,
) -> Result<(Vec<u8>, u32), GitError> {
    let file = workspaces
        .open_file(window, workspace_id, path)
        .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?;
    let metadata = file
        .metadata()
        .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?;
    if !metadata.is_file() || metadata.len() as usize > limit {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
    if bytes.len() > limit {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    Ok((bytes, metadata.mode() & 0o777))
}

fn create_private_dir(path: &Path) -> Result<(), GitError> {
    fs::create_dir(path).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
    }
    let metadata = fs::symlink_metadata(path).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    if !metadata.is_dir()
        || metadata.file_type().is_symlink()
        || metadata.uid() != rustix::process::getuid().as_raw()
        || metadata.mode() & 0o777 != 0o700
    {
        return Err(GitError::new(GitErrorCode::Unauthorized));
    }
    Ok(())
}

fn write_private_file(path: &Path, bytes: &[u8]) -> Result<(), GitError> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|_| GitError::new(GitErrorCode::Internal))?;
    conflict_io_checkpoint().map_err(|_| GitError::new(GitErrorCode::Internal))?;
    file.write_all(bytes)
        .map_err(|_| GitError::new(GitErrorCode::Internal))?;
    conflict_io_checkpoint().map_err(|_| GitError::new(GitErrorCode::Internal))?;
    file.sync_all()
        .map_err(|_| GitError::new(GitErrorCode::Internal))
}

fn persist_conflict_journal(
    directory: &Path,
    manifest: &ConflictJournal,
    old_file: &[u8],
    new_file: &[u8],
    old_index: &[u8],
    new_index: &[u8],
) -> Result<(), GitError> {
    write_private_file(&directory.join("old-file"), old_file)?;
    write_private_file(&directory.join("new-file"), new_file)?;
    write_private_file(&directory.join("old-index"), old_index)?;
    write_private_file(&directory.join("new-index"), new_index)?;
    write_journal_manifest(directory, manifest)?;
    conflict_io_checkpoint().map_err(|_| GitError::new(GitErrorCode::Internal))?;
    File::open(directory)
        .and_then(|file| file.sync_all())
        .map_err(|_| GitError::new(GitErrorCode::Internal))
}

fn write_journal_manifest(directory: &Path, manifest: &ConflictJournal) -> Result<(), GitError> {
    let bytes = serde_json::to_vec(manifest).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    let temporary = directory.join("manifest.tmp");
    write_private_file(&temporary, &bytes)?;
    fs::rename(temporary, directory.join("manifest.json"))
        .map_err(|_| GitError::new(GitErrorCode::Internal))?;
    conflict_io_checkpoint().map_err(|_| GitError::new(GitErrorCode::Internal))?;
    File::open(directory)
        .and_then(|file| file.sync_all())
        .map_err(|_| GitError::new(GitErrorCode::Internal))
}

fn read_conflict_journals(root: &Path) -> Result<Vec<ConflictJournal>, GitError> {
    let root_metadata =
        fs::symlink_metadata(root).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    if !root_metadata.is_dir()
        || root_metadata.file_type().is_symlink()
        || root_metadata.uid() != rustix::process::getuid().as_raw()
        || root_metadata.mode() & 0o777 != 0o700
    {
        return Err(GitError::new(GitErrorCode::Unauthorized));
    }
    let mut result = Vec::new();
    let entries = fs::read_dir(root).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    for entry in entries {
        let entry = entry.map_err(|_| GitError::new(GitErrorCode::Internal))?;
        let metadata = entry
            .file_type()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
        let entry_metadata = fs::symlink_metadata(entry.path())
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| GitError::new(GitErrorCode::Internal))?;
        if !metadata.is_dir()
            || metadata.is_symlink()
            || entry_metadata.uid() != rustix::process::getuid().as_raw()
            || entry_metadata.mode() & 0o777 != 0o700
        {
            return Err(GitError::new(GitErrorCode::Internal));
        }
        let directory = entry.path();
        if is_conflict_cleanup_name(&name) {
            fs::remove_dir_all(directory).map_err(|_| GitError::new(GitErrorCode::Internal))?;
            sync_directory(root)?;
            continue;
        }
        if !is_simple_token(&name) {
            return Err(GitError::new(GitErrorCode::Internal));
        }
        match read_conflict_journal(&directory) {
            Ok(manifest) => result.push(manifest),
            Err(_) if !directory.join("manifest.json").exists() => {
                fs::remove_dir_all(directory).map_err(|_| GitError::new(GitErrorCode::Internal))?;
            }
            Err(error) => return Err(error),
        }
    }
    Ok(result)
}

fn ensure_conflict_journal_capacity(root: &Path, additional: usize) -> Result<(), GitError> {
    let journals = read_conflict_journals(root)?;
    if journals.len() >= CONFLICT_JOURNAL_COUNT_LIMIT {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    let mut used = 0usize;
    for journal in journals {
        let directory = root.join(journal.id);
        for name in [
            "manifest.json",
            "old-file",
            "new-file",
            "old-index",
            "new-index",
            "prepared-index",
            "manifest.tmp",
        ] {
            let path = directory.join(name);
            match fs::symlink_metadata(&path) {
                Ok(metadata)
                    if metadata.is_file()
                        && !metadata.file_type().is_symlink()
                        && metadata.uid() == rustix::process::getuid().as_raw()
                        && metadata.mode() & 0o777 == 0o600 =>
                {
                    used = used.saturating_add(metadata.len() as usize);
                }
                Ok(_) => return Err(GitError::new(GitErrorCode::Unauthorized)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(_) => return Err(GitError::new(GitErrorCode::Internal)),
            }
        }
    }
    if used.saturating_add(additional) > 256 * 1024 * 1024 {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    Ok(())
}

fn read_conflict_journal(directory: &Path) -> Result<ConflictJournal, GitError> {
    let metadata =
        fs::symlink_metadata(directory).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    if !metadata.is_dir()
        || metadata.file_type().is_symlink()
        || metadata.uid() != rustix::process::getuid().as_raw()
        || metadata.mode() & 0o777 != 0o700
    {
        return Err(GitError::new(GitErrorCode::Internal));
    }
    let bytes = fs::read(directory.join("manifest.json"))
        .map_err(|_| GitError::new(GitErrorCode::Internal))?;
    let manifest_metadata = fs::symlink_metadata(directory.join("manifest.json"))
        .map_err(|_| GitError::new(GitErrorCode::Internal))?;
    if !manifest_metadata.is_file()
        || manifest_metadata.file_type().is_symlink()
        || manifest_metadata.uid() != rustix::process::getuid().as_raw()
        || manifest_metadata.mode() & 0o777 != 0o600
    {
        return Err(GitError::new(GitErrorCode::Unauthorized));
    }
    if bytes.len() > 16 * 1024 {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    serde_json::from_slice(&bytes).map_err(|_| GitError::new(GitErrorCode::Internal))
}

fn read_journal_file(directory: &Path, name: &str) -> Result<Vec<u8>, GitError> {
    let path = directory.join(name);
    let metadata =
        fs::symlink_metadata(&path).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    if !metadata.is_file()
        || metadata.file_type().is_symlink()
        || metadata.uid() != rustix::process::getuid().as_raw()
        || metadata.mode() & 0o777 != 0o600
        || metadata.len() > 2 * CONFLICT_INDEX_LIMIT as u64
    {
        return Err(GitError::new(GitErrorCode::Internal));
    }
    fs::read(path).map_err(|_| GitError::new(GitErrorCode::Internal))
}

fn remove_conflict_journal(directory: &Path) -> Result<(), GitError> {
    remove_conflict_journal_with_checkpoint(directory, |_| Ok(()))
}

fn remove_conflict_journal_with_checkpoint(
    directory: &Path,
    mut checkpoint: impl FnMut(ConflictFailpoint) -> Result<(), GitError>,
) -> Result<(), GitError> {
    let name = directory
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|name| is_simple_token(name))
        .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
    let parent = directory
        .parent()
        .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
    let parent_handle = File::open(parent).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    let tombstone_name = format!("{name}{CONFLICT_CLEANUP_SUFFIX}");
    rustix::fs::renameat_with(
        &parent_handle,
        name,
        &parent_handle,
        &tombstone_name,
        rustix::fs::RenameFlags::NOREPLACE,
    )
    .map_err(|_| GitError::new(GitErrorCode::Internal))?;
    parent_handle
        .sync_all()
        .map_err(|_| GitError::new(GitErrorCode::Internal))?;
    checkpoint(ConflictFailpoint::JournalCleanupRenamed)?;
    let tombstone = parent.join(tombstone_name);
    fs::remove_dir_all(tombstone).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    checkpoint(ConflictFailpoint::JournalCleanupRemoved)?;
    parent_handle
        .sync_all()
        .map_err(|_| GitError::new(GitErrorCode::Internal))
}

fn sync_directory(path: &Path) -> Result<(), GitError> {
    conflict_io_checkpoint().map_err(|_| GitError::new(GitErrorCode::Internal))?;
    File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| GitError::new(GitErrorCode::Internal))
}

fn is_conflict_cleanup_name(name: &str) -> bool {
    name.len() == 32 + CONFLICT_CLEANUP_SUFFIX.len()
        && name.ends_with(CONFLICT_CLEANUP_SUFFIX)
        && name
            .get(..32)
            .is_some_and(|prefix| prefix.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn create_index_lock(root: &File, bytes: &[u8], mode: u32) -> Result<File, GitError> {
    let descriptor = openat2(
        root,
        ".git/index.lock",
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::from_raw_mode(0o600),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
    )
    .map_err(|_| branch_stale())?;
    let mut lock = File::from(descriptor);
    let write_result = (|| {
        conflict_io_checkpoint().map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
        lock.write_all(bytes)
            .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
        fchmod(&lock, Mode::from_raw_mode(mode & 0o777))
            .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
        conflict_io_checkpoint().map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
        lock.sync_all()
            .map_err(|_| GitError::new(GitErrorCode::ToolFailed))
    })();
    if let Err(error) = write_result {
        remove_created_index_lock(root, &lock)?;
        return Err(error);
    }
    Ok(lock)
}

fn remove_created_index_lock(root: &File, lock: &File) -> Result<(), GitError> {
    use std::os::unix::fs::MetadataExt;
    let created = lock
        .metadata()
        .map_err(|_| GitError::new(GitErrorCode::CleanupFailed))?;
    let descriptor = match openat2(
        root,
        ".git/index.lock",
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
    ) {
        Ok(descriptor) => descriptor,
        Err(rustix::io::Errno::NOENT) => return Ok(()),
        Err(_) => return Err(GitError::new(GitErrorCode::CleanupFailed)),
    };
    let current = File::from(descriptor)
        .metadata()
        .map_err(|_| GitError::new(GitErrorCode::CleanupFailed))?;
    if current.dev() != created.dev() || current.ino() != created.ino() {
        return Err(GitError::new(GitErrorCode::CleanupFailed));
    }
    let git_dir = openat2(
        root,
        ".git",
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
    )
    .map_err(|_| GitError::new(GitErrorCode::CleanupFailed))?;
    unlinkat(&git_dir, "index.lock", AtFlags::empty())
        .map_err(|_| GitError::new(GitErrorCode::CleanupFailed))?;
    fsync(&git_dir).map_err(|_| GitError::new(GitErrorCode::CleanupFailed))
}

fn commit_index_lock(root: &File, lock: File) -> Result<(), GitError> {
    let held = lock.metadata().map_err(|_| branch_stale())?;
    let git_dir = openat2(
        root,
        ".git",
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
    )
    .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
    let current = File::from(
        openat2(
            &git_dir,
            "index.lock",
            OFlags::PATH | OFlags::CLOEXEC | OFlags::NOFOLLOW,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
        )
        .map_err(|_| branch_stale())?,
    )
    .metadata()
    .map_err(|_| branch_stale())?;
    if !current.is_file()
        || held.dev() != current.dev()
        || held.ino() != current.ino()
        || held.nlink() != 1
        || current.nlink() != 1
    {
        return Err(branch_stale());
    }
    // Keep our descriptor open across rename. An external process that ignores
    // Git's lock protocol can still race the pathname after this check.
    renameat(&git_dir, "index.lock", &git_dir, "index").map_err(|_| branch_stale())?;
    drop(lock);
    conflict_io_checkpoint().map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
    fsync(&git_dir).map_err(|_| GitError::new(GitErrorCode::ToolFailed))
}

#[cfg(test)]
std::thread_local! {
    static CONFLICT_IO_FAULT: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    static CONFLICT_IO_SEEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn set_conflict_io_fault(fail_at: Option<usize>) {
    CONFLICT_IO_SEEN.with(|seen| seen.set(0));
    CONFLICT_IO_FAULT.with(|fault| fault.set(fail_at));
}

#[cfg(test)]
fn conflict_io_fault_steps() -> usize {
    CONFLICT_IO_SEEN.with(std::cell::Cell::get)
}

fn conflict_io_checkpoint() -> Result<(), std::io::Error> {
    #[cfg(test)]
    {
        let target = CONFLICT_IO_FAULT.with(std::cell::Cell::get);
        if let Some(target) = target {
            let seen = CONFLICT_IO_SEEN.with(|counter| {
                counter.set(counter.get() + 1);
                counter.get()
            });
            if seen == target {
                CONFLICT_IO_FAULT.with(|fault| fault.set(None));
                return Err(std::io::Error::other(
                    "injected conflict transaction I/O failure",
                ));
            }
        }
        Ok(())
    }
    #[cfg(not(test))]
    Ok(())
}

fn remove_matching_index_lock(
    root: &File,
    old_index: &[u8],
    new_index: &[u8],
) -> Result<(), GitError> {
    let descriptor = match openat2(
        root,
        ".git/index.lock",
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
    ) {
        Ok(descriptor) => descriptor,
        Err(rustix::io::Errno::NOENT) => return Ok(()),
        Err(_) => return Err(branch_stale()),
    };
    let mut bytes = Vec::new();
    File::from(descriptor)
        .take(new_index.len() as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
    let matches_recorded = !bytes.is_empty()
        && ((bytes.len() <= old_index.len() && old_index.starts_with(&bytes))
            || (bytes.len() <= new_index.len() && new_index.starts_with(&bytes)));
    if !matches_recorded {
        return Err(branch_stale());
    }
    let git_dir = openat2(
        root,
        ".git",
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
    )
    .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
    unlinkat(&git_dir, "index.lock", AtFlags::empty()).map_err(|_| branch_stale())
}

fn validate_history_token(token: &str) -> Result<(), GitError> {
    if token.len() != 32 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(GitError::new(GitErrorCode::HistoryStale));
    }
    Ok(())
}

fn git_snapshot_scratch() -> PathBuf {
    std::env::temp_dir().join(format!(
        "arp-git-comparisons-{}",
        rustix::process::getuid().as_raw()
    ))
}

fn read_history_page(
    context: &Context<'_>,
    previous: Option<&HistoryCursor>,
) -> Result<HistoryPage, GitError> {
    use super::{
        git_isolation::{self, HISTORY_COMMIT_LIMIT, HISTORY_PAGE_SIZE, Query},
        git_snapshot::GitSnapshot,
    };
    use sha2::{Digest, Sha256};

    let snapshot = GitSnapshot::create(
        context.root,
        &git_snapshot_scratch(),
        context.cancel,
        context.deadline,
    )?;
    let result = (|| {
        let run =
            |query| git_isolation::run(snapshot.git_dir(), query, context.cancel, context.deadline);
        let stale = || GitError::new(GitErrorCode::HistoryStale);
        if snapshot.head_unborn() {
            if previous.is_some() {
                return Err(stale());
            }
            return Ok(HistoryPage {
                head_oid: None,
                commits: Vec::new(),
                next_offset: None,
                order: [0; 32],
                limit_reached: false,
            });
        }

        let oid_len = snapshot.oid_len();
        let head_output = run(Query::Head)?;
        let head = history_line(&head_output)?;
        validate_comparison_oid(head, oid_len)?;
        if previous.is_some_and(|cursor| cursor.head_oid != head) {
            return Err(stale());
        }
        let order_output = run(Query::HistoryOrder { head })?;
        let order_text = history_text(&order_output)?;
        if !order_text.ends_with('\n') {
            return Err(malformed_history());
        }
        let oids: Vec<_> = order_text.split_terminator('\n').collect();
        if oids.first().copied() != Some(head) || oids.len() > HISTORY_COMMIT_LIMIT + 1 {
            return Err(malformed_history());
        }
        let mut positions = HashMap::with_capacity(oids.len());
        for (position, oid) in oids.iter().enumerate() {
            validate_comparison_oid(oid, oid_len)?;
            if positions.insert(*oid, position).is_some() {
                return Err(malformed_history());
            }
        }
        let shallow_bytes = snapshot.read_shallow()?;
        let shallow_oids: HashSet<_> = history_text(&shallow_bytes)?
            .split_terminator('\n')
            .collect();
        let mut digest = Sha256::new();
        digest.update(order_output.len().to_le_bytes());
        digest.update(&order_output);
        digest.update(&shallow_bytes);
        let order: [u8; 32] = digest.finalize().into();
        if previous.is_some_and(|cursor| cursor.order != order) {
            return Err(stale());
        }

        let offset = previous.map_or(0, |cursor| cursor.offset);
        let end = (offset + HISTORY_PAGE_SIZE)
            .min(oids.len())
            .min(HISTORY_COMMIT_LIMIT);
        if offset >= end {
            return Err(stale());
        }
        let ids = &oids[offset..end];
        let objects = run(Query::HistoryObjects { oids: ids })?;
        let mut commits = Vec::with_capacity(ids.len());
        let mut remainder = objects.as_slice();
        for (relative, oid) in ids.iter().enumerate() {
            check_cancel(context.cancel, context.deadline)?;
            let shallow = shallow_oids.contains(oid);
            let object = take_commit_object(&mut remainder, oid)?;
            let commit = parse_history_commit(object, oid, shallow)?;
            if !shallow
                && commit
                    .parents
                    .iter()
                    .any(|parent| match positions.get(parent.as_str()) {
                        Some(position) => *position <= offset + relative,
                        None => oids.len() <= HISTORY_COMMIT_LIMIT,
                    })
            {
                return Err(malformed_history());
            }
            commits.push(commit);
        }
        if !remainder.is_empty() {
            return Err(malformed_history());
        }
        Ok(HistoryPage {
            head_oid: Some(head.to_owned()),
            commits,
            next_offset: (end < oids.len() && end < HISTORY_COMMIT_LIMIT).then_some(end),
            order,
            limit_reached: end == HISTORY_COMMIT_LIMIT && end < oids.len(),
        })
    })();
    let result = result.and_then(|page| {
        snapshot.verify(context.root, context.cancel, context.deadline)?;
        Ok(page)
    });
    snapshot.close()?;
    result
}

fn malformed_history() -> GitError {
    let mut error = GitError::new(GitErrorCode::ToolFailed);
    error.message = "O Git retornou um registro de histórico inválido.".into();
    error.retryable = false;
    error
}

fn history_text(bytes: &[u8]) -> Result<&str, GitError> {
    std::str::from_utf8(bytes).map_err(|_| malformed_history())
}

fn history_line(bytes: &[u8]) -> Result<&str, GitError> {
    history_text(bytes.strip_suffix(b"\n").ok_or_else(malformed_history)?)
}

fn take_commit_object<'a>(input: &mut &'a [u8], oid: &str) -> Result<&'a [u8], GitError> {
    use super::git_isolation::{HISTORY_OBJECT_BYTES, HISTORY_OBJECT_FRAME_BYTES};

    // The complete header is bounded by 64 OID bytes, " commit ", a length, and LF.
    let line_end = input
        .iter()
        .take(HISTORY_OBJECT_FRAME_BYTES - 1)
        .position(|&byte| byte == b'\n')
        .ok_or_else(malformed_history)?;
    let line = history_text(&input[..line_end])?;
    let mut fields = line.split(' ');
    if fields.next() != Some(oid) || fields.next() != Some("commit") {
        return Err(malformed_history());
    }
    let length = fields
        .next()
        .filter(|field| !field.is_empty() && field.bytes().all(|byte| byte.is_ascii_digit()))
        .ok_or_else(malformed_history)?;
    if fields.next().is_some() {
        return Err(malformed_history());
    }
    let length = length
        .parse::<usize>()
        .map_err(|_| GitError::new(GitErrorCode::LimitExceeded))?;
    if length > HISTORY_OBJECT_BYTES {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    let (object, remainder) = input[line_end + 1..]
        .split_at_checked(length)
        .ok_or_else(malformed_history)?;
    *input = remainder
        .strip_prefix(b"\n")
        .ok_or_else(malformed_history)?;
    Ok(object)
}

fn parse_history_commit(
    object: &[u8],
    oid: &str,
    shallow_boundary: bool,
) -> Result<GitHistoryCommit, GitError> {
    if object.contains(&0) {
        return Err(malformed_history());
    }
    let split = object
        .windows(2)
        .position(|pair| pair == b"\n\n")
        .ok_or_else(malformed_history)?;
    let mut headers = object[..split].split(|&byte| byte == b'\n').peekable();
    let tree = headers
        .next()
        .and_then(|line| line.strip_prefix(b"tree "))
        .ok_or_else(malformed_history)?;
    validate_comparison_oid(history_text(tree)?, oid.len())?;
    let mut parents = Vec::new();
    while let Some(parent) = headers
        .peek()
        .and_then(|line| line.strip_prefix(b"parent "))
    {
        if parents.len() >= 64 {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        let parent = history_text(parent)?;
        validate_comparison_oid(parent, oid.len())?;
        parents.push(parent.to_owned());
        headers.next();
    }
    let author_line = headers
        .next()
        .and_then(|line| line.strip_prefix(b"author "))
        .ok_or_else(malformed_history)?;
    let (author, authored_at) = parse_history_identity(author_line)?;
    let committer = headers
        .next()
        .and_then(|line| line.strip_prefix(b"committer "))
        .ok_or_else(malformed_history)?;
    let (committer_name, _) = parse_history_identity(committer)?;
    limited_history_text(committer_name, 1024)?;
    let mut extra_header = false;
    for header in headers {
        if header.iter().any(u8::is_ascii_control) {
            return Err(malformed_history());
        }
        if extra_header && header.starts_with(b" ") {
            continue;
        }
        let separator = header
            .iter()
            .position(|&byte| byte == b' ')
            .ok_or_else(malformed_history)?;
        let key = &header[..separator];
        if key.is_empty()
            || !key
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
            || matches!(key, b"tree" | b"parent" | b"author" | b"committer")
        {
            return Err(malformed_history());
        }
        extra_header = true;
    }
    let message = &object[split + 2..];
    let subject = message
        .split(|&byte| byte == b'\n')
        .next()
        .unwrap_or_default();
    Ok(GitHistoryCommit {
        oid: oid.to_owned(),
        parents,
        author: limited_history_text(author, 1024)?.to_owned(),
        authored_at,
        subject: limited_history_text(subject, 8192)?.to_owned(),
        shallow_boundary,
    })
}

fn parse_history_identity(line: &[u8]) -> Result<(&[u8], i64), GitError> {
    if line.iter().any(u8::is_ascii_control) {
        return Err(malformed_history());
    }
    let email_start = line
        .iter()
        .position(|&byte| byte == b'<')
        .filter(|&position| position > 0 && line[position - 1] == b' ')
        .ok_or_else(malformed_history)?;
    let date_start = line[email_start + 1..]
        .iter()
        .position(|&byte| byte == b'>')
        .map(|position| position + email_start + 2)
        .ok_or_else(malformed_history)?;
    let date = line[date_start..]
        .strip_prefix(b" ")
        .ok_or_else(malformed_history)?;
    let (date, tz) = history_text(date)?
        .split_once(' ')
        .ok_or_else(malformed_history)?;
    if tz.len() != 5
        || !matches!(tz.as_bytes()[0], b'+' | b'-')
        || !tz.as_bytes()[1..].iter().all(u8::is_ascii_digit)
    {
        return Err(malformed_history());
    }
    // Stay inside the JavaScript Date range after converting seconds to milliseconds.
    let date = date
        .parse::<i64>()
        .ok()
        .filter(|date| date.unsigned_abs() <= 8_640_000_000_000)
        .ok_or_else(malformed_history)?;
    Ok((&line[..email_start - 1], date))
}

fn limited_history_text(bytes: &[u8], max: usize) -> Result<&str, GitError> {
    if bytes.len() > max {
        return Err(GitError::new(GitErrorCode::LimitExceeded));
    }
    let value = history_text(bytes)?;
    if value.chars().any(|ch| ch.is_control()
        || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
    {
        return Err(malformed_history());
    }
    Ok(value)
}

/// Captures a read-only view for an internal selection; policy stays unverified.
fn capture_selection_internal(
    context: &Context<'_>,
    path: &str,
    scope: GitComparisonScope,
) -> Result<(super::git_selection::SelectionView, Vec<u8>, Vec<u8>), GitError> {
    use super::{
        git_isolation::{self, Query},
        git_selection::{MAX_INPUT_BYTES, SelectionView},
        git_snapshot::GitSnapshot,
    };

    validate_path(context.root, path)?;
    let attribute_paths = selection_attribute_paths(path)?;
    reject_present_local_attributes(context.root, &attribute_paths)?;
    let snapshot = GitSnapshot::create(
        context.root,
        &git_snapshot_scratch(),
        context.cancel,
        context.deadline,
    )?;
    let result = (|| {
        snapshot.check_index_path(path)?;
        let total = std::cell::Cell::new(0usize);
        let run = |query| {
            let bytes =
                git_isolation::run(snapshot.git_dir(), query, context.cancel, context.deadline)?;
            let next = total.get().saturating_add(bytes.len());
            total.set(next);
            if next > OPERATION_QUEUE_LIMIT {
                return Err(GitError::new(GitErrorCode::LimitExceeded));
            }
            Ok(bytes)
        };
        let head = utf8(run(Query::Head)?)?.trim().to_owned();
        validate_comparison_oid(&head, snapshot.oid_len())?;
        let index_entry = run(Query::Index { path })?;
        let index_oid = comparison_entry(&index_entry, path, snapshot.oid_len())?
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        let index_mode = comparison_entry_mode(&index_entry)?;
        let mut expected_flags = b"H ".to_vec();
        expected_flags.extend_from_slice(path.as_bytes());
        expected_flags.push(0);
        if run(Query::IndexFlags { path })? != expected_flags {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        if !run(Query::IndexAttributes {
            paths: &attribute_paths,
        })?
        .is_empty()
        {
            return Err(selection_attributes_unsupported());
        }
        if !run(Query::TreeAttributes {
            commit: &head,
            paths: &attribute_paths,
        })?
        .is_empty()
        {
            return Err(selection_attributes_unsupported());
        }
        let tree_entry = run(Query::Tree {
            commit: &head,
            path,
        })?;
        let head_oid = comparison_entry(&tree_entry, path, snapshot.oid_len())?
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        if comparison_entry_mode(&tree_entry)? != index_mode {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        reject_comparison_renames(&run(Query::StagedStatus)?, path)?;
        let worktree = read_comparison_worktree(context.root, path)?
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        if worktree.bytes.len() > MAX_INPUT_BYTES {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        let worktree_mode = if worktree.mode & 0o111 == 0 {
            0o100644
        } else {
            0o100755
        };
        if index_mode != worktree_mode {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        }
        let source = run(Query::Blob { oid: &index_oid })?;
        let target = match scope {
            GitComparisonScope::Staged => run(Query::Blob { oid: &head_oid })?,
            GitComparisonScope::Unstaged => worktree.bytes.clone(),
        };
        if source.len() > MAX_INPUT_BYTES || target.len() > MAX_INPUT_BYTES {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        let root = context
            .root
            .metadata()
            .map_err(|_| GitError::new(GitErrorCode::NotRepository))?;
        let revision = snapshot.selection_revision();
        let view = SelectionView {
            repository: (root.dev(), root.ino()),
            git_directory: revision.git_directory,
            path_digest: sha256(path.as_bytes()),
            file_identity: (worktree.dev, worktree.ino),
            file_mode: index_mode,
            file_times: (
                worktree.mtime,
                worktree.mtime_nsec,
                worktree.ctime,
                worktree.ctime_nsec,
            ),
            head: Some(head),
            head_reference_digest: revision.head_reference_digest,
            index_digest: revision
                .index_digest
                .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?,
            worktree_digest: worktree.digest,
            source_content_digest: sha256(&source),
            target_content_digest: sha256(&target),
            policy_digest: None,
            scope,
        };
        let after = read_comparison_worktree(context.root, path)?
            .ok_or_else(|| GitError::new(GitErrorCode::Stale))?;
        if !worktree.same_revision(&after) {
            return Err(GitError::new(GitErrorCode::Stale));
        }
        snapshot.verify(context.root, context.cancel, context.deadline)?;
        reject_present_local_attributes(context.root, &attribute_paths)?;
        check_cancel(context.cancel, context.deadline)?;
        Ok((view, source, target))
    })();
    snapshot.close()?;
    result
}

fn selection_attribute_paths(path: &str) -> Result<Vec<String>, GitError> {
    let mut paths = vec![".gitattributes".to_owned()];
    let mut parent = PathBuf::new();
    for part in Path::new(path)
        .parent()
        .into_iter()
        .flat_map(Path::components)
    {
        let Component::Normal(name) = part else {
            return Err(GitError::new(GitErrorCode::InvalidInput));
        };
        parent.push(name);
        if paths.len() >= 32 {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        let attributes = parent.join(".gitattributes");
        paths.push(
            attributes
                .to_str()
                .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?
                .to_owned(),
        );
    }
    Ok(paths)
}

fn reject_present_local_attributes(root: &File, paths: &[String]) -> Result<(), GitError> {
    for path in paths
        .iter()
        .map(String::as_str)
        .chain([".git/info/attributes"])
    {
        match openat2(
            root,
            path,
            OFlags::PATH | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
        ) {
            Ok(_) => return Err(selection_attributes_unsupported()),
            Err(rustix::io::Errno::NOENT) => (),
            Err(_) => return Err(selection_attributes_unsupported()),
        }
    }
    Ok(())
}

fn selection_attributes_unsupported() -> GitError {
    let mut error = GitError::new(GitErrorCode::InvalidInput);
    error.message = "A seleção parcial ainda não aceita arquivos de atributos Git locais.".into();
    error
}

fn compare_file(
    context: &Context<'_>,
    path: String,
    scope: GitComparisonScope,
) -> Result<GitResponse, GitError> {
    use super::{git_isolation, git_snapshot::GitSnapshot};
    validate_path(context.root, &path)?;
    let scratch = git_snapshot_scratch();
    let snapshot = GitSnapshot::create(context.root, &scratch, context.cancel, context.deadline)?;
    let result = (|| {
        snapshot.check_index_path(&path)?;
        let total = std::cell::Cell::new(0usize);
        let run = |args: git_isolation::Query<'_>| {
            let bytes =
                git_isolation::run(snapshot.git_dir(), args, context.cancel, context.deadline)?;
            let count = total.get().saturating_add(bytes.len());
            total.set(count);
            if count > OPERATION_QUEUE_LIMIT {
                return Err(GitError::new(GitErrorCode::LimitExceeded));
            }
            Ok(bytes)
        };
        let indexed = if snapshot.has_index() {
            run(git_isolation::Query::Index { path: &path })?
        } else {
            Vec::new()
        };
        let index = comparison_entry(&indexed, &path, snapshot.oid_len())?;
        let status = run(git_isolation::Query::StagedStatus)?;
        reject_comparison_renames(&status, &path)?;
        let blob = |oid: Option<String>| -> Result<GitComparisonSide, GitError> {
            match oid {
                None => Ok(GitComparisonSide {
                    state: "absent",
                    text: None,
                    revision: None,
                }),
                Some(oid) => {
                    let bytes = run(git_isolation::Query::Blob { oid: &oid })?;
                    comparison_side(bytes, Some(oid))
                }
            }
        };
        let (left, right) = match scope {
            GitComparisonScope::Staged => {
                let head = run(git_isolation::Query::Head);
                let original = match head {
                    Ok(bytes) => {
                        let oid = utf8(bytes)?.trim().to_owned();
                        validate_comparison_oid(&oid, snapshot.oid_len())?;
                        comparison_entry(
                            &run(git_isolation::Query::Tree {
                                commit: &oid,
                                path: &path,
                            })?,
                            &path,
                            snapshot.oid_len(),
                        )?
                    }
                    Err(error) if error.exit_code == Some(1) && snapshot.head_unborn() => None,
                    Err(error) => return Err(error),
                };
                (blob(original)?, blob(index)?)
            }
            GitComparisonScope::Unstaged => (blob(index)?, comparison_disk(context.root, &path)?),
        };
        snapshot.verify(context.root, context.cancel, context.deadline)?;
        if scope == GitComparisonScope::Unstaged && right != comparison_disk(context.root, &path)? {
            return Err(GitError::new(GitErrorCode::ToolFailed));
        }
        check_cancel(context.cancel, context.deadline)?;
        let response = GitResponse::FileComparison {
            path,
            scope,
            left,
            right,
        };
        if serde_json::to_vec(&response)
            .map_err(|_| GitError::new(GitErrorCode::Internal))?
            .len()
            > CONTROL_MESSAGE_LIMIT.saturating_sub(4096)
        {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        Ok(response)
    })();
    snapshot.close()?;
    result
}

fn reject_comparison_renames(status: &[u8], path: &str) -> Result<(), GitError> {
    let mut records = status
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty());
    while let Some(change) = records.next() {
        let name = records
            .next()
            .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
        if matches!(change.first(), Some(b'R' | b'C')) {
            let other = records
                .next()
                .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
            if name == path.as_bytes() || other == path.as_bytes() {
                return Err(GitError::new(GitErrorCode::InvalidInput));
            }
        }
    }
    Ok(())
}

fn comparison_entry_mode(entry: &[u8]) -> Result<u32, GitError> {
    match entry.split(|byte| *byte == b' ').next() {
        Some(b"100644") => Ok(0o100644),
        Some(b"100755") => Ok(0o100755),
        _ => Err(GitError::new(GitErrorCode::InvalidInput)),
    }
}

fn validate_comparison_oid(oid: &str, length: usize) -> Result<(), GitError> {
    if oid.len() != length || !oid.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    Ok(())
}

fn comparison_entry(bytes: &[u8], path: &str, oid_len: usize) -> Result<Option<String>, GitError> {
    let mut entries = bytes.split(|b| *b == 0).filter(|e| !e.is_empty());
    let Some(entry) = entries.next() else {
        return Ok(None);
    };
    if entries.next().is_some() {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    let tab = entry
        .iter()
        .position(|byte| *byte == b'\t')
        .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
    let (meta, name) = (&entry[..tab], &entry[tab + 1..]);
    if name != path.as_bytes() {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    let fields = std::str::from_utf8(meta)
        .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?
        .split(' ')
        .collect::<Vec<_>>();
    if fields.len() != 3 || !matches!(fields[0], "100644" | "100755") {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    let oid = if fields[1] == "blob" {
        fields[2]
    } else if fields[2] == "0" {
        fields[1]
    } else {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    };
    validate_comparison_oid(oid, oid_len)?;
    Ok(Some(oid.to_owned()))
}

fn comparison_side(
    bytes: Vec<u8>,
    revision: Option<String>,
) -> Result<GitComparisonSide, GitError> {
    if bytes.len() > CONTROL_MESSAGE_LIMIT || bytes.contains(&0) {
        return Err(GitError::new(if bytes.len() > CONTROL_MESSAGE_LIMIT {
            GitErrorCode::LimitExceeded
        } else {
            GitErrorCode::InvalidInput
        }));
    }
    Ok(GitComparisonSide {
        state: "present",
        text: Some(utf8(bytes)?),
        revision,
    })
}

fn comparison_disk(root: &File, path: &str) -> Result<GitComparisonSide, GitError> {
    let Some(state) = read_comparison_worktree(root, path)? else {
        return Ok(GitComparisonSide {
            state: "absent",
            text: None,
            revision: None,
        });
    };
    let revision = format!(
        "{}:{}:{}:{}:{}:{}:{}:{}:{}",
        state.dev,
        state.ino,
        state.mode,
        state.length,
        state.mtime,
        state.mtime_nsec,
        state.ctime,
        state.ctime_nsec,
        state
            .digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
    comparison_side(state.bytes, Some(revision))
}

/// A bounded read from a pinned regular file. File bytes must never be logged.
struct ComparisonWorktree {
    bytes: Vec<u8>,
    dev: u64,
    ino: u64,
    mode: u32,
    length: u64,
    mtime: i64,
    mtime_nsec: i64,
    ctime: i64,
    ctime_nsec: i64,
    digest: [u8; 32],
}

impl ComparisonWorktree {
    fn same_revision(&self, other: &Self) -> bool {
        self.dev == other.dev
            && self.ino == other.ino
            && self.mode == other.mode
            && self.length == other.length
            && self.mtime == other.mtime
            && self.mtime_nsec == other.mtime_nsec
            && self.ctime == other.ctime
            && self.ctime_nsec == other.ctime_nsec
            && self.digest == other.digest
            && self.bytes == other.bytes
    }
}

fn read_comparison_worktree(
    root: &File,
    path: &str,
) -> Result<Option<ComparisonWorktree>, GitError> {
    read_comparison_worktree_with(root, path, || {})
}

fn read_comparison_worktree_with(
    root: &File,
    path: &str,
    after_read: impl FnOnce(),
) -> Result<Option<ComparisonWorktree>, GitError> {
    validate_path(root, path)?;
    let fd = match openat2(
        root,
        path,
        OFlags::PATH | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
    ) {
        Ok(fd) => fd,
        Err(rustix::io::Errno::NOENT) => {
            return Ok(None);
        }
        Err(_) => return Err(GitError::new(GitErrorCode::InvalidInput)),
    };
    let file = File::from(fd);
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    let file = File::from(
        rustix::fs::openat(
            rustix_linux_procfs::proc_self_fd()
                .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?,
            rustix::path::DecInt::from_fd(&file),
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
        )
        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?,
    );
    let before = file
        .metadata()
        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
    let mut bytes = Vec::new();
    (&file)
        .take(CONTROL_MESSAGE_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
    let after = file
        .metadata()
        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
    let identity = |m: &fs::Metadata| {
        (
            m.dev(),
            m.ino(),
            m.mode(),
            m.len(),
            m.mtime(),
            m.mtime_nsec(),
            m.ctime(),
            m.ctime_nsec(),
        )
    };
    if identity(&before) != identity(&after) {
        return Err(GitError::new(GitErrorCode::ToolFailed));
    }
    after_read();
    let current = File::from(
        openat2(
            root,
            path,
            OFlags::PATH | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
        )
        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?,
    )
    .metadata()
    .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
    if identity(&after) != identity(&current) {
        return Err(GitError::new(GitErrorCode::ToolFailed));
    }
    Ok(Some(ComparisonWorktree {
        digest: sha256(&bytes),
        bytes,
        dev: after.dev(),
        ino: after.ino(),
        mode: after.mode(),
        length: after.len(),
        mtime: after.mtime(),
        mtime_nsec: after.mtime_nsec(),
        ctime: after.ctime(),
        ctime_nsec: after.ctime_nsec(),
    }))
}

impl Context<'_> {
    fn run(&self, args: &[&str]) -> Result<Vec<u8>, GitError> {
        self.run_configured(args, false, None, None, None, None, None)
    }

    fn run_allow_exit_code(
        &self,
        args: &[&str],
        allowed_exit_code: i32,
    ) -> Result<Vec<u8>, GitError> {
        self.run_configured(args, false, None, None, Some(allowed_exit_code), None, None)
    }

    fn run_with_hooks_disabled(&self, args: &[&str]) -> Result<Vec<u8>, GitError> {
        self.run_configured(args, true, None, None, None, None, None)
    }

    fn run_with_input(&self, args: &[&str], input: &[u8]) -> Result<Vec<u8>, GitError> {
        self.run_configured(args, false, Some(input), None, None, None, None)
    }

    fn run_with_index_and_input(
        &self,
        args: &[&str],
        index_file: &Path,
        input: &[u8],
    ) -> Result<Vec<u8>, GitError> {
        self.run_configured(args, false, Some(input), Some(index_file), None, None, None)
    }

    /// Runs a pull, push or global config read with the account's Git setup (ADR 022).
    fn run_network(
        &self,
        args: &[&str],
        network: Network,
        allowed_exit_code: Option<i32>,
    ) -> Result<Vec<u8>, GitError> {
        self.run_configured(
            args,
            false,
            None,
            None,
            allowed_exit_code,
            Some(network),
            None,
        )
    }

    fn run_commit(&self, message: &str) -> Result<Vec<u8>, GitError> {
        let mut identity = Vec::new();
        for key in [
            "user.name",
            "user.email",
            "user.useConfigOnly",
            "author.name",
            "author.email",
            "committer.name",
            "committer.email",
        ] {
            let raw = self.run_network(
                &["config", "--null", "--get", key],
                Network { strict_ssh: false },
                Some(1),
            )?;
            if raw.is_empty() {
                continue;
            }
            let value = raw
                .strip_suffix(&[0])
                .ok_or_else(|| GitError::new(GitErrorCode::InvalidInput))?;
            if value.len() > 4096
                || value.contains(&0)
                || value.contains(&b'\n')
                || value.contains(&b'\r')
            {
                return Err(GitError::new(GitErrorCode::InvalidInput));
            }
            identity.push((key, utf8(value.to_vec())?));
        }
        self.run_configured(
            &["commit", "--no-gpg-sign", "-m", message],
            false,
            None,
            None,
            None,
            None,
            Some(&identity),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn run_configured(
        &self,
        args: &[&str],
        hooks_disabled: bool,
        input: Option<&[u8]>,
        index_file: Option<&Path>,
        allowed_exit_code: Option<i32>,
        network: Option<Network>,
        identity: Option<&[(&str, String)]>,
    ) -> Result<Vec<u8>, GitError> {
        check_cancel(self.cancel, self.deadline)?;
        let mut command = Command::new("/usr/bin/git");
        if let Some(network) = network {
            command
                .args([
                    "--no-pager",
                    "--git-dir=.git",
                    "--work-tree=.",
                    "-c",
                    "core.editor=/bin/false",
                    "-c",
                    "commit.gpgSign=false",
                    "-c",
                    "merge.gpgSign=false",
                    "-c",
                    "submodule.recurse=false",
                ])
                .args(args)
                .current_dir(format!("/proc/self/fd/{}", self.root.as_raw_fd()))
                .env_clear()
                // The account environment carries the SSH agent, askpass and helper paths.
                .envs(
                    std::env::vars_os()
                        .filter(|(key, _)| !key.as_encoded_bytes().starts_with(b"GIT_")),
                )
                .env("LANG", "C.UTF-8")
                .env("GIT_TERMINAL_PROMPT", "0")
                .env("GIT_ALLOW_PROTOCOL", "ssh:https:file")
                .env("GIT_LFS_SKIP_SMUDGE", "1")
                .env("GIT_NO_REPLACE_OBJECTS", "1")
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .process_group(0);
            if network.strict_ssh {
                command.env("GIT_SSH_COMMAND", "ssh -o StrictHostKeyChecking=yes");
            }
            return self.collect(command, None, allowed_exit_code);
        }
        command.args([
            "--literal-pathspecs",
            "--no-pager",
            "--git-dir=.git",
            "--work-tree=.",
            "-c",
            "credential.helper=",
            "-c",
            "core.askPass=/bin/false",
            "-c",
            "core.editor=/bin/false",
            "-c",
            "commit.gpgSign=false",
            "-c",
            "merge.gpgSign=false",
            "-c",
            "submodule.recurse=false",
            "-c",
            "protocol.allow=never",
            "-c",
            "protocol.file.allow=always",
        ]);
        if hooks_disabled {
            command.args(["-c", "core.hooksPath=/dev/null"]);
        }
        command
            .args(args)
            .current_dir(format!("/proc/self/fd/{}", self.root.as_raw_fd()))
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LANG", "C.UTF-8")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_ALLOW_PROTOCOL", "file")
            .env("GIT_LFS_SKIP_SMUDGE", "1")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        if let Some(index_file) = index_file {
            command.env("GIT_INDEX_FILE", index_file);
        }
        if let Some(identity) = identity {
            command.env("GIT_CONFIG_COUNT", identity.len().to_string());
            for (index, (key, value)) in identity.iter().enumerate() {
                command.env(format!("GIT_CONFIG_KEY_{index}"), key);
                command.env(format!("GIT_CONFIG_VALUE_{index}"), value);
            }
        }
        self.collect(command, input, allowed_exit_code)
    }

    fn collect(
        &self,
        mut command: Command,
        input: Option<&[u8]>,
        allowed_exit_code: Option<i32>,
    ) -> Result<Vec<u8>, GitError> {
        let mut child = command.spawn().map_err(|error| {
            GitError::new(if error.kind() == io::ErrorKind::NotFound {
                GitErrorCode::ToolMissing
            } else {
                GitErrorCode::ToolFailed
            })
        })?;
        if let Some(input) = input {
            let input_result = child
                .stdin
                .take()
                .ok_or_else(|| GitError::new(GitErrorCode::Internal))
                .and_then(|mut stdin| {
                    stdin
                        .write_all(input)
                        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))
                });
            if let Err(error) = input_result {
                terminate_process_group(&mut child)
                    .map_err(|_| GitError::new(GitErrorCode::CleanupFailed))?;
                return Err(error);
            }
        }
        let result = (|| {
            let mut stdout = child
                .stdout
                .take()
                .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
            let mut stderr = child
                .stderr
                .take()
                .ok_or_else(|| GitError::new(GitErrorCode::Internal))?;
            set_nonblocking(&stdout)?;
            set_nonblocking(&stderr)?;
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let (mut out_end, mut err_end) = (false, false);
            let mut status = None;
            loop {
                check_cancel(self.cancel, self.deadline)?;
                out_end |= read_pipe(&mut stdout, &mut out, err.len())?;
                err_end |= read_pipe(&mut stderr, &mut err, out.len())?;
                if status.is_none() {
                    status = child
                        .try_wait()
                        .map_err(|_| GitError::new(GitErrorCode::ToolFailed))?;
                }
                if let Some(status) = status
                    && out_end
                    && err_end
                {
                    if status.success()
                        || allowed_exit_code.is_some_and(|code| status.code() == Some(code))
                    {
                        return Ok(out);
                    }
                    let mut error = GitError::new(GitErrorCode::ToolFailed);
                    error.exit_code = status.code();
                    let diagnostic = if err.is_empty() { &out } else { &err };
                    if !diagnostic.is_empty() {
                        let redacted = redact_text(&String::from_utf8_lossy(diagnostic));
                        let mut chars = redacted.chars();
                        error.message = chars.by_ref().take(8192).collect();
                        if chars.next().is_some() {
                            error
                                .message
                                .push_str("\n[diagnóstico limitado a 8192 caracteres]");
                        }
                    }
                    return Err(error);
                }
                thread::sleep(POLL);
            }
        })();
        // Always confirm group cleanup, including background descendants of hooks.
        terminate_process_group(&mut child)
            .map_err(|_| GitError::new(GitErrorCode::CleanupFailed))?;
        result
    }
}

fn set_nonblocking(pipe: &impl AsFd) -> Result<(), GitError> {
    let flags = fcntl_getfl(pipe).map_err(|_| GitError::new(GitErrorCode::Internal))?;
    fcntl_setfl(pipe, flags | OFlags::NONBLOCK).map_err(|_| GitError::new(GitErrorCode::Internal))
}

fn read_pipe(
    reader: &mut impl Read,
    bytes: &mut Vec<u8>,
    other_len: usize,
) -> Result<bool, GitError> {
    // Bound each turn so intense stdout cannot starve stderr, cancellation or the deadline.
    for _ in 0..16 {
        let mut chunk = [0; 8192];
        match reader.read(&mut chunk) {
            Ok(0) => return Ok(true),
            Ok(length) => {
                if bytes.len() + other_len + length > OPERATION_QUEUE_LIMIT {
                    return Err(GitError::new(GitErrorCode::LimitExceeded));
                }
                bytes.extend_from_slice(&chunk[..length]);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(false),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(GitError::new(GitErrorCode::ToolFailed)),
        }
    }
    Ok(false)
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
fn utf8(bytes: Vec<u8>) -> Result<String, GitError> {
    String::from_utf8(bytes).map_err(|_| GitError::new(GitErrorCode::InvalidInput))
}

fn validate_path(root: &File, path: &str) -> Result<(), GitError> {
    let path = Path::new(path);
    if path.as_os_str().is_empty()
        || path.as_os_str().as_encoded_bytes().contains(&0)
        || path.as_os_str().as_encoded_bytes().starts_with(b":")
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        || path.components().any(|c| c.as_os_str() == ".git")
    {
        return Err(GitError::new(GitErrorCode::InvalidInput));
    }
    let flags = ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV;
    match openat2(
        root,
        path,
        OFlags::PATH | OFlags::CLOEXEC,
        Mode::empty(),
        flags,
    ) {
        Ok(fd) => {
            let file = File::from(fd);
            if !file.metadata().is_ok_and(|m| m.is_file()) {
                return Err(GitError::new(GitErrorCode::InvalidInput));
            }
        }
        // Deleted tracked files must still be stageable; pin/check their existing parent.
        Err(rustix::io::Errno::NOENT) => {
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            openat2(
                root,
                parent,
                OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
                flags,
            )
            .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?;
        }
        Err(_) => return Err(GitError::new(GitErrorCode::InvalidInput)),
    }
    Ok(())
}

fn parse_status(bytes: &[u8]) -> Result<Vec<GitStatusEntry>, GitError> {
    let mut fields = bytes.split(|byte| *byte == 0);
    let mut entries = Vec::new();
    while let Some(record) = fields.next() {
        if record.is_empty() {
            continue;
        }
        if record.len() < 4 || record[2] != b' ' {
            return Err(GitError::new(GitErrorCode::ToolFailed));
        }
        let index = record[0] as char;
        let worktree = record[1] as char;
        let path = utf8(record[3..].to_vec())?;
        let original_path = if matches!(index, 'R' | 'C') || matches!(worktree, 'R' | 'C') {
            Some(utf8(
                fields
                    .next()
                    .filter(|field| !field.is_empty())
                    .ok_or_else(|| GitError::new(GitErrorCode::ToolFailed))?
                    .to_vec(),
            )?)
        } else {
            None
        };
        entries.push(GitStatusEntry {
            index,
            worktree,
            path,
            original_path,
        });
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    #[test]
    fn fetch_destination_accepts_plain_https_ssh_and_file() {
        use super::validate_fetch_requested_url;

        for destination in [
            b"https://example.invalid/repo.git\n".as_slice(),
            b"ssh://git@example.invalid/repo.git\n",
            b"git@example.invalid:team/repo.git\n",
            b"file:///tmp/demo.git\n",
            b"/tmp/demo.git\n",
        ] {
            assert!(validate_fetch_requested_url(destination).is_ok());
        }
    }

    #[test]
    fn fetch_destination_rejects_hidden_credentials_ambiguous_urls_and_extra_lines() {
        use super::validate_fetch_requested_url;

        for (case, destination) in [
            b"https://user:secret@example.invalid/repo.git\n".as_slice(),
            b"https://@example.invalid/repo.git\n",
            b"https://user%40name:secret%3Avalue@example.invalid/repo.git\n",
            b"https://example.invalid/repo.git?\n",
            b"https://example.invalid/repo.git#\n",
            b"https:///repo.git\n",
            b"https://example.invalid:bad/repo.git\n",
            b"https://example.invalid\\@other.invalid/repo.git\n",
            b"https://example.invalid/repo.git extra\n",
            b"ssh://git:secret@example.invalid/repo.git\n",
            b"ssh://git:@example.invalid/repo.git\n",
            b"ssh://git%3Asecret@example.invalid/repo.git\n",
            b"https://example.invalid/repo.git\nhttps://other.invalid/repo.git\n",
            b"https://example.invalid/repo.git\r\n",
            b"\n",
            b"",
        ]
        .into_iter()
        .enumerate()
        {
            let error = match validate_fetch_requested_url(destination) {
                Err(error) => error,
                Ok(()) => panic!("destination case {case} was accepted"),
            };
            let diagnostic = format!("{error:?}");
            assert!(!diagnostic.contains("secret"));
            assert!(!diagnostic.contains("example.invalid"));
        }
    }

    #[test]
    fn fetch_local_config_rejects_incomplete_or_empty_keys_without_values_in_errors() {
        use super::validate_fetch_local_config;

        for config in [
            b"core.bare\nfalse".as_slice(),
            b"core.bare\nfalse\0\0",
            b"\nvalue\0",
            b"core.\tbad\nvalue\0",
            b"credential.\xff.helper\nprivate-value\0",
        ] {
            let error = validate_fetch_local_config(config).unwrap_err();
            assert!(!format!("{error:?}").contains("value"));
        }
        assert!(validate_fetch_local_config(b"arp.flag\0").is_ok());
        assert!(validate_fetch_local_config(b"arp.repeat\none\0arp.repeat\ntwo\0").is_ok());
        assert!(validate_fetch_local_config(b"arp.\xc3\xa9quipe.field\nok\0").is_ok());
        assert!(validate_fetch_local_config(b"arp.multiline\nfirst\nsecond\0").is_ok());
    }

    #[test]
    fn fetch_local_config_rejects_unsafe_keys_without_including_values() {
        use super::validate_fetch_local_config;

        for key in [
            "include.path",
            "includeif.gitdir:/tmp/.path",
            "core.sshcommand",
            "remote.origin.uploadpack",
            "remote.origin.proxy",
            "fetch.bundleuri",
        ] {
            let config = format!("{key}\nprivate-value\0");
            let error = validate_fetch_local_config(config.as_bytes()).unwrap_err();
            assert!(!format!("{error:?}").contains("private-value"));
        }
    }
    use super::*;

    #[test]
    fn selection_attribute_paths_are_bounded_and_do_not_escape() {
        let max_path = format!("{}file.txt", "dir/".repeat(31));
        assert_eq!(selection_attribute_paths(&max_path).unwrap().len(), 32);
        let too_deep = format!("{}file.txt", "dir/".repeat(32));
        assert_eq!(
            selection_attribute_paths(&too_deep).unwrap_err().code,
            GitErrorCode::LimitExceeded
        );
        assert_eq!(
            selection_attribute_paths("dir/../file.txt")
                .unwrap_err()
                .code,
            GitErrorCode::InvalidInput
        );
    }

    #[test]
    fn internal_selection_candidate_binds_real_revisions_and_remains_read_only() {
        use crate::services::git_selection::SelectionSessionError;

        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let path = repo.join("file.txt");
        fs::write(&path, b"new content\n").unwrap();
        let index_before = fs::read(repo.join(".git/index")).unwrap();
        let head_before = fs::read(repo.join(".git/HEAD")).unwrap();
        let git_metadata = fs::metadata(repo.join(".git")).unwrap();
        let file_metadata = fs::metadata(&path).unwrap();
        let response = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::PrepareSelectionInternal {
                    path: "file.txt".into(),
                    scope: GitComparisonScope::Unstaged,
                },
                &AtomicBool::new(false),
            )
            .unwrap();
        assert!(serde_json::to_vec(&response).is_err());
        assert!(!format!("{response:?}").contains("new content"));
        let GitResponse::SelectionCandidateInternal { candidate } = response else {
            panic!("expected internal selection candidate");
        };
        let InternalSelectionCandidate {
            session,
            owner,
            view,
            edits,
        } = *candidate;
        assert_eq!(view.git_directory, (git_metadata.dev(), git_metadata.ino()));
        assert_eq!(
            view.file_identity,
            (file_metadata.dev(), file_metadata.ino())
        );
        assert_eq!(view.head_reference_digest, sha256(&head_before));
        assert_eq!(view.index_digest, sha256(&index_before));
        assert_eq!(view.worktree_digest, sha256(b"new content\n"));
        assert_eq!(view.policy_digest, None);
        let ids = edits.iter().map(|edit| edit.id.clone()).collect::<Vec<_>>();
        let mut sessions = fixture.service.selections.lock().unwrap();
        let (preview, text) = sessions.prepare(&session, &owner, &view, &ids).unwrap();
        assert_eq!(text, b"new content\n");
        assert_eq!(
            sessions.take_confirmed_preview(&session, &owner, &view, &preview),
            Err(SelectionSessionError::UnverifiedPolicy)
        );
        assert_eq!(fs::read(repo.join(".git/index")).unwrap(), index_before);
        assert_eq!(fs::read(path).unwrap(), b"new content\n");
        assert!(
            serde_json::from_value::<GitRequest>(serde_json::json!({
                "type": "prepareSelectionInternal", "path": "file.txt", "scope": "unstaged"
            }))
            .is_err()
        );
    }

    #[test]
    fn internal_selection_preview_rechecks_real_file_and_is_not_exposed_to_ipc() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let path = repo.join("file.txt");
        fs::write(&path, b"candidate\n").unwrap();
        let index_before = fs::read(repo.join(".git/index")).unwrap();
        let request = GitRequest::PrepareSelectionInternal {
            path: "file.txt".into(),
            scope: GitComparisonScope::Unstaged,
        };
        let candidate = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                request,
                &AtomicBool::new(false),
            )
            .unwrap();
        let GitResponse::SelectionCandidateInternal { candidate } = candidate else {
            panic!("expected candidate")
        };
        let ids = candidate
            .edits
            .iter()
            .map(|edit| edit.id.clone())
            .collect::<Vec<_>>();
        let session = candidate.session.clone();
        let request = || GitRequest::PreviewSelectionInternal {
            session: session.clone(),
            selected: ids.clone(),
        };
        let preview = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                request(),
                &AtomicBool::new(false),
            )
            .unwrap();
        assert!(serde_json::to_vec(&preview).is_err());
        let GitResponse::SelectionPreviewInternal { preview } = preview else {
            panic!("expected preview")
        };
        assert_eq!(preview.bytes, b"candidate\n");
        assert!(!format!("{preview:?}").contains("candidate"));
        fs::write(&path, b"changed after preview\n").unwrap();
        assert_eq!(
            fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    request(),
                    &AtomicBool::new(false)
                )
                .unwrap_err()
                .code,
            GitErrorCode::Stale
        );
        assert_eq!(fs::read(path).unwrap(), b"changed after preview\n");
        assert_eq!(fs::read(repo.join(".git/index")).unwrap(), index_before);
        assert!(
            serde_json::from_value::<GitRequest>(serde_json::json!({
                "type": "previewSelectionInternal", "session": session, "selected": ids
            }))
            .is_err()
        );
    }

    #[test]
    fn internal_selection_preview_rejects_index_or_head_reference_changes() {
        for change in ["index", "head"] {
            let fixture = ConflictRecoveryFixture::new();
            let repo = fixture.root.join("repo");
            fs::write(repo.join("file.txt"), b"candidate\n").unwrap();
            let candidate = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::PrepareSelectionInternal {
                        path: "file.txt".into(),
                        scope: GitComparisonScope::Unstaged,
                    },
                    &AtomicBool::new(false),
                )
                .unwrap();
            let GitResponse::SelectionCandidateInternal { candidate } = candidate else {
                panic!("expected candidate")
            };
            let ids = candidate
                .edits
                .iter()
                .map(|edit| edit.id.clone())
                .collect::<Vec<_>>();
            let arguments: &[&str] = if change == "index" {
                &["add", "--", "file.txt"]
            } else {
                &["switch", "-c", "same-commit"]
            };
            let output = Command::new("/usr/bin/git")
                .args(["-C", repo.to_str().unwrap()])
                .args(arguments)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(output.status.success(), "fixture Git command failed");
            let index = fs::read(repo.join(".git/index")).unwrap();
            let file = fs::read(repo.join("file.txt")).unwrap();
            let error = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::PreviewSelectionInternal {
                        session: candidate.session,
                        selected: ids,
                    },
                    &AtomicBool::new(false),
                )
                .unwrap_err();
            assert_eq!(error.code, GitErrorCode::Stale, "{change}");
            assert_eq!(fs::read(repo.join(".git/index")).unwrap(), index);
            assert_eq!(fs::read(repo.join("file.txt")).unwrap(), file);
        }
    }

    #[test]
    fn internal_selection_preview_rejects_a_new_trust_grant() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        fs::write(repo.join("file.txt"), b"candidate\n").unwrap();
        let response = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::PrepareSelectionInternal {
                    path: "file.txt".into(),
                    scope: GitComparisonScope::Unstaged,
                },
                &AtomicBool::new(false),
            )
            .unwrap();
        let GitResponse::SelectionCandidateInternal { candidate } = response else {
            panic!("expected candidate")
        };
        let ids = candidate
            .edits
            .iter()
            .map(|edit| edit.id.clone())
            .collect::<Vec<_>>();
        fixture
            .registry
            .set_trust("main", fixture.workspace.id(), WorkspaceTrust::Untrusted)
            .unwrap();
        fixture
            .registry
            .set_trust("main", fixture.workspace.id(), WorkspaceTrust::Trusted)
            .unwrap();
        let request = || GitRequest::PreviewSelectionInternal {
            session: candidate.session.clone(),
            selected: ids.clone(),
        };
        assert_eq!(
            fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    request(),
                    &AtomicBool::new(false)
                )
                .unwrap_err()
                .code,
            GitErrorCode::Stale
        );
        assert_eq!(
            fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    request(),
                    &AtomicBool::new(false)
                )
                .unwrap_err()
                .code,
            GitErrorCode::Unauthorized
        );
    }

    #[test]
    fn internal_selection_for_staged_changes_previews_unstage_without_writing() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let path = repo.join("file.txt");
        fs::write(&path, b"staged content\n").unwrap();
        let output = Command::new("/usr/bin/git")
            .args(["-C", repo.to_str().unwrap(), "add", "--", "file.txt"])
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(output.status.success());
        fs::write(&path, b"unstaged content\n").unwrap();
        let index_before = fs::read(repo.join(".git/index")).unwrap();
        let response = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::PrepareSelectionInternal {
                    path: "file.txt".into(),
                    scope: GitComparisonScope::Staged,
                },
                &AtomicBool::new(false),
            )
            .unwrap();
        let GitResponse::SelectionCandidateInternal { candidate } = response else {
            panic!("expected internal selection candidate");
        };
        let InternalSelectionCandidate {
            session,
            owner,
            view,
            edits,
        } = *candidate;
        let ids = edits.iter().map(|edit| edit.id.clone()).collect::<Vec<_>>();
        let (_, preview) = fixture
            .service
            .selections
            .lock()
            .unwrap()
            .prepare(&session, &owner, &view, &ids)
            .unwrap();
        assert_eq!(preview, b"old content\n");
        assert_eq!(fs::read(repo.join(".git/index")).unwrap(), index_before);
        assert_eq!(fs::read(path).unwrap(), b"unstaged content\n");
    }

    #[test]
    fn internal_selection_supports_sha256_fixture_without_writing() {
        use crate::core::workspace::WorkspaceTarget;

        struct Fixture(PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) {
                fs::remove_dir_all(&self.0).expect("remove disposable fixture");
            }
        }
        let fixture = Fixture(
            std::env::temp_dir().join(format!("arp-select-sha256-{}", uuid::Uuid::new_v4())),
        );
        fs::create_dir(&fixture.0).unwrap();
        let git = |args: &[&str]| {
            let output = Command::new("/usr/bin/git")
                .args(args)
                .current_dir(&fixture.0)
                .env_clear()
                .env("PATH", "/usr/bin:/bin")
                .env("HOME", &fixture.0)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_AUTHOR_NAME", "ArP fixture")
                .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
                .env("GIT_COMMITTER_NAME", "ArP fixture")
                .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
                .output()
                .unwrap();
            assert!(output.status.success(), "fixture Git command failed");
        };
        git(&[
            "init",
            "--initial-branch=main",
            "--template=",
            "--object-format=sha256",
        ]);
        fs::write(fixture.0.join("file.txt"), b"old\n").unwrap();
        git(&["add", "file.txt"]);
        git(&["commit", "-m", "fixture"]);
        fs::write(fixture.0.join("file.txt"), b"new\n").unwrap();
        let index_before = fs::read(fixture.0.join(".git/index")).unwrap();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open(
                "main",
                fixture.0.clone(),
                WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        registry
            .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
            .unwrap();
        let response = GitService::default()
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::PrepareSelectionInternal {
                    path: "file.txt".into(),
                    scope: GitComparisonScope::Unstaged,
                },
                &AtomicBool::new(false),
            )
            .unwrap();
        let GitResponse::SelectionCandidateInternal { candidate } = response else {
            panic!("expected candidate")
        };
        assert_eq!(candidate.view.head.as_ref().unwrap().len(), 64);
        assert_eq!(candidate.view.policy_digest, None);
        assert_eq!(
            fs::read(fixture.0.join(".git/index")).unwrap(),
            index_before
        );
        assert_eq!(fs::read(fixture.0.join("file.txt")).unwrap(), b"new\n");
    }

    #[test]
    fn internal_selection_refuses_wrong_window_untrusted_workspace_and_symlink() {
        use crate::core::workspace::WorkspaceTrust;
        use std::os::unix::fs::symlink;

        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let request = || GitRequest::PrepareSelectionInternal {
            path: "file.txt".into(),
            scope: GitComparisonScope::Unstaged,
        };
        assert_eq!(
            fixture
                .service
                .execute(
                    &fixture.registry,
                    "other",
                    fixture.workspace.id(),
                    request(),
                    &AtomicBool::new(false)
                )
                .unwrap_err()
                .code,
            GitErrorCode::Unauthorized
        );
        fixture
            .registry
            .set_trust("main", fixture.workspace.id(), WorkspaceTrust::Untrusted)
            .unwrap();
        assert_eq!(
            fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    request(),
                    &AtomicBool::new(false)
                )
                .unwrap_err()
                .code,
            GitErrorCode::Untrusted
        );
        fixture
            .registry
            .set_trust("main", fixture.workspace.id(), WorkspaceTrust::Trusted)
            .unwrap();
        let sentinel = fixture.root.join("selection-outside");
        fs::write(&sentinel, b"outside fixture").unwrap();
        fs::remove_file(repo.join("file.txt")).unwrap();
        symlink(&sentinel, repo.join("file.txt")).unwrap();
        assert!(
            fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    request(),
                    &AtomicBool::new(false)
                )
                .is_err()
        );
        assert_eq!(fs::read(sentinel).unwrap(), b"outside fixture");
    }

    #[test]
    fn internal_selection_refuses_oversized_new_or_mode_changed_files_and_cancellation() {
        use std::os::unix::fs::PermissionsExt;

        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let request = |path: &str| GitRequest::PrepareSelectionInternal {
            path: path.into(),
            scope: GitComparisonScope::Unstaged,
        };
        let run = |path: &str, cancelled: &AtomicBool| {
            fixture.service.execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                request(path),
                cancelled,
            )
        };
        let cancelled = AtomicBool::new(true);
        assert_eq!(
            run("file.txt", &cancelled).unwrap_err().code,
            GitErrorCode::Cancelled
        );
        let cancelled = AtomicBool::new(false);
        fs::write(repo.join("file.txt"), vec![b'a'; 128 * 1024 + 1]).unwrap();
        assert_eq!(
            run("file.txt", &cancelled).unwrap_err().code,
            GitErrorCode::LimitExceeded
        );
        fs::write(repo.join("file.txt"), b"changed\n").unwrap();
        fs::set_permissions(repo.join("file.txt"), fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            run("file.txt", &cancelled).unwrap_err().code,
            GitErrorCode::InvalidInput
        );
        fs::write(repo.join("new.txt"), b"new file\n").unwrap();
        let result = Command::new("/usr/bin/git")
            .args(["-C", repo.to_str().unwrap(), "add", "--", "new.txt"])
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(result.status.success());
        assert_eq!(
            run("new.txt", &cancelled).unwrap_err().code,
            GitErrorCode::InvalidInput
        );
        assert_eq!(fs::read(repo.join("new.txt")).unwrap(), b"new file\n");
    }

    #[test]
    fn internal_selection_refuses_special_index_flags() {
        for flag in ["--assume-unchanged", "--skip-worktree"] {
            let fixture = ConflictRecoveryFixture::new();
            let repo = fixture.root.join("repo");
            fs::write(repo.join("file.txt"), b"candidate\n").unwrap();
            let output = Command::new("/usr/bin/git")
                .args([
                    "-C",
                    repo.to_str().unwrap(),
                    "update-index",
                    flag,
                    "--",
                    "file.txt",
                ])
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(output.status.success());
            let index = fs::read(repo.join(".git/index")).unwrap();
            let error = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::PrepareSelectionInternal {
                        path: "file.txt".into(),
                        scope: GitComparisonScope::Unstaged,
                    },
                    &AtomicBool::new(false),
                )
                .unwrap_err();
            assert_eq!(error.code, GitErrorCode::InvalidInput, "{flag}");
            assert_eq!(fs::read(repo.join(".git/index")).unwrap(), index);
            assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"candidate\n");
        }
    }

    #[test]
    fn internal_selection_refuses_worktree_indexed_and_repository_info_attributes() {
        use std::os::unix::fs::symlink;

        for scenario in ["worktree", "index-only", "head-only", "info", "symlink"] {
            let fixture = ConflictRecoveryFixture::new();
            let repo = fixture.root.join("repo");
            fs::write(repo.join("file.txt"), b"candidate\n").unwrap();
            let attributes = repo.join(".gitattributes");
            match scenario {
                "worktree" => fs::write(&attributes, b"file.txt -text\n").unwrap(),
                "index-only" => {
                    fs::write(&attributes, b"file.txt -text\n").unwrap();
                    let output = Command::new("/usr/bin/git")
                        .args(["-C", repo.to_str().unwrap(), "add", "--", ".gitattributes"])
                        .env("GIT_CONFIG_NOSYSTEM", "1")
                        .env("GIT_CONFIG_GLOBAL", "/dev/null")
                        .output()
                        .unwrap();
                    assert!(output.status.success());
                    fs::remove_file(&attributes).unwrap();
                }
                "head-only" => {
                    fs::write(&attributes, b"file.txt -text\n").unwrap();
                    for arguments in [
                        &["add", "--", ".gitattributes"][..],
                        &["commit", "-m", "attributes fixture"][..],
                        &["rm", "--", ".gitattributes"][..],
                    ] {
                        let output = Command::new("/usr/bin/git")
                            .args(["-C", repo.to_str().unwrap()])
                            .args(arguments)
                            .env("GIT_CONFIG_NOSYSTEM", "1")
                            .env("GIT_CONFIG_GLOBAL", "/dev/null")
                            .output()
                            .unwrap();
                        assert!(output.status.success());
                    }
                }
                "info" => {
                    fs::write(repo.join(".git/info/attributes"), b"file.txt -text\n").unwrap()
                }
                "symlink" => {
                    let outside = fixture.root.join("attribute-sentinel");
                    fs::write(&outside, b"fixture sentinel").unwrap();
                    symlink(outside, &attributes).unwrap();
                }
                _ => unreachable!(),
            }
            let index = fs::read(repo.join(".git/index")).unwrap();
            let error = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::PrepareSelectionInternal {
                        path: "file.txt".into(),
                        scope: GitComparisonScope::Unstaged,
                    },
                    &AtomicBool::new(false),
                )
                .unwrap_err();
            assert_eq!(error.code, GitErrorCode::InvalidInput, "{scenario}");
            assert_eq!(fs::read(repo.join(".git/index")).unwrap(), index);
            assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"candidate\n");
        }
    }

    #[test]
    fn internal_selection_refuses_attributes_in_the_selected_files_parent() {
        for scenario in ["worktree", "index-only", "head-only"] {
            let fixture = ConflictRecoveryFixture::new();
            let repo = fixture.root.join("repo");
            let directory = repo.join("nested");
            fs::create_dir(&directory).unwrap();
            let file = directory.join("file.txt");
            fs::write(&file, b"base\n").unwrap();
            let git = |args: &[&str]| {
                let output = Command::new("/usr/bin/git")
                    .args(["-C", repo.to_str().unwrap()])
                    .args(args)
                    .env("GIT_CONFIG_NOSYSTEM", "1")
                    .env("GIT_CONFIG_GLOBAL", "/dev/null")
                    .output()
                    .unwrap();
                assert!(output.status.success(), "fixture Git command failed");
            };
            git(&["add", "--", "nested/file.txt"]);
            git(&["commit", "-m", "nested fixture"]);
            fs::write(&file, b"candidate\n").unwrap();
            let attributes = directory.join(".gitattributes");
            fs::write(&attributes, b"file.txt -text\n").unwrap();
            if scenario != "worktree" {
                git(&["add", "--", "nested/.gitattributes"]);
                if scenario == "head-only" {
                    git(&["commit", "-m", "attributes fixture"]);
                    git(&["rm", "--", "nested/.gitattributes"]);
                } else {
                    fs::remove_file(&attributes).unwrap();
                }
            }
            let index = fs::read(repo.join(".git/index")).unwrap();
            let error = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::PrepareSelectionInternal {
                        path: "nested/file.txt".into(),
                        scope: GitComparisonScope::Unstaged,
                    },
                    &AtomicBool::new(false),
                )
                .unwrap_err();
            assert_eq!(error.code, GitErrorCode::InvalidInput, "{scenario}");
            assert_eq!(fs::read(repo.join(".git/index")).unwrap(), index);
            assert_eq!(fs::read(file).unwrap(), b"candidate\n");
        }
    }

    #[test]
    fn selection_worktree_snapshot_detects_content_mode_and_path_replacement() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let root = File::open(&repo).unwrap();
        let path = repo.join("file.txt");
        let original = read_comparison_worktree(&root, "file.txt")
            .unwrap()
            .unwrap();
        assert_eq!(original.bytes, b"old content\n");
        fs::write(&path, b"changed content\n").unwrap();
        let changed = read_comparison_worktree(&root, "file.txt")
            .unwrap()
            .unwrap();
        assert_ne!(original.digest, changed.digest);
        assert_eq!((original.dev, original.ino), (changed.dev, changed.ino));
        let revision_before_mode = comparison_disk(&root, "file.txt").unwrap().revision;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        let changed_mode = read_comparison_worktree(&root, "file.txt")
            .unwrap()
            .unwrap();
        assert_ne!(changed.mode, changed_mode.mode);
        assert_ne!(
            comparison_disk(&root, "file.txt").unwrap().revision,
            revision_before_mode
        );
        let replacement = repo.join("replacement.txt");
        fs::write(&replacement, b"changed content\n").unwrap();
        fs::set_permissions(&replacement, fs::Permissions::from_mode(0o755)).unwrap();
        fs::rename(&replacement, &path).unwrap();
        let replaced = read_comparison_worktree(&root, "file.txt")
            .unwrap()
            .unwrap();
        assert_eq!(changed_mode.digest, replaced.digest);
        assert_ne!(
            (changed_mode.dev, changed_mode.ino),
            (replaced.dev, replaced.ino)
        );
        let sentinel = fixture.root.join("outside-sentinel");
        fs::write(&sentinel, b"outside fixture").unwrap();
        fs::remove_file(&path).unwrap();
        symlink(&sentinel, &path).unwrap();
        assert!(read_comparison_worktree(&root, "file.txt").is_err());
        assert_eq!(fs::read(sentinel).unwrap(), b"outside fixture");
    }

    #[test]
    fn selection_worktree_snapshot_rejects_path_replaced_during_read() {
        use std::os::unix::fs::symlink;

        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let root = File::open(&repo).unwrap();
        let replacement = repo.join("replacement.txt");
        let path = repo.join("file.txt");
        fs::write(&replacement, b"replacement\n").unwrap();
        let error = read_comparison_worktree_with(&root, "file.txt", || {
            fs::rename(&replacement, &path).unwrap();
        })
        .err()
        .expect("replaced path must be rejected");
        assert_eq!(error.code, GitErrorCode::ToolFailed);
        assert_eq!(fs::read(&path).unwrap(), b"replacement\n");
        let sentinel = fixture.root.join("outside-sentinel");
        fs::write(&sentinel, b"private fixture").unwrap();
        let error = read_comparison_worktree_with(&root, "file.txt", || {
            fs::remove_file(&path).unwrap();
            symlink(&sentinel, &path).unwrap();
        })
        .err()
        .expect("replacement symlink must be rejected");
        assert_eq!(error.code, GitErrorCode::ToolFailed);
        assert_eq!(fs::read(sentinel).unwrap(), b"private fixture");
    }

    #[test]
    fn index_commit_refuses_replaced_lock_and_preserves_the_existing_index() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let root = File::open(&repo).unwrap();
        let index_path = repo.join(".git/index");
        let lock_path = repo.join(".git/index.lock");
        let before = fs::read(&index_path).unwrap();
        let lock = create_index_lock(&root, b"our disposable lock", 0o600).unwrap();
        fs::remove_file(&lock_path).unwrap();
        fs::write(&lock_path, b"another process lock").unwrap();
        assert_eq!(
            commit_index_lock(&root, lock).unwrap_err().code,
            GitErrorCode::Stale
        );
        assert_eq!(fs::read(&index_path).unwrap(), before);
        assert_eq!(fs::read(&lock_path).unwrap(), b"another process lock");
    }

    #[test]
    fn index_commit_refuses_an_aliased_lock() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let root = File::open(&repo).unwrap();
        let index_path = repo.join(".git/index");
        let lock_path = repo.join(".git/index.lock");
        let before = fs::read(&index_path).unwrap();
        let lock = create_index_lock(&root, b"our disposable lock", 0o600).unwrap();
        fs::hard_link(&lock_path, repo.join(".git/index.lock-alias")).unwrap();
        assert_eq!(
            commit_index_lock(&root, lock).unwrap_err().code,
            GitErrorCode::Stale
        );
        assert_eq!(fs::read(&index_path).unwrap(), before);
        assert_eq!(fs::read(&lock_path).unwrap(), b"our disposable lock");
    }

    #[test]
    fn forgetting_a_workspace_removes_its_partial_selection_sessions() {
        use crate::services::git_selection::{
            SelectionOwner, SelectionPlan, SelectionSessionError, SelectionView,
        };
        let workspace: WorkspaceId =
            serde_json::from_value(serde_json::json!(uuid::Uuid::new_v4())).unwrap();
        let owner = SelectionOwner {
            window: "main".into(),
            workspace,
            trust_generation: 1,
        };
        let view = SelectionView {
            repository: (1, 2),
            git_directory: (1, 3),
            path_digest: [1; 32],
            file_identity: (1, 4),
            file_mode: 0o100644,
            file_times: (1, 2, 3, 4),
            head: Some("a".repeat(40)),
            head_reference_digest: [2; 32],
            index_digest: [3; 32],
            worktree_digest: [4; 32],
            source_content_digest: [6; 32],
            target_content_digest: [7; 32],
            policy_digest: Some([5; 32]),
            scope: GitComparisonScope::Unstaged,
        };
        let service = GitService::default();
        let token = service
            .selections
            .lock()
            .unwrap()
            .create(
                owner.clone(),
                view.clone(),
                SelectionPlan::new(b"a", b"b").unwrap(),
            )
            .unwrap();
        service.forget_workspace(workspace).unwrap();
        assert_eq!(
            service
                .selections
                .lock()
                .unwrap()
                .prepare(&token, &owner, &view, &[]),
            Err(SelectionSessionError::Unauthorized)
        );
    }

    #[test]
    fn fetch_rechecks_branch_after_authorization_before_network() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let run = |args: &[&str]| {
            let output = Command::new("/usr/bin/git")
                .args(["-C", repo.to_str().unwrap()])
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        run(&[
            "remote",
            "add",
            "origin",
            fixture.root.join("absent.git").to_str().unwrap(),
        ]);
        run(&["config", "branch.main.remote", "origin"]);
        run(&["config", "branch.main.merge", "refs/heads/main"]);
        run(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        run(&["branch", "other"]);
        let root = File::open(&repo).unwrap();
        let cancelled = AtomicBool::new(false);
        let context = Context {
            root: &root,
            cancel: &cancelled,
            deadline: Instant::now() + Duration::from_secs(10),
            remote: None,
        };
        let error = fetch_upstream(&context, || {
            run(&["symbolic-ref", "HEAD", "refs/heads/other"]);
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.code, GitErrorCode::Stale);
        assert!(!error.may_have_changed);
    }

    #[test]
    fn fetch_rechecks_local_config_after_authorization_before_network() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let run = |args: &[&str]| {
            let output = Command::new("/usr/bin/git")
                .args(["-C", repo.to_str().unwrap()])
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        run(&[
            "remote",
            "add",
            "origin",
            fixture.root.join("absent.git").to_str().unwrap(),
        ]);
        run(&["config", "branch.main.remote", "origin"]);
        run(&["config", "branch.main.merge", "refs/heads/main"]);
        run(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        let root = File::open(&repo).unwrap();
        let cancelled = AtomicBool::new(false);
        let context = Context {
            root: &root,
            cancel: &cancelled,
            deadline: Instant::now() + Duration::from_secs(10),
            remote: None,
        };
        let changed_url = fixture.root.join("changed.git");
        let error = fetch_upstream(&context, || {
            run(&["remote", "set-url", "origin", changed_url.to_str().unwrap()]);
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.code, GitErrorCode::Stale);
        assert!(!error.may_have_changed);
    }

    #[test]
    fn fetch_deadline_stops_a_stalled_local_connection() {
        use std::{net::TcpListener, sync::mpsc};

        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let run = |args: &[&str]| {
            let output = Command::new("/usr/bin/git")
                .args(["-C", repo.to_str().unwrap()])
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        run(&[
            "remote",
            "add",
            "origin",
            &format!("https://{address}/fixture"),
        ]);
        run(&["config", "branch.main.remote", "origin"]);
        run(&["config", "branch.main.merge", "refs/heads/main"]);
        run(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        let root = File::open(&repo).unwrap();
        let cancelled = AtomicBool::new(false);
        let (connected_tx, connected_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        thread::scope(|scope| {
            let server = scope.spawn(move || {
                let end = Instant::now() + Duration::from_secs(8);
                loop {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            connected_tx.send(()).unwrap();
                            let _ = release_rx.recv_timeout(Duration::from_secs(8));
                            drop(stream);
                            break;
                        }
                        Err(error)
                            if error.kind() == io::ErrorKind::WouldBlock
                                && Instant::now() < end =>
                        {
                            thread::sleep(Duration::from_millis(10))
                        }
                        Err(_) => break,
                    }
                }
            });
            let context = Context {
                root: &root,
                cancel: &cancelled,
                deadline: Instant::now() + Duration::from_secs(2),
                remote: None,
            };
            let result = fetch_upstream(&context, || Ok(()));
            let connected = connected_rx.try_recv();
            let _ = release_tx.send(());
            server.join().unwrap();
            assert!(
                connected.is_ok(),
                "fixture did not receive the local connection"
            );
            let error = result.unwrap_err();
            assert_eq!(error.code, GitErrorCode::Timeout);
            assert!(error.may_have_changed);
        });
    }

    #[test]
    fn fetch_config_change_after_last_check_cannot_run_alternate_refs_command() {
        use std::cell::Cell;

        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let remote = fixture.root.join("remote.git");
        let run = |args: &[&str]| {
            let output = Command::new("/usr/bin/git")
                .args(["-C", repo.to_str().unwrap()])
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        run(&[
            "init",
            "--bare",
            "--initial-branch=main",
            remote.to_str().unwrap(),
        ]);
        run(&["remote", "add", "origin", remote.to_str().unwrap()]);
        run(&["push", "-u", "origin", "main"]);
        fs::write(
            repo.join(".git/objects/info/alternates"),
            format!("{}\n", remote.join("objects").display()),
        )
        .unwrap();
        let marker = fixture.root.join("late-command-ran");
        let root = File::open(&repo).unwrap();
        let cancelled = AtomicBool::new(false);
        let context = Context {
            root: &root,
            cancel: &cancelled,
            deadline: Instant::now() + Duration::from_secs(20),
            remote: None,
        };
        let calls = Cell::new(0);
        let result = fetch_upstream(&context, || {
            calls.set(calls.get() + 1);
            if calls.get() == 2 {
                run(&[
                    "config",
                    "core.alternateRefsCommand",
                    &format!("touch {}; echo", marker.display()),
                ]);
            }
            Ok(())
        });
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(calls.get(), 2);
        assert!(
            !marker.exists(),
            "repository command ran after the last configuration check"
        );
    }

    #[test]
    fn history_batch_checks_length_oid_and_commit_type() {
        let oid = "a".repeat(40);
        let frame = format!("{oid} commit 4\nbody\nrest");
        let mut input = frame.as_bytes();
        assert_eq!(take_commit_object(&mut input, &oid).unwrap(), b"body");
        assert_eq!(input, b"rest");
        for invalid in [
            format!("{oid} blob 4\nbody\n"),
            format!("{oid} commit 4\nbody"),
            format!("{oid} commit 4 trail\nbody\n"),
            format!("{oid} commit 4\nbo\n"),
        ] {
            assert!(take_commit_object(&mut invalid.as_bytes(), &oid).is_err());
        }
        let invalid = format!("{oid} commit 65537\n");
        assert_eq!(
            take_commit_object(&mut invalid.as_bytes(), &oid)
                .unwrap_err()
                .code,
            GitErrorCode::LimitExceeded
        );
    }

    #[test]
    fn history_metadata_checks_displayed_text_and_accepts_signature_continuation() {
        let oid = "a".repeat(40);
        let header = format!(
            "tree {oid}\nauthor Usuário <author@example.invalid> 123 +0000\n\
             committer Demo <committer@example.invalid> 456 +0000\n\
             gpgsig fake\n continuation\n\n"
        );
        let object = format!("{header}Assunto\nCorpo do commit.");
        let commit = parse_history_commit(object.as_bytes(), &oid, false).unwrap();
        assert_eq!(commit.author, "Usuário");
        assert_eq!(commit.authored_at, 123);
        assert_eq!(commit.subject, "Assunto");
        for suffix in [
            b"subject\0".as_slice(),
            b"\xff",
            b"escape\x1b",
            "\u{202e}".as_bytes(),
        ] {
            let mut bytes = header.as_bytes().to_vec();
            bytes.extend(suffix);
            assert!(parse_history_commit(&bytes, &oid, false).is_err());
        }
        let invalid = format!("{header}{}", "a".repeat(8193));
        assert_eq!(
            parse_history_commit(invalid.as_bytes(), &oid, false)
                .unwrap_err()
                .code,
            GitErrorCode::LimitExceeded
        );
        for invalid in [
            object.replace("gpgsig fake", "gpgsig \u{007f}"),
            object.replace(" continuation", " continuation\u{001b}"),
            object.replace("committer Demo", "committer Demo\u{001b}"),
            object.replace("123 +0000", "8640000000001 +0000"),
        ] {
            assert!(parse_history_commit(invalid.as_bytes(), &oid, false).is_err());
        }
    }

    #[test]
    fn history_sessions_remove_expired_tokens() {
        let service = GitService::default();
        let id =
            serde_json::from_value::<WorkspaceId>(serde_json::json!(uuid::Uuid::new_v4())).unwrap();
        service.history_sessions().unwrap().cursors.insert(
            id,
            HistoryCursor {
                token: uuid::Uuid::new_v4().simple().to_string(),
                owner: "main".into(),
                trust_generation: 1,
                expires: Instant::now(),
                offset: 50,
                head_oid: "a".repeat(40),
                order: [0; 32],
            },
        );
        assert!(service.history_sessions().unwrap().cursors.is_empty());
    }

    #[test]
    fn history_queued_before_revocation_cannot_use_a_new_trust_grant() {
        use crate::core::workspace::WorkspaceTarget;

        let root = std::env::temp_dir().join(format!("arp-history-auth-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open(
                "main",
                root.clone(),
                WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let id = workspace.id();
        let before = registry
            .set_trust("main", id, WorkspaceTrust::Trusted)
            .unwrap()
            .trust_generation();
        registry
            .set_trust("main", id, WorkspaceTrust::Untrusted)
            .unwrap();
        registry
            .set_trust("main", id, WorkspaceTrust::Trusted)
            .unwrap();
        let service = GitService::default();
        let error = service
            .execute_with_generation(
                &registry,
                "main",
                id,
                GitRequest::History { cursor: None },
                &AtomicBool::new(false),
                Some(before),
            )
            .unwrap_err();
        registry.close("main", id).unwrap();
        fs::remove_dir(root).unwrap();
        assert_eq!(error.code, GitErrorCode::HistoryStale);
        assert!(service.history_sessions().unwrap().loading.is_empty());
    }

    #[test]
    fn comparison_queued_before_revocation_cannot_use_a_new_trust_grant() {
        use crate::core::workspace::WorkspaceTarget;

        let root = std::env::temp_dir().join(format!("arp-git-auth-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open(
                "main",
                root.clone(),
                WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let id = workspace.id();
        let before = registry
            .set_trust("main", id, WorkspaceTrust::Trusted)
            .unwrap()
            .trust_generation();
        registry
            .set_trust("main", id, WorkspaceTrust::Untrusted)
            .unwrap();
        registry
            .set_trust("main", id, WorkspaceTrust::Trusted)
            .unwrap();

        assert_eq!(
            authorize_comparison(&registry, "main", id, before)
                .unwrap_err()
                .code,
            GitErrorCode::Stale
        );
        assert_eq!(
            GitService::default()
                .execute_with_generation(
                    &registry,
                    "main",
                    id,
                    GitRequest::FileComparison {
                        path: "file.php".into(),
                        scope: GitComparisonScope::Staged,
                    },
                    &AtomicBool::new(false),
                    Some(before),
                )
                .unwrap_err()
                .code,
            GitErrorCode::Stale
        );

        registry.close("main", id).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn conflict_request_queued_before_revocation_cannot_use_a_new_trust_grant() {
        use crate::core::workspace::WorkspaceTarget;

        let root =
            std::env::temp_dir().join(format!("arp-git-conflict-auth-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open(
                "main",
                root.clone(),
                WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let id = workspace.id();
        let before = registry
            .set_trust("main", id, WorkspaceTrust::Trusted)
            .unwrap()
            .trust_generation();
        registry
            .set_trust("main", id, WorkspaceTrust::Untrusted)
            .unwrap();
        registry
            .set_trust("main", id, WorkspaceTrust::Trusted)
            .unwrap();

        assert_eq!(
            authorize_branch_access(&registry, "main", id, before)
                .unwrap_err()
                .code,
            GitErrorCode::Stale
        );
        assert_eq!(
            GitService::default()
                .execute_with_generation(
                    &registry,
                    "main",
                    id,
                    GitRequest::LocalConflicts {
                        session: "arbitrary-session-token".into(),
                    },
                    &AtomicBool::new(false),
                    Some(before),
                )
                .unwrap_err()
                .code,
            GitErrorCode::Stale
        );

        registry.close("main", id).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn porcelain_rename_preserves_both_paths_and_newlines() {
        let entries = parse_status(b"R  new\nname.php\0old name.php\0?? \xc3\xa7.php\0").unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "new\nname.php");
        assert_eq!(entries[0].original_path.as_deref(), Some("old name.php"));
        assert_eq!(entries[1].path, "ç.php");
        assert!(parse_status(b"R  missing-origin\0").is_err());
        assert!(parse_status(b"?? \xff\0").is_err());
    }

    struct ConflictRecoveryFixture {
        root: PathBuf,
        registry: WorkspaceRegistry,
        workspace: crate::core::workspace::Workspace,
        service: GitService,
    }

    impl ConflictRecoveryFixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "arp-conflict-recovery-{}",
                uuid::Uuid::new_v4().simple()
            ));
            Self::new_at(root)
        }

        fn new_at(root: PathBuf) -> Self {
            use crate::core::workspace::WorkspaceTarget;
            fs::create_dir_all(root.join("repo")).unwrap();
            let repo = root.join("repo");
            let run = |args: &[&str]| {
                let output = Command::new("/usr/bin/git")
                    .args(["-C", repo.to_str().unwrap()])
                    .args(args)
                    .env("GIT_CONFIG_NOSYSTEM", "1")
                    .env("GIT_CONFIG_GLOBAL", "/dev/null")
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
            };
            run(&["init", "-qb", "main"]);
            run(&["config", "user.name", "ArP Test"]);
            run(&["config", "user.email", "arp-test@example.invalid"]);
            fs::write(repo.join("file.txt"), "old content\n").unwrap();
            run(&["add", "file.txt"]);
            run(&["commit", "-qm", "base"]);
            let registry = WorkspaceRegistry::new().unwrap();
            let workspace = registry
                .open(
                    "main",
                    repo,
                    WorkspaceTarget {
                        php_target: "7.0".into(),
                        laravel_major: None,
                    },
                )
                .unwrap();
            let workspace = registry
                .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
                .unwrap();
            let service = GitService::with_recovery_dir(root.join("private/recovery")).unwrap();
            Self {
                root,
                registry,
                workspace,
                service,
            }
        }

        fn open_existing(root: PathBuf) -> Self {
            use crate::core::workspace::WorkspaceTarget;
            let repo = root.join("repo");
            let registry = WorkspaceRegistry::new().unwrap();
            let workspace = registry
                .open(
                    "main",
                    repo,
                    WorkspaceTarget {
                        php_target: "7.0".into(),
                        laravel_major: None,
                    },
                )
                .unwrap();
            let workspace = registry
                .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
                .unwrap();
            let service = GitService::with_recovery_dir(root.join("private/recovery")).unwrap();
            Self {
                root,
                registry,
                workspace,
                service,
            }
        }

        fn write_interrupted_journal(
            &self,
            current: &[u8],
            committed: bool,
            index_is_new: bool,
        ) -> String {
            let repo = self.root.join("repo");
            let old_file = b"old content\n".to_vec();
            let new_file = b"resolved content\n".to_vec();
            let old_index = fs::read(repo.join(".git/index")).unwrap();
            let mut new_index = old_index.clone();
            new_index.extend_from_slice(b"new-index-state");
            let id = uuid::Uuid::new_v4().simple().to_string();
            let directory = self.root.join("private/recovery").join(&id);
            create_private_dir(&directory).unwrap();
            let metadata = fs::metadata(&repo).unwrap();
            let manifest = ConflictJournal {
                id: id.clone(),
                root_device: metadata.dev(),
                root_inode: metadata.ino(),
                path: "file.txt".into(),
                mode: 0o644,
                index_mode: fs::metadata(repo.join(".git/index")).unwrap().mode() & 0o777,
                before_worktree: sha256(&old_file),
                after_worktree: sha256(&new_file),
                before_index: sha256(&old_index),
                after_index: sha256(&new_index),
                committed,
            };
            persist_conflict_journal(
                &directory, &manifest, &old_file, &new_file, &old_index, &new_index,
            )
            .unwrap();
            fs::write(repo.join("file.txt"), current).unwrap();
            if index_is_new {
                fs::write(repo.join(".git/index"), &new_index).unwrap();
            }
            id
        }

        fn make_content_conflict(&self) {
            let repo = self.root.join("repo");
            let git = |args: &[&str]| {
                Command::new("/usr/bin/git")
                    .args(["-C", repo.to_str().unwrap()])
                    .args(args)
                    .env("GIT_CONFIG_NOSYSTEM", "1")
                    .env("GIT_CONFIG_GLOBAL", "/dev/null")
                    .output()
                    .unwrap()
            };
            let ok = |args: &[&str]| {
                let output = git(args);
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
            };
            ok(&["switch", "-c", "incoming"]);
            fs::write(repo.join("file.txt"), "incoming line\n").unwrap();
            ok(&["add", "file.txt"]);
            ok(&["commit", "-m", "incoming"]);
            ok(&["switch", "main"]);
            fs::write(repo.join("file.txt"), "local line\n").unwrap();
            ok(&["add", "file.txt"]);
            ok(&["commit", "-m", "local"]);
            assert!(!git(&["merge", "incoming"]).status.success());
        }
    }

    impl Drop for ConflictRecoveryFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn conflict_recovery_restores_interrupted_worktree_and_preserves_original_index() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let old_index = fs::read(repo.join(".git/index")).unwrap();
        let id = fixture.write_interrupted_journal(b"resolved content\n", false, false);
        let root = fixture.workspace.directory_handle().unwrap();
        let cancel = AtomicBool::new(false);
        let context = Context {
            root: &root,
            cancel: &cancel,
            deadline: Instant::now() + TIMEOUT,
            remote: None,
        };
        let restarted_service =
            GitService::with_recovery_dir(fixture.root.join("private/recovery")).unwrap();
        assert!(matches!(
            restarted_service
                .recover_conflict(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    &context,
                    fixture.workspace.trust_generation(),
                    &id,
                )
                .unwrap(),
            GitResponse::Completed
        ));
        assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"old content\n");
        assert_eq!(fs::read(repo.join(".git/index")).unwrap(), old_index);
        assert!(!fixture.root.join("private/recovery").join(id).exists());
    }

    #[test]
    fn conflict_recovery_rolls_back_when_index_rename_completed_before_commit_marker() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let old_index = fs::read(repo.join(".git/index")).unwrap();
        let id = fixture.write_interrupted_journal(b"resolved content\n", false, true);
        let root = fixture.workspace.directory_handle().unwrap();
        let cancel = AtomicBool::new(false);
        let context = Context {
            root: &root,
            cancel: &cancel,
            deadline: Instant::now() + TIMEOUT,
            remote: None,
        };
        assert!(matches!(
            fixture
                .service
                .recover_conflict(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    &context,
                    fixture.workspace.trust_generation(),
                    &id,
                )
                .unwrap(),
            GitResponse::Completed
        ));
        assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"old content\n");
        assert_eq!(fs::read(repo.join(".git/index")).unwrap(), old_index);
    }

    #[test]
    fn conflict_recovery_refuses_to_overwrite_a_file_changed_after_interruption() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let id = fixture.write_interrupted_journal(b"user changed this later\n", false, false);
        let root = fixture.workspace.directory_handle().unwrap();
        let cancel = AtomicBool::new(false);
        let context = Context {
            root: &root,
            cancel: &cancel,
            deadline: Instant::now() + TIMEOUT,
            remote: None,
        };
        assert_eq!(
            fixture
                .service
                .recover_conflict(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    &context,
                    fixture.workspace.trust_generation(),
                    &id,
                )
                .unwrap_err()
                .code,
            GitErrorCode::Stale
        );
        assert_eq!(
            fs::read(repo.join("file.txt")).unwrap(),
            b"user changed this later\n"
        );
        assert!(fixture.root.join("private/recovery").join(id).exists());
    }

    #[test]
    fn conflict_recovery_survives_abrupt_child_process_exit() {
        const ROOT_ENV: &str = "ARP_CONFLICT_RECOVERY_CRASH_TEST_ROOT";
        const CHILD_ENV: &str = "ARP_CONFLICT_RECOVERY_CRASH_TEST_CHILD";
        if std::env::var_os(CHILD_ENV).is_some() {
            let root = PathBuf::from(std::env::var_os(ROOT_ENV).unwrap());
            let fixture = ConflictRecoveryFixture::new_at(root);
            fixture.write_interrupted_journal(b"resolved content\n", false, true);
            std::process::exit(86);
        }

        let root = std::env::temp_dir().join(format!(
            "arp-conflict-process-recovery-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir(&root).unwrap();
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "services::git::tests::conflict_recovery_survives_abrupt_child_process_exit",
                "--nocapture",
            ])
            .env(ROOT_ENV, &root)
            .env(CHILD_ENV, "1")
            .output()
            .unwrap();
        assert_eq!(child.status.code(), Some(86));

        let recovery_dir = root.join("private/recovery");
        let entry = fs::read_dir(&recovery_dir)
            .unwrap()
            .next()
            .expect("child process left a recovery journal")
            .unwrap();
        let id = entry.file_name().into_string().unwrap();
        let repo = root.join("repo");
        let old_index = {
            // The child stored the original index separately in its durable journal.
            read_journal_file(&entry.path(), "old-index").unwrap()
        };
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open(
                "main",
                repo.clone(),
                crate::core::workspace::WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let workspace = registry
            .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
            .unwrap();
        let service = GitService::with_recovery_dir(recovery_dir).unwrap();
        let root_handle = workspace.directory_handle().unwrap();
        let cancel = AtomicBool::new(false);
        let context = Context {
            root: &root_handle,
            cancel: &cancel,
            deadline: Instant::now() + TIMEOUT,
            remote: None,
        };
        assert!(matches!(
            service
                .recover_conflict(
                    &registry,
                    "main",
                    workspace.id(),
                    &context,
                    workspace.trust_generation(),
                    &id,
                )
                .unwrap(),
            GitResponse::Completed
        ));
        assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"old content\n");
        assert_eq!(fs::read(repo.join(".git/index")).unwrap(), old_index);
        assert!(!entry.path().exists());
        registry.close("main", workspace.id()).unwrap();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn committed_journal_cleanup_keeps_the_resolved_state() {
        let fixture = ConflictRecoveryFixture::new();
        let repo = fixture.root.join("repo");
        let id = fixture.write_interrupted_journal(b"resolved content\n", true, true);
        let resolved_index = fs::read(repo.join(".git/index")).unwrap();
        let root = fixture.workspace.directory_handle().unwrap();
        let cancel = AtomicBool::new(false);
        let context = Context {
            root: &root,
            cancel: &cancel,
            deadline: Instant::now() + TIMEOUT,
            remote: None,
        };
        let restarted_service =
            GitService::with_recovery_dir(fixture.root.join("private/recovery")).unwrap();
        assert!(matches!(
            restarted_service
                .recover_conflict(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    &context,
                    fixture.workspace.trust_generation(),
                    &id,
                )
                .unwrap(),
            GitResponse::Completed
        ));
        assert_eq!(
            fs::read(repo.join("file.txt")).unwrap(),
            b"resolved content\n"
        );
        assert_eq!(fs::read(repo.join(".git/index")).unwrap(), resolved_index);
        assert!(!fixture.root.join("private/recovery").join(id).exists());
    }

    #[test]
    fn conflict_transaction_failpoints_recover_each_durable_boundary() {
        let points = [
            ConflictFailpoint::PreparedIndexWritten,
            ConflictFailpoint::JournalPersisted,
            ConflictFailpoint::IndexLockCreated,
            ConflictFailpoint::WorktreeReplaced,
            ConflictFailpoint::IndexCommitted,
            ConflictFailpoint::JournalCommitted,
        ];
        for point in points {
            let fixture = ConflictRecoveryFixture::new();
            fixture.make_content_conflict();
            let repo = fixture.root.join("repo");
            let before_file = fs::read(repo.join("file.txt")).unwrap();
            let before_index = fs::read(repo.join(".git/index")).unwrap();
            let service =
                GitService::with_recovery_dir(fixture.root.join("private/recovery")).unwrap();
            *service.conflict_failpoint.lock().unwrap() = Some(point);
            let cancel = AtomicBool::new(false);
            let GitResponse::LocalBranches { session, .. } = service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::LocalBranches {},
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected branch session");
            };
            let GitResponse::LocalConflicts { conflicts, .. } = service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::LocalConflicts {
                        session: session.clone(),
                    },
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected conflict list");
            };
            let GitResponse::ConflictResolutionPreview {
                confirmation_id, ..
            } = service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::PreviewConflictResolution {
                        session: session.clone(),
                        conflict_id: conflicts[0].id.clone(),
                        resolved_text: "resolved line\n".into(),
                    },
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected preview");
            };
            let error = service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::ConfirmConflictResolution {
                        session,
                        confirmation_id,
                    },
                    &cancel,
                )
                .unwrap_err();
            assert_eq!(error.code, GitErrorCode::ToolFailed, "{point:?}");
            assert_eq!(
                error.may_have_changed,
                point != ConflictFailpoint::PreparedIndexWritten,
                "{point:?}"
            );

            let recovery_dir = fixture.root.join("private/recovery");
            let journals = fs::read_dir(&recovery_dir)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .collect::<Vec<_>>();
            if point == ConflictFailpoint::PreparedIndexWritten {
                assert!(journals.is_empty(), "{point:?}");
                assert_eq!(fs::read(repo.join("file.txt")).unwrap(), before_file);
                assert_eq!(fs::read(repo.join(".git/index")).unwrap(), before_index);
                continue;
            }
            assert_eq!(journals.len(), 1, "{point:?}");
            let recovery_id = journals[0]
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let restarted = GitService::with_recovery_dir(recovery_dir).unwrap();
            assert!(matches!(
                restarted
                    .execute(
                        &fixture.registry,
                        "main",
                        fixture.workspace.id(),
                        GitRequest::RecoverConflict { recovery_id },
                        &cancel,
                    )
                    .unwrap(),
                GitResponse::Completed
            ));
            if point == ConflictFailpoint::JournalCommitted {
                assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"resolved line\n");
                let output = Command::new("/usr/bin/git")
                    .args(["-C", repo.to_str().unwrap(), "ls-files", "--unmerged"])
                    .output()
                    .unwrap();
                assert!(output.stdout.is_empty());
            } else {
                assert_eq!(fs::read(repo.join("file.txt")).unwrap(), before_file);
                assert_eq!(fs::read(repo.join(".git/index")).unwrap(), before_index);
            }
        }
    }

    #[test]
    fn conflict_transaction_io_failures_are_recoverable_at_each_write_and_sync_boundary() {
        fn confirm(
            fixture: &ConflictRecoveryFixture,
            fault_at: usize,
        ) -> (Result<(), GitError>, usize) {
            let cancel = AtomicBool::new(false);
            let GitResponse::LocalBranches { session, .. } = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::LocalBranches {},
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected branch session");
            };
            let GitResponse::LocalConflicts { conflicts, .. } = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::LocalConflicts {
                        session: session.clone(),
                    },
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected conflict list");
            };
            let GitResponse::ConflictResolutionPreview {
                confirmation_id, ..
            } = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::PreviewConflictResolution {
                        session: session.clone(),
                        conflict_id: conflicts[0].id.clone(),
                        resolved_text: "resolved line\n".into(),
                    },
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected preview");
            };
            set_conflict_io_fault(Some(fault_at));
            let result = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::ConfirmConflictResolution {
                        session,
                        confirmation_id,
                    },
                    &cancel,
                )
                .map(|_| ());
            let steps = conflict_io_fault_steps();
            set_conflict_io_fault(None);
            (result, steps)
        }

        let baseline = ConflictRecoveryFixture::new();
        baseline.make_content_conflict();
        let (result, steps) = confirm(&baseline, usize::MAX);
        assert!(result.is_ok());
        assert!(steps > 0);

        for failure_at in 1..=steps {
            let fixture = ConflictRecoveryFixture::new();
            fixture.make_content_conflict();
            let repo = fixture.root.join("repo");
            let before_file = fs::read(repo.join("file.txt")).unwrap();
            let (result, reached) = confirm(&fixture, failure_at);
            assert!(result.is_err(), "I/O boundary {failure_at} did not fail");
            assert_eq!(reached, failure_at, "I/O boundary {failure_at}");

            let cancel = AtomicBool::new(false);
            let GitResponse::ConflictRecoveries { recoveries } = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::ListConflictRecoveries {},
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected recovery list");
            };
            for recovery in recoveries {
                assert!(
                    matches!(
                        fixture
                            .service
                            .execute(
                                &fixture.registry,
                                "main",
                                fixture.workspace.id(),
                                GitRequest::RecoverConflict {
                                    recovery_id: recovery.id,
                                },
                                &cancel,
                            )
                            .unwrap_or_else(|error| {
                                panic!("recovery after I/O boundary {failure_at}: {error:?}")
                            }),
                        GitResponse::Completed
                    ),
                    "recovery after I/O boundary {failure_at}"
                );
            }

            let unmerged = Command::new("/usr/bin/git")
                .args(["-C", repo.to_str().unwrap(), "ls-files", "--unmerged"])
                .output()
                .unwrap();
            assert!(unmerged.status.success());
            if unmerged.stdout.is_empty() {
                assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"resolved line\n");
            } else {
                assert_eq!(fs::read(repo.join("file.txt")).unwrap(), before_file);
            }
        }
    }

    #[test]
    fn external_process_edit_during_conflict_commit_is_preserved_and_recovery_refuses_it() {
        let fixture = ConflictRecoveryFixture::new();
        fixture.make_content_conflict();
        let repo = fixture.root.join("repo");
        let external_bytes = b"written by another process\n";
        let cancel = AtomicBool::new(false);
        let GitResponse::LocalBranches { session, .. } = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::LocalBranches {},
                &cancel,
            )
            .unwrap()
        else {
            panic!("expected branch session");
        };
        let GitResponse::LocalConflicts { conflicts, .. } = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::LocalConflicts {
                    session: session.clone(),
                },
                &cancel,
            )
            .unwrap()
        else {
            panic!("expected conflict list");
        };
        let GitResponse::ConflictResolutionPreview {
            confirmation_id, ..
        } = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::PreviewConflictResolution {
                    session: session.clone(),
                    conflict_id: conflicts[0].id.clone(),
                    resolved_text: "resolved line\n".into(),
                },
                &cancel,
            )
            .unwrap()
        else {
            panic!("expected preview");
        };

        let pause = Arc::new(ConflictPause {
            entered: Barrier::new(2),
            resume: Barrier::new(2),
        });
        *fixture.service.conflict_pause.lock().unwrap() =
            Some((ConflictFailpoint::WorktreeReplaced, Arc::clone(&pause)));

        let result = std::thread::scope(|scope| {
            let service = &fixture.service;
            let registry = &fixture.registry;
            let workspace_id = fixture.workspace.id();
            let session = session.clone();
            let worker = scope.spawn(move || {
                service.execute(
                    registry,
                    "main",
                    workspace_id,
                    GitRequest::ConfirmConflictResolution {
                        session,
                        confirmation_id,
                    },
                    &AtomicBool::new(false),
                )
            });

            pause.entered.wait();
            let external = Command::new("/usr/bin/python3")
                .args([
                    "-c",
                    "import pathlib, sys; pathlib.Path(sys.argv[1]).write_bytes(b'written by another process\\n')",
                    repo.join("file.txt").to_str().unwrap(),
                ])
                .output()
                .unwrap();
            assert!(
                external.status.success(),
                "external writer failed: {}",
                String::from_utf8_lossy(&external.stderr)
            );
            pause.resume.wait();
            worker.join().unwrap()
        });

        let error = result.unwrap_err();
        assert_eq!(error.code, GitErrorCode::Stale);
        assert!(error.may_have_changed);
        assert_eq!(fs::read(repo.join("file.txt")).unwrap(), external_bytes);

        let GitResponse::ConflictRecoveries { recoveries } = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::ListConflictRecoveries {},
                &AtomicBool::new(false),
            )
            .unwrap()
        else {
            panic!("expected pending recovery");
        };
        assert_eq!(recoveries.len(), 1);
        let recovery_error = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::RecoverConflict {
                    recovery_id: recoveries[0].id.clone(),
                },
                &AtomicBool::new(false),
            )
            .unwrap_err();
        assert_eq!(recovery_error.code, GitErrorCode::Stale);
        assert_eq!(fs::read(repo.join("file.txt")).unwrap(), external_bytes);
        assert!(repo.join(".git/index").is_file());
    }

    #[test]
    fn concurrent_git_process_cannot_replace_the_held_index_lock() {
        let fixture = ConflictRecoveryFixture::new();
        fixture.make_content_conflict();
        let repo = fixture.root.join("repo");
        let GitResponse::LocalBranches { session, .. } = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::LocalBranches {},
                &AtomicBool::new(false),
            )
            .unwrap()
        else {
            panic!("expected branch session");
        };
        let GitResponse::LocalConflicts { conflicts, .. } = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::LocalConflicts {
                    session: session.clone(),
                },
                &AtomicBool::new(false),
            )
            .unwrap()
        else {
            panic!("expected conflict list");
        };
        let GitResponse::ConflictResolutionPreview {
            confirmation_id, ..
        } = fixture
            .service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::PreviewConflictResolution {
                    session: session.clone(),
                    conflict_id: conflicts[0].id.clone(),
                    resolved_text: "resolved line\n".into(),
                },
                &AtomicBool::new(false),
            )
            .unwrap()
        else {
            panic!("expected preview");
        };
        let pause = Arc::new(ConflictPause {
            entered: Barrier::new(2),
            resume: Barrier::new(2),
        });
        *fixture.service.conflict_pause.lock().unwrap() =
            Some((ConflictFailpoint::IndexLockCreated, Arc::clone(&pause)));

        let response = std::thread::scope(|scope| {
            let service = &fixture.service;
            let registry = &fixture.registry;
            let workspace_id = fixture.workspace.id();
            let worker = scope.spawn(move || {
                service.execute(
                    registry,
                    "main",
                    workspace_id,
                    GitRequest::ConfirmConflictResolution {
                        session,
                        confirmation_id,
                    },
                    &AtomicBool::new(false),
                )
            });

            pause.entered.wait();
            let competing_git = Command::new("/usr/bin/git")
                .args(["-C", repo.to_str().unwrap(), "add", "file.txt"])
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(
                !competing_git.status.success(),
                "concurrent Git unexpectedly acquired the index lock"
            );
            pause.resume.wait();
            worker.join().unwrap()
        });

        assert!(
            matches!(response, Ok(GitResponse::ConflictResolutionResult { .. })),
            "competing process result: {}",
            response
                .as_ref()
                .map(|_| "completed".to_owned())
                .unwrap_or_else(|error| format!("{error:?}"))
        );
        assert!(!repo.join(".git/index.lock").exists());
        assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"resolved line\n");
        let unmerged = Command::new("/usr/bin/git")
            .args(["-C", repo.to_str().unwrap(), "ls-files", "--unmerged"])
            .output()
            .unwrap();
        assert!(unmerged.status.success());
        assert!(unmerged.stdout.is_empty());
    }

    #[test]
    fn abrupt_exit_after_worktree_replacement_is_recovered_from_the_journal() {
        const ROOT_ENV: &str = "ARP_CONFLICT_MUTATION_CRASH_ROOT";
        const CHILD_ENV: &str = "ARP_CONFLICT_MUTATION_CRASH_CHILD";
        const STAGE_ENV: &str = "ARP_CONFLICT_MUTATION_CRASH_STAGE";
        if let Some(root) = std::env::var_os(ROOT_ENV) {
            let fixture = ConflictRecoveryFixture::open_existing(PathBuf::from(root));
            *fixture.service.conflict_crashpoint.lock().unwrap() =
                Some(match std::env::var(STAGE_ENV).as_deref() {
                    Ok("cleanup") => ConflictFailpoint::JournalCleanupRenamed,
                    _ => ConflictFailpoint::WorktreeReplaced,
                });
            let cancel = AtomicBool::new(false);
            let GitResponse::LocalBranches { session, .. } = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::LocalBranches {},
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected branch session");
            };
            let GitResponse::LocalConflicts { conflicts, .. } = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::LocalConflicts {
                        session: session.clone(),
                    },
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected conflict list");
            };
            let GitResponse::ConflictResolutionPreview {
                confirmation_id, ..
            } = fixture
                .service
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::PreviewConflictResolution {
                        session: session.clone(),
                        conflict_id: conflicts[0].id.clone(),
                        resolved_text: "resolved line\n".into(),
                    },
                    &cancel,
                )
                .unwrap()
            else {
                panic!("expected resolution preview");
            };
            let _ = fixture.service.execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::ConfirmConflictResolution {
                    session,
                    confirmation_id,
                },
                &cancel,
            );
            panic!("test failpoint should terminate the child process");
        }

        let fixture = ConflictRecoveryFixture::new();
        fixture.make_content_conflict();
        let repo = fixture.root.join("repo");
        let before_file = fs::read(repo.join("file.txt")).unwrap();
        let before_index = fs::read(repo.join(".git/index")).unwrap();
        let spawn_child = |stage: &str| {
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "services::git::tests::abrupt_exit_after_worktree_replacement_is_recovered_from_the_journal",
                    "--nocapture",
                ])
                .env(ROOT_ENV, &fixture.root)
                .env(CHILD_ENV, "1")
                .env(STAGE_ENV, stage)
                .output()
                .unwrap()
        };
        let child = spawn_child("worktree");
        assert_eq!(child.status.code(), Some(86));
        assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"resolved line\n");
        assert_eq!(fs::read(repo.join(".git/index")).unwrap(), before_index);
        assert!(repo.join(".git/index.lock").is_file());

        let recovery_dir = fixture.root.join("private/recovery");
        let journal = fs::read_dir(&recovery_dir)
            .unwrap()
            .next()
            .expect("crashed transaction journal")
            .unwrap();
        let recovery_id = journal.file_name().into_string().unwrap();
        let restarted = GitService::with_recovery_dir(recovery_dir).unwrap();
        assert!(matches!(
            restarted
                .execute(
                    &fixture.registry,
                    "main",
                    fixture.workspace.id(),
                    GitRequest::RecoverConflict { recovery_id },
                    &AtomicBool::new(false),
                )
                .unwrap(),
            GitResponse::Completed
        ));
        assert_eq!(fs::read(repo.join("file.txt")).unwrap(), before_file);
        assert_eq!(fs::read(repo.join(".git/index")).unwrap(), before_index);
        assert!(!repo.join(".git/index.lock").exists());

        let cleanup_child = spawn_child("cleanup");
        assert_eq!(cleanup_child.status.code(), Some(86));
        assert_eq!(fs::read(repo.join("file.txt")).unwrap(), b"resolved line\n");
        let recovery_dir = fixture.root.join("private/recovery");
        let tombstone = fs::read_dir(&recovery_dir)
            .unwrap()
            .next()
            .expect("cleanup tombstone survives child exit")
            .unwrap()
            .path();
        assert!(is_conflict_cleanup_name(
            tombstone.file_name().unwrap().to_str().unwrap()
        ));
        fs::remove_file(tombstone.join("new-file")).unwrap();
        let cleanup_service = GitService::with_recovery_dir(recovery_dir.clone()).unwrap();
        let GitResponse::ConflictRecoveries { recoveries } = cleanup_service
            .execute(
                &fixture.registry,
                "main",
                fixture.workspace.id(),
                GitRequest::ListConflictRecoveries {},
                &AtomicBool::new(false),
            )
            .unwrap()
        else {
            panic!("expected recovery list after tombstone cleanup");
        };
        assert!(recoveries.is_empty());
        assert!(!tombstone.exists());
        let unmerged = Command::new("/usr/bin/git")
            .args(["-C", repo.to_str().unwrap(), "ls-files", "--unmerged"])
            .output()
            .unwrap();
        assert!(unmerged.stdout.is_empty());
    }
}

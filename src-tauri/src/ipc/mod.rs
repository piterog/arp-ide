use std::path::PathBuf;

use tauri::{AppHandle, Manager, State, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

use crate::core::{
    error::{AppError, ErrorCode},
    operation::{OperationId, OperationRegistry},
    workspace::{Workspace, WorkspaceId, WorkspaceRegistry, WorkspaceTarget, WorkspaceTrust},
};
use crate::services::{
    explorer,
    filesystem::{FileReadResult, FileRevision, LineEnding, read_file, save_file},
    language::LanguageService,
    recovery::{self, RecoverySnapshot},
    session, settings, trust,
};

/// Commands intentionally exposed by the PoC capability. There is no generic shell,
/// filesystem, process, or plugin command in this allow list.
pub const ALLOWED_COMMANDS: &[&str] = &[
    "workspace_open",
    "workspace_set_target",
    "workspace_set_trust",
    "workspace_mark_dirty",
    "workspace_close",
    "workspace_list_children",
    "workspace_find_files",
    "workspace_create_entry",
    "workspace_session_read",
    "workspace_session_write",
    "workspace_session_forget",
    "editor_settings_read",
    "editor_settings_write",
    "operation_cancel",
    "workspace_window_new",
    "file_read",
    "file_save",
    "file_recovery_read",
    "file_recovery_write",
    "file_recovery_clear",
    "ai_start",
    "ai_discard",
    "ai_watch",
    "ai_tools_status",
    "ai_settings_write",
    "search_start",
    "search_watch",
    "search_output",
    "search_cancel",
    "search_close",
    "git_start",
    "git_remote_select",
    "terminal_open",
    "terminal_input",
    "terminal_resize",
    "terminal_output",
    "terminal_close",
    "language_start",
    "language_change",
    "language_request",
    "language_cancel",
    "language_stop",
    "credentials_probe",
];

/// Use a Tauri-provided window's label as the caller identity in every IPC handler.
pub fn owner_window(window: &tauri::WebviewWindow) -> &str {
    window.label()
}

#[tauri::command]
pub async fn workspace_open(
    app: AppHandle,
    window: WebviewWindow,
    startup: Option<bool>,
) -> Result<Option<Workspace>, AppError> {
    let owner = owner_window(&window).to_owned();
    let workspaces = app.state::<WorkspaceRegistry>();
    if startup == Some(true) {
        if owner != "main" {
            return Err(crate::core::workspace::WorkspaceError::Unauthorized.into());
        }
        let Some(current) = workspaces.current(&owner).map_err(AppError::from)? else {
            return Ok(None);
        };
        return tauri::async_runtime::spawn_blocking(move || {
            let opened = restore_trust(&app, &owner, current)?;
            refresh_title(&app, &owner);
            Ok(Some(opened))
        })
        .await
        .map_err(|_| AppError::internal())?;
    }
    if workspaces
        .current(&owner)
        .map_err(AppError::from)?
        .is_some()
    {
        return Err(AppError::from(
            crate::core::workspace::WorkspaceError::AlreadyOpen,
        ));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let selected = app
            .dialog()
            .file()
            .set_parent(&window)
            .blocking_pick_folder()
            .ok_or_else(|| AppError::new(ErrorCode::Cancelled, "Seleção cancelada.", false))?;
        let root: PathBuf = selected.into_path().map_err(|_| AppError::internal())?;
        let registry = app.state::<WorkspaceRegistry>();
        let opened = registry.open_detected(&owner, root)?;
        if app.get_webview_window(&owner).is_none() {
            registry.close(&owner, opened.id())?;
            return Err(crate::core::workspace::WorkspaceError::Unauthorized.into());
        }
        let opened = registry.get(&owner, opened.id())?;
        let opened = restore_trust(&app, &owner, opened)?;
        refresh_title(&app, &owner);
        Ok(Some(opened))
    })
    .await
    .map_err(|_| AppError::internal())?
}

/// Names the branch and folder in the window title, which Alt+Tab and the taskbar show.
fn refresh_title(app: &AppHandle, owner: &str) {
    let titled = app
        .state::<WorkspaceRegistry>()
        .window_title(owner)
        .map_err(AppError::from)
        .and_then(|title| {
            #[cfg(feature = "us5-desktop-fixture")]
            let title = format!("ArP · FIXTURE US5 · {title}");
            match app.get_webview_window(owner) {
                Some(window) => window.set_title(&title).map_err(|_| AppError::internal()),
                None => Ok(()),
            }
        });
    if titled.is_err() {
        eprintln!("INTERNAL while updating the window title");
    }
}

fn workbench_dir(app: &AppHandle) -> Result<PathBuf, AppError> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|_| AppError::internal())?
        .join("workbench"))
}

/// ADR 023: a folder trusted before opens trusted. An unreadable record leaves it restricted.
fn restore_trust(app: &AppHandle, owner: &str, opened: Workspace) -> Result<Workspace, AppError> {
    if opened.trust() == WorkspaceTrust::Trusted {
        return Ok(opened);
    }
    let registry = app.state::<WorkspaceRegistry>();
    match trust::remembered(&workbench_dir(app)?, &registry, owner, opened.id()) {
        Ok(true) => Ok(registry.set_trust(owner, opened.id(), WorkspaceTrust::Trusted)?),
        Ok(false) => Ok(opened),
        Err(error) => {
            eprintln!("remembered trust ignored: {:?}", error.code);
            Ok(opened)
        }
    }
}

#[tauri::command]
pub async fn workspace_set_target(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    generation: u64,
    target: WorkspaceTarget,
) -> Result<Workspace, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<LanguageService>()
            .set_target(
                &app.state::<WorkspaceRegistry>(),
                &owner,
                workspace_id,
                generation,
                target,
            )
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}

#[tauri::command]
pub async fn workspace_list_children(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    path: Option<String>,
) -> Result<explorer::EntryList, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        explorer::list_children(
            &app.state::<WorkspaceRegistry>(),
            &owner,
            workspace_id,
            path.as_deref(),
        )
    })
    .await
    .map_err(|_| AppError::internal())?
}

#[tauri::command]
pub async fn workspace_create_entry(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    parent: Option<String>,
    name: String,
    kind: explorer::EntryKind,
) -> Result<explorer::Entry, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        explorer::create_entry(
            &app.state::<WorkspaceRegistry>(),
            &owner,
            workspace_id,
            parent.as_deref(),
            &name,
            kind,
        )
    })
    .await
    .map_err(|_| AppError::internal())?
}

#[tauri::command]
pub async fn workspace_find_files(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    query: String,
) -> Result<crate::services::search::SearchId, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::search::SearchService>()
            .find_files(
                &app.state::<WorkspaceRegistry>(),
                &owner,
                workspace_id,
                query,
            )
    })
    .await
    .map_err(|_| AppError::internal())?
    .map_err(AppError::from)
}

async fn private_state<T: Send + 'static>(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    action: impl FnOnce(&std::path::Path, &WorkspaceRegistry, &str, WorkspaceId) -> Result<T, AppError>
    + Send
    + 'static,
) -> Result<T, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        let dir = workbench_dir(&app)?;
        action(
            &dir,
            &app.state::<WorkspaceRegistry>(),
            &owner,
            workspace_id,
        )
    })
    .await
    .map_err(|_| AppError::internal())?
}

#[tauri::command]
pub async fn workspace_session_read(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
) -> Result<Option<session::RestoredSession>, AppError> {
    private_state(app, window, workspace_id, session::read).await
}

#[tauri::command]
pub async fn workspace_session_write(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    layout: session::SessionLayout,
) -> Result<(), AppError> {
    private_state(
        app,
        window,
        workspace_id,
        move |dir, registry, owner, id| session::write(dir, registry, owner, id, &layout),
    )
    .await
}

#[tauri::command]
pub async fn workspace_session_forget(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
) -> Result<(), AppError> {
    private_state(app, window, workspace_id, session::forget).await
}

#[tauri::command]
pub async fn editor_settings_read(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
) -> Result<Option<settings::EditorSettings>, AppError> {
    private_state(app, window, workspace_id, settings::read).await
}

#[tauri::command]
pub async fn editor_settings_write(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    settings: settings::EditorSettings,
) -> Result<(), AppError> {
    private_state(
        app,
        window,
        workspace_id,
        move |dir, registry, owner, id| settings::write(dir, registry, owner, id, &settings),
    )
    .await
}

/// Revoke execution first, then collect services before removing authorization.
pub fn stop_workspace_services(
    app: &AppHandle,
    owner: &str,
    id: WorkspaceId,
) -> Result<(), AppError> {
    let workspaces = app.state::<WorkspaceRegistry>();
    workspaces
        .set_trust(owner, id, WorkspaceTrust::Untrusted)
        .map_err(AppError::from)?;
    app.state::<crate::services::git::GitService>()
        .forget_selections(id)
        .map_err(|_| AppError::internal())?;
    app.state::<crate::services::git::GitService>()
        .forget_history(id)
        .map_err(|_| AppError::internal())?;
    app.state::<crate::services::terminal::TerminalService>()
        .close_workspace(owner, id)
        .map_err(AppError::from)?;
    app.state::<LanguageService>()
        .stop_workspace(owner, id)
        .map_err(AppError::from)?;
    app.state::<OperationRegistry>()
        .cancel_workspace(owner, id)
        .map_err(AppError::from)?;
    app.state::<crate::services::ai_mock::AiMockService>()
        .forget_workspace(id)
        .map_err(AppError::from)?;
    app.state::<crate::services::git::GitService>()
        .forget_workspace(id)
        .map_err(|_| AppError::internal())?;
    Ok(())
}
pub fn teardown_workspace(app: &AppHandle, owner: &str, id: WorkspaceId) -> Result<(), AppError> {
    app.state::<WorkspaceRegistry>()
        .begin_close(owner, id)
        .map_err(AppError::from)?;
    stop_workspace_services(app, owner, id)?;
    app.state::<crate::services::search::SearchService>()
        .close_workspace(owner, id)
        .map_err(|_| {
            AppError::new(
                ErrorCode::CleanupFailed,
                "Não foi possível confirmar encerramento da busca/watch.",
                false,
            )
        })?;
    app.state::<WorkspaceRegistry>()
        .close(owner, id)
        .map_err(AppError::from)
}
#[tauri::command]
pub async fn workspace_set_trust(
    app: AppHandle,
    window: WebviewWindow,
    id: WorkspaceId,
    trust: WorkspaceTrust,
) -> Result<Workspace, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        // Persist first, so a failed write or removal leaves the session as it was.
        let registry = app.state::<WorkspaceRegistry>();
        let dir = workbench_dir(&app)?;
        if trust == WorkspaceTrust::Untrusted {
            trust::forget(&dir, &registry, &owner, id)?;
            stop_workspace_services(&app, &owner, id)?;
        } else {
            trust::remember(&dir, &registry, &owner, id)?;
        }
        let updated = registry.set_trust(&owner, id, trust)?;
        refresh_title(&app, &owner);
        Ok(updated)
    })
    .await
    .map_err(|_| AppError::internal())?
}
#[tauri::command]
pub async fn workspace_close(
    app: AppHandle,
    window: WebviewWindow,
    id: WorkspaceId,
) -> Result<(), AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        teardown_workspace(&app, &owner, id)?;
        refresh_title(&app, &owner);
        Ok(())
    })
    .await
    .map_err(|_| AppError::internal())?
}

#[tauri::command]
pub async fn operation_cancel(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    operation_id: OperationId,
) -> Result<crate::core::operation::Operation, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<WorkspaceRegistry>()
            .get(&owner, workspace_id)
            .map_err(AppError::from)?;
        app.state::<OperationRegistry>()
            .cancel(&owner, workspace_id, operation_id)
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}

#[tauri::command]
pub fn workspace_window_new(app: AppHandle, window: WebviewWindow) -> Result<String, AppError> {
    if owner_window(&window) != "main" {
        return Err(AppError::from(
            crate::core::operation::OperationError::Unauthorized,
        ));
    }
    let label = format!("workspace-{}", Uuid::new_v4().simple());
    WebviewWindowBuilder::new(&app, &label, tauri::WebviewUrl::App("index.html".into()))
        .title("ArP — Workspace")
        .inner_size(900.0, 600.0)
        .build()
        .map_err(|_| AppError::internal())?;
    Ok(label)
}

#[tauri::command]
pub fn file_read(
    window: WebviewWindow,
    workspaces: State<'_, WorkspaceRegistry>,
    workspace_id: WorkspaceId,
    path: String,
) -> Result<FileReadResult, AppError> {
    read_file(&workspaces, owner_window(&window), workspace_id, &path).map_err(AppError::from)
}

#[tauri::command]
pub fn file_save(
    window: WebviewWindow,
    workspaces: State<'_, WorkspaceRegistry>,
    workspace_id: WorkspaceId,
    revision: FileRevision,
    eol: LineEnding,
    text: String,
) -> Result<FileRevision, AppError> {
    save_file(
        &workspaces,
        owner_window(&window),
        workspace_id,
        &revision,
        eol,
        &text,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn file_recovery_read(
    app: AppHandle,
    window: WebviewWindow,
    workspaces: State<'_, WorkspaceRegistry>,
    workspace_id: WorkspaceId,
    revision: FileRevision,
) -> Result<Option<RecoverySnapshot>, AppError> {
    let state_dir = app
        .path()
        .app_data_dir()
        .map_err(|_| AppError::internal())?;
    recovery::read(
        &state_dir,
        &workspaces,
        owner_window(&window),
        workspace_id,
        &revision,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn file_recovery_write(
    app: AppHandle,
    window: WebviewWindow,
    workspaces: State<'_, WorkspaceRegistry>,
    workspace_id: WorkspaceId,
    revision: FileRevision,
    eol: LineEnding,
    text: String,
) -> Result<(), AppError> {
    let state_dir = app
        .path()
        .app_data_dir()
        .map_err(|_| AppError::internal())?;
    recovery::write(
        &state_dir,
        &workspaces,
        owner_window(&window),
        workspace_id,
        &revision,
        eol,
        &text,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn file_recovery_clear(
    app: AppHandle,
    window: WebviewWindow,
    workspaces: State<'_, WorkspaceRegistry>,
    workspace_id: WorkspaceId,
    revision: FileRevision,
    expected_text: String,
) -> Result<bool, AppError> {
    let state_dir = app
        .path()
        .app_data_dir()
        .map_err(|_| AppError::internal())?;
    recovery::clear(
        &state_dir,
        &workspaces,
        owner_window(&window),
        workspace_id,
        &revision,
        &expected_text,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub async fn language_start(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    on_notification: tauri::ipc::Channel<crate::services::language::LanguageNotification>,
) -> Result<crate::services::language::LanguageSessionInfo, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<LanguageService>()
            .start_with_notifications(
                &app.state::<WorkspaceRegistry>(),
                &owner,
                workspace_id,
                move |notification| {
                    if on_notification.send(notification).is_err() {
                        eprintln!("TOOL_FAILED while delivering a language diagnostic");
                    }
                },
            )
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}
#[tauri::command]
pub async fn language_change(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    method: String,
    params: serde_json::Value,
) -> Result<(), AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<LanguageService>()
            .notify(
                &app.state::<WorkspaceRegistry>(),
                &owner,
                workspace_id,
                &method,
                params,
            )
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}
#[tauri::command]
pub async fn language_request(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    request_id: String,
    method: String,
    params: serde_json::Value,
) -> Result<serde_json::Value, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<LanguageService>()
            .request(
                &app.state::<WorkspaceRegistry>(),
                &owner,
                workspace_id,
                &request_id,
                &method,
                params,
            )
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}
#[tauri::command]
pub async fn language_cancel(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    request_id: String,
) -> Result<(), AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<LanguageService>()
            .cancel_request(
                &app.state::<WorkspaceRegistry>(),
                &owner,
                workspace_id,
                &request_id,
            )
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}
#[tauri::command]
pub async fn language_stop(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
) -> Result<(), AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<LanguageService>()
            .stop(&app.state::<WorkspaceRegistry>(), &owner, workspace_id)
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}

#[tauri::command]
pub async fn credentials_probe(
    window: WebviewWindow,
) -> Result<crate::services::credentials::CredentialProbe, AppError> {
    if owner_window(&window) != "main" {
        return Err(AppError::from(
            crate::core::operation::OperationError::Unauthorized,
        ));
    }

    tauri::async_runtime::spawn_blocking(crate::services::credentials::probe)
        .await
        .map_err(|_| AppError::internal())?
        .map_err(AppError::from)
}

#[tauri::command]
pub async fn terminal_open(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    confirm_fallback: Option<bool>,
    rows: u16,
    columns: u16,
) -> Result<crate::services::terminal::TerminalInfo, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::terminal::TerminalService>()
            .open_account(
                &app.state::<WorkspaceRegistry>(),
                &owner,
                workspace_id,
                confirm_fallback.unwrap_or(false),
                rows,
                columns,
            )
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}
#[tauri::command]
pub async fn terminal_input(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    terminal_id: crate::services::terminal::TerminalId,
    bytes: Vec<u8>,
) -> Result<(), AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::terminal::TerminalService>()
            .write(&owner, workspace_id, terminal_id, &bytes)
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}
#[tauri::command]
pub async fn terminal_resize(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    terminal_id: crate::services::terminal::TerminalId,
    rows: u16,
    columns: u16,
) -> Result<(), AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::terminal::TerminalService>()
            .resize(&owner, workspace_id, terminal_id, rows, columns)
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}
#[tauri::command]
pub async fn terminal_output(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    terminal_id: crate::services::terminal::TerminalId,
    on_event: tauri::ipc::Channel<crate::services::terminal::TerminalFrame>,
) -> Result<bool, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        let service = app.state::<crate::services::terminal::TerminalService>();
        match service
            .deliver_output(&owner, workspace_id, terminal_id, |frame| {
                on_event.send(frame)
            })
            .map_err(AppError::from)?
        {
            Some(sent) => {
                sent.map_err(|_| {
                    AppError::new(
                        ErrorCode::ToolFailed,
                        "Falha ao entregar saída do terminal.",
                        true,
                    )
                })?;
                Ok(true)
            }
            None => Ok(false),
        }
    })
    .await
    .map_err(|_| AppError::internal())?
}
#[tauri::command]
pub async fn terminal_close(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    terminal_id: crate::services::terminal::TerminalId,
) -> Result<(), AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::terminal::TerminalService>()
            .close(&owner, workspace_id, terminal_id)
            .map_err(AppError::from)
    })
    .await
    .map_err(|_| AppError::internal())?
}

#[derive(serde::Serialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum GitReply {
    Response(crate::services::git::GitResponse),
    Error(crate::services::git::GitError),
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitEvent {
    operation_id: OperationId,
    reply: GitReply,
}

fn authorize_git_reply_delivery(
    workspaces: &WorkspaceRegistry,
    owner: &str,
    workspace_id: WorkspaceId,
    trust_generation: u64,
    reply: &GitReply,
) -> Result<(), crate::services::git::GitError> {
    use crate::services::git::{GitResponse, authorize_branch_access};

    if matches!(
        reply,
        GitReply::Response(
            GitResponse::LocalBranches { .. }
                | GitResponse::BranchComparison { .. }
                | GitResponse::CommitFileComparison { .. }
                | GitResponse::BranchMutationPreview { .. }
                | GitResponse::BranchMutationResult { .. }
                | GitResponse::LocalConflicts { .. }
                | GitResponse::ConflictSide { .. }
                | GitResponse::ConflictResolutionPreview { .. }
                | GitResponse::ConflictResolutionResult { .. }
                | GitResponse::ConflictRecoveries { .. }
        )
    ) {
        authorize_branch_access(workspaces, owner, workspace_id, trust_generation)
    } else if matches!(
        reply,
        GitReply::Response(GitResponse::FetchCompleted { .. })
    ) {
        authorize_branch_access(workspaces, owner, workspace_id, trust_generation).map_err(
            |mut error| {
                // A stale success cannot establish that fetch left refs and objects untouched.
                error.message =
                    "O workspace ou sua autorização mudou durante o fetch. Atualize o estado Git."
                        .into();
                error.may_have_changed = true;
                error
            },
        )
    } else if let GitReply::Response(response) = reply {
        authorize_branch_access(workspaces, owner, workspace_id, trust_generation).map_err(
            |mut error| {
                error.message =
                    "O workspace ou sua autorização mudou. Atualize o estado Git.".into();
                error.may_have_changed = matches!(
                    response,
                    GitResponse::Completed | GitResponse::Commit { .. }
                );
                error
            },
        )
    } else {
        Ok(())
    }
}

fn validate_git_start(
    workspaces: &WorkspaceRegistry,
    owner: &str,
    workspace_id: WorkspaceId,
    _request: &crate::services::git::GitRequest,
) -> Result<Workspace, AppError> {
    let workspace = workspaces
        .get(owner, workspace_id)
        .map_err(AppError::from)?;
    if workspace.trust() != WorkspaceTrust::Trusted {
        return Err(AppError::new(
            ErrorCode::Untrusted,
            "Confie no workspace antes de usar Git.",
            false,
        ));
    }
    Ok(workspace)
}

#[tauri::command]
pub fn git_start(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    request: crate::services::git::GitRequest,
    on_result: tauri::ipc::Channel<GitEvent>,
) -> Result<crate::core::operation::Operation, AppError> {
    if serde_json::to_vec(&request)
        .map_err(|_| AppError::invalid_input())?
        .len()
        > crate::core::operation::CONTROL_MESSAGE_LIMIT
    {
        return Err(AppError::new(
            ErrorCode::LimitExceeded,
            "A requisição Git excede 1 MiB.",
            false,
        ));
    }
    let owner = window.label().to_owned();
    let workspaces = app.state::<WorkspaceRegistry>();
    let workspace = validate_git_start(&workspaces, &owner, workspace_id, &request)?;
    let operations = app.state::<OperationRegistry>();
    let worker_app = app.clone();
    let delivery_app = app.clone();
    let delivery_owner = owner.clone();
    let trust_generation = workspace.trust_generation();
    // Network sync may wait on the remote for up to 120 s (ADR 022).
    let kind = if matches!(
        request,
        crate::services::git::GitRequest::FetchUpstream {}
            | crate::services::git::GitRequest::PullUpstream {}
            | crate::services::git::GitRequest::PushUpstream {}
    ) {
        crate::core::operation::OperationKind::Startup
    } else {
        crate::core::operation::OperationKind::Point
    };
    operations
        .spawn_task_for(
            kind,
            &workspaces,
            &owner.clone(),
            workspace_id,
            move |cancel| {
                use crate::{
                    core::operation::OperationState,
                    services::git::{GitErrorCode, GitResponse},
                };
                let mut result = worker_app
                    .state::<crate::services::git::GitService>()
                    .execute_with_generation(
                        &worker_app.state::<WorkspaceRegistry>(),
                        &owner,
                        workspace_id,
                        request,
                        cancel,
                        Some(trust_generation),
                    );
                if serde_json::to_vec(&result).map_or(true, |bytes| {
                    bytes.len() > crate::core::operation::CONTROL_MESSAGE_LIMIT - 1024
                }) {
                    result = Err(crate::services::git::GitError::new(
                        GitErrorCode::LimitExceeded,
                    ));
                }
                let state = match &result {
                    Ok(GitResponse::Commit {
                        push_error: Some(_),
                        ..
                    }) => OperationState::Failed,
                    Ok(_) => OperationState::Succeeded,
                    Err(error) if error.code == GitErrorCode::Cancelled => {
                        OperationState::Cancelled
                    }
                    Err(_) => OperationState::Failed,
                };
                (state, result)
            },
            move |operation_id, value| {
                use crate::services::git::{GitResponse, authorize_comparison, authorize_history};

                let reply = match value {
                    Some(Ok(response)) => GitReply::Response(response),
                    Some(Err(error)) => GitReply::Error(error),
                    None => GitReply::Error(crate::services::git::GitError::new(
                        crate::services::git::GitErrorCode::CleanupFailed,
                    )),
                };
                let mut event = GitEvent {
                    operation_id,
                    reply,
                };
                if serde_json::to_vec(&event).map_or(true, |bytes| {
                    bytes.len() > crate::core::operation::CONTROL_MESSAGE_LIMIT
                }) {
                    event.reply = GitReply::Error(crate::services::git::GitError::new(
                        crate::services::git::GitErrorCode::LimitExceeded,
                    ));
                }
                if matches!(
                    &event.reply,
                    GitReply::Response(GitResponse::History { .. })
                ) {
                    let workspaces = delivery_app.state::<WorkspaceRegistry>();
                    if let Err(error) = authorize_history(
                        &workspaces,
                        &delivery_owner,
                        workspace_id,
                        trust_generation,
                    ) {
                        event.reply = GitReply::Error(error);
                    }
                }
                if matches!(
                    &event.reply,
                    GitReply::Response(GitResponse::FileComparison { .. })
                ) {
                    let workspaces = delivery_app.state::<WorkspaceRegistry>();
                    if let Err(error) = authorize_comparison(
                        &workspaces,
                        &delivery_owner,
                        workspace_id,
                        trust_generation,
                    ) {
                        event.reply = GitReply::Error(error);
                    }
                }
                let workspaces = delivery_app.state::<WorkspaceRegistry>();
                if let Err(error) = authorize_git_reply_delivery(
                    &workspaces,
                    &delivery_owner,
                    workspace_id,
                    trust_generation,
                    &event.reply,
                ) {
                    event.reply = GitReply::Error(error);
                }
                if let GitReply::Response(GitResponse::Head { branch, .. }) = &event.reply {
                    if workspaces
                        .set_branch(
                            &delivery_owner,
                            workspace_id,
                            trust_generation,
                            branch.clone(),
                        )
                        .is_err()
                    {
                        eprintln!("INTERNAL while recording the branch for the window title");
                    }
                    refresh_title(&delivery_app, &delivery_owner);
                }
                if on_result.send(event).is_err() {
                    eprintln!("TOOL_FAILED while delivering Git result");
                }
            },
        )
        .map_err(AppError::from)
}

#[tauri::command]
pub async fn git_remote_select(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
) -> Result<(), crate::services::git::GitError> {
    tauri::async_runtime::spawn_blocking(move || {
        use crate::services::git::{GitError, GitErrorCode, GitService};
        let owner = window.label();
        let workspaces = app.state::<WorkspaceRegistry>();
        if workspaces
            .get(owner, workspace_id)
            .map_err(|_| GitError::new(GitErrorCode::Unauthorized))?
            .trust()
            != WorkspaceTrust::Trusted
        {
            return Err(GitError::new(GitErrorCode::Untrusted));
        }
        let selected = app
            .dialog()
            .file()
            .set_parent(&window)
            .set_title("Selecionar remoto Git bare local")
            .blocking_pick_folder()
            .ok_or_else(|| GitError::new(GitErrorCode::Cancelled))?;
        let path = selected
            .into_path()
            .map_err(|_| GitError::new(GitErrorCode::InvalidInput))?;
        app.state::<GitService>()
            .configure_local_remote(&workspaces, owner, workspace_id, path)
    })
    .await
    .map_err(|_| {
        crate::services::git::GitError::new(crate::services::git::GitErrorCode::Internal)
    })?
}

#[tauri::command]
pub async fn search_start(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    query: crate::services::search::SearchQuery,
) -> Result<crate::services::search::SearchId, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::search::SearchService>().start(
            &app.state::<WorkspaceRegistry>(),
            &owner,
            workspace_id,
            query,
        )
    })
    .await
    .map_err(|_| AppError::internal())?
    .map_err(AppError::from)
}
#[tauri::command]
pub async fn search_watch(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    paths: Vec<String>,
) -> Result<crate::services::search::SearchId, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::search::SearchService>().watch(
            &app.state::<WorkspaceRegistry>(),
            &owner,
            workspace_id,
            paths,
        )
    })
    .await
    .map_err(|_| AppError::internal())?
    .map_err(AppError::from)
}
#[tauri::command]
pub async fn search_output(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    search_id: crate::services::search::SearchId,
    on_event: tauri::ipc::Channel<crate::services::search::StreamEvent>,
) -> Result<bool, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(
        move || -> Result<bool, crate::services::search::SearchError> {
            match app
                .state::<crate::services::search::SearchService>()
                .next_output(&owner, workspace_id, search_id)?
            {
                Some(event) => {
                    on_event
                        .send(event)
                        .map_err(|_| crate::services::search::SearchError::ToolFailed)?;
                    Ok(true)
                }
                None => Ok(false),
            }
        },
    )
    .await
    .map_err(|_| AppError::internal())?
    .map_err(AppError::from)
}
#[tauri::command]
pub async fn search_cancel(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    search_id: crate::services::search::SearchId,
) -> Result<(), AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::search::SearchService>()
            .cancel(&owner, workspace_id, search_id)
    })
    .await
    .map_err(|_| AppError::internal())?
    .map_err(AppError::from)
}
#[tauri::command]
pub async fn search_close(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    search_id: crate::services::search::SearchId,
) -> Result<(), AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::search::SearchService>()
            .close(&owner, workspace_id, search_id)
    })
    .await
    .map_err(|_| AppError::internal())?
    .map_err(AppError::from)
}

#[derive(serde::Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum AiRequest {
    Preview {},
    Generate {
        context_id: crate::services::ai_mock::ContextId,
        permit_id: crate::services::ai_mock::PermitId,
        /// The provider and model the user saw before sending; they must match the saved choice.
        provider: crate::services::ai_tools::AiProvider,
        model: String,
    },
}
#[derive(serde::Serialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum AiReply {
    Preview(crate::services::ai_mock::ContextPreview),
    Suggestion(crate::services::ai_mock::Suggestion),
    Error(AppError),
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiEvent {
    operation_id: OperationId,
    reply: AiReply,
}

fn validate_ai_tool_selection(
    settings: &crate::services::ai_tools::AiSettings,
    provider: crate::services::ai_tools::AiProvider,
    model: &str,
) -> Result<(), AppError> {
    if provider == crate::services::ai_tools::AiProvider::None {
        return Err(AppError::invalid_input());
    }
    crate::services::ai_tools::AiSettings {
        provider,
        model: model.into(),
    }
    .validate()?;
    if settings.provider != provider || settings.model != model {
        return Err(AppError::new(
            ErrorCode::Conflict,
            "As preferências de IA mudaram. Revise a ferramenta e o modelo antes de enviar.",
            false,
        ));
    }
    Ok(())
}

#[tauri::command]
pub fn ai_start(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    request: AiRequest,
    on_result: tauri::ipc::Channel<AiEvent>,
) -> Result<crate::core::operation::Operation, AppError> {
    let owner = window.label().to_owned();
    let workspaces = app.state::<WorkspaceRegistry>();
    if workspaces
        .get(&owner, workspace_id)
        .map_err(AppError::from)?
        .trust()
        != WorkspaceTrust::Trusted
    {
        return Err(AppError::from(crate::services::ai_mock::AiError::Untrusted));
    }
    let operations = app.state::<OperationRegistry>();
    let worker_app = app.clone();
    // Tool calls may take up to 120 s (ADR 021).
    let kind = if matches!(request, AiRequest::Generate { .. }) {
        crate::core::operation::OperationKind::Startup
    } else {
        crate::core::operation::OperationKind::Point
    };
    let delivery_app = app.clone();
    let delivery_owner = owner.clone();
    operations
        .spawn_task_for_shared_cancel(
            kind,
            &workspaces,
            &owner.clone(),
            workspace_id,
            move |cancel| {
                use crate::{
                    core::{error::ErrorCode, operation::OperationState},
                    services::{ai_mock::AiMockService, ai_tools},
                };
                let ai = worker_app.state::<AiMockService>();
                let git = worker_app.state::<crate::services::git::GitService>();
                let registry = worker_app.state::<WorkspaceRegistry>();
                let result = match request {
                    AiRequest::Preview {} => (|| {
                        let dir = worker_app
                            .path()
                            .app_data_dir()
                            .map_err(|_| AppError::internal())?
                            .join("workbench");
                        let settings = ai_tools::read(&dir, &registry, &owner, workspace_id)?;
                        ai.preview_reviewed(
                            &git,
                            &registry,
                            &owner,
                            workspace_id,
                            &settings,
                            &dir,
                            &cancel,
                        )
                        .map(AiReply::Preview)
                    })(),
                    AiRequest::Generate {
                        context_id,
                        permit_id,
                        provider,
                        model,
                    } => (|| {
                        let consumed = ai.consume_generation(
                            &registry,
                            &owner,
                            workspace_id,
                            context_id,
                            permit_id,
                            std::sync::Arc::clone(&cancel),
                        )?;
                        let result = (|| {
                            let dir = worker_app
                                .path()
                                .app_data_dir()
                                .map_err(|_| AppError::internal())?
                                .join("workbench");
                            let settings = ai_tools::read(&dir, &registry, &owner, workspace_id)?;
                            validate_ai_tool_selection(&settings, provider, &model)?;
                            consumed.confirm_selection(&settings, provider, &model)?;
                            let suggestion = ai.generate_consumed(
                                &git,
                                &registry,
                                &owner,
                                workspace_id,
                                &consumed,
                            )?;
                            validate_ai_tool_selection(
                                &ai_tools::read(&dir, &registry, &owner, workspace_id)?,
                                provider,
                                &model,
                            )?;
                            if cancel.load(std::sync::atomic::Ordering::Acquire) {
                                return Err(AppError::from(
                                    crate::services::ai_mock::AiError::Cancelled,
                                ));
                            }
                            Ok(AiReply::Suggestion(suggestion))
                        })();
                        ai.finish_consumed(consumed)?;
                        result
                    })(),
                };
                let state = match &result {
                    Ok(_) => OperationState::Succeeded,
                    Err(error) if error.code == ErrorCode::Cancelled => OperationState::Cancelled,
                    Err(_) => OperationState::Failed,
                };
                (state, result)
            },
            move |operation_id, value| {
                let mut reply = match value {
                    Some(Ok(reply)) => reply,
                    Some(Err(error)) => AiReply::Error(error),
                    None => AiReply::Error(AppError::from(
                        crate::services::ai_mock::AiError::CleanupFailed,
                    )),
                };
                let binding = match &reply {
                    AiReply::Preview(preview) => Some((preview.id, false)),
                    AiReply::Suggestion(suggestion) => Some((suggestion.context_id, true)),
                    AiReply::Error(_) => None,
                };
                if let Some((context, suggestion)) = binding
                    && let Err(error) = delivery_app
                        .state::<crate::services::ai_mock::AiMockService>()
                        .validate_delivery(
                            &delivery_app.state::<WorkspaceRegistry>(),
                            &delivery_owner,
                            workspace_id,
                            context,
                            suggestion,
                        )
                {
                    reply = AiReply::Error(error);
                }
                if on_result
                    .send(AiEvent {
                        operation_id,
                        reply,
                    })
                    .is_err()
                {
                    eprintln!("TOOL_FAILED while delivering AI suggestion");
                }
            },
        )
        .map_err(AppError::from)
}
#[tauri::command]
pub async fn ai_tools_status(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
) -> Result<crate::services::ai_tools::AiToolsStatus, AppError> {
    use crate::services::ai_tools;
    private_state(app, window, workspace_id, |dir, registry, owner, id| {
        Ok(ai_tools::status(ai_tools::read(dir, registry, owner, id)?))
    })
    .await
}

#[tauri::command]
pub async fn ai_settings_write(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
    settings: crate::services::ai_tools::AiSettings,
) -> Result<(), AppError> {
    private_state(
        app,
        window,
        workspace_id,
        move |dir, registry, owner, id| {
            crate::services::ai_tools::write(dir, registry, owner, id, &settings)
        },
    )
    .await
}

#[tauri::command]
pub fn ai_discard(
    window: WebviewWindow,
    ai: State<'_, crate::services::ai_mock::AiMockService>,
    workspace_id: WorkspaceId,
    context_id: crate::services::ai_mock::ContextId,
) -> Result<(), AppError> {
    ai.discard(window.label(), workspace_id, context_id)
        .map_err(AppError::from)
}
#[tauri::command]
pub async fn ai_watch(
    app: AppHandle,
    window: WebviewWindow,
    workspace_id: WorkspaceId,
) -> Result<crate::services::search::SearchId, AppError> {
    let owner = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::services::search::SearchService>()
            .watch_git_index(&app.state::<WorkspaceRegistry>(), &owner, workspace_id)
    })
    .await
    .map_err(|_| AppError::internal())?
    .map_err(AppError::from)
}

#[tauri::command]
pub fn workspace_mark_dirty(
    app: AppHandle,
    window: WebviewWindow,
    workspaces: State<'_, WorkspaceRegistry>,
    workspace_id: WorkspaceId,
    dirty: bool,
) -> Result<(), AppError> {
    workspaces
        .mark_dirty(window.label(), workspace_id, dirty)
        .map_err(AppError::from)?;
    refresh_title(&app, window.label());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::workspace::{WorkspaceTarget, WorkspaceTrust},
        services::git::{GitRequest, GitResponse},
    };

    #[test]
    fn ai_generate_requires_opaque_permit_and_refuses_execution_parameters() {
        let context = Uuid::new_v4().to_string();
        let permit = Uuid::new_v4().to_string();
        let mut request = serde_json::json!({"type":"generate", "contextId":context,
            "provider":"codex", "model":""});
        assert!(serde_json::from_value::<AiRequest>(request.clone()).is_err());
        request["permitId"] = serde_json::json!(permit);
        assert!(serde_json::from_value::<AiRequest>(request.clone()).is_ok());
        for (name, value) in [
            ("program", serde_json::json!("/tmp/tool")),
            ("flags", serde_json::json!(["--unsafe"])),
            ("policy", serde_json::json!({"allow":true})),
        ] {
            let mut malicious = request.clone();
            malicious[name] = value;
            assert!(serde_json::from_value::<AiRequest>(malicious).is_err());
        }
    }

    #[test]
    fn ai_start_rejects_provider_or_model_changed_since_review() {
        use crate::services::ai_tools::{AiProvider, AiSettings};

        let saved = AiSettings {
            provider: AiProvider::Claude,
            model: "haiku".into(),
        };
        assert!(validate_ai_tool_selection(&saved, AiProvider::Claude, "haiku").is_ok());
        assert_eq!(
            validate_ai_tool_selection(&saved, AiProvider::Codex, "haiku")
                .unwrap_err()
                .code,
            ErrorCode::Conflict
        );
        assert_eq!(
            validate_ai_tool_selection(&saved, AiProvider::Claude, "other")
                .unwrap_err()
                .code,
            ErrorCode::Conflict
        );
    }

    #[test]
    fn git_start_allows_fetch_only_for_trusted_workspace_owner() {
        let root = std::env::temp_dir().join(format!("arp-git-ipc-gate-{}", Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let workspace = workspaces
            .open(
                "workspace-test",
                root.clone(),
                WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let id = workspace.id();
        let fetch = GitRequest::FetchUpstream {};
        assert_eq!(
            validate_git_start(&workspaces, "other-window", id, &fetch)
                .err()
                .unwrap()
                .code,
            ErrorCode::Unauthorized
        );
        assert_eq!(
            validate_git_start(&workspaces, "workspace-test", id, &fetch)
                .err()
                .unwrap()
                .code,
            ErrorCode::Untrusted
        );
        workspaces
            .set_trust("workspace-test", id, WorkspaceTrust::Trusted)
            .unwrap();
        assert!(validate_git_start(&workspaces, "workspace-test", id, &fetch).is_ok());
        assert!(
            validate_git_start(&workspaces, "workspace-test", id, &GitRequest::Status {}).is_ok()
        );
        workspaces
            .set_trust("workspace-test", id, WorkspaceTrust::Untrusted)
            .unwrap();
        assert_eq!(
            validate_git_start(&workspaces, "workspace-test", id, &fetch)
                .err()
                .unwrap()
                .code,
            ErrorCode::Untrusted
        );
        workspaces.close("workspace-test", id).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn branch_reply_is_redacted_after_trust_is_revoked_and_granted_again() {
        let root = std::env::temp_dir().join(format!("arp-git-ipc-auth-{}", Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let workspace = workspaces
            .open(
                "workspace-test",
                root.clone(),
                WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let workspace_id = workspace.id();
        let captured_generation = workspaces
            .set_trust("workspace-test", workspace_id, WorkspaceTrust::Trusted)
            .unwrap()
            .trust_generation();
        workspaces
            .set_trust("workspace-test", workspace_id, WorkspaceTrust::Untrusted)
            .unwrap();
        workspaces
            .set_trust("workspace-test", workspace_id, WorkspaceTrust::Trusted)
            .unwrap();

        let reply = GitReply::Response(GitResponse::LocalConflicts {
            session: "opaque-session".into(),
            conflicts: Vec::new(),
        });
        assert_eq!(
            authorize_git_reply_delivery(
                &workspaces,
                "workspace-test",
                workspace_id,
                captured_generation,
                &reply,
            )
            .unwrap_err()
            .code,
            crate::services::git::GitErrorCode::Stale
        );

        workspaces.close("workspace-test", workspace_id).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn fetch_success_is_stale_after_trust_is_revoked_and_granted_again() {
        use crate::services::git::{GitError, GitErrorCode};

        let root = std::env::temp_dir().join(format!("arp-fetch-ipc-auth-{}", Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let workspaces = WorkspaceRegistry::new().unwrap();
        let workspace = workspaces
            .open(
                "workspace-test",
                root.clone(),
                WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap();
        let workspace_id = workspace.id();
        let captured_generation = workspaces
            .set_trust("workspace-test", workspace_id, WorkspaceTrust::Trusted)
            .unwrap()
            .trust_generation();
        let success = GitReply::Response(GitResponse::FetchCompleted { forced: false });
        assert!(
            authorize_git_reply_delivery(
                &workspaces,
                "workspace-test",
                workspace_id,
                captured_generation,
                &success,
            )
            .is_ok()
        );

        workspaces
            .set_trust("workspace-test", workspace_id, WorkspaceTrust::Untrusted)
            .unwrap();
        workspaces
            .set_trust("workspace-test", workspace_id, WorkspaceTrust::Trusted)
            .unwrap();
        let stale = authorize_git_reply_delivery(
            &workspaces,
            "workspace-test",
            workspace_id,
            captured_generation,
            &success,
        )
        .unwrap_err();
        assert_eq!(stale.code, GitErrorCode::Stale);
        assert_eq!(
            stale.message,
            "O workspace ou sua autorização mudou durante o fetch. Atualize o estado Git."
        );
        assert!(stale.may_have_changed);

        let wrong_window = authorize_git_reply_delivery(
            &workspaces,
            "other-window",
            workspace_id,
            captured_generation,
            &success,
        )
        .unwrap_err();
        assert_eq!(wrong_window.code, GitErrorCode::Unauthorized);
        assert_eq!(wrong_window.message, stale.message);
        assert!(wrong_window.may_have_changed);

        for response in [
            GitResponse::Completed,
            GitResponse::Status {
                entries: Vec::new(),
                revision: None,
                revision_error: None,
            },
            GitResponse::Diff {
                text: "fixture".into(),
            },
        ] {
            let reply = GitReply::Response(response);
            assert_eq!(
                authorize_git_reply_delivery(
                    &workspaces,
                    "workspace-test",
                    workspace_id,
                    captured_generation,
                    &reply
                )
                .unwrap_err()
                .code,
                GitErrorCode::Stale
            );
        }
        let service = crate::services::git::GitService::new(None).unwrap();
        for request in [
            GitRequest::Status {},
            GitRequest::Diff { staged: false },
            GitRequest::PullUpstream {},
            GitRequest::PushUpstream {},
        ] {
            let error = service
                .execute_with_generation(
                    &workspaces,
                    "workspace-test",
                    workspace_id,
                    request,
                    &std::sync::atomic::AtomicBool::new(false),
                    Some(captured_generation),
                )
                .unwrap_err();
            assert_eq!(error.code, GitErrorCode::Stale);
            assert!(!error.may_have_changed);
        }

        // A failed fetch already carries its own uncertainty and must not be redacted.
        let mut original_error = GitError::new(GitErrorCode::Cancelled);
        original_error.may_have_changed = true;
        let failure = GitReply::Error(original_error);
        assert!(
            authorize_git_reply_delivery(
                &workspaces,
                "workspace-test",
                workspace_id,
                captured_generation,
                &failure,
            )
            .is_ok()
        );
        if let GitReply::Error(error) = failure {
            assert_eq!(error.code, GitErrorCode::Cancelled);
            assert!(error.may_have_changed);
        } else {
            panic!("expected original fetch error");
        }

        workspaces.close("workspace-test", workspace_id).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}

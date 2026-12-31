#![cfg(target_os = "linux")]

use std::{fs, path::PathBuf, process::Command};

use arp_poc::{
    core::{
        operation::{
            LONG_OPERATION_LIMIT, OperationError, OperationKind, OperationRegistry, OperationState,
        },
        workspace::{WorkspaceError, WorkspaceRegistry, WorkspaceTarget},
    },
    ipc::ALLOWED_COMMANDS,
};
use uuid::Uuid;

struct DemoProject(PathBuf);

impl DemoProject {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("arp-ipc-{}", Uuid::new_v4()));
        fs::create_dir(&path).expect("create demonstration project");
        Self(path)
    }

    fn open(
        &self,
        registry: &WorkspaceRegistry,
        window: &str,
    ) -> arp_poc::core::workspace::Workspace {
        registry
            .open(
                window,
                self.0.clone(),
                WorkspaceTarget {
                    php_target: "7.0".to_owned(),
                    laravel_major: None,
                },
            )
            .expect("open demonstration workspace")
    }
}

impl Drop for DemoProject {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("could not remove demonstration project: {error}");
        }
    }
}

#[test]
fn operation_ids_cannot_cross_window_or_workspace_boundaries() {
    let project = DemoProject::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let owner = project.open(&workspaces, "main");
    let other = project.open(&workspaces, "comparison");
    let operations = OperationRegistry::new();
    let operation = operations
        .start(&workspaces, "main", owner.id(), OperationKind::Persistent)
        .unwrap();
    assert_eq!(
        operations.cancel("main", other.id(), operation.id),
        Err(OperationError::Unauthorized)
    );
    assert!(operations.get("main", owner.id(), operation.id).is_ok());

    assert_eq!(
        operations.get("comparison", owner.id(), operation.id),
        Err(OperationError::Unauthorized)
    );
    assert_eq!(
        operations.get("main", other.id(), operation.id),
        Err(OperationError::Unauthorized)
    );
    assert_eq!(
        operations.cancel("comparison", owner.id(), operation.id),
        Err(OperationError::Unauthorized)
    );
}

#[test]
fn invalid_workspace_target_and_excess_concurrency_fail_explicitly() {
    let project = DemoProject::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    assert_eq!(
        workspaces
            .open(
                "main",
                project.0.clone(),
                WorkspaceTarget {
                    php_target: "8.2".to_owned(),
                    laravel_major: Some(6),
                },
            )
            .err(),
        Some(WorkspaceError::UnsupportedTarget)
    );
    let workspace = project.open(&workspaces, "main");
    let operations = OperationRegistry::new();
    let active: Vec<_> = (0..LONG_OPERATION_LIMIT)
        .map(|_| {
            operations
                .start(
                    &workspaces,
                    "main",
                    workspace.id(),
                    OperationKind::Persistent,
                )
                .unwrap()
        })
        .collect();
    assert_eq!(
        operations.start(
            &workspaces,
            "main",
            workspace.id(),
            OperationKind::Persistent
        ),
        Err(OperationError::LimitExceeded)
    );
    for operation in active {
        operations
            .finish("main", workspace.id(), operation.id, OperationState::Failed)
            .unwrap();
    }
}

#[test]
fn cancellation_is_idempotent_and_late_completion_cannot_report_success() {
    let project = DemoProject::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    let operations = OperationRegistry::new();
    let operation = operations
        .start(
            &workspaces,
            "main",
            workspace.id(),
            OperationKind::Persistent,
        )
        .unwrap();

    assert_eq!(
        operations
            .cancel("main", workspace.id(), operation.id)
            .unwrap()
            .state,
        OperationState::Cancelled
    );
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

#[test]
fn workspace_teardown_cancels_processes_before_revoking_the_workspace() {
    let project = DemoProject::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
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

    operations.cancel_workspace("main", workspace.id()).unwrap();
    assert_eq!(
        operations
            .get("main", workspace.id(), operation.id)
            .unwrap()
            .state,
        OperationState::Cancelled
    );
    workspaces.close("main", workspace.id()).unwrap();
    assert_eq!(
        workspaces.get("main", workspace.id()).err(),
        Some(WorkspaceError::Unauthorized)
    );
}

#[test]
fn tauri_acl_contains_only_the_window_scoped_typed_command_allowlist() {
    let permission = include_str!("../permissions/poc.toml");
    let build_script = include_str!("../build.rs");
    let capability: serde_json::Value =
        serde_json::from_str(include_str!("../capabilities/poc.json")).unwrap();
    let workspace_capability: serde_json::Value =
        serde_json::from_str(include_str!("../capabilities/workspace.json")).unwrap();
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();

    assert_eq!(capability["windows"], serde_json::json!(["main"]));
    assert_eq!(
        capability["permissions"],
        serde_json::json!(["poc-window-management"])
    );
    assert_eq!(
        workspace_capability["windows"],
        serde_json::json!(["workspace-*"])
    );
    assert_eq!(
        workspace_capability["permissions"],
        serde_json::json!(["poc-workspace-commands"])
    );
    let security = &config["app"]["security"];
    assert_eq!(
        security["capabilities"],
        serde_json::json!(["poc", "workspace"])
    );
    assert_eq!(security["assetProtocol"]["enable"], false);
    let production_csp = security["csp"].as_str().unwrap();
    assert!(production_csp.contains("connect-src ipc: http://ipc.localhost"));
    assert!(!production_csp.contains("https:"));
    let production_directives = production_csp.split(';').map(str::trim).collect::<Vec<_>>();
    assert!(production_directives.contains(&"style-src 'self' 'unsafe-inline'"));
    assert!(production_directives.contains(&"script-src 'self'"));
    assert!(
        production_directives
            .iter()
            .filter(|directive| !directive.starts_with("style-src "))
            .all(|directive| !directive.contains("unsafe-inline"))
    );
    assert!(!production_csp.contains("unsafe-eval"));
    assert!(production_csp.contains("worker-src 'self' blob:"));
    assert!(production_csp.contains("object-src 'none'"));
    assert!(production_csp.contains("base-uri 'none'"));
    let development_csp = security["devCsp"].as_str().unwrap();
    assert!(development_csp.contains("worker-src 'self' blob:"));
    assert!(!development_csp.contains("https:"));
    let development_directives = development_csp
        .split(';')
        .map(str::trim)
        .collect::<Vec<_>>();
    assert!(development_directives.contains(&"style-src 'self' 'unsafe-inline'"));
    assert!(development_directives.contains(&"script-src 'self'"));
    assert!(
        development_directives
            .iter()
            .filter(|directive| !directive.starts_with("style-src "))
            .all(|directive| !directive.contains("unsafe-inline"))
    );
    assert_eq!(
        ALLOWED_COMMANDS,
        [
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
            "credentials_probe"
        ]
    );
    for command in ALLOWED_COMMANDS {
        assert!(permission.contains(&format!("\"{command}\"")));
        assert!(build_script.contains(&format!("\"{command}\"")));
    }
    let workspace_commands = permission.split("[[permission]]").nth(2).unwrap();
    assert!(!workspace_commands.contains("workspace_window_new"));
    for command in ALLOWED_COMMANDS {
        if !matches!(*command, "workspace_window_new" | "credentials_probe") {
            assert!(workspace_commands.contains(&format!("\"{command}\"")));
        }
    }
    assert!(workspace_commands.contains("\"file_read\""));
    assert!(workspace_commands.contains("\"file_save\""));
    assert!(workspace_commands.contains("\"file_recovery_read\""));
    assert!(workspace_commands.contains("\"file_recovery_write\""));
    assert!(workspace_commands.contains("\"file_recovery_clear\""));
    assert!(workspace_commands.contains("\"language_start\""));
    assert!(workspace_commands.contains("\"language_change\""));
    assert!(workspace_commands.contains("\"language_request\""));
    assert!(workspace_commands.contains("\"language_cancel\""));
    assert!(workspace_commands.contains("\"language_stop\""));
    assert!(!workspace_commands.contains("credentials_probe"));
    assert!(!permission.contains("dialog:allow-open"));
    assert!(!permission.contains("shell_execute"));
    assert!(!permission.contains("filesystem_read"));
}

#[test]
fn service_task_cancellation_waits_for_cleanup_and_delivers_after_terminal_state() {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
            mpsc,
        },
        thread,
        time::{Duration, Instant},
    };
    let project = DemoProject::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    let operations = Arc::new(OperationRegistry::new());
    let cleaned = Arc::new(AtomicBool::new(false));
    let task_cleaned = Arc::clone(&cleaned);
    let callback_operations = Arc::clone(&operations);
    let (sender, receiver) = mpsc::channel();
    let workspace_id = workspace.id();
    let operation = operations
        .spawn_task(
            &workspaces,
            "main",
            workspace_id,
            move |cancel| {
                let deadline = Instant::now() + Duration::from_secs(2);
                while !cancel.load(Ordering::Acquire) && Instant::now() < deadline {
                    thread::sleep(Duration::from_millis(5));
                }
                thread::sleep(Duration::from_millis(50));
                task_cleaned.store(true, Ordering::Release);
                (OperationState::Cancelled, 42)
            },
            move |id, value| {
                let state = callback_operations
                    .get("main", workspace_id, id)
                    .unwrap()
                    .state;
                sender.send((id, value, state)).unwrap();
            },
        )
        .unwrap();
    let cancelled = operations
        .cancel("main", workspace_id, operation.id)
        .unwrap();
    assert!(cleaned.load(Ordering::Acquire));
    assert_eq!(cancelled.state, OperationState::Cancelled);
    assert_eq!(
        receiver.recv_timeout(Duration::from_secs(1)).unwrap(),
        (operation.id, Some(42), OperationState::Cancelled)
    );
}

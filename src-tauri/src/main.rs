use arp_poc::{
    core::{operation::OperationRegistry, workspace::WorkspaceRegistry},
    ipc,
    services::language::LanguageService,
};
use tauri::Manager;

#[cfg(target_os = "linux")]
fn startup_directory(
    args: &[std::ffi::OsString],
) -> Result<Option<&std::path::Path>, &'static str> {
    match args {
        [] => Ok(None),
        [path] if !path.is_empty() && !path.as_encoded_bytes().starts_with(b"-") => {
            Ok(Some(std::path::Path::new(path)))
        }
        _ => Err("Uso: arpi [pasta]  (exemplo: arpi .)"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    let (args, detached) = {
        let mut args = std::env::args_os().skip(1).collect::<Vec<_>>();
        if args
            .first()
            .is_some_and(|arg| arg == "--internal-ai-capture")
        {
            std::process::exit(arp_poc::services::ai_tools::run_internal_capture_worker(
                &args[1..],
            ));
        }
        if args
            .first()
            .is_some_and(|arg| arg == "--internal-analyzer-supervisor")
        {
            std::process::exit(
                arp_poc::services::language::run_internal_analyzer_supervisor(&args[1..]),
            );
        }
        let detached = args.first().is_some_and(|arg| arg == "--internal-detached");
        if detached {
            args.remove(0);
        }
        (args, detached)
    };
    #[cfg(feature = "us5-desktop-fixture")]
    if args
        .first()
        .is_some_and(|arg| arg == "--internal-us5-fixture-info")
    {
        if args.len() != 1 {
            return Err("invalid fixture info arguments".into());
        }
        println!("{}", arp_poc::services::ai_tools::desktop_fixture::info());
        return Ok(());
    }
    let workspaces = WorkspaceRegistry::new()?;
    #[cfg(target_os = "linux")]
    {
        if let Some(directory) = startup_directory(&args)? {
            workspaces
                .open_initial(directory)
                .map_err(|error| format!("arpi: {error}"))?;
        }
        use std::io::IsTerminal;
        let invoked_as_arpi = std::env::args_os().next().is_some_and(|name| {
            std::path::Path::new(&name)
                .file_name()
                .is_some_and(|name| name == "arpi")
        });
        if !detached && invoked_as_arpi && std::io::stdin().is_terminal() {
            use std::os::unix::process::CommandExt;
            use std::process::{Command, Stdio};

            let mut command = Command::new(std::env::current_exe()?);
            command
                .arg0("arpi")
                .arg("--internal-detached")
                .args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::null());
            // Only the async-signal-safe setsid syscall runs between fork and exec.
            unsafe {
                command.pre_exec(|| rustix::process::setsid().map(|_| ()).map_err(Into::into));
            }
            command
                .spawn()
                .map_err(|error| format!("arpi: falha ao iniciar: {error}"))?;
            return Ok(());
        }
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(workspaces)
        .manage(OperationRegistry::new())
        .manage(LanguageService::default())
        .manage(arp_poc::services::ai_mock::AiMockService::default())
        .manage(arp_poc::services::search::SearchService::new())
        .manage(arp_poc::services::terminal::TerminalService::new())
        .setup(|app| {
            #[cfg(feature = "us5-desktop-fixture")]
            {
                if app.config().identifier != "local.arp.us5fixture" {
                    return Err("US5 fixture requires its dedicated Tauri identifier".into());
                }
                arp_poc::services::ai_tools::desktop_fixture::initialize()
                    .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
                if let Some(window) = app.get_webview_window("main") {
                    window.set_title("ArP · FIXTURE US5 · offline")?;
                }
            }
            let recovery_dir = app.path().app_data_dir()?.join("git-conflict-recovery");
            app.manage(arp_poc::services::git::GitService::with_recovery_dir(
                recovery_dir,
            )?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ipc::workspace_open,
            ipc::workspace_set_target,
            ipc::workspace_set_trust,
            ipc::workspace_mark_dirty,
            ipc::workspace_close,
            ipc::workspace_list_children,
            ipc::workspace_find_files,
            ipc::workspace_create_entry,
            ipc::workspace_session_read,
            ipc::workspace_session_write,
            ipc::workspace_session_forget,
            ipc::editor_settings_read,
            ipc::editor_settings_write,
            ipc::operation_cancel,
            ipc::workspace_window_new,
            ipc::file_read,
            ipc::file_save,
            ipc::file_recovery_read,
            ipc::file_recovery_write,
            ipc::file_recovery_clear,
            ipc::ai_start,
            ipc::ai_discard,
            ipc::ai_watch,
            ipc::ai_tools_status,
            ipc::ai_settings_write,
            ipc::search_start,
            ipc::search_watch,
            ipc::search_output,
            ipc::search_cancel,
            ipc::search_close,
            ipc::git_start,
            ipc::git_remote_select,
            ipc::terminal_open,
            ipc::terminal_input,
            ipc::terminal_resize,
            ipc::terminal_output,
            ipc::terminal_close,
            ipc::language_start,
            ipc::language_change,
            ipc::language_request,
            ipc::language_cancel,
            ipc::language_stop,
            ipc::credentials_probe,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let workspaces = window.state::<WorkspaceRegistry>();
                match workspaces.current(window.label()) {
                    Ok(Some(workspace)) => {
                        api.prevent_close();
                        if window.set_enabled(false).is_err() {
                            eprintln!("INTERNAL while disabling a closing workspace window");
                            return;
                        }
                        let closing_window = window.clone();
                        let app = window.app_handle().clone();
                        tauri::async_runtime::spawn_blocking(move || {
                            if let Err(error) = ipc::teardown_workspace(
                                &app,
                                closing_window.label(),
                                workspace.id(),
                            ) {
                                eprintln!("workspace cleanup failed: {:?}", error.code);
                                let title =
                                    if error.code == arp_poc::core::error::ErrorCode::Conflict {
                                        "ArP — salve o arquivo antes de fechar"
                                    } else {
                                        "ArP — falha ao encerrar workspace"
                                    };
                                if closing_window.set_title(title).is_err() {
                                    eprintln!("INTERNAL while updating close feedback");
                                }
                                if closing_window.set_enabled(true).is_err() {
                                    eprintln!("INTERNAL while restoring workspace input");
                                }
                                return;
                            }
                            if closing_window.destroy().is_err() {
                                eprintln!("INTERNAL while closing workspace window");
                            }
                        });
                    }
                    Ok(None) => {}
                    Err(_) => {
                        api.prevent_close();
                        eprintln!("INTERNAL while checking workspace window state");
                    }
                }
            }
        })
        .run(tauri::generate_context!())?;
    Ok(())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::startup_directory;
    use std::path::Path;

    #[test]
    fn accepts_only_a_single_directory_or_the_welcome_screen() {
        assert_eq!(startup_directory(&[]), Ok(None));
        for path in [".", "../loja", "/tmp/projeto á", "./-loja"] {
            assert_eq!(startup_directory(&[path.into()]), Ok(Some(Path::new(path))));
        }
        assert!(startup_directory(&["".into()]).is_err());
        assert!(startup_directory(&["--unknown".into()]).is_err());
        assert!(startup_directory(&["a".into(), "b".into()]).is_err());
    }
}

fn main() {
    println!("cargo:rerun-if-changed=../scripts/poc/us5-desktop-fixture/tool.c");
    println!("cargo:rerun-if-changed=../scripts/poc/us5-desktop-fixture/build.py");
    if std::env::var_os("CARGO_FEATURE_US5_DESKTOP_FIXTURE").is_some() {
        assert_eq!(
            std::env::var("PROFILE").as_deref(),
            Ok("debug"),
            "US5 fixture is debug-only; release is forbidden"
        );
        let status = std::process::Command::new("/usr/bin/python3")
            .args(["../scripts/poc/us5-desktop-fixture/build.py", "--out"])
            .arg(std::env::var_os("OUT_DIR").expect("OUT_DIR"))
            .status()
            .expect("local US5 fixture builder must start");
        assert!(status.success(), "US5 fixture build failed; no fallback");
    }
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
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
        ]),
    ))
    .expect("Tauri security manifest must be valid");
}

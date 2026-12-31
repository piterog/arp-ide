#![cfg(target_os = "linux")]
//! Public service contract; legacy raw-path execution cases live in cfg(test) only.
use arp_poc::{
    core::workspace::{WorkspaceRegistry, WorkspaceTarget, WorkspaceTrust},
    services::{
        ai_mock::AiMockService,
        ai_tools::{self, AiProvider, AiSettings, ToolPolicy},
        git::GitService,
    },
};
use std::{fs, path::PathBuf, process::Command, sync::atomic::AtomicBool};
use uuid::Uuid;

#[test]
fn production_policy_and_status_never_authorize_an_installed_tool() {
    let status = ai_tools::status(AiSettings::default());
    assert!(
        status
            .tools
            .iter()
            .all(|tool| !tool.validated && tool.version.is_none())
    );
    for provider in [AiProvider::Claude, AiProvider::Codex] {
        assert!(!ToolPolicy::production().has_provider(provider));
    }
}

#[test]
fn public_review_keeps_manual_context_without_execution_authorization() {
    struct Demo(PathBuf);
    impl Drop for Demo {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let demo = Demo(std::env::temp_dir().join(format!("arp-ai-public-{}", Uuid::new_v4())));
    fs::create_dir(&demo.0).unwrap();
    let git = |args: &[&str]| {
        assert!(
            Command::new("/usr/bin/git")
                .args(args)
                .current_dir(&demo.0)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap()
                .status
                .success()
        );
    };
    git(&["init", "-b", "main"]);
    fs::write(demo.0.join("demo.php"), "<?php // staged demo\n").unwrap();
    git(&["add", "--", "demo.php"]);
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = workspaces
        .open(
            "main",
            demo.0.clone(),
            WorkspaceTarget {
                php_target: "8.3".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let service = AiMockService::default();
    let preview = service
        .preview_reviewed(
            &GitService::default(),
            &workspaces,
            "main",
            workspace.id(),
            &AiSettings::default(),
            &demo.0,
            &AtomicBool::new(false),
        )
        .unwrap();
    assert!(preview.generation.is_none());
    assert!(preview.text.contains("staged demo"));
    service.discard("main", workspace.id(), preview.id).unwrap();
}

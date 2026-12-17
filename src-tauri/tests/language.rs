#![cfg(target_os = "linux")]

use std::{fs, path::PathBuf};

use arp_poc::{
    core::{
        error::AppError,
        operation::{
            OperationBudget, OperationError, OperationKind, OperationRegistry, OperationState,
        },
        workspace::{WorkspaceRegistry, WorkspaceTarget},
    },
    services::language::{AnalyzerConfig, LanguageError, LanguageService},
};
use serde_json::Value;
use uuid::Uuid;

const MANIFEST: &str = include_str!("../../fixtures/manifest.json");

fn assert_utf16_prefix(file: &str, line_number: usize, character: usize, expected: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures")
        .join(file);
    let source = fs::read_to_string(path).expect("read fixture source");
    let line = source
        .lines()
        .nth(line_number)
        .expect("fixture line exists");
    let units: Vec<_> = line.encode_utf16().take(character).collect();
    let prefix = String::from_utf16(&units).expect("UTF-16 position ends at a code point boundary");
    assert!(
        prefix.ends_with(expected),
        "{file}:{line_number} at UTF-16 {character} should follow {expected:?}; got {prefix:?}"
    );
}

struct DemoProject(PathBuf);

impl DemoProject {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("arp-language-{}", Uuid::new_v4()));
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
            .unwrap()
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
fn php_7_0_is_a_supported_analysis_target_independent_of_host_runtime() {
    let manifest: Value = serde_json::from_str(MANIFEST).unwrap();
    let php_70 = manifest["targets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|target| target["id"] == "php-7.0")
        .unwrap();
    assert_eq!(php_70["phpTarget"], "7.0");
    assert!(php_70["laravelMajor"].is_null());

    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    let workspace = registry
        .open(
            "main",
            project.0.clone(),
            WorkspaceTarget {
                php_target: "7.0".to_owned(),
                laravel_major: None,
            },
        )
        .expect("PHP 7.0 is a valid target in the manifest");
    assert_eq!(workspace.target().unwrap().php_target, "7.0");
}

#[test]
fn fixture_positions_are_utf16_and_dynamic_laravel_cases_are_exploratory() {
    let manifest: Value = serde_json::from_str(MANIFEST).unwrap();
    assert_eq!(
        manifest["fixtureProfiles"]["php-basic"]["positionEncoding"],
        "utf-16"
    );
    assert_eq!(
        manifest["fixtureProfiles"]["laravel"]["positionEncoding"],
        "utf-16"
    );

    assert_utf16_prefix("php/php-7.0/examples/completion.php", 8, 35, "Greet");
    assert_utf16_prefix("php/php-7.0/examples/completion.php", 14, 22, "mess");
    assert_utf16_prefix("php/php-7.0/examples/first.php", 4, 10, "::");
    assert_utf16_prefix("laravel/laravel-6/examples/eloquent.php", 4, 9, "pub");
    assert_utf16_prefix("laravel/laravel-6/examples/eloquent.php", 5, 6, "::");
    assert_utf16_prefix("laravel/laravel-6/examples/facade.php", 4, 9, "ge");
    assert_utf16_prefix("laravel/laravel-6/examples/facade.php", 5, 7, "::");

    // LSP counts UTF-16 code units: the supplementary emoji occupies two positions.
    let line = "é😀Greet";
    let utf16_character = line.encode_utf16().count() - "Greet".encode_utf16().count();
    assert_eq!(utf16_character, 3);
    assert_eq!(
        line.encode_utf16()
            .skip(utf16_character)
            .collect::<Vec<_>>(),
        "Greet".encode_utf16().collect::<Vec<_>>()
    );

    let cases = manifest["cases"].as_array().unwrap();
    for id in [
        "eloquent-completion",
        "eloquent-definition",
        "facade-completion",
        "facade-definition",
    ] {
        let case = cases.iter().find(|case| case["id"] == id).unwrap();
        assert_eq!(case["appliesTo"], "laravel");
        assert_eq!(case["classification"], "exploratory");
    }
    for target in manifest["targets"].as_array().unwrap() {
        let case_ids = target["caseIds"].as_array().unwrap();
        assert!(case_ids.iter().any(|id| id == "completion"));
        if target["laravelMajor"].is_null() {
            assert!(
                !case_ids
                    .iter()
                    .any(|id| id.as_str().unwrap().starts_with("eloquent-")
                        || id.as_str().unwrap().starts_with("facade-"))
            );
        } else {
            for id in [
                "eloquent-completion",
                "eloquent-definition",
                "facade-completion",
                "facade-definition",
            ] {
                assert!(case_ids.iter().any(|case_id| case_id == id));
            }
        }
    }
}

#[test]
fn language_operation_budgets_and_stale_completion_after_cancel_are_explicit() {
    assert_eq!(
        OperationBudget::for_kind(OperationKind::Point).timeout_ms,
        Some(60_000)
    );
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

    let project = DemoProject::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = workspaces
        .open(
            "main",
            project.0.clone(),
            WorkspaceTarget {
                php_target: "7.0".to_owned(),
                laravel_major: None,
            },
        )
        .unwrap();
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
fn missing_analyzer_has_a_structured_tool_missing_error_code() {
    let project = DemoProject::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    workspaces
        .set_trust(
            "main",
            workspace.id(),
            arp_poc::core::workspace::WorkspaceTrust::Trusted,
        )
        .unwrap();
    let service = LanguageService::new(AnalyzerConfig {
        php_runtime: "php".into(),
        phpactor_phar: project.0.join("missing-phpactor.phar"),
        #[cfg(debug_assertions)]
        test_supervisor_executable: Some(PathBuf::from(env!("CARGO_BIN_EXE_arp-poc"))),
    });
    assert_eq!(
        service.start(&workspaces, "main", workspace.id()),
        Err(LanguageError::ToolMissing)
    );
    let error = AppError::from(LanguageError::ToolMissing);
    let serialized = serde_json::to_value(error).unwrap();
    assert_eq!(serialized["code"], "TOOL_MISSING");
    assert_eq!(serialized["retryable"], true);
    assert!(serialized["operationId"].is_null());
}

#[test]
fn closing_workspace_collects_an_analyzer_still_initializing() {
    while_initializing(|service, _, id| service.stop_workspace("main", id));
}

#[test]
fn revoking_trust_collects_an_analyzer_still_initializing() {
    while_initializing(|service, registry, id| {
        registry
            .set_trust(
                "main",
                id,
                arp_poc::core::workspace::WorkspaceTrust::Untrusted,
            )
            .unwrap();
        service.stop_workspace("main", id)?;
        assert_eq!(
            service.start(registry, "main", id),
            Err(LanguageError::Untrusted)
        );
        Ok(())
    });
}

fn while_initializing(
    interrupt: impl FnOnce(
        &LanguageService,
        &WorkspaceRegistry,
        arp_poc::core::workspace::WorkspaceId,
    ) -> Result<(), LanguageError>,
) {
    use arp_poc::{
        core::workspace::{WorkspaceRegistry, WorkspaceTarget, WorkspaceTrust},
        services::language::{AnalyzerConfig, LanguageService},
    };
    use std::{
        fs,
        path::PathBuf,
        thread,
        time::{Duration, Instant},
    };
    let root = std::env::temp_dir().join(format!("arp-lsp-startup-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&root).unwrap();
    let script = root.join("stalled.py");
    fs::write(&script, "import os,time\nfrom pathlib import Path\nPath('startup.pid').write_text(str(os.getpid()))\ntime.sleep(30)\n").unwrap();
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
    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let service = LanguageService::new(AnalyzerConfig {
        php_runtime: PathBuf::from("/usr/bin/python3"),
        phpactor_phar: script.clone(),
        #[cfg(debug_assertions)]
        test_supervisor_executable: Some(PathBuf::from(env!("CARGO_BIN_EXE_arp-poc"))),
    });
    let (collected, stopped) = thread::scope(|scope| {
        let start = scope.spawn(|| service.start(&registry, "main", workspace.id()));
        let deadline = Instant::now() + Duration::from_secs(3);
        while !root.join("startup.pid").exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        let pid: i32 = fs::read_to_string(root.join("startup.pid"))
            .unwrap()
            .parse()
            .unwrap();
        let stopped = interrupt(&service, &registry, workspace.id());
        let collected = !PathBuf::from(format!("/proc/{pid}")).exists();
        if !collected {
            // Cleanup the controlled failing baseline before asserting; never touch an unrelated PID.
            let cmdline = fs::read(format!("/proc/{pid}/cmdline")).unwrap();
            assert!(
                cmdline
                    .split(|b| *b == 0)
                    .any(|arg| arg == script.as_os_str().as_encoded_bytes())
            );
            rustix::process::kill_process_group(
                rustix::process::Pid::from_raw(pid).unwrap(),
                rustix::process::Signal::KILL,
            )
            .unwrap();
        }
        assert!(start.join().unwrap().is_err());
        (collected, stopped)
    });
    fs::remove_dir_all(root).unwrap();
    assert!(
        stopped.is_ok(),
        "cleanup must succeed after collecting the controlled process"
    );
    assert!(
        collected,
        "initializing analyzer was missing from teardown registry"
    );
}

#[test]
fn pending_target_blocks_analyzer_even_after_explicit_trust() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    registry.open_initial(&project.0).unwrap();
    let workspace = registry.current("main").unwrap().unwrap();
    registry
        .set_trust(
            "main",
            workspace.id(),
            arp_poc::core::workspace::WorkspaceTrust::Trusted,
        )
        .unwrap();
    let service = LanguageService::new(AnalyzerConfig {
        php_runtime: "/usr/bin/php".into(),
        phpactor_phar: project.0.join("missing.phar"),
        #[cfg(debug_assertions)]
        test_supervisor_executable: Some(PathBuf::from(env!("CARGO_BIN_EXE_arp-poc"))),
    });
    assert_eq!(
        service.start(&registry, "main", workspace.id()),
        Err(LanguageError::InvalidInput)
    );
}

#[path = "language/target.rs"]
mod target_changes;

#![cfg(target_os = "linux")]

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    thread,
};

use arp_poc::core::workspace::{
    WorkspaceError, WorkspaceRegistry, WorkspaceTarget, WorkspaceTrust,
};
use serde_json::json;
use uuid::Uuid;

struct DemoProject(PathBuf);

impl DemoProject {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("arp-poc-workspace-{}", Uuid::new_v4()));
        fs::create_dir(&path).expect("create demonstration project");
        Self(path)
    }

    fn root(&self) -> &Path {
        &self.0
    }
}

impl Drop for DemoProject {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("could not remove demonstration project: {error}");
        }
    }
}

fn target(php: &str, laravel: Option<u32>) -> WorkspaceTarget {
    WorkspaceTarget {
        php_target: php.to_owned(),
        laravel_major: laravel,
    }
}

#[test]
fn workspace_access_and_trust_are_scoped_to_the_owner() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    let first = registry
        .open("main", project.root().into(), target("7.0", None))
        .unwrap();
    let second = registry
        .open("comparison", project.root().into(), target("7.4", Some(6)))
        .unwrap();

    assert_ne!(first.id(), second.id());
    assert_eq!(first.root(), project.root());
    assert_eq!(first.trust(), WorkspaceTrust::Untrusted);
    assert_eq!(
        registry.get("comparison", first.id()).err(),
        Some(WorkspaceError::Unauthorized)
    );
    assert_eq!(
        registry
            .set_trust("comparison", first.id(), WorkspaceTrust::Trusted)
            .err(),
        Some(WorkspaceError::Unauthorized)
    );
    assert_eq!(
        registry.close("comparison", first.id()),
        Err(WorkspaceError::Unauthorized)
    );

    registry
        .set_trust("main", first.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let trusted = registry.get("main", first.id()).unwrap();
    assert_eq!(trusted.trust(), WorkspaceTrust::Trusted);
    assert_eq!(
        registry.get("comparison", second.id()).unwrap().trust(),
        WorkspaceTrust::Untrusted
    );

    registry.close("main", first.id()).unwrap();
    let reopened = registry
        .open("main", project.root().into(), target("7.0", None))
        .unwrap();
    assert_ne!(reopened.id(), first.id());
    assert_eq!(reopened.trust(), WorkspaceTrust::Untrusted);
    assert_eq!(
        registry.get("main", first.id()).err(),
        Some(WorkspaceError::Unauthorized)
    );
    assert_eq!(
        registry.close("main", first.id()),
        Err(WorkspaceError::Unauthorized)
    );
    assert!(registry.get("main", reopened.id()).is_ok());
}

#[test]
fn concurrent_opens_do_not_replace_a_workspace_in_the_same_window() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    thread::scope(|scope| {
        let open = || registry.open("main", project.root().into(), target("7.0", None));
        let first = scope.spawn(open);
        let second = scope.spawn(open);
        let opened = match (first.join().unwrap(), second.join().unwrap()) {
            (Ok(workspace), Err(WorkspaceError::AlreadyOpen))
            | (Err(WorkspaceError::AlreadyOpen), Ok(workspace)) => workspace,
            _ => panic!("exactly one open should succeed"),
        };
        assert_eq!(registry.get("main", opened.id()).unwrap().id(), opened.id());
    });
}

#[test]
fn window_workspace_lookup_tracks_open_and_close_lifecycle() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    assert!(registry.current("main").unwrap().is_none());
    let opened = registry
        .open("main", project.root().into(), target("7.0", None))
        .unwrap();
    assert_eq!(registry.current("main").unwrap().unwrap().id(), opened.id());

    registry.close("main", opened.id()).unwrap();
    assert!(registry.current("main").unwrap().is_none());
}

#[test]
fn window_title_names_the_trusted_branch_before_the_folder() {
    let project = DemoProject::new();
    let folder = project.root().file_name().unwrap().to_str().unwrap();
    let registry = WorkspaceRegistry::new().unwrap();
    assert_eq!(registry.window_title("main").unwrap(), "ArP — Artisan PHP");
    let id = registry
        .open("main", project.root().into(), target("7.0", None))
        .unwrap()
        .id();
    let branch = Some("feature/login".to_owned());
    let plain = format!("{folder} — ArP");

    registry.set_branch("main", id, 0, branch.clone()).unwrap();
    assert_eq!(
        registry.window_title("main").unwrap(),
        plain,
        "restricted: no Git"
    );

    // Trusting bumps the generation from 0 to 1; a reply from before is stale.
    registry
        .set_trust("main", id, WorkspaceTrust::Trusted)
        .unwrap();
    registry.set_branch("main", id, 0, branch.clone()).unwrap();
    assert_eq!(registry.window_title("main").unwrap(), plain);
    registry
        .set_branch("main", id, 1, Some("x\u{202e}y".into()))
        .unwrap();
    assert_eq!(registry.window_title("main").unwrap(), plain);

    registry.set_branch("main", id, 1, branch).unwrap();
    registry.mark_dirty("main", id, true).unwrap();
    assert_eq!(
        registry.window_title("main").unwrap(),
        format!("● feature/login · {folder} — ArP")
    );

    registry
        .set_trust("main", id, WorkspaceTrust::Untrusted)
        .unwrap();
    assert_eq!(registry.window_title("main").unwrap(), format!("● {plain}"));
    registry.mark_dirty("main", id, false).unwrap();
    registry.close("main", id).unwrap();
    assert_eq!(registry.window_title("main").unwrap(), "ArP — Artisan PHP");
}

#[test]
fn validates_the_explicit_php_and_laravel_pair_against_the_matrix() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    assert!(serde_json::from_value::<WorkspaceTarget>(json!({ "phpTarget": "7.0" })).is_err());

    for invalid in [
        target("", None),
        target("7.0.0", None),
        target("5.6", None),
        target("7.0", Some(6)),
        target("8.5", Some(14)),
    ] {
        assert_eq!(
            registry.open("main", project.root().into(), invalid).err(),
            Some(WorkspaceError::UnsupportedTarget)
        );
    }

    for valid in [
        target("7.0", None),
        target("8.6", None),
        target("8.5", Some(13)),
    ] {
        let workspace = registry
            .open("main", project.root().into(), valid.clone())
            .unwrap();
        assert_eq!(workspace.target(), Some(&valid));
        registry.close("main", workspace.id()).unwrap();
    }
}

#[test]
fn checks_roots_without_leaking_them_in_errors() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    let file = project.root().join("source.php");
    fs::write(&file, "<?php\n").unwrap();

    for invalid in [
        PathBuf::from("relative"),
        project.root().join("nul\0"),
        file,
    ] {
        assert_eq!(
            registry.open("main", invalid, target("7.0", None)).err(),
            Some(WorkspaceError::InvalidRoot)
        );
    }
    let error = registry
        .open("main", project.root().join("missing"), target("7.0", None))
        .err()
        .unwrap();
    assert_eq!(error, WorkspaceError::RootUnavailable(ErrorKind::NotFound));
    assert!(!error.to_string().contains(project.root().to_str().unwrap()));
    assert!(
        registry
            .open("main", project.root().into(), target("7.0", None))
            .is_ok()
    );
}

#[test]
fn the_public_workspace_shape_omits_the_root_and_window_label() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    let workspace = registry
        .open("main", project.root().into(), target("7.0", None))
        .unwrap();
    let data = serde_json::to_value(workspace).unwrap();

    assert!(data["id"].is_string());
    assert_eq!(
        data,
        json!({
            "id": data["id"],
            "trust": "untrusted",
            "label": project.root().file_name().unwrap().to_str().unwrap(),
            "analysis":{"state":"defined","source":"manual","target":target("7.0",None),"generation":0},
        })
    );
}

mod paths {
    use super::*;
    use arp_poc::security::paths::PathError;
    use rustix::fs::{CWD, Mode, RenameFlags, mkfifoat, renameat_with};
    use std::{fs::File, io::Read, os::unix::fs::symlink, sync::Barrier};

    fn read_text(mut file: File) -> String {
        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();
        contents
    }

    #[test]
    fn accepts_regular_files_and_rejects_escapes_links_and_special_files() {
        let project = DemoProject::new();
        let outside = DemoProject::new();
        let directory = project.root().join("código fonte");
        fs::create_dir(&directory).unwrap();
        let source = directory.join("edição.php");
        let sentinel = outside.root().join("sentinel.php");
        fs::write(&source, "inside").unwrap();
        fs::write(&sentinel, "outside").unwrap();
        symlink(&source, project.root().join("internal-link")).unwrap();
        symlink(&sentinel, project.root().join("external-link")).unwrap();
        symlink(outside.root(), project.root().join("linked-directory")).unwrap();
        mkfifoat(CWD, project.root().join("pipe"), Mode::RUSR).unwrap();

        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open("main", project.root().into(), target("7.0", None))
            .unwrap();
        let open = |path| registry.open_file("main", workspace.id(), path);
        assert_eq!(
            read_text(open(Path::new("código fonte/edição.php")).unwrap()),
            "inside"
        );

        for path in [
            Path::new(""),
            Path::new("../file"),
            Path::new("a/../file"),
            Path::new("a\0b"),
            &sentinel,
        ] {
            assert_eq!(
                open(path).unwrap_err(),
                WorkspaceError::Path(PathError::InvalidRelativePath)
            );
        }
        for path in [
            "internal-link",
            "external-link",
            "linked-directory/sentinel.php",
        ] {
            assert_eq!(
                open(Path::new(path)).unwrap_err(),
                WorkspaceError::Path(PathError::RestrictedResolution)
            );
        }
        for path in ["pipe", "código fonte"] {
            assert_eq!(
                open(Path::new(path)).unwrap_err(),
                WorkspaceError::Path(PathError::NotRegularFile)
            );
        }
        assert_eq!(fs::read_to_string(sentinel).unwrap(), "outside");
    }

    #[test]
    fn keeps_the_authorized_root_when_its_path_is_replaced() {
        let parent = DemoProject::new();
        let outside = DemoProject::new();
        let selected = parent.root().join("project");
        fs::create_dir(&selected).unwrap();
        fs::write(selected.join("source.php"), "inside").unwrap();
        fs::write(outside.root().join("source.php"), "outside").unwrap();

        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open("main", selected.clone(), target("7.0", None))
            .unwrap();
        fs::rename(&selected, parent.root().join("original")).unwrap();
        symlink(outside.root(), &selected).unwrap();

        let path = Path::new("source.php");
        assert_eq!(
            read_text(registry.open_file("main", workspace.id(), path).unwrap()),
            "inside"
        );
        assert_eq!(
            registry.open("other", selected, target("7.0", None)).err(),
            Some(WorkspaceError::Path(PathError::RestrictedResolution))
        );
        registry.close("main", workspace.id()).unwrap();
        assert_eq!(
            registry
                .open_file("main", workspace.id(), path)
                .unwrap_err(),
            WorkspaceError::Unauthorized
        );
    }

    #[test]
    fn never_reads_the_external_sentinel_during_concurrent_symlink_swaps() {
        let project = DemoProject::new();
        let outside = DemoProject::new();
        let live = project.root().join("live");
        let alternate = project.root().join("alternate");
        fs::create_dir(&live).unwrap();
        fs::write(live.join("file.php"), "inside").unwrap();
        fs::write(outside.root().join("file.php"), "outside").unwrap();
        symlink(outside.root(), &alternate).unwrap();

        let registry = WorkspaceRegistry::new().unwrap();
        let id = registry
            .open("main", project.root().into(), target("7.0", None))
            .unwrap()
            .id();
        let start = Barrier::new(2);
        thread::scope(|scope| {
            scope.spawn(|| {
                start.wait();
                for _ in 0..2_000 {
                    renameat_with(CWD, &live, CWD, &alternate, RenameFlags::EXCHANGE).unwrap();
                }
            });
            start.wait();
            for _ in 0..2_000 {
                match registry.open_file("main", id, Path::new("live/file.php")) {
                    Ok(file) => assert_eq!(read_text(file), "inside"),
                    Err(WorkspaceError::Path(PathError::RestrictedResolution)) => (),
                    Err(error) => panic!("unexpected path error: {error}"),
                }
            }
        });
        assert_eq!(
            fs::read_to_string(outside.root().join("file.php")).unwrap(),
            "outside"
        );
    }
}

#[test]
fn beginning_teardown_revokes_new_access_before_handles_are_released() {
    use arp_poc::core::workspace::{WorkspaceRegistry, WorkspaceTarget, WorkspaceTrust};
    let path = std::env::temp_dir().join(format!("arp-closing-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&path).unwrap();
    let registry = WorkspaceRegistry::new().unwrap();
    let workspace = registry
        .open(
            "main",
            path.clone(),
            WorkspaceTarget {
                php_target: "7.0".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    registry.begin_close("main", workspace.id()).unwrap();
    assert!(registry.get("main", workspace.id()).is_err());
    assert!(
        registry
            .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
            .is_err()
    );
    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Untrusted)
        .unwrap();
    registry.close("main", workspace.id()).unwrap();
    std::fs::remove_dir(path).unwrap();
}

#[test]
fn unsaved_buffer_blocks_native_teardown_until_owner_marks_it_clean() {
    use arp_poc::core::workspace::{WorkspaceError, WorkspaceRegistry, WorkspaceTarget};
    let path = std::env::temp_dir().join(format!("arp-dirty-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&path).unwrap();
    let registry = WorkspaceRegistry::new().unwrap();
    let workspace = registry
        .open(
            "main",
            path.clone(),
            WorkspaceTarget {
                php_target: "7.0".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    assert!(registry.mark_dirty("other", workspace.id(), true).is_err());
    registry.mark_dirty("main", workspace.id(), true).unwrap();
    assert_eq!(
        registry.begin_close("main", workspace.id()),
        Err(WorkspaceError::UnsavedBuffers)
    );
    assert!(registry.get("main", workspace.id()).is_ok());
    registry.mark_dirty("main", workspace.id(), false).unwrap();
    registry.begin_close("main", workspace.id()).unwrap();
    registry.close("main", workspace.id()).unwrap();
    std::fs::remove_dir(path).unwrap();
}

#[test]
fn startup_selects_only_main_without_trust_and_rejects_links_and_files() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    let folder = project.root().join("minha aplicação");
    fs::create_dir(&folder).unwrap();
    let link = project.root().join("link");
    std::os::unix::fs::symlink(&folder, &link).unwrap();
    let file = folder.join("demo.php");
    fs::write(&file, "<?php").unwrap();
    for invalid in [link.clone(), link.join(".."), file, folder.join("missing")] {
        assert!(registry.open_initial(&invalid).is_err());
        assert!(registry.current("main").unwrap().is_none());
    }
    registry.open_initial(&folder).unwrap();
    let opened = registry.current("main").unwrap().unwrap();
    assert_eq!(opened.root(), folder);
    assert_eq!(opened.trust(), WorkspaceTrust::Untrusted);
    assert_eq!(opened.target(), None);
    assert!(registry.current("workspace-other").unwrap().is_none());
    registry.close("main", opened.id()).unwrap();
    assert!(registry.current("main").unwrap().is_none());
}

fn initial_snapshot(project: &Path) -> serde_json::Value {
    let registry = WorkspaceRegistry::new().unwrap();
    registry.open_initial(project).unwrap();
    let opened = registry.current("main").unwrap().unwrap();
    assert_eq!(opened.trust(), WorkspaceTrust::Untrusted);
    let snapshot = serde_json::to_value(&opened).unwrap();
    assert!(!snapshot.to_string().contains(project.to_str().unwrap()));
    snapshot
}

#[test]
fn composer_precedence_ranges_and_supported_pairs() {
    let project = DemoProject::new();
    for (manifest, php, laravel, source) in [
        (
            include_str!("../../fixtures/php/php-8.2/composer.json"),
            "8.2",
            None,
            "platform",
        ),
        (
            include_str!("../../fixtures/laravel/laravel-11/composer.json"),
            "8.4",
            Some(11),
            "platform",
        ),
        (
            r#"{"require":{"php":"^8.1"},"config":{"platform":{"php":"8.3.2"}}}"#,
            "8.3",
            None,
            "platform",
        ),
        (r#"{"require":{"php":"8.2.*"}}"#, "8.2", None, "exact"),
        (r#"{"require":{"php":"8.2.1"}}"#, "8.2", None, "exact"),
        (r#"{"require":{"php":"^8.1"}}"#, "8.1", None, "minimum"),
        (r#"{"require":{"php":"~8.1.3"}}"#, "8.1", None, "minimum"),
        (r#"{"require":{"php":">=8.1"}}"#, "8.1", None, "minimum"),
        (
            r#"{"require":{"php":"8.4","laravel/framework":"^11.1"}}"#,
            "8.4",
            Some(11),
            "exact",
        ),
        (
            r#"{"require":{"php":"8.4","laravel/framework":"11.*"}}"#,
            "8.4",
            Some(11),
            "exact",
        ),
    ] {
        fs::write(project.root().join("composer.json"), manifest).unwrap();
        let snapshot = initial_snapshot(project.root());
        assert_eq!(
            snapshot["label"],
            project.root().file_name().unwrap().to_str().unwrap()
        );
        assert!(snapshot.get("phpTarget").is_none());
        assert_eq!(
            snapshot["analysis"],
            json!({"state":"defined","generation":0,"source":source,"target":target(php,laravel)}),
            "{manifest}"
        );
    }
}

#[test]
fn composer_pending_for_unsafe_or_inconclusive_input() {
    let project = DemoProject::new();
    let path = project.root().join("composer.json");
    assert_eq!(
        initial_snapshot(project.root())["analysis"]["reason"],
        "missing"
    );
    for (input, reason) in [
        ("{", "invalid"),
        (r#"{"require":{"php":8.2}}"#, "invalid"),
        (r#"{"require":{"php":"^8.1 || ^7.4"}}"#, "ambiguous"),
        (
            r#"{"require":{"php":"^8.2.4"},"config":{"platform":{"php":"8.2.3"}}}"#,
            "incompatible",
        ),
        (
            r#"{"require":{"php":"~8.2.4"},"config":{"platform":{"php":"8.3.0"}}}"#,
            "incompatible",
        ),
        (r#"{"require":{"php":"5.6"}}"#, "incompatible"),
    ] {
        fs::write(&path, input).unwrap();
        let analysis = &initial_snapshot(project.root())["analysis"];
        assert_eq!(analysis["state"], "pending");
        assert_eq!(analysis["reason"], reason, "{input}");
        assert!(analysis.get("target").is_none());
    }
    fs::write(
        &path,
        r#"{"require":{"php":"8.4","laravel/framework":"^10 || ^11"}}"#,
    )
    .unwrap();
    assert_eq!(
        initial_snapshot(project.root())["analysis"]["suggestion"],
        "8.4"
    );
    let manifest = r#"{"require":{"php":"8.4"}}"#;
    fs::write(
        &path,
        format!("{manifest:<256}{}", " ".repeat(256 * 1024 - 256)),
    )
    .unwrap();
    assert_eq!(
        initial_snapshot(project.root())["analysis"]["state"],
        "defined"
    );
    fs::write(
        &path,
        format!("{manifest:<256}{}", " ".repeat(256 * 1024 - 255)),
    )
    .unwrap();
    assert_eq!(
        initial_snapshot(project.root())["analysis"]["reason"],
        "limit"
    );
    let nested = project.root().join("unsafe\u{202e}folder");
    fs::create_dir(&nested).unwrap();
    fs::write(&path, manifest).unwrap();
    std::os::unix::fs::symlink(&path, nested.join("composer.json")).unwrap();
    let snapshot = initial_snapshot(&nested);
    assert_eq!(snapshot["label"], "Projeto");
    assert_eq!(snapshot["analysis"]["reason"], "unavailable");
}

#[test]
fn cancelled_detection_does_not_reopen_or_replace_a_workspace() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    let path = project.root().join("composer.json");
    fs::write(&path, r#"{"require":{"php":"8.2"}}"#).unwrap();
    registry.open_initial(project.root()).unwrap();
    let first = registry.current("main").unwrap().unwrap();
    registry.begin_close("main", first.id()).unwrap();
    assert!(registry.get("main", first.id()).is_err());
    registry.close("main", first.id()).unwrap();
    fs::write(path, r#"{"require":{"php":"7.4"}}"#).unwrap();
    registry.open_initial(project.root()).unwrap();
    let second = registry.current("main").unwrap().unwrap();
    assert_ne!(first.id(), second.id());
    assert!(registry.get("main", first.id()).is_err());
    assert_eq!(
        serde_json::to_value(second).unwrap()["analysis"]["target"]["phpTarget"],
        "7.4"
    );
}

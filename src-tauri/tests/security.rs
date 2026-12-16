#![cfg(target_os = "linux")]

use std::{
    fs,
    fs::File,
    io::Read,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    sync::Barrier,
    thread,
};

use arp_poc::{
    core::workspace::{WorkspaceError, WorkspaceRegistry, WorkspaceTarget},
    security::paths::PathError,
    services::filesystem::{FileError, LineEnding, read_file, save_file},
};
use rustix::fs::{CWD, RenameFlags, renameat_with};
use uuid::Uuid;

#[test]
fn raw_json_cannot_inject_fields_into_an_ipc_envelope() {
    use serde::Deserialize;
    use serde_json::{Map, Value, value::RawValue};

    let map: Map<String, Value> =
        serde_json::from_str(r#"{"$serde_json::private::RawValue":"null,\"authorized\":true"}"#)
            .unwrap();
    assert!(<&RawValue>::deserialize(&map).is_err());
    assert!(Box::<RawValue>::deserialize(map).is_err());
}

#[test]
fn json_depth_limit_cannot_be_reset_by_nested_raw_wrappers() {
    let mut encoded = "null".to_owned();
    for _ in 0..4 {
        let inner = format!("{}{}{}", "[".repeat(64), encoded, "]".repeat(64));
        encoded = format!(
            r#"{{"$serde_json::private::RawValue":{}}}"#,
            serde_json::to_string(&inner).unwrap()
        );
    }
    // A small payload exercises the bypass without deliberately overflowing a test thread.
    assert!(encoded.len() < 8192);
    assert!(serde_json::from_str::<serde_json::Value>(&encoded).is_err());
}

struct SecurityTree {
    base: PathBuf,
    workspace: PathBuf,
    external: PathBuf,
}

impl SecurityTree {
    fn new() -> Self {
        let base = std::env::temp_dir().join(format!("arp-poc-security-{}", Uuid::new_v4()));
        let workspace = base.join("workspace");
        let external = base.join("external");
        fs::create_dir_all(&workspace).expect("create isolated workspace fixture");
        fs::create_dir_all(&external).expect("create external sentinel directory");
        fs::copy(fixture("workspace.php"), workspace.join("workspace.php"))
            .expect("copy contained workspace file");
        fs::copy(fixture("read-only.php"), workspace.join("read-only.php"))
            .expect("copy read-only fixture");
        fs::copy(
            fixture("external-sentinel.php"),
            external.join("external-sentinel.php"),
        )
        .expect("copy external sentinel");
        Self {
            base,
            workspace,
            external,
        }
    }

    fn open(&self) -> (WorkspaceRegistry, arp_poc::core::workspace::WorkspaceId) {
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open("main", self.workspace.clone(), target())
            .unwrap();
        (registry, workspace.id())
    }
}

impl Drop for SecurityTree {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.base) {
            eprintln!("could not remove security test tree: {error}");
        }
    }
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures/security")
        .join(name)
}

fn target() -> WorkspaceTarget {
    WorkspaceTarget {
        php_target: "8.4".to_owned(),
        laravel_major: None,
    }
}

fn contents(mut file: File) -> String {
    let mut text = String::new();
    file.read_to_string(&mut text).unwrap();
    text
}

#[test]
fn traversal_absolute_paths_and_symlinks_cannot_read_external_sentinels() {
    let tree = SecurityTree::new();
    let sentinel = tree.external.join("external-sentinel.php");
    symlink(
        tree.workspace.join("workspace.php"),
        tree.workspace.join("internal-link.php"),
    )
    .unwrap();
    symlink(&sentinel, tree.workspace.join("external-link.php")).unwrap();
    symlink(&tree.external, tree.workspace.join("linked-directory")).unwrap();
    let (registry, workspace_id) = tree.open();

    assert_eq!(
        contents(
            registry
                .open_file("main", workspace_id, Path::new("workspace.php"))
                .unwrap()
        ),
        include_str!("../../fixtures/security/workspace.php")
    );
    for path in [
        Path::new("../external/external-sentinel.php"),
        sentinel.as_path(),
    ] {
        assert_eq!(
            registry.open_file("main", workspace_id, path).unwrap_err(),
            WorkspaceError::Path(PathError::InvalidRelativePath)
        );
    }
    for path in [
        Path::new("internal-link.php"),
        Path::new("external-link.php"),
        Path::new("linked-directory/external-sentinel.php"),
    ] {
        assert_eq!(
            registry.open_file("main", workspace_id, path).unwrap_err(),
            WorkspaceError::Path(PathError::RestrictedResolution)
        );
    }
    assert_eq!(
        fs::read_to_string(sentinel).unwrap(),
        include_str!("../../fixtures/security/external-sentinel.php")
    );
}

#[test]
fn symlink_swaps_never_expose_the_external_sentinel() {
    let tree = SecurityTree::new();
    let live = tree.workspace.join("live");
    let alternate = tree.workspace.join("alternate");
    fs::create_dir(&live).unwrap();
    fs::copy(tree.workspace.join("workspace.php"), live.join("file.php")).unwrap();
    fs::copy(
        fixture("external-sentinel.php"),
        tree.external.join("file.php"),
    )
    .unwrap();
    symlink(&tree.external, &alternate).unwrap();
    let (registry, workspace_id) = tree.open();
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
            match registry.open_file("main", workspace_id, Path::new("live/file.php")) {
                Ok(file) => assert_eq!(
                    contents(file),
                    include_str!("../../fixtures/security/workspace.php")
                ),
                Err(WorkspaceError::Path(PathError::RestrictedResolution)) => (),
                Err(error) => panic!("unexpected resolution result: {error}"),
            }
        }
    });

    assert_eq!(
        fs::read_to_string(tree.external.join("file.php")).unwrap(),
        include_str!("../../fixtures/security/external-sentinel.php")
    );
}

#[test]
fn read_only_permissions_block_saves_without_changing_fixture_bytes() {
    let tree = SecurityTree::new();
    let path = tree.workspace.join("read-only.php");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    let before = fs::read(&path).unwrap();
    let (registry, workspace_id) = tree.open();
    let read = read_file(&registry, "main", workspace_id, "read-only.php").unwrap();

    assert_eq!(read.eol, LineEnding::Lf);
    assert_eq!(
        save_file(
            &registry,
            "main",
            workspace_id,
            &read.revision,
            read.eol,
            "alteração não autorizada\n",
        ),
        Err(FileError::ReadOnly)
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o222, 0);
}

#[test]
fn file_handles_are_scoped_to_the_window_that_opened_the_workspace() {
    let tree = SecurityTree::new();
    let registry = WorkspaceRegistry::new().unwrap();
    let primary = registry
        .open("main", tree.workspace.clone(), target())
        .unwrap();
    let comparison = registry
        .open("comparison", tree.workspace.clone(), target())
        .unwrap();

    assert_eq!(
        contents(
            registry
                .open_file("main", primary.id(), Path::new("workspace.php"))
                .unwrap()
        ),
        include_str!("../../fixtures/security/workspace.php")
    );
    assert_eq!(
        registry
            .open_file("comparison", primary.id(), Path::new("workspace.php"))
            .unwrap_err(),
        WorkspaceError::Unauthorized
    );
    assert_eq!(
        registry
            .open_file("main", comparison.id(), Path::new("workspace.php"))
            .unwrap_err(),
        WorkspaceError::Unauthorized
    );
}

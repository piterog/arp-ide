#![cfg(target_os = "linux")]

use std::{fs, io::Read, os::unix::fs::PermissionsExt, path::PathBuf};

use arp_poc::{
    core::workspace::{WorkspaceId, WorkspaceRegistry, WorkspaceTarget},
    services::filesystem::{
        EDITABLE_FILE_LIMIT, FileEncoding, FileError, LineEnding, read_file, save_file,
    },
    services::recovery::{self, RecoveryError},
};
use uuid::Uuid;

struct DemoProject(PathBuf);

impl DemoProject {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("arp-filesystem-{}", Uuid::new_v4()));
        fs::create_dir(&path).expect("create isolated filesystem fixture");
        Self(path)
    }

    fn copy_fixture(&self, name: &str) {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../fixtures/editor")
            .join(name);
        fs::copy(source, self.0.join(name)).expect("copy editor fixture");
    }

    fn open(&self) -> (WorkspaceRegistry, WorkspaceId) {
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = registry
            .open(
                "filesystem-test",
                self.0.clone(),
                WorkspaceTarget {
                    php_target: "7.0".to_owned(),
                    laravel_major: None,
                },
            )
            .unwrap();
        (registry, workspace.id())
    }
}

impl Drop for DemoProject {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("could not remove isolated filesystem fixture: {error}");
        }
    }
}

fn open_fixture(project: &DemoProject, name: &str) -> Vec<u8> {
    let registry = WorkspaceRegistry::new().unwrap();
    let workspace = registry
        .open(
            "filesystem-test",
            project.0.clone(),
            WorkspaceTarget {
                php_target: "7.0".to_owned(),
                laravel_major: None,
            },
        )
        .unwrap();
    let mut file = registry
        .open_file(
            "filesystem-test",
            workspace.id(),
            std::path::Path::new(name),
        )
        .unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).unwrap();
    bytes
}

#[test]
fn authorized_reads_preserve_unicode_bom_and_each_line_ending_byte_for_byte() {
    let project = DemoProject::new();
    for name in ["unicode-lf.txt", "unicode-bom-crlf.txt", "mixed-eol.txt"] {
        project.copy_fixture(name);
        let expected = fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../fixtures/editor")
                .join(name),
        )
        .unwrap();

        assert_eq!(open_fixture(&project, name), expected, "fixture {name}");
    }
}

#[test]
fn external_conflict_and_recovery_fixtures_represent_distinct_revisions() {
    let base = include_bytes!("../../fixtures/editor/conflict-base.txt");
    let external = include_bytes!("../../fixtures/editor/conflict-external.txt");
    let recovery = include_bytes!("../../fixtures/editor/recovery-buffer.txt");

    assert_ne!(
        base.as_slice(),
        external.as_slice(),
        "the external edit must differ from the saved revision"
    );
    assert_ne!(
        base.as_slice(),
        recovery.as_slice(),
        "the recovered buffer must contain an unsaved edit"
    );
    assert_ne!(
        external.as_slice(),
        recovery.as_slice(),
        "the recovery and disk conflict are separate versions"
    );
}

#[test]
fn read_only_fixture_has_no_write_bits() {
    let metadata = fs::metadata(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures/editor/read-only.txt"
    ))
    .unwrap();

    assert_eq!(metadata.permissions().mode() & 0o222, 0);
}

#[test]
fn read_reports_utf8_bom_text_eol_and_raw_byte_digest() {
    let project = DemoProject::new();
    project.copy_fixture("unicode-bom-crlf.txt");
    let (registry, workspace_id) = project.open();

    let result = read_file(
        &registry,
        "filesystem-test",
        workspace_id,
        "unicode-bom-crlf.txt",
    )
    .unwrap();

    assert_eq!(result.revision.encoding, FileEncoding::Utf8Bom);
    assert_eq!(result.eol, LineEnding::CrLf);
    assert!(result.text.starts_with("Título: Café ☕\n"));
    assert_eq!(result.revision.digest.len(), 64);
    assert!(!result.read_only);
}

#[test]
fn mixed_eol_is_explicitly_read_only_and_invalid_utf8_is_rejected() {
    let project = DemoProject::new();
    project.copy_fixture("mixed-eol.txt");
    fs::write(project.0.join("invalid-utf8.txt"), [0xff, 0xfe]).unwrap();
    let (registry, workspace_id) = project.open();

    let mixed = read_file(&registry, "filesystem-test", workspace_id, "mixed-eol.txt").unwrap();
    assert_eq!(mixed.eol, LineEnding::Mixed);
    assert_eq!(mixed.read_only_reason.as_deref(), Some("mixedEol"));
    assert!(mixed.read_only);
    assert_eq!(
        read_file(
            &registry,
            "filesystem-test",
            workspace_id,
            "invalid-utf8.txt"
        ),
        Err(FileError::UnsupportedEncoding)
    );
}

#[test]
fn save_preserves_bom_line_ending_and_mode_and_conflicts_keep_external_bytes() {
    let project = DemoProject::new();
    project.copy_fixture("unicode-bom-crlf.txt");
    let path = project.0.join("unicode-bom-crlf.txt");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let (registry, workspace_id) = project.open();
    let opened = read_file(
        &registry,
        "filesystem-test",
        workspace_id,
        "unicode-bom-crlf.txt",
    )
    .unwrap();
    let saved = save_file(
        &registry,
        "filesystem-test",
        workspace_id,
        &opened.revision,
        opened.eol,
        "Título atualizado\nNova linha\n",
    )
    .unwrap();
    let bytes = fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"\xef\xbb\xbf"));
    assert!(bytes.windows(3).any(|window| window == b"\r\nN"));
    assert!(!bytes.windows(2).any(|window| window == b"\nT"));
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o640
    );
    assert_ne!(saved.digest, opened.revision.digest);

    let stale = read_file(
        &registry,
        "filesystem-test",
        workspace_id,
        "unicode-bom-crlf.txt",
    )
    .unwrap();
    fs::write(&path, b"external version\r\n").unwrap();
    assert_eq!(
        save_file(
            &registry,
            "filesystem-test",
            workspace_id,
            &stale.revision,
            stale.eol,
            "editor version\n",
        ),
        Err(FileError::Conflict)
    );
    assert_eq!(fs::read(path).unwrap(), b"external version\r\n");
}

#[test]
fn read_only_save_traversal_and_file_size_limits_fail_explicitly() {
    let project = DemoProject::new();
    project.copy_fixture("read-only.txt");
    fs::write(
        project.0.join("large.txt"),
        vec![b'x'; EDITABLE_FILE_LIMIT + 1],
    )
    .unwrap();
    let (registry, workspace_id) = project.open();
    let readonly = read_file(&registry, "filesystem-test", workspace_id, "read-only.txt").unwrap();
    assert_eq!(
        save_file(
            &registry,
            "filesystem-test",
            workspace_id,
            &readonly.revision,
            readonly.eol,
            "cannot save\n",
        ),
        Err(FileError::ReadOnly)
    );
    assert_eq!(
        read_file(&registry, "filesystem-test", workspace_id, "../outside.txt"),
        Err(FileError::InvalidInput)
    );
    assert_eq!(
        read_file(&registry, "filesystem-test", workspace_id, "large.txt"),
        Err(FileError::LimitExceeded)
    );
}

#[test]
fn recovery_is_private_survives_workspace_reopen_and_preserves_revision_conflicts() {
    let project = DemoProject::new();
    project.copy_fixture("unicode-lf.txt");
    let state = project.0.join("app-state");
    let (registry, id) = project.open();
    let base = read_file(&registry, "filesystem-test", id, "unicode-lf.txt").unwrap();
    let recovered_text = format!("{}alteração não salva\n", base.text);
    recovery::write(
        &state,
        &registry,
        "filesystem-test",
        id,
        &base.revision,
        base.eol,
        &recovered_text,
    )
    .unwrap();

    let recovery_dir = state.join("editor-recovery");
    assert_eq!(
        fs::metadata(&recovery_dir).unwrap().permissions().mode() & 0o777,
        0o700
    );
    let entry = fs::read_dir(&recovery_dir)
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    assert_eq!(
        fs::metadata(entry.path()).unwrap().permissions().mode() & 0o777,
        0o600
    );

    let reopened_registry = WorkspaceRegistry::new().unwrap();
    let reopened = reopened_registry
        .open(
            "filesystem-test",
            project.0.clone(),
            WorkspaceTarget {
                php_target: "7.0".to_owned(),
                laravel_major: None,
            },
        )
        .unwrap();
    let snapshot = recovery::read(
        &state,
        &reopened_registry,
        "filesystem-test",
        reopened.id(),
        &base.revision,
    )
    .unwrap()
    .unwrap();
    assert_eq!(snapshot.text, recovered_text);
    assert!(!snapshot.conflict);

    fs::write(project.0.join("unicode-lf.txt"), b"external update\n").unwrap();
    let current = read_file(
        &reopened_registry,
        "filesystem-test",
        reopened.id(),
        "unicode-lf.txt",
    )
    .unwrap();
    let conflicted = recovery::read(
        &state,
        &reopened_registry,
        "filesystem-test",
        reopened.id(),
        &current.revision,
    )
    .unwrap()
    .unwrap();
    assert!(conflicted.conflict);
    assert!(
        !recovery::clear(
            &state,
            &reopened_registry,
            "filesystem-test",
            reopened.id(),
            &current.revision,
            "different text"
        )
        .unwrap()
    );
    assert!(
        recovery::clear(
            &state,
            &reopened_registry,
            "filesystem-test",
            reopened.id(),
            &current.revision,
            &recovered_text
        )
        .unwrap()
    );
    assert!(
        recovery::read(
            &state,
            &reopened_registry,
            "filesystem-test",
            reopened.id(),
            &current.revision
        )
        .unwrap()
        .is_none()
    );
}

#[test]
fn recovery_rejects_stale_revisions_and_oversized_buffers() {
    let project = DemoProject::new();
    project.copy_fixture("unicode-lf.txt");
    let state = project.0.join("app-state");
    let (registry, id) = project.open();
    let base = read_file(&registry, "filesystem-test", id, "unicode-lf.txt").unwrap();
    fs::write(project.0.join("unicode-lf.txt"), b"new disk version\n").unwrap();
    assert_eq!(
        recovery::write(
            &state,
            &registry,
            "filesystem-test",
            id,
            &base.revision,
            base.eol,
            "stale buffer\n"
        ),
        Err(RecoveryError::File(FileError::Conflict)),
    );
    let current = read_file(&registry, "filesystem-test", id, "unicode-lf.txt").unwrap();
    assert_eq!(
        recovery::write(
            &state,
            &registry,
            "filesystem-test",
            id,
            &current.revision,
            current.eol,
            &"x".repeat(EDITABLE_FILE_LIMIT + 1)
        ),
        Err(RecoveryError::LimitExceeded),
    );
}

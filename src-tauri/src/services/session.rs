//! Private, versioned workbench metadata. No editor contents or execution state.
use std::{
    collections::HashSet,
    fs::File,
    io::{ErrorKind, Read},
    os::unix::fs::MetadataExt,
    path::{Component, Path},
};

use rustix::{
    fs::{AtFlags, CWD, Mode, OFlags, fsync, mkdirat, openat, unlinkat},
    io::Errno,
    process::geteuid,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};

use crate::{
    core::{
        error::{AppError, ErrorCode},
        workspace::{WorkspaceError, WorkspaceId, WorkspaceRegistry},
    },
    security::paths::{PathError, WorkspaceRoot},
    services::filesystem::EDITABLE_FILE_LIMIT,
};

const MAX_RECORD: usize = 128 * 1024;
const MAX_TABS: usize = 32;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionLayout {
    pub version: u8,
    pub tabs: Vec<SessionTab>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub active: Option<String>,
    pub dimensions: Dimensions,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionTab {
    pub path: String,
    pub line: u32,
    pub column: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Dimensions {
    pub project: f64,
    pub bottom: f64,
    pub right: f64,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RestoredSession {
    pub layout: SessionLayout,
    pub skipped: usize,
}

impl SessionLayout {
    fn validate(&self) -> Result<(), AppError> {
        if self.tabs.len() > MAX_TABS {
            return Err(limit());
        }
        let sizes = &self.dimensions;
        if self.version != 1
            || !(144.0..=440.0).contains(&sizes.project)
            || !(120.0..=16384.0).contains(&sizes.bottom)
            || !(220.0..=500.0).contains(&sizes.right)
        {
            return Err(AppError::invalid_input());
        }
        let mut paths = HashSet::new();
        for tab in &self.tabs {
            if tab.path.len() >= 4096
                || tab.path.contains('\0')
                || tab
                    .path
                    .split('/')
                    .any(|part| matches!(part, "" | "." | "..") || part.len() > 255)
                || !paths.insert(tab.path.as_str())
                || [tab.line, tab.column]
                    .iter()
                    .any(|&n| !(1..=EDITABLE_FILE_LIMIT + 1).contains(&(n as usize)))
            {
                return Err(AppError::invalid_input());
            }
        }
        if self
            .active
            .as_ref()
            .is_some_and(|path| !paths.contains(path.as_str()))
        {
            return Err(AppError::invalid_input());
        }
        Ok(())
    }
}

pub fn read(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
) -> Result<Option<RestoredSession>, AppError> {
    let identity = workspaces.recovery_identity(window, workspace_id)?;
    let Some(mut layout) =
        read_record::<SessionLayout>(state_dir, identity, &session_name(identity))?
    else {
        return Ok(None);
    };
    layout.validate()?;
    let workspace = workspaces.get(window, workspace_id)?;
    let count = layout.tabs.len();
    // Only check the pinned file handles. Contents and recovery are loaded by the editor.
    for tab in std::mem::take(&mut layout.tabs) {
        match workspace.open_file(Path::new(&tab.path)) {
            Ok(_) => layout.tabs.push(tab),
            Err(WorkspaceError::Path(
                PathError::RestrictedResolution
                | PathError::NotRegularFile
                | PathError::Io(
                    ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::PermissionDenied,
                ),
            )) => continue,
            Err(error) => return Err(error.into()),
        }
    }
    if !layout
        .tabs
        .iter()
        .any(|tab| Some(&tab.path) == layout.active.as_ref())
    {
        layout.active = None;
    }
    workspaces.get(window, workspace_id)?;
    Ok(Some(RestoredSession {
        skipped: count - layout.tabs.len(),
        layout,
    }))
}

pub fn write(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    layout: &SessionLayout,
) -> Result<(), AppError> {
    let identity = workspaces.recovery_identity(window, workspace_id)?;
    layout.validate()?;
    write_record(state_dir, identity, &session_name(identity), layout)
}

pub fn forget(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
) -> Result<(), AppError> {
    let identity = workspaces.recovery_identity(window, workspace_id)?;
    remove_record(state_dir, identity, &session_name(identity))
}

pub(super) fn remove_record(dir: &Path, workspace: (u64, u64), name: &str) -> Result<(), AppError> {
    let Some(root) = private_dir(dir, workspace, false)? else {
        return Ok(());
    };
    if record(&root, name)?.is_none() {
        return Ok(());
    }
    let dir = openat(
        root.directory_handle()?,
        ".",
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(storage)?;
    match unlinkat(&dir, name, AtFlags::empty()) {
        Ok(()) => fsync(&dir).map_err(storage),
        Err(Errno::NOENT) => Ok(()),
        Err(error) => Err(storage(error)),
    }
}

fn session_name((dev, ino): (u64, u64)) -> String {
    let hash = Sha256::digest(format!("arp-session:{dev}:{ino}").as_bytes());
    use std::fmt::Write;
    let mut name = String::from("session-");
    for byte in hash {
        write!(name, "{byte:02x}").expect("writing to a string is infallible");
    }
    name.push_str(".json");
    name
}

fn storage(_: impl std::fmt::Debug) -> AppError {
    AppError::new(
        ErrorCode::ToolFailed,
        "Não foi possível acessar o estado local do editor.",
        true,
    )
}
fn forbidden() -> AppError {
    AppError::new(
        ErrorCode::Unauthorized,
        "O armazenamento do editor precisa ser privado e externo ao projeto.",
        false,
    )
}
fn limit() -> AppError {
    AppError::new(
        ErrorCode::LimitExceeded,
        "Limite de 32 abas e 128 KiB por registro do editor.",
        false,
    )
}

// Walk from / by pinned descriptors, including during first-use creation. Even if
// XDG_DATA_HOME is inside the selected workspace, never create private data there.
fn private_dir(
    path: &Path,
    workspace: (u64, u64),
    create: bool,
) -> Result<Option<WorkspaceRoot>, AppError> {
    if !path.is_absolute() || path.file_name().is_none() {
        return Err(forbidden());
    }
    let flags = OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut dir = File::from(openat(CWD, "/", flags, Mode::empty()).map_err(storage)?);
    for part in path.components().skip(1) {
        let Component::Normal(name) = part else {
            return Err(forbidden());
        };
        let parent = dir.metadata().map_err(storage)?;
        if (parent.dev(), parent.ino()) == workspace {
            return Err(forbidden());
        }
        dir = File::from(match openat(&dir, name, flags, Mode::empty()) {
            Ok(next) => next,
            Err(Errno::NOENT) if !create => return Ok(None),
            Err(Errno::NOENT) => {
                match mkdirat(&dir, name, Mode::from_raw_mode(0o700)) {
                    Ok(()) | Err(Errno::EXIST) => (),
                    Err(error) => return Err(storage(error)),
                }
                openat(&dir, name, flags, Mode::empty()).map_err(storage)?
            }
            Err(error) => return Err(storage(error)),
        });
    }
    let meta = dir.metadata().map_err(storage)?;
    let identity = (meta.dev(), meta.ino());
    if identity == workspace || meta.uid() != geteuid().as_raw() || meta.mode() & 0o7777 != 0o700 {
        return Err(forbidden());
    }
    // Reuse the workspace's link-safe file reads and atomic replacements. Confirm
    // that a directory swap did not change the handle between walk and open.
    let root = WorkspaceRoot::open(path.to_path_buf())?;
    if root.identity()? != identity {
        return Err(forbidden());
    }
    Ok(Some(root))
}

fn record(root: &WorkspaceRoot, name: &str) -> Result<Option<File>, AppError> {
    let file = match root.open_file(Path::new(name)) {
        Ok(file) => file,
        Err(PathError::Io(ErrorKind::NotFound)) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let meta = file.metadata().map_err(storage)?;
    if meta.uid() != geteuid().as_raw() || meta.mode() & 0o7777 != 0o600 || meta.nlink() != 1 {
        return Err(forbidden());
    }
    Ok(Some(file))
}

pub(super) fn read_record<T: DeserializeOwned>(
    dir: &Path,
    workspace: (u64, u64),
    name: &str,
) -> Result<Option<T>, AppError> {
    let Some(root) = private_dir(dir, workspace, false)? else {
        return Ok(None);
    };
    let Some(file) = record(&root, name)? else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    file.take((MAX_RECORD + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(storage)?;
    if bytes.len() > MAX_RECORD {
        return Err(limit());
    }
    serde_json::from_slice(&bytes).map(Some).map_err(|_| {
        AppError::new(
            ErrorCode::InvalidInput,
            "Registro local do editor inválido.",
            false,
        )
    })
}

pub(super) fn write_record<T: Serialize>(
    dir: &Path,
    workspace: (u64, u64),
    name: &str,
    data: &T,
) -> Result<(), AppError> {
    let bytes = serde_json::to_vec(data).map_err(|_| AppError::invalid_input())?;
    if bytes.len() > MAX_RECORD {
        return Err(limit());
    }
    let root = private_dir(dir, workspace, true)?.ok_or_else(AppError::internal)?;
    record(&root, name)?;
    root.atomic_replace_file(Path::new(name), &bytes, 0o600)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::workspace::WorkspaceTarget;
    use crate::services::settings::{self, EditorSettings};
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
        path::PathBuf,
    };
    use uuid::Uuid;

    #[test]
    fn private_directory_locks_contend_and_release() {
        use rustix::fs::{FlockOperation, flock};

        let demo = Demo::new();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = demo.open(&registry, "main", "a");
        let identity = registry.recovery_identity("main", workspace).unwrap();
        let root = private_dir(&demo.state(), identity, true).unwrap().unwrap();
        let dir = root.directory_handle().unwrap();
        let open_lock = || {
            File::from(
                openat(
                    &dir,
                    ".",
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .unwrap(),
            )
        };
        let first = open_lock();
        let second = open_lock();
        flock(&first, FlockOperation::NonBlockingLockExclusive).unwrap();
        assert_eq!(
            flock(&second, FlockOperation::NonBlockingLockExclusive),
            Err(Errno::WOULDBLOCK)
        );
        drop(first);
        flock(&second, FlockOperation::NonBlockingLockExclusive).unwrap();
    }

    #[test]
    fn private_directory_lock_contends_with_another_process() {
        use rustix::fs::{FlockOperation, flock};
        use std::process::Command;

        if let Some(state) = std::env::var_os("ARP_TEST_LOCK_STATE") {
            let project =
                std::path::PathBuf::from(std::env::var_os("ARP_TEST_LOCK_PROJECT").unwrap());
            let metadata = std::fs::metadata(project).unwrap();
            let identity = (metadata.dev(), metadata.ino());
            let root = private_dir(Path::new(&state), identity, false)
                .unwrap()
                .unwrap();
            let dir = root.directory_handle().unwrap();
            let handle = File::from(
                openat(
                    &dir,
                    ".",
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .unwrap(),
            );
            let result = flock(&handle, FlockOperation::NonBlockingLockExclusive);
            if std::env::var_os("ARP_TEST_LOCK_EXPECT_BUSY").is_some() {
                assert_eq!(result, Err(Errno::WOULDBLOCK));
            } else {
                result.unwrap();
            }
            return;
        }

        let demo = Demo::new();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = demo.open(&registry, "main", "a");
        let identity = registry.recovery_identity("main", workspace).unwrap();
        let root = private_dir(&demo.state(), identity, true).unwrap().unwrap();
        let dir = root.directory_handle().unwrap();
        let handle = File::from(
            openat(
                &dir,
                ".",
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .unwrap(),
        );
        flock(&handle, FlockOperation::NonBlockingLockExclusive).unwrap();
        let child = |busy: bool| {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command.args(["--exact", "services::session::tests::private_directory_lock_contends_with_another_process"])
                .env("ARP_TEST_LOCK_STATE", demo.state())
                .env("ARP_TEST_LOCK_PROJECT", demo.0.join("a"));
            if busy {
                command.env("ARP_TEST_LOCK_EXPECT_BUSY", "1");
            }
            let output = command.output().unwrap();
            assert!(
                output.status.success(),
                "child: {}",
                String::from_utf8_lossy(&output.stdout)
            );
        };
        child(true);
        drop(handle);
        child(false);
        let after_child = File::from(
            openat(
                &dir,
                ".",
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .unwrap(),
        );
        flock(&after_child, FlockOperation::NonBlockingLockExclusive).unwrap();
    }

    #[test]
    fn private_directory_lock_released_after_process_termination() {
        use rustix::fs::{FlockOperation, flock};
        use std::io::{BufRead, BufReader, Write};
        use std::process::{Command, Stdio};

        if let Some(state) = std::env::var_os("ARP_TEST_LOCK_HOLDER_STATE") {
            let project =
                std::path::PathBuf::from(std::env::var_os("ARP_TEST_LOCK_HOLDER_PROJECT").unwrap());
            let metadata = std::fs::metadata(project).unwrap();
            let root = private_dir(Path::new(&state), (metadata.dev(), metadata.ino()), false)
                .unwrap()
                .unwrap();
            let dir = root.directory_handle().unwrap();
            let handle = File::from(
                openat(
                    &dir,
                    ".",
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .unwrap(),
            );
            flock(&handle, FlockOperation::NonBlockingLockExclusive).unwrap();
            println!("ARP_LOCK_READY");
            std::io::stdout().flush().unwrap();
            let mut line = String::new();
            std::io::stdin().read_line(&mut line).unwrap();
            return;
        }

        let demo = Demo::new();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = demo.open(&registry, "main", "a");
        let identity = registry.recovery_identity("main", workspace).unwrap();
        let root = private_dir(&demo.state(), identity, true).unwrap().unwrap();
        let dir = root.directory_handle().unwrap();
        let handle = File::from(
            openat(
                &dir,
                ".",
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .unwrap(),
        );
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "services::session::tests::private_directory_lock_released_after_process_termination", "--nocapture"])
            .env("ARP_TEST_LOCK_HOLDER_STATE", demo.state())
            .env("ARP_TEST_LOCK_HOLDER_PROJECT", demo.0.join("a"))
            .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        while output.read_line(&mut line).unwrap() != 0 && !line.contains("ARP_LOCK_READY") {
            line.clear();
        }
        assert!(line.contains("ARP_LOCK_READY"));
        assert_eq!(
            flock(&handle, FlockOperation::NonBlockingLockExclusive),
            Err(Errno::WOULDBLOCK)
        );
        child.kill().unwrap();
        assert!(!child.wait().unwrap().success());
        flock(&handle, FlockOperation::NonBlockingLockExclusive).unwrap();
    }

    #[test]
    fn private_directory_lock_does_not_survive_directory_replacement() {
        use rustix::fs::{FlockOperation, flock};
        use std::os::unix::fs::PermissionsExt;

        let demo = Demo::new();
        let registry = WorkspaceRegistry::new().unwrap();
        let workspace = demo.open(&registry, "main", "a");
        let identity = registry.recovery_identity("main", workspace).unwrap();
        let state = demo.state();
        let original = private_dir(&state, identity, true).unwrap().unwrap();
        let original_dir = original.directory_handle().unwrap();
        let first = File::from(
            openat(
                &original_dir,
                ".",
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .unwrap(),
        );
        flock(&first, FlockOperation::NonBlockingLockExclusive).unwrap();

        let previous = state.with_file_name("workbench-previous");
        fs::rename(&state, &previous).unwrap();
        fs::create_dir(&state).unwrap();
        fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
        let replacement = private_dir(&state, identity, false).unwrap().unwrap();
        let replacement_dir = replacement.directory_handle().unwrap();
        let second = File::from(
            openat(
                &replacement_dir,
                ".",
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .unwrap(),
        );
        flock(&second, FlockOperation::NonBlockingLockExclusive).unwrap();
        assert_ne!(
            original.identity().unwrap(),
            replacement.identity().unwrap()
        );
        original
            .atomic_replace_file(Path::new("ai.json"), b"original", 0o600)
            .unwrap();
        replacement
            .atomic_replace_file(Path::new("ai.json"), b"replacement", 0o600)
            .unwrap();
        assert_eq!(fs::read(previous.join("ai.json")).unwrap(), b"original");
        assert_eq!(fs::read(state.join("ai.json")).unwrap(), b"replacement");
    }

    struct Demo(PathBuf);
    impl Demo {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("arp-private-{}", Uuid::new_v4()));
            fs::create_dir(&path).unwrap();
            for project in ["a", "b"] {
                fs::create_dir(path.join(project)).unwrap();
                fs::write(
                    path.join(project).join("demo.php"),
                    "<?php // private marker",
                )
                .unwrap();
            }
            Self(path)
        }
        fn open(&self, registry: &WorkspaceRegistry, owner: &str, project: &str) -> WorkspaceId {
            registry
                .open(
                    owner,
                    self.0.join(project),
                    WorkspaceTarget {
                        php_target: "7.0".into(),
                        laravel_major: None,
                    },
                )
                .unwrap()
                .id()
        }
        fn state(&self) -> PathBuf {
            self.0.join("private/workbench")
        }
    }
    impl Drop for Demo {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap()
        }
    }
    fn layout() -> SessionLayout {
        SessionLayout {
            version: 1,
            tabs: vec![SessionTab {
                path: "demo.php".into(),
                line: 2,
                column: 4,
            }],
            active: Some("demo.php".into()),
            dimensions: Dimensions {
                project: 200.5,
                bottom: 180.,
                right: 312.,
            },
        }
    }
    fn prefs() -> EditorSettings {
        EditorSettings {
            font_family: "Adwaita Mono".into(),
            font_size: 16,
            tab_size: 2,
            insert_spaces: false,
        }
    }

    #[test]
    fn private_state_scopes_layout_to_project_and_preferences_to_user() {
        let demo = Demo::new();
        let registry = WorkspaceRegistry::new().unwrap();
        let dir = demo.state();
        let a = demo.open(&registry, "first", "a");
        let b = demo.open(&registry, "second", "b");
        assert!(read(&dir, &registry, "first", a).unwrap().is_none());
        assert!(!dir.exists());
        write(&dir, &registry, "first", a, &layout()).unwrap();
        let name = session_name(registry.recovery_identity("first", a).unwrap());
        let file = dir.join(name);
        assert_eq!(fs::metadata(&dir).unwrap().mode() & 0o777, 0o700);
        assert_eq!(fs::metadata(&file).unwrap().mode() & 0o777, 0o600);
        let text = fs::read_to_string(&file).unwrap();
        assert!(!text.contains("private marker"));
        assert!(!text.contains(demo.0.to_str().unwrap()));
        assert!(!text.contains("trust"));
        let old = File::open(&file).unwrap();
        write(&dir, &registry, "first", a, &layout()).unwrap();
        assert_ne!(
            fs::metadata(&file).unwrap().ino(),
            old.metadata().unwrap().ino()
        );
        assert!(read(&dir, &registry, "second", b).unwrap().is_none());
        assert_eq!(
            read(&dir, &registry, "second", a).unwrap_err().code,
            ErrorCode::Unauthorized
        );
        assert_eq!(
            forget(&dir, &registry, "second", a).unwrap_err().code,
            ErrorCode::Unauthorized
        );
        assert_eq!(
            settings::write(&dir, &registry, "second", a, &prefs())
                .unwrap_err()
                .code,
            ErrorCode::Unauthorized
        );
        settings::write(&dir, &registry, "first", a, &prefs()).unwrap();
        assert_eq!(
            settings::read(&dir, &registry, "second", b).unwrap(),
            Some(prefs())
        );
        registry.close("first", a).unwrap();
        assert_eq!(
            write(&dir, &registry, "first", a, &layout())
                .unwrap_err()
                .code,
            ErrorCode::Unauthorized
        );
        let reopened = demo.open(&registry, "third", "a");
        let restored = read(&dir, &registry, "third", reopened).unwrap().unwrap();
        assert_eq!(restored.layout, layout());
        assert_eq!(restored.skipped, 0);
        forget(&dir, &registry, "third", reopened).unwrap();
        assert!(read(&dir, &registry, "third", reopened).unwrap().is_none());
        assert_eq!(
            settings::read(&dir, &registry, "third", reopened).unwrap(),
            Some(prefs())
        );
    }

    #[test]
    fn private_state_rechecks_absent_and_replaced_tabs_on_read() {
        let demo = Demo::new();
        let registry = WorkspaceRegistry::new().unwrap();
        let dir = demo.state();
        let id = demo.open(&registry, "owner", "a");
        let mut data = layout();
        for name in ["missing.php", "link.php"] {
            fs::write(demo.0.join("a").join(name), "test").unwrap();
            data.tabs.push(SessionTab {
                path: name.into(),
                line: 1,
                column: 1,
            });
        }
        data.active = Some("missing.php".into());
        write(&dir, &registry, "owner", id, &data).unwrap();
        fs::remove_file(demo.0.join("a/missing.php")).unwrap();
        fs::remove_file(demo.0.join("a/link.php")).unwrap();
        symlink("../b/demo.php", demo.0.join("a/link.php")).unwrap();
        let restored = read(&dir, &registry, "owner", id).unwrap().unwrap();
        assert_eq!(restored.skipped, 2);
        assert_eq!(restored.layout.tabs, layout().tabs);
        assert_eq!(restored.layout.active, None);
    }

    #[test]
    fn private_state_rejects_insecure_storage_links_and_oversized_data() {
        let demo = Demo::new();
        let registry = WorkspaceRegistry::new().unwrap();
        let dir = demo.state();
        let id = demo.open(&registry, "owner", "a");
        let inside = demo.0.join("a/workbench");
        assert_eq!(
            write(&inside, &registry, "owner", id, &layout())
                .unwrap_err()
                .code,
            ErrorCode::Unauthorized
        );
        assert!(!inside.exists());
        symlink(demo.0.join("a"), demo.0.join("alias")).unwrap();
        assert!(
            write(
                &demo.0.join("alias/workbench"),
                &registry,
                "owner",
                id,
                &layout()
            )
            .is_err()
        );
        assert!(!inside.exists());
        write(&dir, &registry, "owner", id, &layout()).unwrap();
        let file = dir.join(session_name(
            registry.recovery_identity("owner", id).unwrap(),
        ));
        fs::write(&file, vec![b'x'; MAX_RECORD + 1]).unwrap();
        assert_eq!(
            read(&dir, &registry, "owner", id).unwrap_err().code,
            ErrorCode::LimitExceeded
        );
        fs::write(&file, b"{").unwrap();
        assert_eq!(
            read(&dir, &registry, "owner", id).unwrap_err().code,
            ErrorCode::InvalidInput
        );
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            read(&dir, &registry, "owner", id).unwrap_err().code,
            ErrorCode::Unauthorized
        );
        fs::remove_file(&file).unwrap();
        let sentinel = demo.0.join("b/demo.php");
        symlink(&sentinel, &file).unwrap();
        assert!(write(&dir, &registry, "owner", id, &layout()).is_err());
        assert!(forget(&dir, &registry, "owner", id).is_err());
        assert_eq!(
            fs::read_to_string(&sentinel).unwrap(),
            "<?php // private marker"
        );
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            settings::write(&dir, &registry, "owner", id, &prefs())
                .unwrap_err()
                .code,
            ErrorCode::Unauthorized
        );
    }

    #[test]
    fn private_state_only_accepts_bounded_known_fields_and_versions() {
        let demo = Demo::new();
        let registry = WorkspaceRegistry::new().unwrap();
        let dir = demo.state();
        let id = demo.open(&registry, "owner", "a");
        let mut value = serde_json::to_value(layout()).unwrap();
        value["tabs"][0]["text"] = "unwanted".into();
        assert!(serde_json::from_value::<SessionLayout>(value).is_err());
        for bad in ["/absolute", "../outside", "a/../b", "a//b", ".", ""] {
            let mut data = layout();
            data.active = None;
            data.tabs[0].path = bad.into();
            assert!(data.validate().is_err());
        }
        let mut data = layout();
        data.version = 2;
        assert!(data.validate().is_err());
        data = layout();
        for bottom in [120., 500., 950., 16384.] {
            data.dimensions.bottom = bottom;
            assert!(data.validate().is_ok());
        }
        for bottom in [119., 16385., f64::NAN, f64::INFINITY] {
            data.dimensions.bottom = bottom;
            assert!(data.validate().is_err());
        }
        data = layout();
        data.dimensions.project = 10.;
        assert!(data.validate().is_err());
        data = layout();
        data.tabs.resize(33, data.tabs[0].clone());
        assert_eq!(
            write(&dir, &registry, "owner", id, &data).unwrap_err().code,
            ErrorCode::LimitExceeded
        );
        let mut settings = prefs();
        settings.font_size = 17;
        assert!(settings::write(&dir, &registry, "owner", id, &settings).is_err());
        settings = prefs();
        settings.font_family = "arbitrary".into();
        assert!(settings::write(&dir, &registry, "owner", id, &settings).is_err());
        settings::write(&dir, &registry, "owner", id, &prefs()).unwrap();
        let editor = dir.join("editor.json");
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&editor).unwrap()).unwrap();
        assert_eq!(value["editor"]["insertSpaces"], false);
        value["version"] = 2.into();
        fs::write(&editor, serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!(
            settings::read(&dir, &registry, "owner", id)
                .unwrap_err()
                .code,
            ErrorCode::InvalidInput
        );
    }
}

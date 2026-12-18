use serde::{Deserialize, Serialize};

use crate::core::{
    error::AppError,
    workspace::{WorkspaceId, WorkspaceRegistry},
};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    File,
    Directory,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub path: String,
    pub kind: EntryKind,
    /// Matched by the project's ignore files (ADR 024); shown dimmed.
    pub ignored: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EntryList {
    pub entries: Vec<Entry>,
    pub truncated: bool,
}

#[cfg(target_os = "linux")]
mod linux {
    use std::{
        collections::HashSet,
        fs::File,
        time::{Duration, Instant},
    };

    use rustix::{
        fs::{Dir, FileType, Mode, OFlags, ResolveFlags, fstat, mkdirat, openat, openat2},
        io::Errno,
    };

    use super::{AppError, Entry, EntryKind, EntryList, WorkspaceId, WorkspaceRegistry};
    use crate::core::{
        error::ErrorCode,
        workspace::{Workspace, WorkspaceTrust},
    };
    use crate::services::search::{pinned_base, project_walker};

    const MAX_ENTRIES: usize = 1_000;
    const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
    const MAX_PATH_BYTES: usize = 4_095;
    const MAX_NAME_BYTES: usize = 255;
    const LIST_TIMEOUT: Duration = Duration::from_secs(5);
    const RESOLVE: ResolveFlags = ResolveFlags::BENEATH
        .union(ResolveFlags::NO_SYMLINKS)
        .union(ResolveFlags::NO_XDEV);

    fn invalid_path() -> AppError {
        AppError::new(
            ErrorCode::InvalidInput,
            "Escolha uma pasta relativa do projeto.",
            false,
        )
    }

    fn denied() -> AppError {
        AppError::new(
            ErrorCode::Unauthorized,
            "Acesso à entrada bloqueado no projeto.",
            false,
        )
    }

    fn fs_error(error: Errno) -> AppError {
        match error {
            Errno::EXIST => AppError::new(
                ErrorCode::Conflict,
                "Já existe uma entrada com este nome.",
                false,
            ),
            Errno::NOENT => AppError::new(
                ErrorCode::NotFound,
                "A pasta não existe mais no projeto.",
                true,
            ),
            Errno::NOTDIR | Errno::NAMETOOLONG => invalid_path(),
            Errno::LOOP
            | Errno::XDEV
            | Errno::AGAIN
            | Errno::ACCESS
            | Errno::PERM
            | Errno::ROFS => denied(),
            Errno::NOSYS => AppError::new(
                ErrorCode::Internal,
                "A abertura segura de pastas está indisponível.",
                false,
            ),
            _ => AppError::new(
                ErrorCode::ToolFailed,
                "O sistema não conseguiu acessar a pasta do projeto.",
                true,
            ),
        }
    }

    fn available_name(name: &str) -> bool {
        !matches!(name, "" | "." | ".." | ".git")
    }

    fn relative_path(parent: Option<&str>, name: &str) -> String {
        match parent {
            Some(parent) => format!("{parent}/{name}"),
            None => name.to_owned(),
        }
    }

    fn open_parent(
        workspace: &Workspace,
        parent: Option<&str>,
        flags: OFlags,
    ) -> Result<File, AppError> {
        if let Some(parent) = parent
            && (parent.len() > MAX_PATH_BYTES
                || parent.contains('\0')
                || !parent.split('/').all(available_name))
        {
            return Err(invalid_path());
        }
        let root = workspace.directory_handle()?;
        openat2(
            &root,
            parent.unwrap_or("."),
            flags | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
            RESOLVE,
        )
        .map(File::from)
        .map_err(fs_error)
    }

    fn entry_kind(parent: &File, name: &str) -> Result<Option<EntryKind>, AppError> {
        let file = match openat2(
            parent,
            name,
            OFlags::PATH | OFlags::CLOEXEC,
            Mode::empty(),
            RESOLVE,
        ) {
            Ok(file) => file,
            Err(Errno::NOENT | Errno::LOOP | Errno::XDEV | Errno::NOTDIR) => return Ok(None),
            Err(error) => return Err(fs_error(error)),
        };
        let metadata = fstat(&file).map_err(fs_error)?;
        Ok(match FileType::from_raw_mode(metadata.st_mode) {
            FileType::RegularFile => Some(EntryKind::File),
            FileType::Directory => Some(EntryKind::Directory),
            _ => None,
        })
    }

    pub fn list_children(
        workspaces: &WorkspaceRegistry,
        owner: &str,
        workspace_id: WorkspaceId,
        path: Option<&str>,
    ) -> Result<EntryList, AppError> {
        let deadline = Instant::now() + LIST_TIMEOUT;
        let workspace = workspaces.get(owner, workspace_id)?;
        let parent = open_parent(&workspace, path, OFlags::RDONLY)?;
        let directory = Dir::read_from(&parent).map_err(fs_error)?;
        let mut list = EntryList {
            entries: Vec::new(),
            truncated: false,
        };
        // Reserve the larger JSON envelope and one separator per entry.
        let mut response_bytes = br#"{"entries":[],"truncated":false}"#.len();
        for child in directory {
            if Instant::now() >= deadline {
                list.truncated = true;
                break;
            }
            let child = child.map_err(fs_error)?;
            let Ok(name) = child.file_name().to_str() else {
                continue;
            };
            if !available_name(name)
                || !matches!(
                    child.file_type(),
                    FileType::Directory | FileType::RegularFile | FileType::Unknown
                )
            {
                continue;
            }
            let Some(kind) = entry_kind(&parent, name)? else {
                continue;
            };
            let path = relative_path(path, name);
            if path.len() > MAX_PATH_BYTES {
                list.truncated = true;
                continue;
            }
            let entry = Entry {
                path,
                kind,
                ignored: false,
            };
            response_bytes += serde_json::to_vec(&entry)
                .map_err(|_| AppError::internal())?
                .len()
                + 1;
            if list.entries.len() == MAX_ENTRIES || response_bytes > MAX_RESPONSE_BYTES {
                list.truncated = true;
                break;
            }
            list.entries.push(entry);
        }
        if let Some(kept) = kept_children(&workspace, path, deadline) {
            for entry in &mut list.entries {
                entry.ignored = !kept.contains(&entry.path);
            }
        }
        list.entries.sort_unstable_by(|left, right| {
            let priority = |kind| match kind {
                EntryKind::Directory => 0,
                EntryKind::File => 1,
            };
            priority(left.kind)
                .cmp(&priority(right.kind))
                .then_with(|| left.path.cmp(&right.path))
        });
        workspaces.get(owner, workspace_id)?;
        Ok(list)
    }

    pub fn create_entry(
        workspaces: &WorkspaceRegistry,
        owner: &str,
        workspace_id: WorkspaceId,
        parent: Option<&str>,
        name: &str,
        kind: EntryKind,
    ) -> Result<Entry, AppError> {
        let workspace = workspaces.get(owner, workspace_id)?;
        if workspace.trust() != WorkspaceTrust::Trusted {
            return Err(AppError::new(
                ErrorCode::Untrusted,
                "Marque o projeto como confiável para criar uma entrada.",
                false,
            ));
        }
        let parent_bytes = parent.map_or(0, |path| path.len() + 1);
        if !available_name(name)
            || name.len() > MAX_NAME_BYTES
            || name
                .chars()
                .any(|ch| matches!(ch, '/' | '\\') || ch.is_control())
            || parent_bytes + name.len() > MAX_PATH_BYTES
        {
            return Err(AppError::new(
                ErrorCode::InvalidInput,
                "Escolha um nome simples com até 255 bytes.",
                false,
            ));
        }
        let path = relative_path(parent, name);
        let parent = open_parent(&workspace, parent, OFlags::PATH)?;
        workspaces
            .with_unchanged_trust(
                owner,
                workspace_id,
                workspace.trust_generation(),
                || match kind {
                    EntryKind::File => openat(
                        &parent,
                        name,
                        OFlags::WRONLY
                            | OFlags::CREATE
                            | OFlags::EXCL
                            | OFlags::NOFOLLOW
                            | OFlags::CLOEXEC,
                        Mode::from_raw_mode(0o600),
                    )
                    .map(drop),
                    EntryKind::Directory => mkdirat(&parent, name, Mode::from_raw_mode(0o700)),
                },
            )?
            .map_err(fs_error)?;
        // shortcut: a new entry starts undimmed, the next listing marks it if it is ignored.
        Ok(Entry {
            path,
            kind,
            ignored: false,
        })
    }

    /// Children of `path` that the project's ignore files keep, walking only its ancestors.
    /// A failed or slow walk dims nothing, so a read error never hides the tree.
    fn kept_children(
        workspace: &Workspace,
        path: Option<&str>,
        deadline: Instant,
    ) -> Option<HashSet<String>> {
        let target: Vec<String> = path.map_or_else(Vec::new, |path| {
            path.split('/').map(str::to_owned).collect()
        });
        let depth = target.len();
        // Keep the pinned handle open while the walker uses its /proc path.
        let root = workspace.directory_handle().ok()?;
        let base = pinned_base(&root);
        let walk_base = base.clone();
        let mut walker = project_walker(&base);
        walker
            .hidden(false)
            .max_depth(Some(depth + 1))
            .filter_entry(move |entry| {
                let Ok(relative) = entry.path().strip_prefix(&walk_base) else {
                    return false;
                };
                let parts: Vec<_> = relative.iter().collect();
                parts.len() <= depth + 1
                    && parts
                        .iter()
                        .zip(&target)
                        .all(|(part, wanted)| part.to_str() == Some(wanted))
                    && entry.file_name() != ".git"
            });
        let mut kept = HashSet::new();
        for entry in walker.build() {
            if Instant::now() >= deadline {
                return None;
            }
            let entry = entry.ok()?;
            if entry.depth() == depth + 1 {
                let relative = entry.path().strip_prefix(&base).ok()?.to_str()?;
                kept.insert(relative.to_owned());
            }
        }
        Some(kept)
    }
}

#[cfg(target_os = "linux")]
pub use linux::{create_entry, list_children};

#[cfg(not(target_os = "linux"))]
pub fn list_children(
    _workspaces: &WorkspaceRegistry,
    _owner: &str,
    _workspace_id: WorkspaceId,
    _path: Option<&str>,
) -> Result<EntryList, AppError> {
    Err(AppError::internal())
}

#[cfg(not(target_os = "linux"))]
pub fn create_entry(
    _workspaces: &WorkspaceRegistry,
    _owner: &str,
    _workspace_id: WorkspaceId,
    _parent: Option<&str>,
    _name: &str,
    _kind: EntryKind,
) -> Result<Entry, AppError> {
    Err(AppError::internal())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::{
        ffi::OsString,
        fs,
        os::unix::{
            ffi::OsStringExt,
            fs::{PermissionsExt, symlink},
        },
        path::PathBuf,
    };

    use super::{Entry, EntryKind, WorkspaceId, WorkspaceRegistry, create_entry, list_children};
    use crate::core::{
        error::ErrorCode,
        workspace::{WorkspaceTarget, WorkspaceTrust},
    };

    const OWNER: &str = "workspace-explorer";

    struct Fixture {
        base: PathBuf,
        root: PathBuf,
        workspaces: WorkspaceRegistry,
        id: WorkspaceId,
    }

    impl Fixture {
        fn new() -> Self {
            let base = std::env::temp_dir().join(format!("arp-explorer-{}", uuid::Uuid::new_v4()));
            fs::create_dir(&base).unwrap();
            let root = base.join("project");
            fs::create_dir(&root).unwrap();
            let workspaces = WorkspaceRegistry::new().unwrap();
            let workspace = workspaces
                .open(
                    OWNER,
                    root.clone(),
                    WorkspaceTarget {
                        php_target: "8.4".to_owned(),
                        laravel_major: None,
                    },
                )
                .unwrap();
            Self {
                base,
                root,
                workspaces,
                id: workspace.id(),
            }
        }

        fn trust(&self, trust: WorkspaceTrust) {
            self.workspaces.set_trust(OWNER, self.id, trust).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.base).unwrap();
        }
    }

    #[test]
    fn marks_entries_from_project_ignore_files_without_trust() {
        let fixture = Fixture::new();
        for dir in [".git/info", "vendor/lib", "src/cache", "docs"] {
            fs::create_dir_all(fixture.root.join(dir)).unwrap();
        }
        fs::write(fixture.root.join(".gitignore"), "vendor/\n.env\n").unwrap();
        fs::write(fixture.root.join(".git/info/exclude"), "local.php\n").unwrap();
        fs::write(fixture.root.join("src/.gitignore"), "cache/\n").unwrap();
        for file in [
            ".env",
            ".env.example",
            "local.php",
            "src/app.php",
            "vendor/lib/a.php",
        ] {
            fs::write(fixture.root.join(file), "x").unwrap();
        }
        // Rules above the project root are not applied.
        fs::write(fixture.base.join(".gitignore"), "docs/\n").unwrap();
        let ignored = |path: Option<&str>| {
            let mut found: Vec<_> = list_children(&fixture.workspaces, OWNER, fixture.id, path)
                .unwrap()
                .entries
                .into_iter()
                .filter(|entry| entry.ignored)
                .map(|entry| entry.path)
                .collect();
            found.sort();
            found
        };
        assert_eq!(ignored(None), [".env", "local.php", "vendor"]);
        assert_eq!(ignored(Some("src")), ["src/cache"]);
        assert_eq!(ignored(Some("vendor")), ["vendor/lib"]);
        assert_eq!(ignored(Some("vendor/lib")), ["vendor/lib/a.php"]);
        fs::write(fixture.root.join(".gitignore"), "").unwrap();
        assert_eq!(ignored(None), ["local.php"]);
    }

    #[test]
    fn lists_one_level_without_trust_and_rejects_another_window_and_external_link() {
        let fixture = Fixture::new();
        let external = fixture.base.join("external");
        fs::create_dir(&external).unwrap();
        fs::write(external.join("sentinel.php"), "dummy").unwrap();
        fs::create_dir(fixture.root.join("src")).unwrap();
        fs::create_dir(fixture.root.join(".git")).unwrap();
        fs::write(fixture.root.join("composer.json"), "{}").unwrap();
        fs::write(fixture.root.join(OsString::from_vec(vec![0xff])), "dummy").unwrap();
        symlink(&external, fixture.root.join("external")).unwrap();
        symlink(
            external.join("sentinel.php"),
            fixture.root.join("external.php"),
        )
        .unwrap();
        let root = list_children(&fixture.workspaces, OWNER, fixture.id, None).unwrap();
        assert_eq!(
            root.entries,
            [
                Entry {
                    path: "src".into(),
                    kind: EntryKind::Directory,
                    ignored: false,
                },
                Entry {
                    path: "composer.json".into(),
                    kind: EntryKind::File,
                    ignored: false,
                },
            ]
        );
        assert!(!root.truncated);
        assert!(
            list_children(&fixture.workspaces, OWNER, fixture.id, Some("src"))
                .unwrap()
                .entries
                .is_empty()
        );
        for path in [
            "../external",
            "/external",
            "src//nested",
            ".git",
            "src/../.git",
        ] {
            assert_eq!(
                list_children(&fixture.workspaces, OWNER, fixture.id, Some(path))
                    .unwrap_err()
                    .code,
                ErrorCode::InvalidInput
            );
        }
        assert_eq!(
            list_children(&fixture.workspaces, OWNER, fixture.id, Some("external"))
                .unwrap_err()
                .code,
            ErrorCode::Unauthorized
        );
        assert_eq!(
            list_children(&fixture.workspaces, "other-window", fixture.id, None)
                .unwrap_err()
                .code,
            ErrorCode::Unauthorized
        );
    }

    #[test]
    fn caps_the_result_at_one_thousand_entries_and_one_mib() {
        let fixture = Fixture::new();
        for index in 0..=1_000 {
            fs::File::create(fixture.root.join(format!("file-{index:04}"))).unwrap();
        }
        let first = list_children(&fixture.workspaces, OWNER, fixture.id, None).unwrap();
        assert!(first.truncated);
        assert_eq!(first.entries.len(), 1_000);

        let component = "p".repeat(240);
        let parent = [component.as_str(); 5].join("/");
        let directory = fixture.root.join(&parent);
        fs::create_dir_all(&directory).unwrap();
        for index in 0..1_000 {
            fs::File::create(directory.join(format!("{index:04}-{}", "f".repeat(200)))).unwrap();
        }
        let second = list_children(&fixture.workspaces, OWNER, fixture.id, Some(&parent)).unwrap();
        assert!(second.truncated);
        assert!(!second.entries.is_empty() && second.entries.len() < 1_000);
        assert!(serde_json::to_vec(&second).unwrap().len() <= 1024 * 1024);
    }

    #[test]
    fn creates_exclusively_with_private_modes_and_requires_current_trust() {
        let fixture = Fixture::new();
        let create = |owner: &str, parent: Option<&str>, name: &str, kind| {
            create_entry(&fixture.workspaces, owner, fixture.id, parent, name, kind)
        };
        assert_eq!(
            create(OWNER, None, "novo.php", EntryKind::File)
                .unwrap_err()
                .code,
            ErrorCode::Untrusted
        );
        fixture.trust(WorkspaceTrust::Trusted);
        assert_eq!(
            create("other-window", None, "novo.php", EntryKind::File)
                .unwrap_err()
                .code,
            ErrorCode::Unauthorized
        );
        for name in [".git", ".", "..", "nome/interno", "nome\\interno", "nome\n"] {
            assert_eq!(
                create(OWNER, None, name, EntryKind::File).unwrap_err().code,
                ErrorCode::InvalidInput
            );
        }
        assert_eq!(
            create(OWNER, None, &"ç".repeat(128), EntryKind::File)
                .unwrap_err()
                .code,
            ErrorCode::InvalidInput
        );
        assert_eq!(
            create(OWNER, None, "src", EntryKind::Directory).unwrap(),
            Entry {
                path: "src".into(),
                kind: EntryKind::Directory,
                ignored: false,
            }
        );
        let created = create(OWNER, Some("src"), "demo.php", EntryKind::File).unwrap();
        assert_eq!(created.path, "src/demo.php");
        let directory = fixture.root.join("src");
        let file = fixture.root.join(&created.path);
        assert_eq!(
            fs::metadata(&directory).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(fs::metadata(&file).unwrap().len(), 0);
        fs::write(&file, b"original").unwrap();
        assert_eq!(
            create(OWNER, Some("src"), "demo.php", EntryKind::Directory)
                .unwrap_err()
                .code,
            ErrorCode::Conflict
        );
        assert_eq!(
            create(OWNER, Some("src"), "demo.php", EntryKind::File)
                .unwrap_err()
                .code,
            ErrorCode::Conflict
        );
        assert_eq!(fs::read(&file).unwrap(), b"original");
        symlink(&fixture.base, fixture.root.join("external")).unwrap();
        assert_eq!(
            create(OWNER, Some("external"), "novo.php", EntryKind::File)
                .unwrap_err()
                .code,
            ErrorCode::Unauthorized
        );
        assert!(!fixture.base.join("novo.php").exists());
        assert_eq!(
            create(OWNER, Some("../external"), "novo.php", EntryKind::File)
                .unwrap_err()
                .code,
            ErrorCode::InvalidInput
        );

        let authorized = fixture.workspaces.get(OWNER, fixture.id).unwrap();
        fixture.trust(WorkspaceTrust::Untrusted);
        assert_eq!(
            create(OWNER, None, "novo.php", EntryKind::File)
                .unwrap_err()
                .code,
            ErrorCode::Untrusted
        );
        fixture.trust(WorkspaceTrust::Trusted);
        assert!(
            fixture
                .workspaces
                .with_unchanged_trust(OWNER, fixture.id, authorized.trust_generation(), || panic!(
                    "trust generation changed"
                ))
                .is_err()
        );
        assert!(!fixture.root.join("novo.php").exists());
    }
}

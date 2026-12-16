use std::{
    collections::{HashMap, hash_map::Entry},
    fmt,
    fs::File,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::security::paths::{PathError, WorkspaceRoot};

const VALIDATION_MATRIX: &str = include_str!("../../../fixtures/manifest.json");

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct WorkspaceId(Uuid);

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkspaceTrust {
    Untrusted,
    Trusted,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceTarget {
    pub php_target: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub laravel_major: Option<u32>,
}

#[derive(Clone, Serialize)]
pub struct Workspace {
    id: WorkspaceId,
    #[serde(skip)]
    root: Arc<WorkspaceRoot>,
    trust: WorkspaceTrust,
    #[serde(skip)]
    trust_generation: u64,
    #[serde(skip)]
    closing: bool,
    #[serde(skip)]
    dirty: bool,
    #[serde(flatten)]
    target: WorkspaceTarget,
}

impl Workspace {
    pub(crate) fn open_file(&self, path: &Path) -> Result<File, WorkspaceError> {
        self.root.open_file(path).map_err(WorkspaceError::Path)
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn directory_handle(&self) -> Result<File, WorkspaceError> {
        self.root.directory_handle().map_err(WorkspaceError::Path)
    }

    pub fn id(&self) -> WorkspaceId {
        self.id
    }

    pub fn root(&self) -> &Path {
        self.root.path()
    }

    pub fn trust(&self) -> WorkspaceTrust {
        self.trust
    }

    pub(crate) fn trust_generation(&self) -> u64 {
        self.trust_generation
    }

    pub fn target(&self) -> &WorkspaceTarget {
        &self.target
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceError {
    InvalidWindow,
    InvalidRoot,
    RootUnavailable(ErrorKind),
    UnsupportedTarget,
    AlreadyOpen,
    Unauthorized,
    StateUnavailable,
    UnsavedBuffers,
    Path(PathError),
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidWindow => "A janela do workspace é inválida.",
            Self::InvalidRoot => "A raiz do workspace deve ser um diretório absoluto válido.",
            Self::RootUnavailable(_) => "O diretório do workspace está indisponível.",
            Self::UnsupportedTarget => "A combinação PHP e Laravel está fora da matriz da PoC.",
            Self::AlreadyOpen => "A janela já possui um workspace aberto.",
            Self::Unauthorized => "O workspace não está autorizado para esta janela.",
            Self::StateUnavailable => "O estado dos workspaces está indisponível.",
            Self::UnsavedBuffers => {
                "Há alterações não salvas. Salve ou preserve o buffer antes de fechar."
            }
            Self::Path(error) => return error.fmt(formatter),
        })
    }
}

impl std::error::Error for WorkspaceError {}

#[derive(Deserialize)]
struct ValidationMatrix {
    targets: Vec<WorkspaceTarget>,
}

pub struct WorkspaceRegistry {
    targets: Vec<WorkspaceTarget>,
    workspaces: Mutex<HashMap<String, Workspace>>,
}

impl WorkspaceRegistry {
    pub fn new() -> Result<Self, serde_json::Error> {
        let matrix: ValidationMatrix = serde_json::from_str(VALIDATION_MATRIX)?;
        Ok(Self {
            targets: matrix.targets,
            workspaces: Mutex::new(HashMap::new()),
        })
    }

    /// Only the native process may select a root before the main window exists.
    pub fn open_initial(&self, directory: &Path) -> Result<(), WorkspaceError> {
        // canonicalize would follow symlinks before WorkspaceRoot can reject them.
        let root = std::path::absolute(directory)
            .map_err(|error| WorkspaceError::RootUnavailable(error.kind()))?;
        let target = self
            .targets
            .first()
            .ok_or(WorkspaceError::UnsupportedTarget)?;
        self.open("main", root, target.clone())?;
        Ok(())
    }

    /// The caller supplies the actual window label and a natively selected directory.
    pub fn open(
        &self,
        window: &str,
        root: PathBuf,
        target: WorkspaceTarget,
    ) -> Result<Workspace, WorkspaceError> {
        if window.is_empty() {
            return Err(WorkspaceError::InvalidWindow);
        }
        self.validate_target(&target)?;
        let root = WorkspaceRoot::open(root).map_err(|error| match error {
            PathError::InvalidRoot => WorkspaceError::InvalidRoot,
            PathError::Io(kind) => WorkspaceError::RootUnavailable(kind),
            other => WorkspaceError::Path(other),
        })?;

        let mut workspaces = self.lock()?;
        match workspaces.entry(window.to_owned()) {
            Entry::Occupied(_) => Err(WorkspaceError::AlreadyOpen),
            Entry::Vacant(entry) => {
                let workspace = Workspace {
                    id: WorkspaceId(Uuid::new_v4()),
                    root: Arc::new(root),
                    trust: WorkspaceTrust::Untrusted,
                    trust_generation: 0,
                    closing: false,
                    dirty: false,
                    target,
                };
                Ok(entry.insert(workspace).clone())
            }
        }
    }

    pub fn validate_target(&self, target: &WorkspaceTarget) -> Result<(), WorkspaceError> {
        if self.targets.contains(target) {
            Ok(())
        } else {
            Err(WorkspaceError::UnsupportedTarget)
        }
    }

    pub fn get(&self, window: &str, id: WorkspaceId) -> Result<Workspace, WorkspaceError> {
        let mut workspaces = self.lock()?;
        let workspace = Self::owned_workspace(&mut workspaces, window, id)?;
        if workspace.closing {
            return Err(WorkspaceError::Unauthorized);
        }
        Ok(workspace.clone())
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn with_unchanged_trust<T>(
        &self,
        window: &str,
        id: WorkspaceId,
        generation: u64,
        action: impl FnOnce() -> T,
    ) -> Result<T, WorkspaceError> {
        let mut workspaces = self.lock()?;
        let workspace = Self::owned_workspace(&mut workspaces, window, id)?;
        if workspace.closing
            || workspace.trust != WorkspaceTrust::Trusted
            || workspace.trust_generation != generation
        {
            return Err(WorkspaceError::Unauthorized);
        }
        // Keep close and trust changes ordered with the checked filesystem mutation.
        Ok(action())
    }

    pub fn current(&self, window: &str) -> Result<Option<Workspace>, WorkspaceError> {
        if window.is_empty() {
            return Err(WorkspaceError::InvalidWindow);
        }
        Ok(self.lock()?.get(window).cloned())
    }

    pub fn open_file(
        &self,
        window: &str,
        id: WorkspaceId,
        path: &Path,
    ) -> Result<File, WorkspaceError> {
        let workspace = self.get(window, id)?;
        workspace.root.open_file(path).map_err(WorkspaceError::Path)
    }

    pub fn recovery_identity(
        &self,
        window: &str,
        id: WorkspaceId,
    ) -> Result<(u64, u64), WorkspaceError> {
        self.get(window, id)?
            .root
            .identity()
            .map_err(WorkspaceError::Path)
    }

    pub fn replace_file_atomically(
        &self,
        window: &str,
        id: WorkspaceId,
        path: &Path,
        bytes: &[u8],
        mode: u32,
    ) -> Result<(), WorkspaceError> {
        let workspace = self.get(window, id)?;
        workspace
            .root
            .atomic_replace_file(path, bytes, mode)
            .map_err(WorkspaceError::Path)
    }

    /// Apply the owner's explicit trust decision for this session.
    pub fn set_trust(
        &self,
        window: &str,
        id: WorkspaceId,
        trust: WorkspaceTrust,
    ) -> Result<Workspace, WorkspaceError> {
        let mut workspaces = self.lock()?;
        let workspace = Self::owned_workspace(&mut workspaces, window, id)?;
        if workspace.closing && trust == WorkspaceTrust::Trusted {
            return Err(WorkspaceError::Unauthorized);
        }
        if workspace.trust != trust {
            workspace.trust_generation = workspace
                .trust_generation
                .checked_add(1)
                .ok_or(WorkspaceError::StateUnavailable)?;
            workspace.trust = trust;
        }
        Ok(workspace.clone())
    }

    pub fn close(&self, window: &str, id: WorkspaceId) -> Result<(), WorkspaceError> {
        let mut workspaces = self.lock()?;
        Self::owned_workspace(&mut workspaces, window, id)?;
        workspaces.remove(window);
        Ok(())
    }

    pub fn begin_close(&self, window: &str, id: WorkspaceId) -> Result<(), WorkspaceError> {
        let mut workspaces = self.lock()?;
        let workspace = Self::owned_workspace(&mut workspaces, window, id)?;
        if workspace.dirty {
            return Err(WorkspaceError::UnsavedBuffers);
        }
        workspace.closing = true;
        workspace.trust = WorkspaceTrust::Untrusted;
        Ok(())
    }
    pub fn mark_dirty(
        &self,
        window: &str,
        id: WorkspaceId,
        dirty: bool,
    ) -> Result<(), WorkspaceError> {
        let mut workspaces = self.lock()?;
        let workspace = Self::owned_workspace(&mut workspaces, window, id)?;
        if workspace.closing {
            return Err(WorkspaceError::Unauthorized);
        }
        workspace.dirty = dirty;
        Ok(())
    }

    fn lock(&self) -> Result<MutexGuard<'_, HashMap<String, Workspace>>, WorkspaceError> {
        self.workspaces
            .lock()
            .map_err(|_| WorkspaceError::StateUnavailable)
    }

    fn owned_workspace<'a>(
        workspaces: &'a mut HashMap<String, Workspace>,
        window: &str,
        id: WorkspaceId,
    ) -> Result<&'a mut Workspace, WorkspaceError> {
        workspaces
            .get_mut(window)
            .filter(|workspace| workspace.id == id)
            .ok_or(WorkspaceError::Unauthorized)
    }
}

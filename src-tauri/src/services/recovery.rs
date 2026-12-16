use std::{
    fmt,
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    core::workspace::{WorkspaceId, WorkspaceRegistry},
    services::filesystem::{
        self, EDITABLE_FILE_LIMIT, FileEncoding, FileError, FileRevision, LineEnding,
    },
};

pub const TOTAL_RECOVERY_LIMIT: u64 = 64 * 1024 * 1024;
const DIRECTORY: &str = "editor-recovery";

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoverySnapshot {
    pub path: String,
    pub base_digest: String,
    pub text_digest: String,
    pub encoding: FileEncoding,
    pub eol: LineEnding,
    pub text: String,
    pub saved_at: u64,
    pub conflict: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryError {
    File(FileError),
    InvalidInput,
    LimitExceeded,
    Storage(ErrorKind),
}

impl fmt::Display for RecoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::File(error) => return error.fmt(f),
            Self::InvalidInput => "Os dados de recuperação são inválidos.",
            Self::LimitExceeded => "O limite de armazenamento de recuperação foi atingido.",
            Self::Storage(_) => "O estado local de recuperação não pôde ser atualizado.",
        })
    }
}

impl std::error::Error for RecoveryError {}

impl From<FileError> for RecoveryError {
    fn from(value: FileError) -> Self {
        Self::File(value)
    }
}

pub fn read(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    revision: &FileRevision,
) -> Result<Option<RecoverySnapshot>, RecoveryError> {
    validate_revision(revision)?;
    let current = filesystem::read_file(workspaces, window, workspace_id, &revision.path)?;
    if current.revision != *revision {
        return Err(RecoveryError::File(FileError::Conflict));
    }
    let file = snapshot_path(state_dir, workspaces, window, workspace_id, &revision.path)?;
    if !verify_private_dir(file.parent().ok_or(RecoveryError::InvalidInput)?)? {
        return Ok(None);
    }
    let Some(metadata) = regular_metadata(&file)? else {
        return Ok(None);
    };
    if metadata.len() > EDITABLE_FILE_LIMIT as u64 {
        return Err(RecoveryError::LimitExceeded);
    }
    let bytes = fs::read(&file).map_err(storage)?;
    let mut snapshot: RecoverySnapshot =
        serde_json::from_slice(&bytes).map_err(|_| RecoveryError::InvalidInput)?;
    validate_snapshot(&snapshot, revision)?;
    snapshot.conflict = snapshot.base_digest != current.revision.digest;
    Ok(Some(snapshot))
}

pub fn write(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    revision: &FileRevision,
    eol: LineEnding,
    text: &str,
) -> Result<(), RecoveryError> {
    validate_revision(revision)?;
    if eol == LineEnding::Mixed
        || text.as_bytes().contains(&0)
        || text.contains('\r')
        || text.len() > EDITABLE_FILE_LIMIT
    {
        return Err(if text.len() > EDITABLE_FILE_LIMIT {
            RecoveryError::LimitExceeded
        } else {
            RecoveryError::InvalidInput
        });
    }
    let current = filesystem::read_file(workspaces, window, workspace_id, &revision.path)?;
    if current.revision != *revision || current.eol != eol || current.read_only {
        return Err(RecoveryError::File(FileError::Conflict));
    }
    let file = snapshot_path(state_dir, workspaces, window, workspace_id, &revision.path)?;
    let dir = file.parent().ok_or(RecoveryError::InvalidInput)?;
    create_private_dir(dir)?;
    let old_len = regular_metadata(&file)?
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    let usage = directory_usage(dir)?;
    let snapshot = RecoverySnapshot {
        path: revision.path.clone(),
        base_digest: revision.digest.clone(),
        text_digest: digest(text.as_bytes()),
        encoding: revision.encoding,
        eol,
        text: text.to_owned(),
        saved_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| RecoveryError::Storage(ErrorKind::Other))?
            .as_secs(),
        conflict: false,
    };
    let bytes = serde_json::to_vec(&snapshot).map_err(|_| RecoveryError::InvalidInput)?;
    if bytes.len() > EDITABLE_FILE_LIMIT {
        return Err(RecoveryError::LimitExceeded);
    }
    if usage
        .saturating_sub(old_len)
        .saturating_add(bytes.len() as u64)
        > TOTAL_RECOVERY_LIMIT
    {
        return Err(RecoveryError::LimitExceeded);
    }
    let temp = dir.join(format!(".{}.tmp", Uuid::new_v4().simple()));
    let result = (|| {
        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)
            .map_err(storage)?;
        out.write_all(&bytes).map_err(storage)?;
        out.sync_all().map_err(storage)?;
        fs::rename(&temp, &file).map_err(storage)?;
        fs::File::open(dir)
            .and_then(|directory| directory.sync_all())
            .map_err(storage)?;
        Ok(())
    })();
    if result.is_err() && temp.exists() {
        fs::remove_file(temp).map_err(storage)?;
    }
    result
}

pub fn clear(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    revision: &FileRevision,
    expected_text_digest: &str,
) -> Result<bool, RecoveryError> {
    validate_revision(revision)?;
    if expected_text_digest.len() > EDITABLE_FILE_LIMIT {
        return Err(RecoveryError::LimitExceeded);
    }
    let file = snapshot_path(state_dir, workspaces, window, workspace_id, &revision.path)?;
    if !verify_private_dir(file.parent().ok_or(RecoveryError::InvalidInput)?)? {
        return Ok(false);
    }
    let Some(_) = regular_metadata(&file)? else {
        return Ok(false);
    };
    let bytes = fs::read(&file).map_err(storage)?;
    let snapshot: RecoverySnapshot =
        serde_json::from_slice(&bytes).map_err(|_| RecoveryError::InvalidInput)?;
    if snapshot.text_digest != digest(expected_text_digest.as_bytes()) {
        return Ok(false);
    }
    fs::remove_file(file).map_err(storage)?;
    Ok(true)
}

fn snapshot_path(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    id: WorkspaceId,
    path: &str,
) -> Result<PathBuf, RecoveryError> {
    let (device, inode) = workspaces.recovery_identity(window, id).map_err(|_| {
        RecoveryError::File(FileError::Workspace(
            crate::core::workspace::WorkspaceError::Unauthorized,
        ))
    })?;
    let mut identity = format!("{device}:{inode}:");
    identity.push_str(path);
    let name = digest(identity.as_bytes());
    Ok(state_dir.join(DIRECTORY).join(format!("{name}.json")))
}

fn create_private_dir(path: &Path) -> Result<(), RecoveryError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(storage)?;
        }
        Ok(_) => return Err(RecoveryError::Storage(ErrorKind::InvalidInput)),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            fs::create_dir_all(path).map_err(storage)?;
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(storage)?;
        }
        Err(error) => return Err(storage(error)),
    }
    Ok(())
}

fn verify_private_dir(path: &Path) -> Result<bool, RecoveryError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            if metadata.permissions().mode() & 0o777 != 0o700 {
                return Err(RecoveryError::Storage(ErrorKind::PermissionDenied));
            }
            Ok(true)
        }
        Ok(_) => Err(RecoveryError::Storage(ErrorKind::InvalidInput)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(storage(error)),
    }
}

fn regular_metadata(path: &Path) -> Result<Option<std::fs::Metadata>, RecoveryError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => {
            if metadata.permissions().mode() & 0o777 != 0o600 {
                return Err(RecoveryError::Storage(ErrorKind::PermissionDenied));
            }
            Ok(Some(metadata))
        }
        Ok(_) => Err(RecoveryError::Storage(ErrorKind::InvalidInput)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(storage(error)),
    }
}

fn directory_usage(dir: &Path) -> Result<u64, RecoveryError> {
    let mut total = 0u64;
    for entry in fs::read_dir(dir).map_err(storage)? {
        let entry = entry.map_err(storage)?;
        let metadata = fs::symlink_metadata(entry.path()).map_err(storage)?;
        if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
            return Err(RecoveryError::Storage(ErrorKind::InvalidInput));
        }
        total = total.saturating_add(metadata.len());
    }
    Ok(total)
}

fn validate_revision(revision: &FileRevision) -> Result<(), RecoveryError> {
    if revision.path.is_empty()
        || revision.path.contains('\0')
        || !valid_digest(&revision.digest)
        || Path::new(&revision.path).is_absolute()
        || Path::new(&revision.path).components().any(|part| {
            matches!(
                part,
                std::path::Component::ParentDir | std::path::Component::Prefix(_)
            )
        })
    {
        return Err(RecoveryError::InvalidInput);
    }
    Ok(())
}

fn validate_snapshot(
    snapshot: &RecoverySnapshot,
    revision: &FileRevision,
) -> Result<(), RecoveryError> {
    if snapshot.path != revision.path
        || !valid_digest(&snapshot.base_digest)
        || !valid_digest(&snapshot.text_digest)
        || digest(snapshot.text.as_bytes()) != snapshot.text_digest
        || snapshot.text.len() > EDITABLE_FILE_LIMIT
        || snapshot.text.contains('\0')
        || snapshot.text.contains('\r')
        || snapshot.eol == LineEnding::Mixed
    {
        return Err(RecoveryError::InvalidInput);
    }
    Ok(())
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}
fn digest(bytes: &[u8]) -> String {
    let value = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in value.iter() {
        use std::fmt::Write as _;
        write!(hex, "{byte:02x}").expect("writing to a string is infallible");
    }
    hex
}
fn storage(error: std::io::Error) -> RecoveryError {
    RecoveryError::Storage(error.kind())
}

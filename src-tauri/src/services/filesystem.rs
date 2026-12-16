use std::{
    fmt,
    fmt::Write as _,
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
    str,
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    core::workspace::{WorkspaceError, WorkspaceId, WorkspaceRegistry},
    security::paths::PathError,
};

pub const EDITABLE_FILE_LIMIT: usize = 16 * 1024 * 1024;
const UTF8_BOM: &[u8] = b"\xef\xbb\xbf";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FileEncoding {
    Utf8,
    Utf8Bom,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LineEnding {
    Lf,
    CrLf,
    Cr,
    Mixed,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileRevision {
    pub path: String,
    pub digest: String,
    pub encoding: FileEncoding,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileReadResult {
    pub revision: FileRevision,
    pub text: String,
    pub eol: LineEnding,
    pub read_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_only_reason: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileError {
    Workspace(WorkspaceError),
    InvalidInput,
    NotFound,
    Conflict,
    UnsupportedEncoding,
    ReadOnly,
    LimitExceeded,
    Io(ErrorKind),
}

impl fmt::Display for FileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Workspace(_) => "O workspace não está autorizado para esta janela.",
            Self::InvalidInput => "Os dados do arquivo são inválidos.",
            Self::NotFound => "O arquivo não existe no workspace.",
            Self::Conflict => "O arquivo foi alterado externamente; o buffer foi preservado.",
            Self::UnsupportedEncoding => "O encoding ou os finais de linha não são editáveis.",
            Self::ReadOnly => "O arquivo não tem permissão de escrita.",
            Self::LimitExceeded => "O arquivo excede o limite editável de 16 MiB.",
            Self::Io(_) => "O sistema não conseguiu concluir a operação do arquivo.",
        })
    }
}

impl std::error::Error for FileError {}

impl From<WorkspaceError> for FileError {
    fn from(error: WorkspaceError) -> Self {
        Self::Workspace(error)
    }
}

impl From<PathError> for FileError {
    fn from(error: PathError) -> Self {
        match error {
            PathError::Io(ErrorKind::NotFound) => Self::NotFound,
            other => Self::Workspace(WorkspaceError::Path(other)),
        }
    }
}

pub fn read_file(
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    path: &str,
) -> Result<FileReadResult, FileError> {
    validate_relative_path(path)?;
    let file = workspaces.open_file(window, workspace_id, Path::new(path))?;
    let metadata = file.metadata().map_err(|error| map_io(error.kind()))?;
    if metadata.len() > EDITABLE_FILE_LIMIT as u64 {
        return Err(FileError::LimitExceeded);
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take((EDITABLE_FILE_LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| map_io(error.kind()))?;
    if bytes.len() > EDITABLE_FILE_LIMIT {
        return Err(FileError::LimitExceeded);
    }
    decode(path, &bytes)
}

pub fn save_file(
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    revision: &FileRevision,
    expected_eol: LineEnding,
    text: &str,
) -> Result<FileRevision, FileError> {
    validate_relative_path(&revision.path)?;
    if !valid_digest(&revision.digest) || text.as_bytes().contains(&0) || text.contains('\r') {
        return Err(FileError::InvalidInput);
    }
    if expected_eol == LineEnding::Mixed {
        return Err(FileError::UnsupportedEncoding);
    }

    let current = read_file(workspaces, window, workspace_id, &revision.path)?;
    if current.revision.digest != revision.digest
        || current.revision.encoding != revision.encoding
        || current.eol != expected_eol
    {
        return Err(FileError::Conflict);
    }
    if current.read_only {
        return Err(FileError::UnsupportedEncoding);
    }

    let current_file = workspaces.open_file(window, workspace_id, Path::new(&revision.path))?;
    let metadata = current_file
        .metadata()
        .map_err(|error| map_io(error.kind()))?;
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode()
    };
    #[cfg(not(unix))]
    let mode = 0o600;
    if mode & 0o222 == 0 {
        return Err(FileError::ReadOnly);
    }

    let expected_bytes = encoded_len(text, revision.encoding, expected_eol)?;
    let mut bytes = Vec::with_capacity(expected_bytes);
    if revision.encoding == FileEncoding::Utf8Bom {
        bytes.extend_from_slice(UTF8_BOM);
    }
    let newline = match expected_eol {
        LineEnding::Lf => "\n",
        LineEnding::CrLf => "\r\n",
        LineEnding::Cr => "\r",
        LineEnding::Mixed => return Err(FileError::UnsupportedEncoding),
    };
    for chunk in text.split_inclusive('\n') {
        if let Some(line) = chunk.strip_suffix('\n') {
            bytes.extend_from_slice(line.as_bytes());
            bytes.extend_from_slice(newline.as_bytes());
        } else {
            bytes.extend_from_slice(chunk.as_bytes());
        }
    }
    if bytes.len() != expected_bytes {
        return Err(FileError::InvalidInput);
    }

    // Re-read the authorized path immediately before the atomic replacement. This detects
    // ordinary external edits; it is optimistic and cannot lock out an uncooperative writer.
    let mut latest = Vec::with_capacity(metadata.len() as usize);
    current_file
        .take((EDITABLE_FILE_LIMIT + 1) as u64)
        .read_to_end(&mut latest)
        .map_err(|error| map_io(error.kind()))?;
    if digest(&latest) != revision.digest {
        return Err(FileError::Conflict);
    }
    workspaces
        .replace_file_atomically(
            window,
            workspace_id,
            &PathBuf::from(&revision.path),
            &bytes,
            mode,
        )
        .map_err(FileError::Workspace)?;
    Ok(FileRevision {
        path: revision.path.clone(),
        digest: digest(&bytes),
        encoding: revision.encoding,
    })
}

fn decode(path: &str, bytes: &[u8]) -> Result<FileReadResult, FileError> {
    let revision_digest = digest(bytes);
    let (encoding, bytes) = if let Some(without_bom) = bytes.strip_prefix(UTF8_BOM) {
        (FileEncoding::Utf8Bom, without_bom)
    } else {
        (FileEncoding::Utf8, bytes)
    };
    let source = str::from_utf8(bytes).map_err(|_| FileError::UnsupportedEncoding)?;
    if source.contains('\0') {
        return Err(FileError::UnsupportedEncoding);
    }
    let mut text = String::with_capacity(source.len());
    let mut styles = [false; 3];
    let mut chars = source.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '\r' if chars.peek() == Some(&'\n') => {
                chars.next();
                styles[1] = true;
                text.push('\n');
            }
            '\r' => {
                styles[2] = true;
                text.push('\n');
            }
            '\n' => {
                styles[0] = true;
                text.push('\n');
            }
            other => text.push(other),
        }
    }
    let eol_count = styles.into_iter().filter(|present| *present).count();
    let eol = if eol_count > 1 {
        LineEnding::Mixed
    } else if styles[1] {
        LineEnding::CrLf
    } else if styles[2] {
        LineEnding::Cr
    } else {
        LineEnding::Lf
    };
    let mixed = eol == LineEnding::Mixed;
    Ok(FileReadResult {
        revision: FileRevision {
            path: path.to_owned(),
            digest: revision_digest,
            encoding,
        },
        text,
        eol,
        read_only: mixed,
        read_only_reason: mixed.then(|| "mixedEol".to_owned()),
    })
}

fn encoded_len(text: &str, encoding: FileEncoding, eol: LineEnding) -> Result<usize, FileError> {
    let line_count = text.bytes().filter(|byte| *byte == b'\n').count();
    let extra_per_line = match eol {
        LineEnding::Lf => 0,
        LineEnding::CrLf => 1,
        LineEnding::Cr => 0,
        LineEnding::Mixed => return Err(FileError::UnsupportedEncoding),
    };
    let bom = usize::from(encoding == FileEncoding::Utf8Bom) * UTF8_BOM.len();
    let len = text
        .len()
        .checked_add(
            line_count
                .checked_mul(extra_per_line)
                .ok_or(FileError::LimitExceeded)?,
        )
        .and_then(|len| len.checked_add(bom))
        .ok_or(FileError::LimitExceeded)?;
    if len > EDITABLE_FILE_LIMIT {
        Err(FileError::LimitExceeded)
    } else {
        Ok(len)
    }
}

fn validate_relative_path(path: &str) -> Result<(), FileError> {
    if path.is_empty() || path.contains('\0') {
        return Err(FileError::InvalidInput);
    }
    let relative = Path::new(path);
    if relative.is_absolute()
        || relative.components().any(|component| {
            matches!(
                component,
                std::path::Component::ParentDir | std::path::Component::Prefix(_)
            )
        })
    {
        return Err(FileError::InvalidInput);
    }
    Ok(())
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn digest(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest.iter() {
        write!(hex, "{byte:02x}").expect("writing to a string is infallible");
    }
    hex
}

fn map_io(kind: ErrorKind) -> FileError {
    match kind {
        ErrorKind::NotFound => FileError::NotFound,
        ErrorKind::PermissionDenied => FileError::ReadOnly,
        other => FileError::Io(other),
    }
}

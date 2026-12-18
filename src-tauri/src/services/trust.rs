//! Remembered folder trust (ADR 023): a private record named after the root's identity and path.
use super::session::{read_record, remove_record, write_record};
use crate::core::{
    error::AppError,
    workspace::{WorkspaceId, WorkspaceRegistry},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fmt::Write,
    os::unix::ffi::OsStrExt,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TrustRecord {
    version: u8,
    trusted_at: u64,
}

/// Identity plus a hashed name: a renamed, moved or recreated folder gets a different record.
fn locate(
    workspaces: &WorkspaceRegistry,
    window: &str,
    id: WorkspaceId,
) -> Result<((u64, u64), String), AppError> {
    let identity = workspaces.recovery_identity(window, id)?;
    let root = std::fs::canonicalize(workspaces.get(window, id)?.root())
        .map_err(|_| AppError::internal())?;
    let mut hash = Sha256::new();
    hash.update(format!("arp-trust:{}:{}:", identity.0, identity.1).as_bytes());
    hash.update(root.as_os_str().as_bytes());
    let mut name = String::from("trust-");
    for byte in hash.finalize() {
        write!(name, "{byte:02x}").expect("writing to a string is infallible");
    }
    name.push_str(".json");
    Ok((identity, name))
}

pub fn remembered(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    id: WorkspaceId,
) -> Result<bool, AppError> {
    let (identity, name) = locate(workspaces, window, id)?;
    Ok(read_record::<TrustRecord>(state_dir, identity, &name)?
        .is_some_and(|record| record.version == 1))
}

pub fn remember(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    id: WorkspaceId,
) -> Result<(), AppError> {
    let (identity, name) = locate(workspaces, window, id)?;
    let trusted_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    write_record(
        state_dir,
        identity,
        &name,
        &TrustRecord {
            version: 1,
            trusted_at,
        },
    )
}

pub fn forget(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    id: WorkspaceId,
) -> Result<(), AppError> {
    let (identity, name) = locate(workspaces, window, id)?;
    remove_record(state_dir, identity, &name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{error::ErrorCode, workspace::WorkspaceTarget};
    use std::{
        fs,
        os::unix::fs::{MetadataExt, PermissionsExt},
        path::{Path, PathBuf},
    };
    use uuid::Uuid;

    struct Demo(PathBuf);
    impl Drop for Demo {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap()
        }
    }
    fn open(registry: &WorkspaceRegistry, path: &Path) -> WorkspaceId {
        let target = WorkspaceTarget {
            php_target: "7.0".into(),
            laravel_major: None,
        };
        registry.open("main", path.into(), target).unwrap().id()
    }

    #[test]
    fn trust_is_remembered_per_folder_identity_and_path() {
        let demo = Demo(std::env::temp_dir().join(format!("arp-trust-{}", Uuid::new_v4())));
        let (project, state) = (demo.0.join("project"), demo.0.join("private/workbench"));
        fs::create_dir_all(&project).unwrap();
        let registry = WorkspaceRegistry::new().unwrap();
        let reopen = |path: &Path| {
            if let Some(current) = registry.current("main").unwrap() {
                registry.close("main", current.id()).unwrap();
            }
            open(&registry, path)
        };

        let id = reopen(&project);
        assert!(!remembered(&state, &registry, "main", id).unwrap());
        remember(&state, &registry, "main", id).unwrap();
        let id = reopen(&project);
        assert!(remembered(&state, &registry, "main", id).unwrap());
        let record = fs::read_dir(&state)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(fs::metadata(&record).unwrap().mode() & 0o777, 0o600);
        let text = fs::read_to_string(&record).unwrap();
        assert!(!text.contains("project") && text.contains("\"version\":1"));

        // Renamed folder: same inode, new path.
        let renamed = demo.0.join("renamed");
        fs::rename(&project, &renamed).unwrap();
        let id = reopen(&renamed);
        assert!(!remembered(&state, &registry, "main", id).unwrap());
        // Recreated folder: same path, new inode.
        registry.close("main", id).unwrap();
        fs::remove_dir(&renamed).unwrap();
        fs::create_dir(&project).unwrap();
        let id = reopen(&project);
        assert!(!remembered(&state, &registry, "main", id).unwrap());

        // Revoking removes the record; forgetting twice is harmless.
        remember(&state, &registry, "main", id).unwrap();
        forget(&state, &registry, "main", id).unwrap();
        forget(&state, &registry, "main", id).unwrap();
        assert!(!remembered(&state, &registry, "main", id).unwrap());

        // A record others can write, or one with unexpected content, is refused.
        remember(&state, &registry, "main", id).unwrap();
        let record = fs::read_dir(&state)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        fs::set_permissions(&record, fs::Permissions::from_mode(0o644)).unwrap();
        let error = remembered(&state, &registry, "main", id).unwrap_err();
        assert_eq!(error.code, ErrorCode::Unauthorized);
        fs::write(&record, br#"{"version":1,"trustedAt":1,"path":"/"}"#).unwrap();
        fs::set_permissions(&record, fs::Permissions::from_mode(0o600)).unwrap();
        let error = remembered(&state, &registry, "main", id).unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidInput);
        fs::write(&record, br#"{"version":2,"trustedAt":1}"#).unwrap();
        assert!(!remembered(&state, &registry, "main", id).unwrap());
        assert_eq!(
            remembered(&state, &registry, "other", id).unwrap_err().code,
            ErrorCode::Unauthorized
        );
    }
}

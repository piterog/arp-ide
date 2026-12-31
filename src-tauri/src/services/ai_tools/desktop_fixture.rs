//! Only the separately compiled, owner-approved offline desktop variant includes this.
use super::{AiProvider, AppError, ErrorCode, Fingerprint, ToolPolicy, ToolRecord};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::PathBuf,
};
include!(concat!(env!("OUT_DIR"), "/us5_fixture.rs"));

pub fn info() -> serde_json::Value {
    serde_json::json!({"marker": MARKER, "root": ROOT, "buildId": BUILD_ID})
}

pub(super) fn policy() -> ToolPolicy {
    ToolPolicy::fixture(
        BUILD_ID,
        vec![
            record(AiProvider::Claude, CLAUDE_SIZE, CLAUDE_DIGEST),
            record(AiProvider::Codex, CODEX_SIZE, CODEX_DIGEST),
        ],
    )
}
fn record(provider: AiProvider, size: u64, digest: [u8; 32]) -> ToolRecord {
    ToolRecord {
        provider,
        version: "1.2.3",
        fingerprint: Fingerprint {
            algorithm: 1,
            block_bytes: 4096,
            size,
            digest,
        },
        origin: "embedded local synthetic US5 desktop ELF",
        runtime_profile: "native-elf-system-v1",
        argument_profile: if provider == AiProvider::Claude {
            "claude-commit-v1"
        } else {
            "codex-commit-v1"
        },
        evidence: MARKER,
    }
}
pub(super) fn source(provider: AiProvider) -> Option<PathBuf> {
    let name = match provider {
        AiProvider::Claude => "claude",
        AiProvider::Codex => "codex",
        AiProvider::None => return None,
    };
    Some(PathBuf::from(ROOT).join("artifacts").join(name))
}

pub fn initialize() -> Result<(), AppError> {
    let invalid = || {
        AppError::new(
            ErrorCode::ToolFailed,
            "Fixture US5 requer seu perfil privado dedicado.",
            false,
        )
    };
    for (variable, subdir) in [
        ("HOME", "home"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_DATA_HOME", "data"),
        ("XDG_STATE_HOME", "state"),
    ] {
        if std::env::var_os(variable).as_deref()
            != Some(PathBuf::from(ROOT).join("profile").join(subdir).as_os_str())
        {
            return Err(invalid());
        }
    }
    for directory in [
        PathBuf::from(ROOT),
        PathBuf::from(ROOT).join("artifacts"),
        PathBuf::from(ROOT).join("control"),
    ] {
        let metadata = fs::symlink_metadata(directory).map_err(|_| invalid())?;
        if !metadata.is_dir()
            || metadata.uid() != rustix::process::geteuid().as_raw()
            || metadata.mode() & 0o077 != 0
        {
            return Err(invalid());
        }
    }
    for (provider, bytes) in [
        (AiProvider::Claude, CLAUDE_BYTES),
        (AiProvider::Codex, CODEX_BYTES),
    ] {
        let path = source(provider).ok_or_else(invalid)?;
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o700)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&path)
        {
            Ok(mut file) => {
                file.write_all(bytes).map_err(|_| invalid())?;
                file.sync_all().map_err(|_| invalid())?;
                file.set_permissions(fs::Permissions::from_mode(0o500))
                    .map_err(|_| invalid())?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let file = OpenOptions::new()
                    .read(true)
                    .custom_flags(libc::O_NOFOLLOW)
                    .open(&path)
                    .map_err(|_| invalid())?;
                let metadata = file.metadata().map_err(|_| invalid())?;
                if !metadata.is_file()
                    || metadata.nlink() != 1
                    || metadata.uid() != rustix::process::geteuid().as_raw()
                    || metadata.mode() & 0o022 != 0
                    || metadata.len() != bytes.len() as u64
                {
                    return Err(invalid());
                }
                let mut saved = Vec::new();
                file.take(bytes.len() as u64 + 1)
                    .read_to_end(&mut saved)
                    .map_err(|_| invalid())?;
                if saved != bytes {
                    return Err(invalid());
                }
            }
            Err(_) => return Err(invalid()),
        }
    }
    Ok(())
}

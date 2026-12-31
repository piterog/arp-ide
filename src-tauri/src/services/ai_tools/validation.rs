//! Closed artifact policy and version syntax. No project/IPC policy overrides.
use super::{AiProvider, AppError, ErrorCode};
use serde::Serialize;
use std::time::Duration;

pub const POLICY_REVISION: &str = "us5-fsverity-v1";
pub const MAX_IMAGE_BYTES: u64 = 384 * 1024 * 1024;
pub const MAX_ALLOCATED_BYTES: u64 = 400 * 1024 * 1024;
pub const COPY_BUFFER_BYTES: usize = 1024 * 1024;
pub const PREPARE_TIMEOUT: Duration = Duration::from_secs(5);
pub const VERSION_TIMEOUT: Duration = Duration::from_secs(5);
pub const IDLE_LIFETIME: Duration = Duration::from_secs(60);
pub const GENERATION_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug)]
pub struct CaptureBudget {
    pub max_image_bytes: u64,
    pub max_allocated_bytes: u64,
    pub copy_buffer_bytes: usize,
    pub max_buffer_bytes: usize,
    pub max_active_images: usize,
    pub max_file_descriptors: usize,
    pub prepare_timeout: Duration,
    pub version_timeout: Duration,
    pub idle_lifetime: Duration,
    pub generation_timeout: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolBlockedReason {
    Missing,
    NotValidated,
    NotPrepared,
    Unsupported,
    ResourceLimit,
    Busy,
    PreparationFailed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fingerprint {
    pub algorithm: u16,
    pub block_bytes: u32,
    pub size: u64,
    pub digest: [u8; 32],
}

/// A production record can only be added by changing the reviewed source policy.
/// Its provenance and runtime qualification must be accepted under G4.
#[derive(Clone, Debug)]
pub struct ToolRecord {
    pub provider: AiProvider,
    pub version: &'static str,
    pub fingerprint: Fingerprint,
    pub origin: &'static str,
    pub runtime_profile: &'static str,
    pub argument_profile: &'static str,
    pub evidence: &'static str,
}

#[derive(Clone, Debug)]
pub struct ToolPolicy {
    revision: &'static str,
    records: Vec<ToolRecord>,
}

impl ToolPolicy {
    #[cfg(any(test, feature = "us5-desktop-fixture"))]
    pub(super) fn fixture(revision: &'static str, records: Vec<ToolRecord>) -> Self {
        Self { revision, records }
    }
    pub(crate) fn current() -> Self {
        #[cfg(test)]
        if let Some(policy) =
            FIXTURE.with(|fixture| fixture.borrow().as_ref().map(|(policy, _)| policy.clone()))
        {
            return policy;
        }
        #[cfg(feature = "us5-desktop-fixture")]
        return super::desktop_fixture::policy();
        #[cfg(not(feature = "us5-desktop-fixture"))]
        Self::production()
    }

    pub fn production() -> Self {
        Self {
            revision: POLICY_REVISION,
            records: Vec::new(),
        }
    }

    pub fn revision(&self) -> &'static str {
        self.revision
    }

    pub fn budget(&self) -> CaptureBudget {
        CaptureBudget {
            max_image_bytes: MAX_IMAGE_BYTES,
            max_allocated_bytes: MAX_ALLOCATED_BYTES,
            copy_buffer_bytes: COPY_BUFFER_BYTES,
            max_buffer_bytes: 4 * 1024 * 1024,
            max_active_images: 1,
            max_file_descriptors: 3,
            prepare_timeout: PREPARE_TIMEOUT,
            version_timeout: VERSION_TIMEOUT,
            idle_lifetime: IDLE_LIFETIME,
            generation_timeout: GENERATION_TIMEOUT,
        }
    }

    pub fn has_provider(&self, provider: AiProvider) -> bool {
        self.records
            .iter()
            .any(|record| record.provider == provider && qualified(record))
    }

    pub fn record(
        &self,
        provider: AiProvider,
        fingerprint: &Fingerprint,
    ) -> Result<&ToolRecord, AppError> {
        self.records
            .iter()
            .find(|record| {
                record.provider == provider
                    && record.fingerprint == *fingerprint
                    && qualified(record)
            })
            .ok_or_else(blocked)
    }
}

// Unit-test dependency injection only: absent from every application build,
// including debug. The same identity/parser/collector remains mandatory.
#[cfg(test)]
thread_local! { static FIXTURE: std::cell::RefCell<Option<(ToolPolicy, std::path::PathBuf)>> = const { std::cell::RefCell::new(None) }; }
#[cfg(test)]
impl ToolPolicy {
    pub(crate) fn revised_fixture(&self, revision: &'static str) -> Self {
        let mut policy = self.clone();
        policy.revision = revision;
        policy
    }
    pub(crate) fn with_fixture<T>(
        policy: Self,
        source: std::path::PathBuf,
        action: impl FnOnce() -> T,
    ) -> T {
        struct Restore(Option<(ToolPolicy, std::path::PathBuf)>);
        impl Drop for Restore {
            fn drop(&mut self) {
                FIXTURE.with(|fixture| {
                    fixture.replace(self.0.take());
                });
            }
        }
        let _restore = Restore(FIXTURE.with(|fixture| fixture.replace(Some((policy, source)))));
        action()
    }
    pub(super) fn fixture_source(provider: AiProvider) -> Option<std::path::PathBuf> {
        FIXTURE.with(|fixture| {
            fixture
                .borrow()
                .as_ref()
                .filter(|(policy, _)| policy.has_provider(provider))
                .map(|(_, source)| source.clone())
        })
    }
}

fn qualified(record: &ToolRecord) -> bool {
    let expected_profile = match record.provider {
        AiProvider::Claude => "claude-commit-v1",
        AiProvider::Codex => "codex-commit-v1",
        AiProvider::None => return false,
    };
    !record.origin.is_empty()
        && !record.evidence.is_empty()
        && record.runtime_profile == "native-elf-system-v1"
        && record.argument_profile == expected_profile
        && record.fingerprint.algorithm == 1
        && record.fingerprint.block_bytes == 4096
        && (1..=MAX_IMAGE_BYTES).contains(&record.fingerprint.size)
        && valid_semver(record.version)
}

fn valid_semver(version: &str) -> bool {
    let parts: Vec<_> = version.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && (part.len() == 1 || !part.starts_with('0'))
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && part.parse::<u32>().is_ok()
        })
}

pub fn parse_version(provider: AiProvider, bytes: &[u8]) -> Result<String, AppError> {
    if bytes.len() > 80 {
        return Err(blocked());
    }
    let line =
        std::str::from_utf8(bytes.strip_suffix(b"\n").unwrap_or(bytes)).map_err(|_| blocked())?;
    let version = match provider {
        AiProvider::Claude => line.strip_suffix(" (Claude Code)"),
        AiProvider::Codex => line.strip_prefix("codex-cli "),
        AiProvider::None => None,
    }
    .filter(|version| valid_semver(version))
    .ok_or_else(blocked)?;
    Ok(version.into())
}

pub fn blocked() -> AppError {
    AppError::new(
        ErrorCode::ToolFailed,
        "Geração indisponível: a versão e a identidade da ferramenta ainda não foram validadas.",
        false,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fingerprint() -> Fingerprint {
        Fingerprint {
            algorithm: 1,
            block_bytes: 4096,
            size: 4096,
            digest: [7; 32],
        }
    }

    fn policy() -> ToolPolicy {
        ToolPolicy {
            revision: "fixture-policy",
            records: vec![ToolRecord {
                provider: AiProvider::Codex,
                version: "1.2.3",
                fingerprint: fingerprint(),
                origin: "synthetic fixture",
                runtime_profile: "native-elf-system-v1",
                argument_profile: "codex-commit-v1",
                evidence: "synthetic unit fixture",
            }],
        }
    }

    #[test]
    fn exact_provider_versions_are_parsed() {
        assert_eq!(
            parse_version(AiProvider::Claude, b"1.2.3 (Claude Code)\n").unwrap(),
            "1.2.3"
        );
        assert_eq!(
            parse_version(AiProvider::Codex, b"codex-cli 1.2.3\n").unwrap(),
            "1.2.3"
        );
    }

    #[test]
    fn malformed_multiline_control_and_unqualified_version_styles_are_refused() {
        for bytes in [
            b"codex-cli 1.2.3\nextra".as_slice(),
            b"codex-cli 01.2.3",
            b"codex-cli 1.2.3-beta",
            b"codex-cli 1.2.3\r",
            b"codex-cli 1.2.3\0",
            b" codex-cli 1.2.3",
            b"codex-cli 1.2",
            b"codex-cli 1.2.4294967296",
            b"\xff",
        ] {
            assert!(
                parse_version(AiProvider::Codex, bytes).is_err(),
                "{bytes:?}"
            );
        }
        assert!(parse_version(AiProvider::Claude, b"codex-cli 1.2.3").is_err());
        assert!(parse_version(AiProvider::None, b"1.2.3").is_err());
    }

    #[test]
    fn production_has_no_approved_artifacts() {
        for provider in [AiProvider::None, AiProvider::Claude, AiProvider::Codex] {
            assert!(!ToolPolicy::production().has_provider(provider));
            assert!(
                ToolPolicy::production()
                    .record(provider, &fingerprint())
                    .is_err()
            );
        }
    }

    #[test]
    fn policy_accepts_only_exact_artifact_provider_and_parameters() {
        let policy = policy();
        assert_eq!(
            policy
                .record(AiProvider::Codex, &fingerprint())
                .unwrap()
                .version,
            "1.2.3"
        );
        assert!(policy.record(AiProvider::Claude, &fingerprint()).is_err());
        let mut changed = fingerprint();
        changed.digest[0] ^= 1;
        assert!(
            policy.record(AiProvider::Codex, &changed).is_err(),
            "same version cannot accept other bytes"
        );
        let mut changed = fingerprint();
        changed.algorithm = 2;
        assert!(policy.record(AiProvider::Codex, &changed).is_err());
        let mut changed = fingerprint();
        changed.block_bytes = 1024;
        assert!(policy.record(AiProvider::Codex, &changed).is_err());
        let mut changed = fingerprint();
        changed.size += 1;
        assert!(policy.record(AiProvider::Codex, &changed).is_err());
    }

    #[test]
    fn incomplete_origin_runtime_or_argument_profile_is_not_qualified() {
        for field in 0..4 {
            let mut policy = policy();
            match field {
                0 => policy.records[0].origin = "",
                1 => policy.records[0].runtime_profile = "",
                2 => policy.records[0].argument_profile = "",
                _ => policy.records[0].evidence = "",
            }
            assert!(policy.record(AiProvider::Codex, &fingerprint()).is_err());
        }
    }
}

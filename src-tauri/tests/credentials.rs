#![cfg(target_os = "linux")]

use arp_poc::security::redaction::redact_text;
use arp_poc::services::credentials;

const FAKE_SECRET: &str = "ARP-TEST-ONLY-fake-secret-7c39b1";

#[derive(Debug, PartialEq, Eq)]
enum ProbeError {
    Unavailable,
    CleanupFailed,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
enum ProbeStatus {
    Available,
}

trait TestVault {
    fn store(&mut self, secret: &str) -> Result<String, ProbeError>;
    fn retrieve(&self, reference: &str) -> Result<String, ProbeError>;
    fn remove(&mut self, reference: &str) -> Result<(), ProbeError>;
}

fn exercise_probe(vault: &mut impl TestVault) -> Result<ProbeStatus, ProbeError> {
    let reference = vault.store(FAKE_SECRET)?;
    let retrieved = vault.retrieve(&reference)?;
    assert_eq!(
        retrieved, FAKE_SECRET,
        "the Rust-side probe verifies its fake value"
    );
    vault.remove(&reference)?;
    Ok(ProbeStatus::Available)
}

#[derive(Default)]
struct AvailableVault {
    item: Option<String>,
    fail_remove: bool,
}

impl TestVault for AvailableVault {
    fn store(&mut self, secret: &str) -> Result<String, ProbeError> {
        self.item = Some(secret.to_owned());
        Ok("opaque-test-reference".to_owned())
    }

    fn retrieve(&self, _reference: &str) -> Result<String, ProbeError> {
        self.item.clone().ok_or(ProbeError::Unavailable)
    }

    fn remove(&mut self, _reference: &str) -> Result<(), ProbeError> {
        if self.fail_remove {
            return Err(ProbeError::CleanupFailed);
        }
        self.item = None;
        Ok(())
    }
}

struct UnavailableVault;

impl TestVault for UnavailableVault {
    fn store(&mut self, _secret: &str) -> Result<String, ProbeError> {
        Err(ProbeError::Unavailable)
    }

    fn retrieve(&self, _reference: &str) -> Result<String, ProbeError> {
        Err(ProbeError::Unavailable)
    }

    fn remove(&mut self, _reference: &str) -> Result<(), ProbeError> {
        Err(ProbeError::Unavailable)
    }
}

#[test]
fn available_vault_round_trip_removes_the_fake_item() {
    let mut vault = AvailableVault::default();
    assert_eq!(exercise_probe(&mut vault), Ok(ProbeStatus::Available));
    assert_eq!(vault.item, None);
}

#[test]
fn unavailable_vault_fails_without_a_plaintext_fallback() {
    let mut vault = UnavailableVault;
    assert_eq!(exercise_probe(&mut vault), Err(ProbeError::Unavailable));
    // This fixture path is deliberately absent: an unavailable vault must not create a file.
    let fallback = std::env::temp_dir().join(format!("arp-credential-{FAKE_SECRET}"));
    assert!(!fallback.exists());
}

#[test]
fn cleanup_failure_is_reported_and_does_not_claim_probe_success() {
    let mut vault = AvailableVault {
        item: None,
        fail_remove: true,
    };
    assert_eq!(exercise_probe(&mut vault), Err(ProbeError::CleanupFailed));
    assert_eq!(vault.item.as_deref(), Some(FAKE_SECRET));
}

#[test]
fn fake_secret_is_redacted_from_diagnostics_and_only_status_is_serialized() {
    let diagnostic = redact_text(&format!("token={FAKE_SECRET}"));
    assert!(!diagnostic.contains(FAKE_SECRET));

    let status = ProbeStatus::Available;
    let serialized = serde_json::to_string(&status).expect("serialize public probe status");
    assert!(!serialized.contains(FAKE_SECRET));
    assert!(!serialized.contains("opaque-test-reference"));
}

#[test]
#[ignore = "requires the user's Secret Service and creates/removes one fake test item"]
fn live_secret_service_round_trip_removes_item_and_serializes_status_only() {
    let probe = credentials::probe().expect("live Secret Service probe succeeds and cleans up");
    assert_eq!(probe.status, credentials::CredentialStatus::Available);
    assert!(!probe.reference().is_empty());
    let serialized = serde_json::to_string(&probe).expect("serialize public status");
    assert!(serialized.contains("available"));
    assert!(!serialized.contains(probe.reference()));
}

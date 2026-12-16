use std::collections::HashMap;

use secret_service::{EncryptionType, blocking::SecretService};
use serde::Serialize;
use uuid::Uuid;

const ITEM_LABEL: &str = "ArP PoC credential probe";
const ATTRIBUTE_KEY: &str = "arp-poc-credential-probe";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CredentialStatus {
    Available,
}

/// Public result exposes status only; the opaque item path stays internal to Rust.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialProbe {
    pub status: CredentialStatus,
    #[serde(skip)]
    reference: String,
}

impl CredentialProbe {
    pub fn reference(&self) -> &str {
        &self.reference
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CredentialError {
    Unavailable,
    VerificationFailed,
    CleanupFailed,
}

impl std::fmt::Display for CredentialError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Unavailable => "O cofre de credenciais do sistema está indisponível.",
            Self::VerificationFailed => "Não foi possível validar o item fictício no cofre.",
            Self::CleanupFailed => "Não foi possível remover o item fictício do cofre.",
        })
    }
}

impl std::error::Error for CredentialError {}

/// Creates, reads, verifies, and removes a unique fake item using encrypted Secret Service I/O.
/// This function performs blocking D-Bus calls and must run away from the UI thread.
pub fn probe() -> Result<CredentialProbe, CredentialError> {
    let service =
        SecretService::connect(EncryptionType::Dh).map_err(|_| CredentialError::Unavailable)?;
    let collection = service
        .get_default_collection()
        .map_err(|_| CredentialError::Unavailable)?;

    let nonce = Uuid::new_v4().to_string();
    let attribute_value = format!("probe-{nonce}");
    let fake_value = format!("arp-poc-fake-secret-{nonce}");
    let mut attributes = HashMap::new();
    attributes.insert(ATTRIBUTE_KEY, attribute_value.as_str());

    let item = collection
        .create_item(
            ITEM_LABEL,
            attributes,
            fake_value.as_bytes(),
            false,
            "text/plain",
        )
        .map_err(|_| CredentialError::Unavailable)?;
    let reference = item.item_path.to_string();

    let mut retrieved = item
        .get_secret()
        .map_err(|_| CredentialError::VerificationFailed);
    let verified = match &retrieved {
        Ok(value) => value.as_slice() == fake_value.as_bytes(),
        Err(_) => false,
    };
    if let Ok(value) = &mut retrieved {
        value.fill(0);
    }

    let cleanup = item.delete().map_err(|_| CredentialError::CleanupFailed);
    if cleanup.is_err() {
        return Err(CredentialError::CleanupFailed);
    }
    if retrieved.is_err() || !verified {
        return Err(CredentialError::VerificationFailed);
    }

    Ok(CredentialProbe {
        status: CredentialStatus::Available,
        reference,
    })
}

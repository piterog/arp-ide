use std::path::{Component, Path};

use serde::Serialize;

use crate::security::redaction::redact_text;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationStatus {
    Passed,
    Failed,
    NotRun,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationClassification {
    Required,
    Exploratory,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Measurement {
    pub name: String,
    pub value: f64,
    pub unit: String,
}

impl Measurement {
    pub fn new(name: &str, value: f64, unit: &str) -> Result<Self, EvidenceError> {
        if name.trim().is_empty()
            || !value.is_finite()
            || value < 0.0
            || unit.trim().is_empty()
            || unit.chars().any(char::is_whitespace)
        {
            return Err(EvidenceError::InvalidMeasurement);
        }
        Ok(Self {
            name: redact_text(name),
            value,
            unit: unit.to_owned(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationResult {
    pub scenario_id: String,
    pub target_id: String,
    pub status: ValidationStatus,
    pub classification: ValidationClassification,
    pub evidence: String,
    pub measurements: Option<Vec<Measurement>>,
    pub security_incident: bool,
}

impl ValidationResult {
    pub fn new(
        scenario_id: &str,
        target_id: &str,
        status: ValidationStatus,
        classification: ValidationClassification,
        evidence: &str,
        measurements: Option<Vec<Measurement>>,
        security_incident: bool,
    ) -> Result<Self, EvidenceError> {
        if scenario_id.trim().is_empty() || target_id.trim().is_empty() {
            return Err(EvidenceError::MissingIdentity);
        }
        if evidence.trim().is_empty() {
            return Err(EvidenceError::MissingEvidence);
        }
        if status != ValidationStatus::NotRun && !is_safe_relative_path(evidence) {
            return Err(EvidenceError::InvalidEvidencePath);
        }
        if status == ValidationStatus::NotRun && measurements.is_some() {
            return Err(EvidenceError::NotRunHasMeasurements);
        }
        Ok(Self {
            scenario_id: redact_text(scenario_id),
            target_id: redact_text(target_id),
            status,
            classification,
            evidence: redact_text(evidence),
            measurements,
            security_incident,
        })
    }

    /// Required failures/not-runs and any security incident block the recommendation.
    /// Exploratory failures remain visible without requiring full dynamic framework coverage.
    pub fn blocks_recommendation(&self) -> bool {
        self.security_incident
            || (self.classification == ValidationClassification::Required
                && self.status != ValidationStatus::Passed)
    }
}

fn is_safe_relative_path(value: &str) -> bool {
    let path = Path::new(value);
    !path.is_absolute()
        && !value.contains('\0')
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceError {
    MissingIdentity,
    MissingEvidence,
    InvalidEvidencePath,
    NotRunHasMeasurements,
    InvalidMeasurement,
}

#[cfg(test)]
mod tests {
    use super::{
        EvidenceError, Measurement, ValidationClassification, ValidationResult, ValidationStatus,
    };

    #[test]
    fn not_run_records_require_a_reason_and_cannot_claim_measurements() {
        assert_eq!(
            ValidationResult::new(
                "scenario",
                "php-8.2",
                ValidationStatus::NotRun,
                ValidationClassification::Required,
                "",
                None,
                false,
            ),
            Err(EvidenceError::MissingEvidence)
        );
        let measurement = Measurement::new("startup", 1.2, "s").unwrap();
        assert_eq!(
            ValidationResult::new(
                "scenario",
                "php-8.2",
                ValidationStatus::NotRun,
                ValidationClassification::Required,
                "PhpStorm indisponível",
                Some(vec![measurement]),
                false,
            ),
            Err(EvidenceError::NotRunHasMeasurements)
        );
    }

    #[test]
    fn evidence_paths_must_be_relative_and_measurements_finite() {
        assert_eq!(
            ValidationResult::new(
                "scenario",
                "php-8.2",
                ValidationStatus::Failed,
                ValidationClassification::Required,
                "../outside.json",
                None,
                false,
            ),
            Err(EvidenceError::InvalidEvidencePath)
        );
        assert_eq!(
            Measurement::new("cpu", f64::NAN, "%"),
            Err(EvidenceError::InvalidMeasurement)
        );
    }

    #[test]
    fn exploratory_failure_is_visible_but_security_incident_blocks() {
        let exploratory_failure = ValidationResult::new(
            "eloquent-dynamic",
            "laravel-10",
            ValidationStatus::Failed,
            ValidationClassification::Exploratory,
            "evidence/laravel-10.json",
            None,
            false,
        )
        .unwrap();
        assert!(!exploratory_failure.blocks_recommendation());
        assert_eq!(exploratory_failure.status, ValidationStatus::Failed);

        let incident = ValidationResult::new(
            "eloquent-path-escape",
            "laravel-10",
            ValidationStatus::Failed,
            ValidationClassification::Exploratory,
            "evidence/security.json",
            None,
            true,
        )
        .unwrap();
        assert!(incident.blocks_recommendation());
    }
}

use std::io::ErrorKind;

use serde::Serialize;

use crate::{
    core::{operation::OperationError, workspace::WorkspaceError},
    security::{paths::PathError, redaction::redact_text},
    services::filesystem::FileError,
    services::recovery::RecoveryError,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    InvalidInput,
    Unauthorized,
    Untrusted,
    NotFound,
    Conflict,
    UnsupportedEncoding,
    ToolMissing,
    ToolFailed,
    LimitExceeded,
    Cancelled,
    CredentialsUnavailable,
    CleanupFailed,
    Internal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
}

impl AppError {
    pub fn new(code: ErrorCode, message: impl AsRef<str>, retryable: bool) -> Self {
        Self {
            code,
            message: redact_text(message.as_ref()),
            retryable,
            operation_id: None,
        }
    }

    pub fn with_operation_id(mut self, operation_id: impl Into<String>) -> Self {
        self.operation_id = Some(operation_id.into());
        self
    }

    pub fn invalid_input() -> Self {
        Self::new(
            ErrorCode::InvalidInput,
            "A entrada da operação é inválida.",
            false,
        )
    }

    pub fn internal() -> Self {
        Self::new(ErrorCode::Internal, "A operação falhou.", false)
    }
}

impl From<OperationError> for AppError {
    fn from(error: OperationError) -> Self {
        let (code, retryable) = match error {
            OperationError::Unauthorized => (ErrorCode::Unauthorized, false),
            OperationError::LimitExceeded => (ErrorCode::LimitExceeded, true),
            OperationError::InvalidState => (ErrorCode::Conflict, false),
            OperationError::ProcessUnavailable => (ErrorCode::ToolFailed, true),
            OperationError::CleanupFailed => (ErrorCode::CleanupFailed, false),
            OperationError::StateUnavailable => (ErrorCode::Internal, false),
        };
        Self::new(code, error.to_string(), retryable)
    }
}

impl From<WorkspaceError> for AppError {
    fn from(error: WorkspaceError) -> Self {
        let (code, retryable) = match error {
            WorkspaceError::UnsavedBuffers => (ErrorCode::Conflict, false),
            WorkspaceError::InvalidWindow | WorkspaceError::InvalidRoot => {
                (ErrorCode::InvalidInput, false)
            }
            WorkspaceError::RootUnavailable(_) => (ErrorCode::NotFound, true),
            WorkspaceError::UnsupportedTarget => (ErrorCode::InvalidInput, false),
            WorkspaceError::AlreadyOpen => (ErrorCode::Conflict, false),
            WorkspaceError::Unauthorized => (ErrorCode::Unauthorized, false),
            WorkspaceError::StateUnavailable => (ErrorCode::Internal, false),
            WorkspaceError::Path(path_error) => return path_error.into(),
        };
        Self::new(code, error.to_string(), retryable)
    }
}

impl From<PathError> for AppError {
    fn from(error: PathError) -> Self {
        let (code, retryable) = match error {
            PathError::InvalidRoot | PathError::InvalidRelativePath | PathError::NotRegularFile => {
                (ErrorCode::InvalidInput, false)
            }
            PathError::RestrictedResolution => (ErrorCode::Unauthorized, false),
            PathError::ResolutionUnavailable => (ErrorCode::Internal, false),
            PathError::Io(std::io::ErrorKind::NotFound) => (ErrorCode::NotFound, true),
            PathError::Io(_) => (ErrorCode::ToolFailed, true),
        };
        Self::new(code, error.to_string(), retryable)
    }
}

impl From<FileError> for AppError {
    fn from(error: FileError) -> Self {
        let (code, retryable) = match error {
            FileError::Workspace(error) => return error.into(),
            FileError::InvalidInput => (ErrorCode::InvalidInput, false),
            FileError::NotFound => (ErrorCode::NotFound, true),
            FileError::Conflict => (ErrorCode::Conflict, false),
            FileError::UnsupportedEncoding => (ErrorCode::UnsupportedEncoding, false),
            FileError::ReadOnly => (ErrorCode::Unauthorized, false),
            FileError::LimitExceeded => (ErrorCode::LimitExceeded, false),
            FileError::Io(ErrorKind::NotFound) => (ErrorCode::NotFound, true),
            FileError::Io(ErrorKind::PermissionDenied) => (ErrorCode::Unauthorized, false),
            FileError::Io(_) => (ErrorCode::ToolFailed, true),
        };
        Self::new(code, error.to_string(), retryable)
    }
}

impl From<RecoveryError> for AppError {
    fn from(error: RecoveryError) -> Self {
        let (code, retryable) = match error {
            RecoveryError::File(error) => return error.into(),
            RecoveryError::InvalidInput => (ErrorCode::InvalidInput, false),
            RecoveryError::LimitExceeded => (ErrorCode::LimitExceeded, false),
            RecoveryError::Storage(ErrorKind::PermissionDenied) => (ErrorCode::Unauthorized, false),
            RecoveryError::Storage(_) => (ErrorCode::ToolFailed, true),
        };
        Self::new(code, error.to_string(), retryable)
    }
}

impl From<crate::services::terminal::TerminalError> for AppError {
    fn from(error: crate::services::terminal::TerminalError) -> Self {
        let (code, retryable) = match error {
            crate::services::terminal::TerminalError::Unauthorized => {
                (ErrorCode::Unauthorized, false)
            }
            crate::services::terminal::TerminalError::Untrusted => (ErrorCode::Untrusted, false),
            crate::services::terminal::TerminalError::InvalidInput => {
                (ErrorCode::InvalidInput, false)
            }
            crate::services::terminal::TerminalError::LimitExceeded => {
                (ErrorCode::LimitExceeded, true)
            }
            crate::services::terminal::TerminalError::ConfirmFallback => {
                (ErrorCode::ToolMissing, true)
            }
            crate::services::terminal::TerminalError::MissingShell => {
                (ErrorCode::ToolMissing, false)
            }
            crate::services::terminal::TerminalError::ProcessUnavailable => {
                (ErrorCode::ToolFailed, true)
            }
            crate::services::terminal::TerminalError::CleanupFailed => {
                (ErrorCode::CleanupFailed, false)
            }
            crate::services::terminal::TerminalError::StateUnavailable => {
                (ErrorCode::Internal, false)
            }
        };
        Self::new(code, error.to_string(), retryable)
    }
}

impl From<crate::services::credentials::CredentialError> for AppError {
    fn from(error: crate::services::credentials::CredentialError) -> Self {
        let (code, retryable) = match error {
            crate::services::credentials::CredentialError::Unavailable => {
                (ErrorCode::CredentialsUnavailable, true)
            }
            crate::services::credentials::CredentialError::VerificationFailed => {
                (ErrorCode::ToolFailed, false)
            }
            crate::services::credentials::CredentialError::CleanupFailed => {
                (ErrorCode::CleanupFailed, false)
            }
        };
        Self::new(code, error.to_string(), retryable)
    }
}

#[cfg(test)]
mod tests {
    use super::{AppError, ErrorCode};
    use crate::{
        core::{operation::OperationError, workspace::WorkspaceError},
        security::paths::PathError,
        services::credentials::CredentialError,
    };

    #[test]
    fn errors_serialize_as_structured_redacted_envelopes() {
        let error = AppError::new(
            ErrorCode::ToolFailed,
            "request failed with token=secret-value",
            true,
        )
        .with_operation_id("opaque-id");
        let serialized = serde_json::to_value(error).unwrap();
        assert_eq!(serialized["code"], "TOOL_FAILED");
        assert_eq!(serialized["retryable"], true);
        assert_eq!(serialized["operationId"], "opaque-id");
        assert!(!serialized.to_string().contains("secret-value"));
    }

    #[test]
    fn terminal_errors_map_to_structured_ipc_codes_without_shell_details() {
        let untrusted = AppError::from(crate::services::terminal::TerminalError::Untrusted);
        let cleanup = AppError::from(crate::services::terminal::TerminalError::CleanupFailed);

        assert_eq!(untrusted.code, ErrorCode::Untrusted);
        assert_eq!(cleanup.code, ErrorCode::CleanupFailed);
        assert!(!untrusted.message.contains("/bin/"));
        assert!(!cleanup.message.contains("/bin/"));
    }

    #[test]
    fn operation_workspace_and_path_failures_keep_explicit_codes() {
        assert_eq!(
            AppError::from(OperationError::LimitExceeded).code,
            ErrorCode::LimitExceeded
        );
        assert_eq!(
            AppError::from(OperationError::CleanupFailed).code,
            ErrorCode::CleanupFailed
        );
        assert_eq!(
            AppError::from(WorkspaceError::Unauthorized).code,
            ErrorCode::Unauthorized
        );
        assert_eq!(
            AppError::from(PathError::InvalidRelativePath).code,
            ErrorCode::InvalidInput
        );
    }

    #[test]
    fn credential_failures_keep_distinct_structured_codes() {
        let unavailable = AppError::from(CredentialError::Unavailable);
        assert_eq!(unavailable.code, ErrorCode::CredentialsUnavailable);
        assert!(unavailable.retryable);

        let cleanup = AppError::from(CredentialError::CleanupFailed);
        assert_eq!(cleanup.code, ErrorCode::CleanupFailed);
        assert!(!cleanup.retryable);

        let verification = AppError::from(CredentialError::VerificationFailed);
        assert_eq!(verification.code, ErrorCode::ToolFailed);
        assert!(!verification.retryable);
    }
}

pub use nomi_core::{ClassifiedError, EmailCodeError, ErrorKind};

use nomi_core::{AuthErrorKind, CoreError, EngineLifecycleState, ValidationCode};

/// Internal engine error type, mapped to [`CoreError`] before crossing the FFI boundary.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NomiError {
    #[error("invalid configuration: {reason}")]
    InvalidConfig { reason: String },
    #[error("the SDK has been shut down")]
    ShutDown,
    #[error("invalid argument: {reason}")]
    InvalidArgument { reason: String },
    #[error("the account store is closed")]
    AccountClosed,
    #[error("network error: {reason}")]
    Network { reason: String },
    #[error("the server answered {status}: {reason}")]
    Http { status: u16, reason: String },
    #[error("unexpected response: {reason}")]
    InvalidResponse { reason: String },
    #[error("unauthorized")]
    Unauthorized,
    #[error("not signed in")]
    NotSignedIn,
    #[error("email code: {error:?}")]
    EmailCode { error: EmailCodeError },
    #[error("storage error: {reason}")]
    Storage { reason: String },
    #[error("internal error: {reason}")]
    Internal { reason: String },
}

impl NomiError {
    pub fn to_core_error(&self) -> CoreError {
        match self {
            NomiError::InvalidConfig { reason } => CoreError::validation(
                Some("config"),
                ValidationCode::InvalidArgument,
                reason.clone(),
            ),
            NomiError::ShutDown => CoreError::lifecycle(EngineLifecycleState::ShutDown),
            NomiError::InvalidArgument { reason } => {
                CoreError::validation(None, ValidationCode::InvalidArgument, reason.clone())
            }
            NomiError::AccountClosed => CoreError::lifecycle(EngineLifecycleState::AccountClosed),
            NomiError::Network { reason } => CoreError::from_network(reason),
            NomiError::Http { status, reason } => CoreError::from_http(*status, reason),
            NomiError::InvalidResponse { reason } => CoreError::InternalError {
                user_message: "Received an unexpected response from Nomi. Please try again."
                    .to_owned(),
                detail: Some(reason.clone()),
            },
            NomiError::Unauthorized => CoreError::auth(
                AuthErrorKind::Expired,
                "Your session expired. Please sign in again.",
            ),
            NomiError::NotSignedIn => {
                CoreError::auth(AuthErrorKind::NotSignedIn, "Please sign in to continue.")
            }
            NomiError::EmailCode { error } => CoreError::from_email_code(error),
            NomiError::Storage { reason } => CoreError::DatabaseError {
                recoverable: false,
                user_message: "Couldn't read or save local app data.".to_owned(),
                detail: Some(reason.clone()),
            },
            NomiError::Internal { reason } => CoreError::InternalError {
                user_message: "Something went wrong. Please try again.".to_owned(),
                detail: Some(reason.clone()),
            },
        }
    }
}

impl From<NomiError> for CoreError {
    fn from(value: NomiError) -> Self {
        value.to_core_error()
    }
}

impl From<CoreError> for NomiError {
    fn from(value: CoreError) -> Self {
        match value {
            CoreError::ValidationError { user_message, .. } => NomiError::InvalidArgument {
                reason: user_message,
            },
            CoreError::AuthenticationError {
                kind: AuthErrorKind::NotSignedIn,
                ..
            } => NomiError::NotSignedIn,
            CoreError::AuthenticationError { .. } => NomiError::Unauthorized,
            CoreError::EngineLifecycleError {
                state: EngineLifecycleState::ShutDown,
                ..
            } => NomiError::ShutDown,
            CoreError::EngineLifecycleError {
                state: EngineLifecycleState::AccountClosed,
                ..
            } => NomiError::AccountClosed,
            CoreError::DatabaseError {
                detail,
                user_message,
                ..
            } => NomiError::Storage {
                reason: detail.unwrap_or(user_message),
            },
            CoreError::NetworkError {
                detail,
                user_message,
                ..
            } => NomiError::Network {
                reason: detail.unwrap_or(user_message),
            },
            other => NomiError::Internal {
                reason: other.user_message().to_owned(),
            },
        }
    }
}

impl From<rusqlite::Error> for NomiError {
    fn from(error: rusqlite::Error) -> Self {
        NomiError::Storage {
            reason: error.to_string(),
        }
    }
}

impl From<std::io::Error> for NomiError {
    fn from(error: std::io::Error) -> Self {
        NomiError::Storage {
            reason: error.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_http_errors_without_leaking_status_codes() {
        let err = NomiError::Http {
            status: 503,
            reason: "upstream failed".into(),
        }
        .to_core_error();
        assert!(!err.user_message().contains("503"));
        assert!(!err.user_message().contains("HTTP"));
    }

    #[test]
    fn maps_email_code_and_lifecycle_errors() {
        assert!(matches!(
            NomiError::ShutDown.to_core_error(),
            CoreError::EngineLifecycleError {
                state: EngineLifecycleState::ShutDown,
                ..
            }
        ));
        assert!(matches!(
            NomiError::EmailCode {
                error: EmailCodeError::Expired
            }
            .to_core_error(),
            CoreError::AuthenticationError {
                kind: AuthErrorKind::CodeExpired,
                ..
            }
        ));
    }
}

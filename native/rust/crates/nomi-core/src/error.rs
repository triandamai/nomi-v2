use serde::{Deserialize, Serialize};

const MAX_CLEAN_MESSAGE_LEN: usize = 180;

/// Why an emailed sign-in code was not accepted or resent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EmailCodeError {
    WrongCode { attempts_left: u32 },
    Expired,
    TooManyAttempts,
    Wait { seconds: u32 },
    TooManyCodes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthErrorKind {
    InvalidCredentials,
    NotSignedIn,
    Expired,
    Revoked,
    VerificationRequired,
    WrongCode,
    CodeExpired,
    TooManyAttempts,
    RateLimited,
    SignedOutElsewhere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkErrorKind {
    Offline,
    Timeout,
    ConnectionFailed,
    Tls,
    ClockSkew,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationCode {
    Required,
    InvalidFormat,
    InvalidEmail,
    InvalidCode,
    InvalidUsername,
    InvalidAmount,
    InvalidMonth,
    InvalidAccountId,
    InvalidTopic,
    InvalidUrl,
    TooLong,
    EmptyMessage,
    AttachmentTooLarge,
    UnsupportedAttachment,
    ConfirmationMismatch,
    InvalidArgument,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictCode {
    ApprovalExpired,
    UsernameTaken,
    DomainTaken,
    CannotEditOlderTurn,
    ChatBusy,
    AlreadyExists,
    Generic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineLifecycleState {
    NotStarted,
    ShutDown,
    AccountClosed,
}

/// Structured, UI-safe error model owned by Rust.
///
/// User-facing strings from [`CoreError::user_message`] never expose raw HTTP status numbers or
/// internal stack/SQL strings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CoreError {
    #[error("{user_message}")]
    AuthenticationError {
        kind: AuthErrorKind,
        user_message: String,
        attempts_left: Option<u32>,
        retry_after_secs: Option<u32>,
    },
    #[error("{user_message}")]
    NetworkError {
        kind: NetworkErrorKind,
        retryable: bool,
        user_message: String,
        detail: Option<String>,
    },
    #[error("{user_message}")]
    ValidationError {
        field: Option<String>,
        code: ValidationCode,
        user_message: String,
    },
    #[error("{user_message}")]
    DatabaseError {
        recoverable: bool,
        user_message: String,
        detail: Option<String>,
    },
    #[error("{user_message}")]
    SynchronizationError {
        scope: String,
        retryable: bool,
        user_message: String,
        detail: Option<String>,
    },
    #[error("{user_message}")]
    NotFoundError {
        resource: String,
        id: Option<String>,
        user_message: String,
    },
    #[error("{user_message}")]
    ConflictError {
        code: ConflictCode,
        user_message: String,
    },
    #[error("{user_message}")]
    StorageLimitError {
        max_bytes: Option<u64>,
        quota_exceeded: bool,
        user_message: String,
    },
    #[error("{user_message}")]
    PermissionError { user_message: String },
    #[error("{user_message}")]
    RateLimitError {
        retry_after_secs: Option<u32>,
        user_message: String,
    },
    #[error("{user_message}")]
    EngineLifecycleError {
        state: EngineLifecycleState,
        user_message: String,
    },
    #[error("{user_message}")]
    InternalError {
        user_message: String,
        detail: Option<String>,
    },
}

impl CoreError {
    pub fn user_message(&self) -> &str {
        match self {
            CoreError::AuthenticationError { user_message, .. }
            | CoreError::NetworkError { user_message, .. }
            | CoreError::ValidationError { user_message, .. }
            | CoreError::DatabaseError { user_message, .. }
            | CoreError::SynchronizationError { user_message, .. }
            | CoreError::NotFoundError { user_message, .. }
            | CoreError::ConflictError { user_message, .. }
            | CoreError::StorageLimitError { user_message, .. }
            | CoreError::PermissionError { user_message }
            | CoreError::RateLimitError { user_message, .. }
            | CoreError::EngineLifecycleError { user_message, .. }
            | CoreError::InternalError { user_message, .. } => user_message,
        }
    }

    pub fn is_retryable(&self) -> bool {
        match self {
            CoreError::NetworkError { retryable, .. } => *retryable,
            CoreError::SynchronizationError { retryable, .. } => *retryable,
            CoreError::RateLimitError { .. } => true,
            CoreError::DatabaseError { recoverable, .. } => *recoverable,
            _ => false,
        }
    }

    pub fn validation(field: Option<&str>, code: ValidationCode, msg: impl Into<String>) -> Self {
        Self::ValidationError {
            field: field.map(str::to_owned),
            code,
            user_message: msg.into(),
        }
    }

    pub fn auth(kind: AuthErrorKind, msg: impl Into<String>) -> Self {
        Self::AuthenticationError {
            kind,
            user_message: msg.into(),
            attempts_left: None,
            retry_after_secs: None,
        }
    }

    pub fn from_email_code(error: &EmailCodeError) -> Self {
        match error {
            EmailCodeError::WrongCode { attempts_left } => Self::AuthenticationError {
                kind: AuthErrorKind::WrongCode,
                user_message: if *attempts_left == 1 {
                    "That code is wrong. 1 attempt left.".to_owned()
                } else {
                    format!("That code is wrong. {attempts_left} attempts left.")
                },
                attempts_left: Some(*attempts_left),
                retry_after_secs: None,
            },
            EmailCodeError::Expired => Self::auth(
                AuthErrorKind::CodeExpired,
                "That sign-in code expired. Please sign in again.",
            ),
            EmailCodeError::TooManyAttempts => Self::auth(
                AuthErrorKind::TooManyAttempts,
                "Too many wrong codes. Please sign in again.",
            ),
            EmailCodeError::Wait { seconds } => Self::AuthenticationError {
                kind: AuthErrorKind::RateLimited,
                user_message: format!(
                    "Please wait {seconds} seconds before asking for another code."
                ),
                attempts_left: None,
                retry_after_secs: Some(*seconds),
            },
            EmailCodeError::TooManyCodes => Self::auth(
                AuthErrorKind::RateLimited,
                "Too many codes were sent for this sign-in. Please start over.",
            ),
        }
    }

    pub fn from_http(status: u16, body: &str) -> Self {
        let cleaned = clean_server_message(body);
        match status {
            401 => Self::auth(
                AuthErrorKind::Expired,
                "Your session expired. Please sign in again.",
            ),
            403 => Self::PermissionError {
                user_message: cleaned
                    .unwrap_or_else(|| "You don't have permission to do that.".to_owned()),
            },
            404 => Self::NotFoundError {
                resource: "resource".to_owned(),
                id: None,
                user_message: cleaned.unwrap_or_else(|| "That item could not be found.".to_owned()),
            },
            409 => Self::ConflictError {
                code: ConflictCode::Generic,
                user_message: cleaned.unwrap_or_else(|| {
                    "That action conflicts with the latest state. Refresh and try again.".to_owned()
                }),
            },
            413 => Self::StorageLimitError {
                max_bytes: None,
                quota_exceeded: false,
                user_message: cleaned
                    .unwrap_or_else(|| "That file is too large to upload.".to_owned()),
            },
            415 => Self::validation(
                Some("file"),
                ValidationCode::UnsupportedAttachment,
                cleaned.unwrap_or_else(|| "That file type isn't supported.".to_owned()),
            ),
            429 => Self::RateLimitError {
                retry_after_secs: None,
                user_message: "Too many requests right now. Please try again shortly.".to_owned(),
            },
            507 => Self::StorageLimitError {
                max_bytes: None,
                quota_exceeded: true,
                user_message:
                    "Your storage is full. Remove old files or upgrade your plan to upload more."
                        .to_owned(),
            },
            400..=499 => Self::validation(
                None,
                ValidationCode::InvalidArgument,
                cleaned.unwrap_or_else(|| {
                    "We couldn't accept that request. Please check your input and try again."
                        .to_owned()
                }),
            ),
            500..=599 => Self::NetworkError {
                kind: NetworkErrorKind::ConnectionFailed,
                retryable: true,
                user_message: "Something went wrong on our side. Please try again in a moment."
                    .to_owned(),
                detail: cleaned,
            },
            _ => Self::InternalError {
                user_message: "Something unexpected happened. Please try again.".to_owned(),
                detail: cleaned,
            },
        }
    }

    pub fn from_network(reason: &str) -> Self {
        let kind = classify_network_error(reason.to_owned());
        let (net_kind, user_message, retryable) = match kind {
            ErrorKind::DeviceClockSkew => (
                NetworkErrorKind::ClockSkew,
                "Your device clock appears out of sync. Turn on automatic date and time, then try again.",
                false,
            ),
            ErrorKind::TlsError => (
                NetworkErrorKind::Tls,
                "Couldn't establish a secure connection to Nomi.",
                false,
            ),
            ErrorKind::Timeout => (
                NetworkErrorKind::Timeout,
                "The request took too long. Check your connection and try again.",
                true,
            ),
            ErrorKind::NoInternet => (
                NetworkErrorKind::Offline,
                "You appear to be offline. Reconnect to the internet and try again.",
                true,
            ),
            _ => (
                NetworkErrorKind::ConnectionFailed,
                "Couldn't reach Nomi right now. Please try again.",
                true,
            ),
        };
        Self::NetworkError {
            kind: net_kind,
            retryable,
            user_message: user_message.to_owned(),
            detail: Some(reason.to_owned()),
        }
    }

    pub fn lifecycle(state: EngineLifecycleState) -> Self {
        let user_message = match state {
            EngineLifecycleState::NotStarted => "The app engine hasn't finished starting yet.",
            EngineLifecycleState::ShutDown => "The app engine has already stopped.",
            EngineLifecycleState::AccountClosed => "Your session closed. Please sign in again.",
        };
        Self::EngineLifecycleError {
            state,
            user_message: user_message.to_owned(),
        }
    }
}

/// High-level error classification for diagnostics and compatibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    DeviceClockSkew,
    TlsError,
    NoInternet,
    ConnectionFailed,
    Timeout,
    Unauthorized,
    Forbidden,
    RateLimited,
    ServerError,
    ClientError,
    SessionEnded,
    InvalidResponse,
    Storage,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassifiedError {
    pub kind: ErrorKind,
    pub status: Option<u16>,
    pub server_message: Option<String>,
}

/// Strips JSON/HTML error payloads and trims plain-text backend messages for display.
pub fn clean_server_message(body: &str) -> Option<String> {
    let trimmed = body.trim();
    if trimmed.is_empty() || trimmed.starts_with('{') || trimmed.starts_with('<') {
        return None;
    }
    if trimmed.len() <= MAX_CLEAN_MESSAGE_LEN {
        return Some(trimmed.to_owned());
    }
    let cut = (0..=MAX_CLEAN_MESSAGE_LEN)
        .rev()
        .find(|&idx| trimmed.is_char_boundary(idx))
        .unwrap_or(0);
    Some(trimmed[..cut].to_owned())
}

pub fn classify_http_error(status: u16, reason: String) -> ClassifiedError {
    match status {
        401 => ClassifiedError {
            kind: ErrorKind::Unauthorized,
            status: Some(status),
            server_message: None,
        },
        403 => ClassifiedError {
            kind: ErrorKind::Forbidden,
            status: Some(status),
            server_message: None,
        },
        429 => ClassifiedError {
            kind: ErrorKind::RateLimited,
            status: Some(status),
            server_message: None,
        },
        500..=599 => ClassifiedError {
            kind: ErrorKind::ServerError,
            status: Some(status),
            server_message: None,
        },
        400..=499 => ClassifiedError {
            kind: ErrorKind::ClientError,
            status: Some(status),
            server_message: clean_server_message(&reason),
        },
        _ => ClassifiedError {
            kind: ErrorKind::Unknown,
            status: Some(status),
            server_message: None,
        },
    }
}

pub fn classify_network_error(reason: String) -> ErrorKind {
    let lower = reason.to_ascii_lowercase();
    if lower.contains("not valid yet")
        || lower.contains("notvalidyet")
        || lower.contains("not valid before")
        || lower.contains("notvalidbefore")
        || lower.contains("not valid after")
        || lower.contains("notvalidafter")
        || lower.contains("certificate expired")
        || lower.contains("expired certificate")
        || lower.contains("verification time")
    {
        ErrorKind::DeviceClockSkew
    } else if lower.contains("invalid peer certificate")
        || lower.contains("certificate")
        || lower.contains("tls")
        || lower.contains("ssl")
        || lower.contains("handshake")
    {
        ErrorKind::TlsError
    } else if lower.contains("timed out") || lower.contains("timeout") {
        ErrorKind::Timeout
    } else if lower.contains("dns")
        || lower.contains("failed to lookup")
        || lower.contains("no address associated")
        || lower.contains("name or service not known")
        || lower.contains("nodename nor servname")
        || lower.contains("network is unreachable")
        || lower.contains("no route to host")
        || lower.contains("temporary failure in name resolution")
    {
        ErrorKind::NoInternet
    } else {
        ErrorKind::ConnectionFailed
    }
}

pub fn classify_message_error(message: String) -> ErrorKind {
    let lower = message.to_ascii_lowercase();
    if lower.contains("not valid yet")
        || lower.contains("certificate expired")
        || lower.contains("invalid peer certificate")
        || lower.contains("dns")
        || lower.contains("timed out")
        || lower.contains("connection refused")
        || lower.contains("network is unreachable")
    {
        classify_network_error(message)
    } else if lower.contains("sqlite")
        || lower.contains("disk full")
        || lower.contains("no space left")
    {
        ErrorKind::Storage
    } else {
        ErrorKind::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_messages_never_expose_raw_http_codes() {
        for status in [400, 401, 403, 404, 409, 413, 415, 429, 500, 502, 503, 507] {
            let err = CoreError::from_http(status, "");
            assert!(
                !err.user_message().contains(&status.to_string()),
                "status {status} leaked into {}",
                err.user_message()
            );
            assert!(
                !err.user_message().contains("HTTP"),
                "HTTP leaked into {}",
                err.user_message()
            );
        }
    }

    #[test]
    fn classifies_network_and_storage_errors() {
        assert_eq!(
            classify_network_error("invalid peer certificate: NotValidYet".into()),
            ErrorKind::DeviceClockSkew
        );
        assert_eq!(
            classify_network_error("dns error: failed to lookup address".into()),
            ErrorKind::NoInternet
        );
        assert_eq!(
            classify_message_error("disk full".into()),
            ErrorKind::Storage
        );
        assert!(matches!(
            CoreError::from_http(507, ""),
            CoreError::StorageLimitError {
                quota_exceeded: true,
                ..
            }
        ));
    }

    #[test]
    fn maps_email_code_errors_cleanly() {
        let wrong = CoreError::from_email_code(&EmailCodeError::WrongCode { attempts_left: 1 });
        assert!(matches!(
            wrong,
            CoreError::AuthenticationError {
                kind: AuthErrorKind::WrongCode,
                attempts_left: Some(1),
                ..
            }
        ));
    }
}

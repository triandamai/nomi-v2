/// Every failure the SDK reports across the FFI boundary.
///
/// Fields are named `reason`, never `message`: Kotlin maps this to an exception, where `message`
/// is already taken by `Throwable`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum NomiError {
    /// The configuration handed to [`crate::NomiSdk::new`] can't be used.
    #[error("invalid configuration: {reason}")]
    InvalidConfig { reason: String },
    /// The SDK was shut down; a new instance is needed.
    #[error("the SDK has been shut down")]
    ShutDown,
    /// An argument the caller passed can't be used, e.g. an account id with path characters.
    #[error("invalid argument: {reason}")]
    InvalidArgument { reason: String },
    /// The account store was closed (sign-out, account switch, shutdown); open the account again.
    #[error("the account store is closed")]
    AccountClosed,
    /// The backend couldn't be reached, or didn't answer in time. Worth retrying.
    #[error("network error: {reason}")]
    Network { reason: String },
    /// The backend answered with a status the SDK doesn't expect for this call.
    #[error("the server answered {status}: {reason}")]
    Http { status: u16, reason: String },
    /// The backend's answer couldn't be read.
    #[error("unexpected response: {reason}")]
    InvalidResponse { reason: String },
    /// The credentials were rejected, or the session ended (its refresh token was refused).
    #[error("unauthorized")]
    Unauthorized,
    /// The call needs a signed-in session and there is none.
    #[error("not signed in")]
    NotSignedIn,
    /// An emailed sign-in code was not accepted or resent.
    #[error("email code: {error:?}")]
    EmailCode { error: EmailCodeError },
    /// The local filesystem or database refused an operation.
    #[error("storage error: {reason}")]
    Storage { reason: String },
    /// A failure inside the SDK that the caller can't act on.
    #[error("internal error: {reason}")]
    Internal { reason: String },
}

/// Why an emailed sign-in code was not accepted or resent (`code_error` in the backend's
/// `routes/auth.rs`).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum EmailCodeError {
    /// The code is wrong; `attempts_left` more tries before the sign-in locks.
    WrongCode { attempts_left: u32 },
    /// The sign-in expired: start over.
    Expired,
    /// Too many wrong codes: start over.
    TooManyAttempts,
    /// A new code can be sent in `seconds`.
    Wait { seconds: u32 },
    /// No more codes for this sign-in.
    TooManyCodes,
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

const MAX_CLEAN_MESSAGE_LEN: usize = 180;

/// High-level error classification for UI presentation, computed in Rust so Kotlin never
/// substring-matches transport or HTTP error strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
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

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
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
        return Some(trimmed.to_string());
    }
    let cut = (0..=MAX_CLEAN_MESSAGE_LEN)
        .rev()
        .find(|&idx| trimmed.is_char_boundary(idx))
        .unwrap_or(0);
    Some(trimmed[..cut].to_string())
}

#[uniffi::export]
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

#[uniffi::export]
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

#[uniffi::export]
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
    fn classifies_network_errors() {
        assert_eq!(
            classify_network_error("invalid peer certificate: NotValidYet".into()),
            ErrorKind::DeviceClockSkew
        );
        assert_eq!(
            classify_network_error("certificate expired".into()),
            ErrorKind::DeviceClockSkew
        );
        assert_eq!(
            classify_network_error("invalid peer certificate: UnknownIssuer".into()),
            ErrorKind::TlsError
        );
        assert_eq!(
            classify_network_error("the request timed out".into()),
            ErrorKind::Timeout
        );
        assert_eq!(
            classify_network_error("dns error: failed to lookup address".into()),
            ErrorKind::NoInternet
        );
        assert_eq!(
            classify_network_error("connection refused".into()),
            ErrorKind::ConnectionFailed
        );
    }

    #[test]
    fn classifies_http_errors_and_cleans_body() {
        assert_eq!(
            classify_http_error(401, "".into()).kind,
            ErrorKind::Unauthorized
        );
        assert_eq!(
            classify_http_error(403, "".into()).kind,
            ErrorKind::Forbidden
        );
        assert_eq!(
            classify_http_error(429, "".into()).kind,
            ErrorKind::RateLimited
        );
        assert_eq!(
            classify_http_error(503, "down".into()).kind,
            ErrorKind::ServerError
        );
        let client = classify_http_error(400, "Username already taken".into());
        assert_eq!(client.kind, ErrorKind::ClientError);
        assert_eq!(
            client.server_message.as_deref(),
            Some("Username already taken")
        );
        let json_body = classify_http_error(400, "{\"error\":\"raw\"}".into());
        assert_eq!(json_body.server_message, None);
    }
}

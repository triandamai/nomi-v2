//! Nomi's legal documents and what each person accepted of them (UU PDP consent evidence). The
//! documents are edited in Admin › Legal (`documents`); a person whose last acceptance of a
//! document is older than its current version (or who never accepted it) is outdated, and the app
//! asks again.

pub mod documents;

use chrono::{DateTime, Utc};
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

/// A document people accept (its consent key: terms, privacy) at the version they're asked to
/// accept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Document {
    pub document: String,
    pub version: String,
}

/// Where the acceptance was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Web,
    Phone,
}

impl Channel {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "web" => Some(Self::Web),
            "phone" => Some(Self::Phone),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Phone => "phone",
        }
    }
}

/// An address as it's kept: a SHA-256 of a server-side salt and the address, never the address.
pub fn ip_hash(salt: &str, ip: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(b"|");
    hasher.update(ip.as_bytes());
    hex::encode(hasher.finalize())
}

/// One document as one person stands with it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DocumentStatus {
    pub document: String,
    pub current_version: String,
    /// The version they last accepted, if any.
    pub accepted_version: Option<String>,
    pub accepted_at: Option<DateTime<Utc>>,
}

/// Where a person stands with `documents`; `outdated` when any is unaccepted or accepted at an
/// older version.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Status {
    pub outdated: bool,
    pub documents: Vec<DocumentStatus>,
}

#[derive(Debug)]
pub enum AcceptError {
    UnknownDocument(String),
    Db(sqlx::Error),
}

impl std::fmt::Display for AcceptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownDocument(name) => write!(f, "there is no legal document \"{name}\""),
            Self::Db(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for AcceptError {}

/// Records that `user_id` accepted `names` at their versions in `documents`. All or nothing: an
/// unknown name records none.
pub async fn accept(
    conn: &mut PgConnection,
    user_id: Uuid,
    names: &[&str],
    documents: &[Document],
    channel: Channel,
    ip_hash: Option<&str>,
) -> Result<(), AcceptError> {
    let chosen: Vec<&Document> = names
        .iter()
        .map(|name| documents.iter().find(|d| d.document == *name).ok_or_else(|| AcceptError::UnknownDocument(name.to_string())))
        .collect::<Result<_, _>>()?;
    for doc in chosen {
        sqlx::query("INSERT INTO legal_acceptances (user_id, document, version, channel, ip_hash) VALUES ($1, $2, $3, $4, $5)")
            .bind(user_id)
            .bind(&doc.document)
            .bind(&doc.version)
            .bind(channel.as_str())
            .bind(ip_hash)
            .execute(&mut *conn)
            .await
            .map_err(AcceptError::Db)?;
    }
    Ok(())
}

/// Where `user_id` stands with `documents`.
pub async fn status(conn: &mut PgConnection, user_id: Uuid, documents: &[Document]) -> Result<Status, sqlx::Error> {
    let latest: Vec<(String, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT DISTINCT ON (document) document, version, accepted_at FROM legal_acceptances \
         WHERE user_id = $1 ORDER BY document, accepted_at DESC, id DESC",
    )
    .bind(user_id)
    .fetch_all(conn)
    .await?;
    let documents: Vec<DocumentStatus> = documents
        .iter()
        .map(|doc| {
            let last = latest.iter().find(|(name, _, _)| *name == doc.document);
            DocumentStatus {
                document: doc.document.clone(),
                current_version: doc.version.clone(),
                accepted_version: last.map(|(_, version, _)| version.clone()),
                accepted_at: last.map(|(_, _, at)| *at),
            }
        })
        .collect();
    let outdated = documents.iter().any(|d| d.accepted_version.as_deref() != Some(d.current_version.as_str()));
    Ok(Status { outdated, documents })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_kept_only_as_a_salted_hash() {
        let hash = ip_hash("server-salt", "203.0.113.7");
        assert_eq!(hash.len(), 64);
        assert!(!hash.contains("203.0.113.7"));
        assert_eq!(hash, ip_hash("server-salt", "203.0.113.7"), "the same address hashes the same way");
        assert_ne!(hash, ip_hash("other-salt", "203.0.113.7"), "the salt is part of it");
    }

    #[test]
    fn only_known_channels_are_taken() {
        assert_eq!(Channel::parse("web"), Some(Channel::Web));
        assert_eq!(Channel::parse("phone"), Some(Channel::Phone));
        assert_eq!(Channel::parse("fax"), None);
    }
}

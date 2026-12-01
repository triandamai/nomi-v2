//! Nomi's legal documents (`nomi_legal`): which versions are current, where a person stands with
//! them, and recording that they accepted. The app asks again whenever a document's version moves.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};

use nomi_auth::extractor::AuthClaims;
use nomi_legal::{Channel, Document, Status};

use crate::app::AppState;

type ApiError = (StatusCode, String);

fn unavailable(e: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %e, "legal: database error");
    (StatusCode::INTERNAL_SERVER_ERROR, "couldn't reach the legal records right now".to_string())
}

#[derive(Serialize)]
pub struct Versions {
    pub documents: &'static [Document],
}

/// `GET /api/legal/versions`: the current version of each document. Public.
pub async fn versions() -> Json<Versions> {
    Json(Versions { documents: nomi_legal::CURRENT })
}

/// `GET /api/legal/status`: where the signed-in person stands with each document.
pub async fn status(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Status>, ApiError> {
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    nomi_legal::status(&mut conn, claims.sub, nomi_legal::CURRENT).await.map(Json).map_err(unavailable)
}

#[derive(Deserialize)]
pub struct AcceptRequest {
    pub documents: Vec<String>,
    /// `web` (the default) or `phone`.
    #[serde(default)]
    pub channel: Option<String>,
}

/// The address the request came from (the first hop the proxy saw), when there is one.
fn address(headers: &HeaderMap) -> Option<String> {
    ["x-forwarded-for", "x-real-ip"]
        .iter()
        .find_map(|name| headers.get(*name).and_then(|value| value.to_str().ok()))
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .map(str::to_string)
}

/// `POST /api/legal/accept` `{documents, channel?}`: records that the signed-in person accepted
/// those documents at their current versions; the address is kept only as a salted hash.
pub async fn accept(State(state): State<AppState>, AuthClaims(claims): AuthClaims, headers: HeaderMap, Json(req): Json<AcceptRequest>) -> Result<StatusCode, ApiError> {
    if req.documents.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "name the documents being accepted".to_string()));
    }
    let channel = match req.channel.as_deref() {
        None => Channel::Web,
        Some(name) => Channel::parse(name).ok_or((StatusCode::BAD_REQUEST, "channel is web or phone".to_string()))?,
    };
    let hash = address(&headers).map(|ip| nomi_legal::ip_hash(&state.jwt_secret, &ip));
    let names: Vec<&str> = req.documents.iter().map(String::as_str).collect();
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    match nomi_legal::accept(&mut conn, claims.sub, &names, nomi_legal::CURRENT, channel, hash.as_deref()).await {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(nomi_legal::AcceptError::UnknownDocument(name)) => Err((StatusCode::BAD_REQUEST, format!("there is no legal document \"{name}\""))),
        Err(nomi_legal::AcceptError::Db(e)) => Err(unavailable(e)),
    }
}

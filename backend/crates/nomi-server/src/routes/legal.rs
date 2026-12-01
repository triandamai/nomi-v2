//! Nomi's legal documents (`nomi_legal`): the published documents anyone can read, which versions
//! people accept, where a person stands with them, and recording that they accepted. The app asks
//! again whenever a document is published with a material change (Admin › Legal).

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};

use nomi_auth::extractor::AuthClaims;
use nomi_legal::documents::{self, EditError, Lang, PublicDocument, PublicListItem};
use nomi_legal::{Channel, Document, Status};

use crate::app::AppState;

type ApiError = (StatusCode, String);

fn unavailable(e: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %e, "legal: database error");
    (StatusCode::INTERNAL_SERVER_ERROR, "couldn't reach the legal records right now".to_string())
}

#[derive(Serialize)]
pub struct Versions {
    pub documents: Vec<Document>,
}

/// `GET /api/legal/versions`: the version of each document people accept. Public.
pub async fn versions(State(state): State<AppState>) -> Result<Json<Versions>, ApiError> {
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let documents = documents::consent_documents(&mut conn).await.map_err(unavailable)?;
    Ok(Json(Versions { documents }))
}

/// `GET /api/legal/status`: where the signed-in person stands with each document.
pub async fn status(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Status>, ApiError> {
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let current = documents::consent_documents(&mut conn).await.map_err(unavailable)?;
    nomi_legal::status(&mut conn, claims.sub, &current).await.map(Json).map_err(unavailable)
}

/// What a document store error says to the caller.
pub(crate) fn edit_error(e: EditError) -> ApiError {
    match e {
        EditError::NotFound => (StatusCode::NOT_FOUND, "not found".to_string()),
        EditError::Conflict(why) => (StatusCode::CONFLICT, why.to_string()),
        EditError::Invalid(why) => (StatusCode::BAD_REQUEST, why.to_string()),
        EditError::Db(e) => unavailable(e),
    }
}

#[derive(Deserialize)]
pub struct LangQuery {
    #[serde(default)]
    pub lang: Option<String>,
}

fn lang_of(query: &LangQuery) -> Result<Lang, ApiError> {
    match query.lang.as_deref() {
        None => Ok(Lang::Id),
        Some(code) => Lang::parse(code).ok_or((StatusCode::BAD_REQUEST, "lang is id or en".to_string())),
    }
}

/// `GET /api/legal/documents`: every published document at its newest version. Public.
pub async fn list_documents(State(state): State<AppState>) -> Result<Json<Vec<PublicListItem>>, ApiError> {
    documents::list_public(&state.pool).await.map(Json).map_err(edit_error)
}

/// `GET /api/legal/documents/:slug?lang=id|en`: a document's newest published version. Public.
pub async fn get_document(State(state): State<AppState>, Path(slug): Path<String>, Query(query): Query<LangQuery>) -> Result<Json<PublicDocument>, ApiError> {
    let lang = lang_of(&query)?;
    documents::get_public(&state.pool, &slug, lang, None).await.map(Json).map_err(edit_error)
}

/// `GET /api/legal/documents/:slug/versions/:version?lang=id|en`: an earlier published version.
pub async fn get_document_version(State(state): State<AppState>, Path((slug, version)): Path<(String, String)>, Query(query): Query<LangQuery>) -> Result<Json<PublicDocument>, ApiError> {
    let lang = lang_of(&query)?;
    documents::get_public(&state.pool, &slug, lang, Some(&version)).await.map(Json).map_err(edit_error)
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
    let current = documents::consent_documents(&mut conn).await.map_err(unavailable)?;
    match nomi_legal::accept(&mut conn, claims.sub, &names, &current, channel, hash.as_deref()).await {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(nomi_legal::AcceptError::UnknownDocument(name)) => Err((StatusCode::BAD_REQUEST, format!("there is no legal document \"{name}\""))),
        Err(nomi_legal::AcceptError::Db(e)) => Err(unavailable(e)),
    }
}

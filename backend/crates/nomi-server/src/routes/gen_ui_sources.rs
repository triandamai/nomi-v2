//! User-configured Generative UI sources (Settings › Gen UI source): paste a markdown component
//! catalog, or provide a documentation URL or `llms.txt` URL (fetched and cached on save, with a
//! manual refresh endpoint). Selecting one makes it available to every agent in a turn.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use nomi_agent_core::gen_ui_sources::{
    self, FetchError, GenUiSource, GenUiSourceKind, StoreError, MAX_CONTENT_BYTES, MAX_NAME_LEN,
    MAX_SOURCES_PER_USER,
};
use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;

const PREVIEW_CHARS: usize = 320;

#[derive(Debug, PartialEq, Eq)]
pub enum ApiError {
    Bad(&'static str, String),
    NotFound(&'static str),
    Internal(&'static str),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            Self::Bad(code, detail) => {
                (StatusCode::BAD_REQUEST, Json(json!({ "error": code, "detail": detail }))).into_response()
            }
            Self::NotFound(what) => {
                (StatusCode::NOT_FOUND, Json(json!({ "error": "not_found", "detail": what }))).into_response()
            }
            Self::Internal(what) => {
                (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "server_error", "detail": what }))).into_response()
            }
        }
    }
}

fn internal<E: std::fmt::Display>(what: &'static str) -> impl FnOnce(E) -> ApiError {
    move |e| {
        tracing::error!(error = %e, "{what}");
        ApiError::Internal(what)
    }
}

fn map_fetch_error(err: FetchError) -> ApiError {
    match err {
        FetchError::InvalidUrl(detail) => ApiError::Bad("invalid_url", detail),
        FetchError::PrivateAddress => {
            ApiError::Bad("private_address", "links to private or local addresses can't be fetched".to_string())
        }
        FetchError::FetchFailed(detail) => ApiError::Bad("fetch_failed", detail),
        FetchError::EmptyContent => {
            ApiError::Bad("empty_content", "the URL returned no readable text".to_string())
        }
        FetchError::UnsupportedContent(ct) => {
            ApiError::Bad("unsupported_content", format!("unsupported content type: {ct}"))
        }
    }
}

fn map_store_error(err: StoreError) -> ApiError {
    match err {
        StoreError::TooMany => ApiError::Bad(
            "too_many_sources",
            format!("you can keep at most {MAX_SOURCES_PER_USER} Gen UI sources"),
        ),
        StoreError::NotFound => ApiError::NotFound("Gen UI source not found"),
        StoreError::Db(e) => internal("failed to save Gen UI source")(e),
    }
}

#[derive(Serialize)]
pub struct SourceSummary {
    pub id: Uuid,
    pub name: String,
    pub kind: GenUiSourceKind,
    pub source_url: Option<String>,
    pub selected: bool,
    pub content_bytes: usize,
    pub preview: String,
    pub fetched_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct SourceDetail {
    pub id: Uuid,
    pub name: String,
    pub kind: GenUiSourceKind,
    pub source_url: Option<String>,
    pub content: String,
    pub content_bytes: usize,
    pub selected: bool,
    pub fetched_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct ListResponse {
    pub sources: Vec<SourceSummary>,
    pub selected_id: Option<Uuid>,
    pub max_sources: i64,
    pub max_content_bytes: usize,
}

fn make_preview(content: &str) -> String {
    let trimmed = content.trim();
    let count = trimmed.chars().count();
    if count <= PREVIEW_CHARS {
        return trimmed.to_string();
    }
    let head: String = trimmed.chars().take(PREVIEW_CHARS).collect();
    format!("{}…", head.trim_end())
}

impl From<GenUiSource> for SourceSummary {
    fn from(s: GenUiSource) -> Self {
        let content_bytes = s.content.len();
        let preview = make_preview(&s.content);
        Self {
            id: s.id,
            name: s.name,
            kind: s.kind,
            source_url: s.source_url,
            selected: s.selected,
            content_bytes,
            preview,
            fetched_at: s.fetched_at,
            created_at: s.created_at,
            updated_at: s.updated_at,
        }
    }
}

impl From<GenUiSource> for SourceDetail {
    fn from(s: GenUiSource) -> Self {
        let content_bytes = s.content.len();
        Self {
            id: s.id,
            name: s.name,
            kind: s.kind,
            source_url: s.source_url,
            content: s.content,
            content_bytes,
            selected: s.selected,
            fetched_at: s.fetched_at,
            created_at: s.created_at,
            updated_at: s.updated_at,
        }
    }
}

fn validate_name(raw: &str) -> Result<String, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ApiError::Bad("name_required", "give this source a name".to_string()));
    }
    if trimmed.chars().count() > MAX_NAME_LEN {
        return Err(ApiError::Bad(
            "name_too_long",
            format!("name must be at most {MAX_NAME_LEN} characters"),
        ));
    }
    Ok(trimmed.to_string())
}

fn validate_markdown(raw: &str) -> Result<String, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ApiError::Bad("content_required", "paste your markdown catalog".to_string()));
    }
    if trimmed.len() > MAX_CONTENT_BYTES {
        return Err(ApiError::Bad(
            "content_too_large",
            format!("catalog must be at most {} KB", MAX_CONTENT_BYTES / 1024),
        ));
    }
    Ok(trimmed.to_string())
}

/// `GET /api/gen-ui-sources`
pub async fn list(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<ListResponse>, ApiError> {
    let rows = gen_ui_sources::list(&state.pool, claims.sub)
        .await
        .map_err(internal("failed to load Gen UI sources"))?;
    let selected_id = rows.iter().find(|s| s.selected).map(|s| s.id);
    let sources = rows.into_iter().map(SourceSummary::from).collect();
    Ok(Json(ListResponse {
        sources,
        selected_id,
        max_sources: MAX_SOURCES_PER_USER,
        max_content_bytes: MAX_CONTENT_BYTES,
    }))
}

/// `GET /api/gen-ui-sources/:id`
pub async fn get_one(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(id): Path<Uuid>,
) -> Result<Json<SourceDetail>, ApiError> {
    let source = gen_ui_sources::get(&state.pool, claims.sub, id)
        .await
        .map_err(internal("failed to load Gen UI source"))?
        .ok_or(ApiError::NotFound("Gen UI source not found"))?;
    Ok(Json(SourceDetail::from(source)))
}

#[derive(Deserialize)]
pub struct CreateRequest {
    pub name: String,
    pub kind: GenUiSourceKind,
    pub content: Option<String>,
    pub source_url: Option<String>,
    #[serde(default)]
    pub select: bool,
}

/// `POST /api/gen-ui-sources`
pub async fn create(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<CreateRequest>,
) -> Result<(StatusCode, Json<SourceDetail>), ApiError> {
    let name = validate_name(&req.name)?;
    let (source_url, content, fetched_at) = match req.kind {
        GenUiSourceKind::Markdown => {
            let content = validate_markdown(req.content.as_deref().unwrap_or_default())?;
            (None, content, None)
        }
        GenUiSourceKind::Url | GenUiSourceKind::LlmsTxt => {
            let raw_url = req.source_url.as_deref().unwrap_or_default();
            let (resolved, cached) = gen_ui_sources::fetch_source_url(req.kind, raw_url)
                .await
                .map_err(map_fetch_error)?;
            (Some(resolved), cached, Some(Utc::now()))
        }
    };

    let created = gen_ui_sources::create(
        &state.pool,
        claims.sub,
        &name,
        req.kind,
        source_url.as_deref(),
        &content,
        fetched_at,
        req.select,
    )
    .await
    .map_err(map_store_error)?;

    Ok((StatusCode::CREATED, Json(SourceDetail::from(created))))
}

#[derive(Deserialize)]
pub struct UpdateRequest {
    pub name: Option<String>,
    pub content: Option<String>,
    pub source_url: Option<String>,
}

/// `PUT /api/gen-ui-sources/:id`
pub async fn update(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateRequest>,
) -> Result<Json<SourceDetail>, ApiError> {
    let existing = gen_ui_sources::get(&state.pool, claims.sub, id)
        .await
        .map_err(internal("failed to load Gen UI source"))?
        .ok_or(ApiError::NotFound("Gen UI source not found"))?;

    let name = match req.name {
        Some(n) => validate_name(&n)?,
        None => existing.name.clone(),
    };

    let (source_url, content, fetched_at) = match existing.kind {
        GenUiSourceKind::Markdown => {
            let content = match req.content {
                Some(c) => validate_markdown(&c)?,
                None => existing.content,
            };
            (None, content, None)
        }
        GenUiSourceKind::Url | GenUiSourceKind::LlmsTxt => {
            if let Some(new_url) = req.source_url {
                let normalized = gen_ui_sources::normalize_source_url(existing.kind, &new_url)
                    .map_err(map_fetch_error)?
                    .to_string();
                if existing.source_url.as_deref() != Some(normalized.as_str()) {
                    let (resolved, cached) = gen_ui_sources::fetch_source_url(existing.kind, &new_url)
                        .await
                        .map_err(map_fetch_error)?;
                    (Some(resolved), cached, Some(Utc::now()))
                } else {
                    (existing.source_url, existing.content, existing.fetched_at)
                }
            } else {
                (existing.source_url, existing.content, existing.fetched_at)
            }
        }
    };

    let updated = gen_ui_sources::update(
        &state.pool,
        claims.sub,
        id,
        &name,
        source_url.as_deref(),
        &content,
        fetched_at,
    )
    .await
    .map_err(internal("failed to update Gen UI source"))?
    .ok_or(ApiError::NotFound("Gen UI source not found"))?;

    Ok(Json(SourceDetail::from(updated)))
}

/// `POST /api/gen-ui-sources/:id/refresh`
pub async fn refresh(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(id): Path<Uuid>,
) -> Result<Json<SourceDetail>, ApiError> {
    let existing = gen_ui_sources::get(&state.pool, claims.sub, id)
        .await
        .map_err(internal("failed to load Gen UI source"))?
        .ok_or(ApiError::NotFound("Gen UI source not found"))?;

    if existing.kind == GenUiSourceKind::Markdown {
        return Err(ApiError::Bad(
            "not_refreshable",
            "markdown catalogs are edited directly rather than fetched".to_string(),
        ));
    }

    let raw_url = existing
        .source_url
        .as_deref()
        .ok_or_else(|| ApiError::Bad("invalid_url", "source has no URL to refresh".to_string()))?;

    let (resolved, cached) = gen_ui_sources::fetch_source_url(existing.kind, raw_url)
        .await
        .map_err(map_fetch_error)?;

    let updated = gen_ui_sources::update(
        &state.pool,
        claims.sub,
        id,
        &existing.name,
        Some(&resolved),
        &cached,
        Some(Utc::now()),
    )
    .await
    .map_err(internal("failed to refresh Gen UI source"))?
    .ok_or(ApiError::NotFound("Gen UI source not found"))?;

    Ok(Json(SourceDetail::from(updated)))
}

#[derive(Deserialize)]
pub struct SelectRequest {
    pub source_id: Option<Uuid>,
}

#[derive(Serialize)]
pub struct SelectResponse {
    pub selected_id: Option<Uuid>,
}

/// `PUT /api/gen-ui-sources/selected`
pub async fn select(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<SelectRequest>,
) -> Result<Json<SelectResponse>, ApiError> {
    let chosen = gen_ui_sources::select(&state.pool, claims.sub, req.source_id)
        .await
        .map_err(map_store_error)?;
    Ok(Json(SelectResponse {
        selected_id: chosen.map(|s| s.id),
    }))
}

/// `DELETE /api/gen-ui-sources/:id`
pub async fn delete(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let removed = gen_ui_sources::delete(&state.pool, claims.sub, id)
        .await
        .map_err(internal("failed to delete Gen UI source"))?;
    if !removed {
        return Err(ApiError::NotFound("Gen UI source not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_name_rejects_empty_and_too_long() {
        assert!(matches!(validate_name("   "), Err(ApiError::Bad("name_required", _))));
        let long = "a".repeat(MAX_NAME_LEN + 1);
        assert!(matches!(validate_name(&long), Err(ApiError::Bad("name_too_long", _))));
        assert_eq!(validate_name("  Shadcn UI  ").unwrap(), "Shadcn UI");
    }

    #[test]
    fn validate_markdown_rejects_empty_and_oversized() {
        assert!(matches!(validate_markdown(" \n "), Err(ApiError::Bad("content_required", _))));
        let big = "x".repeat(MAX_CONTENT_BYTES + 1);
        assert!(matches!(validate_markdown(&big), Err(ApiError::Bad("content_too_large", _))));
        assert_eq!(validate_markdown(" # Catalog ").unwrap(), "# Catalog");
    }

    #[test]
    fn make_preview_truncates_long_text() {
        let short = "Button, Card";
        assert_eq!(make_preview(short), "Button, Card");
        let long = "a".repeat(PREVIEW_CHARS + 50);
        let p = make_preview(&long);
        assert!(p.ends_with('…'));
        assert!(p.chars().count() <= PREVIEW_CHARS + 1);
    }
}

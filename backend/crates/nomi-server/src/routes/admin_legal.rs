//! Admin › Legal: the legal documents and their versions. Reading needs `legal` view; writing
//! and changing drafts, write; publishing (it binds everyone) and deleting, manage.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;

use nomi_auth::extractor::AuthClaims;
use nomi_legal::documents::{self, AdminDocument, AdminListItem, DocumentInput, VersionInput};

use crate::app::AppState;
use crate::routes::admin_access::require_admin_owned;
use crate::routes::legal::edit_error;

type ApiError = (StatusCode, String);

/// `GET /api/admin/legal/documents`
pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Vec<AdminListItem>>, ApiError> {
    require_admin_owned(&claims, "legal", "view")?;
    documents::list_admin(&state.pool).await.map(Json).map_err(edit_error)
}

/// `POST /api/admin/legal/documents` `{slug, sort?, consent_key?}`
pub async fn create(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(input): Json<DocumentInput>) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, "legal", "write")?;
    documents::create_document(&state.pool, &input).await.map_err(edit_error)?;
    Ok(StatusCode::CREATED)
}

/// `GET /api/admin/legal/documents/:slug`: the document with every version.
pub async fn get(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(slug): Path<String>) -> Result<Json<AdminDocument>, ApiError> {
    require_admin_owned(&claims, "legal", "view")?;
    documents::get_admin(&state.pool, &slug).await.map(Json).map_err(edit_error)
}

/// `PATCH /api/admin/legal/documents/:slug` `{sort, consent_key}`
pub async fn update(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(slug): Path<String>, Json(input): Json<DocumentInput>) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, "legal", "write")?;
    documents::update_document(&state.pool, &slug, &input).await.map_err(edit_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /api/admin/legal/documents/:slug`: removed if never published, else withdrawn.
pub async fn delete(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(slug): Path<String>) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, "legal", "manage")?;
    documents::delete_document(&state.pool, &slug).await.map_err(edit_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/admin/legal/documents/:slug/versions`: a new draft.
pub async fn create_version(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(slug): Path<String>, Json(input): Json<VersionInput>) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, "legal", "write")?;
    documents::create_version(&state.pool, &slug, &input, claims.sub).await.map_err(edit_error)?;
    Ok(StatusCode::CREATED)
}

/// `PUT /api/admin/legal/documents/:slug/versions/:version`: changes a draft.
pub async fn update_version(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path((slug, version)): Path<(String, String)>, Json(input): Json<VersionInput>) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, "legal", "write")?;
    documents::update_version(&state.pool, &slug, &version, &input, claims.sub).await.map_err(edit_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/admin/legal/documents/:slug/versions/:version/publish`
pub async fn publish_version(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path((slug, version)): Path<(String, String)>) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, "legal", "manage")?;
    documents::publish_version(&state.pool, &slug, &version, claims.sub).await.map_err(edit_error)?;
    tracing::info!(%slug, %version, by = %claims.sub, "legal document published");
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /api/admin/legal/documents/:slug/versions/:version`: deletes a draft.
pub async fn delete_version(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path((slug, version)): Path<(String, String)>) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, "legal", "write")?;
    documents::delete_version(&state.pool, &slug, &version).await.map_err(edit_error)?;
    Ok(StatusCode::NO_CONTENT)
}

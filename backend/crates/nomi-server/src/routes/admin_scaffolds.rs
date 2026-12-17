//! Admin → Scaffolds: manage the starter app templates pre-seeded into new web projects so Koda
//! focuses on UI and features rather than rewriting boilerplate from scratch.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use nomi_agent_coding::scaffolds::{
    list_scaffolds, load_scaffold, reset_scaffold, save_scaffold, ScaffoldFile, ScaffoldSummary,
    ScaffoldTemplate,
};
use nomi_auth::extractor::AuthClaims;
use serde::{Deserialize, Serialize};

use crate::app::AppState;
use crate::routes::admin_access::require_admin_owned;
use crate::routes::deploy::{internal, ApiError};

const AREA: &str = "projects";
const VIEW: &str = "view";
const WRITE: &str = "write";

#[derive(Serialize)]
pub struct AdminScaffoldsListResponse {
    pub scaffolds: Vec<ScaffoldSummary>,
}

#[derive(Deserialize)]
pub struct UpdateScaffoldRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub files: Vec<ScaffoldFile>,
}

/// `GET /api/admin/scaffolds`: lists all stack scaffolds with customization status.
pub async fn list(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<AdminScaffoldsListResponse>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let mut conn = state
        .pool
        .acquire()
        .await
        .map_err(internal("failed to list scaffolds"))?;
    let scaffolds = list_scaffolds(&mut conn)
        .await
        .map_err(internal("failed to list scaffolds"))?;
    Ok(Json(AdminScaffoldsListResponse { scaffolds }))
}

/// `GET /api/admin/scaffolds/:stack`: returns the active scaffold files for a stack.
pub async fn get(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(stack): Path<String>,
) -> Result<Json<ScaffoldTemplate>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let mut conn = state
        .pool
        .acquire()
        .await
        .map_err(internal("failed to load scaffold"))?;
    let tpl = load_scaffold(&mut conn, &stack)
        .await
        .map_err(internal("failed to load scaffold"))?
        .ok_or((StatusCode::NOT_FOUND, "scaffold stack not found".to_string()))?;
    Ok(Json(tpl))
}

/// `PUT /api/admin/scaffolds/:stack`: saves custom scaffold files for a stack.
pub async fn update(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(stack): Path<String>,
    Json(req): Json<UpdateScaffoldRequest>,
) -> Result<Json<ScaffoldTemplate>, ApiError> {
    require_admin_owned(&claims, AREA, WRITE)?;
    let mut conn = state
        .pool
        .acquire()
        .await
        .map_err(internal("failed to save scaffold"))?;
    let saved = save_scaffold(
        &mut conn,
        &stack,
        &req.name,
        &req.description,
        &req.files,
        claims.sub,
    )
    .await
    .map_err(|msg| (StatusCode::BAD_REQUEST, msg))?;
    Ok(Json(saved))
}

/// `POST /api/admin/scaffolds/:stack/reset`: restores a stack scaffold back to its built-in default.
pub async fn reset(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(stack): Path<String>,
) -> Result<Json<ScaffoldTemplate>, ApiError> {
    require_admin_owned(&claims, AREA, WRITE)?;
    let mut conn = state
        .pool
        .acquire()
        .await
        .map_err(internal("failed to reset scaffold"))?;
    let tpl = reset_scaffold(&mut conn, &stack)
        .await
        .map_err(internal("failed to reset scaffold"))?
        .ok_or((StatusCode::NOT_FOUND, "scaffold stack not found".to_string()))?;
    Ok(Json(tpl))
}

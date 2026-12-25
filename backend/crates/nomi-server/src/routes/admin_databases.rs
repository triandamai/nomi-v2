//! Admin → Configuration: the production databases operators made for published apps. Same area
//! and levels as the rest of the configuration, since an address carries a login.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use nomi_auth::catalog::{MANAGE, VIEW};
use nomi_auth::extractor::AuthClaims;
use serde::Serialize;
use uuid::Uuid;

use crate::app::AppState;
use crate::app_database::{self, AppDatabase, Registration};
use crate::routes::admin_access::require_admin_owned;
use crate::routes::deploy::{internal, ApiError};

const AREA: &str = "configuration";

#[derive(Serialize)]
pub struct Databases {
    pub databases: Vec<AppDatabase>,
}

/// `GET /api/admin/databases`
pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Databases>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let databases = app_database::list(&state.pool).await.map_err(internal("failed to list the databases"))?;
    Ok(Json(Databases { databases }))
}

/// `PUT /api/admin/projects/:id/databases/:environment`: registers the database, or its new
/// password, once both of its addresses answer.
pub async fn register(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, environment)): Path<(Uuid, String)>,
    Json(wanted): Json<Registration>,
) -> Result<Json<AppDatabase>, ApiError> {
    require_admin_owned(&claims, AREA, MANAGE)?;
    let saved = app_database::register(&state.pool, &state.settings_key, project_id, &environment, &wanted, claims.sub).await?;
    tracing::info!(user = %claims.sub, %project_id, %environment, resource = %saved.resource, "app database registered");
    Ok(Json(saved))
}

/// `DELETE /api/admin/projects/:id/databases/:environment`: Nomi forgets it; the data stays at
/// the provider.
pub async fn forget(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, environment)): Path<(Uuid, String)>,
) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, AREA, MANAGE)?;
    if !app_database::forget(&state.pool, project_id, &environment).await.map_err(internal("failed to remove the database"))? {
        return Err((StatusCode::NOT_FOUND, "no database is registered there".to_string()));
    }
    tracing::info!(user = %claims.sub, %project_id, %environment, "app database forgotten");
    Ok(StatusCode::NO_CONTENT)
}

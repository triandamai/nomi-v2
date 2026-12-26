//! Admin → Configuration → App hosting: how publishing is doing, against its limits, and what is
//! left of deleted projects. Counts and names only; the reasons behind a failure stay in the logs.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use nomi_auth::catalog::{MANAGE, VIEW};
use nomi_auth::extractor::AuthClaims;
use serde::Serialize;
use uuid::Uuid;

use crate::app::AppState;
use crate::configuration::CloudRunLimits;
use crate::routes::admin_access::require_admin_owned;
use crate::routes::deploy::{internal, ApiError};

const AREA: &str = "configuration";
const LIST_LIMIT: i64 = 100;

#[derive(Serialize)]
pub struct Operations {
    limits: CloudRunLimits,
    cloud_run_apps: i64,
    publishes: Publishes,
    /// Sandbox minutes across every project.
    workspace_minutes_this_month: i64,
    cleanups: Vec<Cleanup>,
    databases_to_delete: Vec<DatabasesLeft>,
}

/// Days and months are UTC's.
#[derive(Serialize, sqlx::FromRow)]
pub struct Publishes {
    running: i64,
    succeeded_today: i64,
    failed_today: i64,
    minutes_this_month: i64,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Cleanup {
    project_id: Uuid,
    /// What the app is called at its provider.
    apps: Vec<String>,
    attempts: i32,
    retry_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct DatabasesLeft {
    project_id: Uuid,
    resources: Vec<String>,
    created_at: DateTime<Utc>,
}

/// `GET /api/admin/app-operations`
pub async fn show(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Operations>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let failed = || internal("failed to load how publishing is doing");
    let publishes = sqlx::query_as(
        "WITH edge AS (SELECT date_trunc('day', now(), 'UTC') AS today, date_trunc('month', now(), 'UTC') AS month) \
         SELECT count(*) FILTER (WHERE status = 'running') AS running, \
                count(*) FILTER (WHERE status = 'succeeded' AND finished_at >= today) AS succeeded_today, \
                count(*) FILTER (WHERE status = 'failed' AND finished_at >= today) AS failed_today, \
                (COALESCE(sum(EXTRACT(EPOCH FROM finished_at - GREATEST(p.created_at, month))) FILTER (WHERE finished_at >= month), 0) / 60)::bigint AS minutes_this_month \
         FROM project_publishes p, edge WHERE status = 'running' OR finished_at >= LEAST(today, month)",
    )
    .fetch_one(&state.pool)
    .await
    .map_err(failed())?;
    let cleanups = sqlx::query_as(
        "SELECT project_id, array_remove(ARRAY[cloud_run_service, fly_app_name, cf_script_name], NULL) || domains AS apps, attempts, retry_at, created_at \
         FROM app_deletions WHERE cloud_run_service IS NOT NULL OR fly_app_name IS NOT NULL OR cf_script_name IS NOT NULL OR domains <> '{}' \
         ORDER BY created_at LIMIT $1",
    )
    .bind(LIST_LIMIT)
    .fetch_all(&state.pool)
    .await
    .map_err(failed())?;
    let databases_to_delete =
        sqlx::query_as("SELECT project_id, databases AS resources, created_at FROM app_deletions WHERE databases <> '{}' ORDER BY created_at LIMIT $1")
            .bind(LIST_LIMIT)
            .fetch_all(&state.pool)
            .await
            .map_err(failed())?;
    let mut conn = state.pool.acquire().await.map_err(failed())?;
    Ok(Json(Operations {
        limits: crate::configuration::cloud_run_limits_for(&state.pool, Some(&state.settings_key)).await,
        cloud_run_apps: crate::cloud_run_deploy::apps_in_use(&state.pool).await.map_err(failed())?,
        publishes,
        workspace_minutes_this_month: crate::sandbox_usage::minutes_this_month_all(&mut conn).await.map_err(failed())?,
        cleanups,
        databases_to_delete,
    }))
}

/// `DELETE /api/admin/app-operations/databases/:project_id`: an operator deleted the project's
/// databases at Sumopod.
pub async fn databases_deleted(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, AREA, MANAGE)?;
    let mut tx = state.pool.begin().await.map_err(internal("failed to record it"))?;
    let known = sqlx::query("UPDATE app_deletions SET databases = '{}' WHERE project_id = $1 AND databases <> '{}'")
        .bind(project_id)
        .execute(&mut *tx)
        .await
        .map_err(internal("failed to record it"))?
        .rows_affected();
    if known == 0 {
        return Err((StatusCode::NOT_FOUND, "no database is waiting there".to_string()));
    }
    sqlx::query(
        "DELETE FROM app_deletions WHERE project_id = $1 AND cloud_run_service IS NULL AND fly_app_name IS NULL AND cf_script_name IS NULL AND domains = '{}'",
    )
    .bind(project_id)
    .execute(&mut *tx)
    .await
    .map_err(internal("failed to record it"))?;
    tx.commit().await.map_err(internal("failed to record it"))?;
    tracing::info!(user = %claims.sub, %project_id, "a deleted project's databases were deleted at the provider");
    Ok(StatusCode::NO_CONTENT)
}

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::configuration::sandbox_config;
use crate::routes::admin_access::require_admin_owned;
use crate::routes::domain::env_suffix;
use crate::routes::deploy::{internal, require_builder, ApiError};
use crate::routes::project_sandbox::RUNTIME_SANDBOX;
use crate::share_door::{router_key, share_home, token_for, token_hash, ShareHome};

const LASTS_DAYS: i64 = 7;
const ADMIN_REPORTS_LIMIT: i64 = 200;
pub(crate) const REPORTS_TO_CLOSE: i64 = 3;

#[derive(Serialize)]
pub struct PreviewShare {
    pub id: Uuid,
    pub url: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct PreviewShares {
    pub available: bool,
    pub shares: Vec<PreviewShare>,
    pub closed_by: Option<String>,
}

#[derive(sqlx::FromRow)]
struct Last {
    id: Uuid,
    token_hash: String,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    closed_by: Option<String>,
}

impl Last {
    fn open(self, key: &[u8; 32], home: &ShareHome) -> Option<PreviewShare> {
        let token = token_for(key, self.id);
        let works = self.closed_by.is_none() && self.expires_at > Utc::now() && token_hash(&token) == self.token_hash;
        works.then(|| PreviewShare { id: self.id, url: home.url(&token), created_at: self.created_at, expires_at: self.expires_at })
    }

    fn closed_by_nomi(&self) -> Option<String> {
        self.closed_by.clone().filter(|who| who != "builder" && self.expires_at > Utc::now())
    }
}

async fn last(conn: &mut sqlx::PgConnection, project_id: Uuid) -> Result<Option<Last>, sqlx::Error> {
    sqlx::query_as("SELECT id, token_hash, created_at, expires_at, closed_by FROM preview_shares WHERE project_id = $1 ORDER BY created_at DESC LIMIT 1")
        .bind(project_id)
        .fetch_optional(conn)
        .await
}

async fn home_for(pool: &PgPool, project_id: Uuid) -> Result<Option<ShareHome>, ApiError> {
    let runtime: String = sqlx::query_scalar("SELECT runtime FROM projects WHERE id = $1").bind(project_id).fetch_one(pool).await.map_err(internal("failed to look up project"))?;
    if runtime != RUNTIME_SANDBOX || sandbox_config().await.is_none() {
        return Ok(None);
    }
    Ok(share_home(pool).await)
}

pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<PreviewShares>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let home = home_for(&state.pool, project_id).await?;
    let mut conn = state.pool.acquire().await.map_err(internal("failed to read the shared links"))?;
    let last = last(&mut conn, project_id).await.map_err(internal("failed to read the shared links"))?;
    let closed_by = last.as_ref().and_then(Last::closed_by_nomi);
    let shares: Vec<PreviewShare> = home.as_ref().zip(last).and_then(|(home, last)| last.open(&state.settings_key, home)).into_iter().collect();
    drop(conn);
    if !shares.is_empty() {
        tell_the_router_once(&state).await;
    }
    Ok(Json(PreviewShares { available: home.is_some(), shares, closed_by }))
}

fn refused(status: StatusCode, code: &'static str) -> Response {
    (status, Json(json!({ "error": code }))).into_response()
}

const ROUTER_WITHIN: std::time::Duration = std::time::Duration::from_secs(3);
/// The routing table that has the key since this server started.
static TOLD: std::sync::Mutex<Option<nomi_cloudflare::CloudflareAppsConfig>> = std::sync::Mutex::new(None);

/// [`tell_the_router`], unless it's known already: for links shared before there was a router.
async fn tell_the_router_once(state: &AppState) {
    let Some(cloudflare) = crate::configuration::cloudflare_credentials_for(&state.pool, Some(&state.settings_key)).await else { return };
    let known = TOLD.lock().is_ok_and(|told| told.as_ref() == Some(&cloudflare));
    if !known && tokio::time::timeout(ROUTER_WITHIN, tell_the_router(&state.pool, &state.http_client, &state.settings_key)).await.is_err() {
        tracing::warn!("Cloudflare was too slow to be told about shared links; the next look at a link tries again");
    }
}

/// Gives the router at Cloudflare the key it brings visitors of shared links in with. Without
/// Cloudflare in Admin the links only work where the domain points straight at Nomi.
pub async fn tell_the_router(pool: &PgPool, http: &reqwest::Client, settings_key: &[u8; 32]) {
    let Some(cloudflare) = crate::configuration::cloudflare_credentials_for(pool, Some(settings_key)).await else {
        return tracing::warn!("Cloudflare isn't set in Admin → App hosting, so the router wasn't told about shared links; they may not open");
    };
    match give_the_router_its_key(http, &cloudflare, settings_key).await {
        Ok(true) => {}
        Ok(false) => tracing::warn!("the routes KV isn't set in Admin → App hosting, so the router wasn't told about shared links; they may not open"),
        Err(error) => tracing::error!(%error, "the router wasn't told about shared links; they may not open"),
    }
}

/// Answers whether there was a place to keep it.
pub(crate) async fn give_the_router_its_key(http: &reqwest::Client, cloudflare: &nomi_cloudflare::CloudflareAppsConfig, settings_key: &[u8; 32]) -> Result<bool, nomi_cloudflare::CloudflareError> {
    let kept = nomi_cloudflare::CloudflareClient::new(http, cloudflare).put_preview_key(env_suffix().unwrap_or_default(), &router_key(settings_key)).await?;
    if let (true, Ok(mut told)) = (kept, TOLD.lock()) {
        *told = Some(cloudflare.clone());
    }
    Ok(kept)
}

pub async fn create(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Response, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let Some(home) = home_for(&state.pool, project_id).await? else {
        return Ok(refused(StatusCode::CONFLICT, "not_available"));
    };
    tell_the_router(&state.pool, &state.http_client, &state.settings_key).await;
    let failed = internal("failed to share the app");
    let mut tx = state.pool.begin().await.map_err(&failed)?;
    sqlx::query("SELECT 1 FROM projects WHERE id = $1 FOR UPDATE").bind(project_id).execute(&mut *tx).await.map_err(&failed)?;
    if let Some(last) = last(&mut tx, project_id).await.map_err(&failed)? {
        if last.closed_by_nomi().as_deref() == Some("staff") {
            return Ok(refused(StatusCode::FORBIDDEN, "closed_by_staff"));
        }
        if let Some(share) = last.open(&state.settings_key, &home) {
            return Ok(Json(share).into_response());
        }
    }
    let id = Uuid::new_v4();
    let token = token_for(&state.settings_key, id);
    let (created_at, expires_at) = sqlx::query_as("INSERT INTO preview_shares (id, project_id, token_hash, created_by, expires_at) VALUES ($1, $2, $3, $4, $5) RETURNING created_at, expires_at")
        .bind(id)
        .bind(project_id)
        .bind(token_hash(&token))
        .bind(claims.sub)
        .bind(Utc::now() + Duration::days(LASTS_DAYS))
        .fetch_one(&mut *tx)
        .await
        .map_err(&failed)?;
    tx.commit().await.map_err(&failed)?;
    Ok((StatusCode::CREATED, Json(PreviewShare { id, url: home.url(&token), created_at, expires_at })).into_response())
}

pub async fn close(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path((project_id, share_id)): Path<(Uuid, Uuid)>) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let closed = sqlx::query("UPDATE preview_shares SET revoked_at = now(), closed_by = 'builder' WHERE id = $1 AND project_id = $2 AND revoked_at IS NULL")
        .bind(share_id)
        .bind(project_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to close the link"))?;
    Ok(if closed.rows_affected() == 0 { StatusCode::NOT_FOUND } else { StatusCode::NO_CONTENT })
}

pub(crate) async fn report(pool: &PgPool, share_id: Uuid, reason: &str, reporter: &str) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO preview_share_reports (share_id, reason, reporter) VALUES ($1, $2, $3) ON CONFLICT (share_id, reporter) DO NOTHING")
        .bind(share_id)
        .bind(reason)
        .bind(reporter)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE preview_shares SET revoked_at = now(), closed_by = 'reports' \
         WHERE id = $1 AND revoked_at IS NULL AND (SELECT count(*) FROM preview_share_reports WHERE share_id = $1) >= $2",
    )
    .bind(share_id)
    .bind(REPORTS_TO_CLOSE)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

#[derive(Serialize, sqlx::FromRow)]
pub struct PreviewShareReport {
    pub id: Uuid,
    pub share_id: Uuid,
    pub project_id: Uuid,
    pub project: String,
    pub reason: String,
    pub open: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct PreviewShareReports {
    pub reports: Vec<PreviewShareReport>,
}

pub async fn admin_reports(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<PreviewShareReports>, ApiError> {
    require_admin_owned(&claims, "support", "view")?;
    let reports = sqlx::query_as(
        "SELECT r.id, r.share_id, s.project_id, p.name AS project, r.reason, s.revoked_at IS NULL AND s.expires_at > now() AS open, r.created_at \
         FROM preview_share_reports r JOIN preview_shares s ON s.id = r.share_id JOIN projects p ON p.id = s.project_id \
         ORDER BY r.created_at DESC LIMIT $1",
    )
    .bind(ADMIN_REPORTS_LIMIT)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to read the reports"))?;
    Ok(Json(PreviewShareReports { reports }))
}

pub async fn admin_close(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(share_id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    require_admin_owned(&claims, "support", "manage")?;
    let closed = sqlx::query("UPDATE preview_shares SET revoked_at = COALESCE(revoked_at, now()), closed_by = 'staff' WHERE id = $1")
        .bind(share_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to close the link"))?;
    Ok(if closed.rows_affected() == 0 { StatusCode::NOT_FOUND } else { StatusCode::NO_CONTENT })
}

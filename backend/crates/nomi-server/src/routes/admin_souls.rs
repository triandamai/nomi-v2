//! Admin → Souls: single source of truth for every System Soul (Core, Sub-agents, Agents).
//!
//! Strictly Admin-only (`agents:view` to read, `agents:write` to edit/reset/rollback/sync).
//! Regular users never see System Souls; they only edit their own Individual Souls under Settings → Crew.

use std::collections::HashMap;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use nomi_auth::extractor::AuthClaims;
use nomi_soul::{SoulError, SoulGroup, SoulSource, SyncReport};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use crate::routes::admin_access::require_admin_owned;
use crate::routes::deploy::{internal, ApiError};

const AREA: &str = "agents";
const VIEW: &str = "view";
const WRITE: &str = "write";
const VERSIONS_LIMIT: i64 = 50;

#[derive(Debug, Serialize)]
pub struct AdminSoulListItem {
    pub id: String,
    pub group: SoulGroup,
    pub slug: String,
    pub name: String,
    pub agent_type: Option<String>,
    pub description: String,
    pub remixable: bool,
    pub variables: Vec<String>,
    pub customized: bool,
    pub source: SoulSource,
    pub current_version: i32,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct AdminSoulGroupView {
    pub id: SoulGroup,
    pub items: Vec<AdminSoulListItem>,
}

#[derive(Debug, Serialize)]
pub struct AdminSoulsListResponse {
    pub s3_enabled: bool,
    pub disk_dir: String,
    pub groups: Vec<AdminSoulGroupView>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct AdminSoulVersion {
    pub version: i32,
    pub raw_markdown: String,
    pub updated_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct AdminSoulDetail {
    pub id: String,
    pub group: SoulGroup,
    pub slug: String,
    pub name: String,
    pub agent_type: Option<String>,
    pub description: String,
    pub remixable: bool,
    pub variables: Vec<String>,
    pub customized: bool,
    pub source: SoulSource,
    pub raw_markdown: String,
    pub body: String,
    pub default_markdown: String,
    pub current_version: i32,
    pub updated_at: DateTime<Utc>,
    pub versions: Vec<AdminSoulVersion>,
}

#[derive(Debug, Deserialize)]
pub struct SaveSoulRequest {
    pub raw_markdown: String,
}

#[derive(Debug, Deserialize)]
pub struct RollbackSoulRequest {
    pub version: i32,
}

fn map_soul_error(err: SoulError) -> ApiError {
    match err {
        SoulError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
        SoulError::Invalid(parse) => (StatusCode::UNPROCESSABLE_ENTITY, parse.to_string()),
        SoulError::Io(e) => internal("couldn't write the soul file")(e),
        SoulError::Storage(msg) => (StatusCode::BAD_GATEWAY, msg),
    }
}

async fn latest_versions_map(pool: &sqlx::PgPool) -> Result<HashMap<String, (i32, DateTime<Utc>)>, ApiError> {
    let rows: Vec<(String, i32, DateTime<Utc>)> = sqlx::query_as(
        "SELECT DISTINCT ON (soul_id) soul_id, version, created_at \
         FROM system_soul_versions ORDER BY soul_id, version DESC",
    )
    .fetch_all(pool)
    .await
    .map_err(internal("couldn't read soul versions"))?;
    Ok(rows
        .into_iter()
        .map(|(id, version, created_at)| (id, (version, created_at)))
        .collect())
}

async fn record_version(
    pool: &sqlx::PgPool,
    soul_id: &str,
    raw_markdown: &str,
    updated_by: Uuid,
) -> Result<i32, ApiError> {
    sqlx::query_scalar(
        "INSERT INTO system_soul_versions (soul_id, version, raw_markdown, updated_by) \
         SELECT $1, COALESCE(MAX(version), 0) + 1, $2, $3 FROM system_soul_versions WHERE soul_id = $1 \
         RETURNING version",
    )
    .bind(soul_id)
    .bind(raw_markdown)
    .bind(updated_by)
    .fetch_one(pool)
    .await
    .map_err(internal("couldn't record soul version"))
}

async fn build_detail(
    pool: &sqlx::PgPool,
    spec: &'static nomi_soul::SoulSpec,
) -> Result<AdminSoulDetail, ApiError> {
    let loaded = nomi_soul::global()
        .get(spec.id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("unknown soul '{}'", spec.id)))?;
    let versions: Vec<AdminSoulVersion> = sqlx::query_as(
        "SELECT version, raw_markdown, updated_by, created_at \
         FROM system_soul_versions WHERE soul_id = $1 ORDER BY version DESC LIMIT $2",
    )
    .bind(spec.id)
    .bind(VERSIONS_LIMIT)
    .fetch_all(pool)
    .await
    .map_err(internal("couldn't load soul version history"))?;
    let current_version = versions.first().map(|v| v.version).unwrap_or(0);
    let updated_at = versions
        .first()
        .map(|v| v.created_at)
        .unwrap_or(loaded.updated_at);
    Ok(AdminSoulDetail {
        id: spec.id.to_string(),
        group: spec.group,
        slug: spec.slug.to_string(),
        name: loaded.doc.meta.name,
        agent_type: spec.agent_type.map(str::to_string),
        description: loaded.doc.meta.description,
        remixable: spec.remixable,
        variables: spec.required_vars.iter().map(|v| (*v).to_string()).collect(),
        customized: loaded.customized,
        source: loaded.source,
        raw_markdown: loaded.doc.raw,
        body: loaded.doc.body,
        default_markdown: spec.seed_md.to_string(),
        current_version,
        updated_at,
        versions,
    })
}

fn resolve_spec(group: &str, slug: &str) -> Result<&'static nomi_soul::SoulSpec, ApiError> {
    nomi_soul::catalog::find_by_group_slug(group, slug)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("unknown soul '{group}/{slug}'")))
}

/// `GET /api/admin/souls`: lists every System Soul grouped into `core`, `sub-agents`, and `agents`.
pub async fn list(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<AdminSoulsListResponse>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let store = nomi_soul::global();
    let loaded = store.list();
    let latest = latest_versions_map(&state.pool).await?;

    let mut groups: Vec<AdminSoulGroupView> = SoulGroup::ALL
        .into_iter()
        .map(|id| AdminSoulGroupView {
            id,
            items: Vec::new(),
        })
        .collect();

    for entry in loaded {
        let Some(spec) = nomi_soul::catalog::find(&entry.id) else {
            continue;
        };
        let (current_version, updated_at) = latest
            .get(&entry.id)
            .copied()
            .unwrap_or((0, entry.updated_at));
        let item = AdminSoulListItem {
            id: entry.id,
            group: spec.group,
            slug: spec.slug.to_string(),
            name: entry.doc.meta.name,
            agent_type: spec.agent_type.map(str::to_string),
            description: entry.doc.meta.description,
            remixable: spec.remixable,
            variables: spec.required_vars.iter().map(|v| (*v).to_string()).collect(),
            customized: entry.customized,
            source: entry.source,
            current_version,
            updated_at,
        };
        if let Some(group) = groups.iter_mut().find(|g| g.id == spec.group) {
            group.items.push(item);
        }
    }

    Ok(Json(AdminSoulsListResponse {
        s3_enabled: store.s3_enabled(),
        disk_dir: store.disk_dir().display().to_string(),
        groups,
    }))
}

/// `GET /api/admin/souls/:group/:slug`: full Markdown content, default seed, and version history.
pub async fn get_one(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((group, slug)): Path<(String, String)>,
) -> Result<Json<AdminSoulDetail>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let spec = resolve_spec(&group, &slug)?;
    Ok(Json(build_detail(&state.pool, spec).await?))
}

/// `PUT /api/admin/souls/:group/:slug`: validates frontmatter + required variables, writes `.md`
/// to local `SOUL_DIR`, syncs to S3 when configured, records a version, and updates live memory.
pub async fn save(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((group, slug)): Path<(String, String)>,
    Json(req): Json<SaveSoulRequest>,
) -> Result<Json<AdminSoulDetail>, ApiError> {
    require_admin_owned(&claims, AREA, WRITE)?;
    let spec = resolve_spec(&group, &slug)?;
    let saved = nomi_soul::global()
        .save(spec.id, &req.raw_markdown)
        .await
        .map_err(map_soul_error)?;
    let version = record_version(&state.pool, spec.id, &saved.doc.raw, claims.sub).await?;
    tracing::info!(
        user = %claims.sub,
        soul = spec.id,
        version,
        source = ?saved.source,
        "admin updated system soul"
    );
    Ok(Json(build_detail(&state.pool, spec).await?))
}

/// `POST /api/admin/souls/:group/:slug/reset`: restores the embedded default `.md` seed.
pub async fn reset(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((group, slug)): Path<(String, String)>,
) -> Result<Json<AdminSoulDetail>, ApiError> {
    require_admin_owned(&claims, AREA, WRITE)?;
    let spec = resolve_spec(&group, &slug)?;
    let restored = nomi_soul::global()
        .reset_to_default(spec.id)
        .await
        .map_err(map_soul_error)?;
    let version = record_version(&state.pool, spec.id, &restored.doc.raw, claims.sub).await?;
    tracing::info!(
        user = %claims.sub,
        soul = spec.id,
        version,
        "admin reset system soul to default"
    );
    Ok(Json(build_detail(&state.pool, spec).await?))
}

/// `POST /api/admin/souls/:group/:slug/rollback`: restores a saved version into `.md` + S3 + memory.
pub async fn rollback(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((group, slug)): Path<(String, String)>,
    Json(req): Json<RollbackSoulRequest>,
) -> Result<Json<AdminSoulDetail>, ApiError> {
    require_admin_owned(&claims, AREA, WRITE)?;
    let spec = resolve_spec(&group, &slug)?;
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT raw_markdown FROM system_soul_versions WHERE soul_id = $1 AND version = $2",
    )
    .bind(spec.id)
    .bind(req.version)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("couldn't load soul version"))?;
    let Some(raw) = raw else {
        return Err((
            StatusCode::NOT_FOUND,
            format!("version {} not found for '{}'", req.version, spec.id),
        ));
    };
    let saved = nomi_soul::global()
        .save(spec.id, &raw)
        .await
        .map_err(map_soul_error)?;
    let version = record_version(&state.pool, spec.id, &saved.doc.raw, claims.sub).await?;
    tracing::info!(
        user = %claims.sub,
        soul = spec.id,
        restored_from = req.version,
        version,
        "admin rolled back system soul"
    );
    Ok(Json(build_detail(&state.pool, spec).await?))
}

/// `POST /api/admin/souls/sync`: immediately runs S3 ↔ local disk sync across all System Souls.
pub async fn sync(
    AuthClaims(claims): AuthClaims,
) -> Result<Json<SyncReport>, ApiError> {
    require_admin_owned(&claims, AREA, WRITE)?;
    let report = nomi_soul::global().boot_sync().await;
    Ok(Json(report))
}

//! Publishing a project on Shipyard and looking after it once it's live: publish, the history
//! of publishes (each can be rolled back to), deployment and runtime logs, resource usage and its history, the
//! events Shipyard sent, taking an environment offline, and deleting the whole project.
//!
//! Everyone who can open a project sees all of it; only its admins (whoever started it, people
//! made admin on it, and the organization's owners and admins) change anything.

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;
use nomi_shipyard::{manifest, MetricsRange, Shipyard, ShipyardError};

use crate::app::AppState;
use crate::publish_check::NotReady;
use crate::project_ops::ShipyardAccess;
use crate::shipyard::{self as nomi_shipyard_side, EnsureError, ProjectTarget};

pub type ApiError = (StatusCode, String);

/// The environment a publish goes to unless another is named.
const DEFAULT_ENV: &str = "production";

pub(crate) fn internal<E: std::fmt::Display>(context: &'static str) -> impl Fn(E) -> ApiError {
    move |e| {
        tracing::error!(error = %e, "{context}");
        (StatusCode::INTERNAL_SERVER_ERROR, context.to_string())
    }
}

pub(crate) fn shipyard_error(e: ShipyardError) -> ApiError {
    match e {
        // Busy (a publish is running, the name is taken) is a conflict; anything else Shipyard
        // refused (a bad manifest, a missing secret, a plan or billing limit) can't be done as asked.
        ShipyardError::Rejected { status: 409, message, .. } => (StatusCode::CONFLICT, message),
        ShipyardError::Rejected { status: 413, message, .. } => {
            tracing::warn!(%message, "Shipyard rejected payload as too large");
            (
                StatusCode::PAYLOAD_TOO_LARGE,
                if message.is_empty() || message == "Payload Too Large" {
                    "The project files are too large to publish. Remove large media or data files and try again.".to_string()
                } else {
                    format!("The project files are too large to publish: {message}")
                },
            )
        }
        ShipyardError::Rejected { message, .. } => (StatusCode::UNPROCESSABLE_ENTITY, message),
        ShipyardError::NotFound(message) => (StatusCode::NOT_FOUND, message),
        ShipyardError::Unauthorized(message) => {
            tracing::error!(%message, "Shipyard refused Nomi's key");
            (StatusCode::BAD_GATEWAY, "Shipyard refused Nomi's key".to_string())
        }
        ShipyardError::Unavailable(message) => {
            tracing::warn!(%message, "Shipyard unavailable");
            (StatusCode::BAD_GATEWAY, "Shipyard couldn't be reached. Try again in a moment.".to_string())
        }
    }
}

pub(crate) fn ensure_error(e: EnsureError) -> ApiError {
    match e {
        EnsureError::Shipyard(e) => shipyard_error(e),
        EnsureError::Db(e) => internal("failed to prepare the project on Shipyard")(e),
    }
}

/// The person's role on the project, or 404 when they can't open it.
pub(crate) async fn project_role(pool: &sqlx::PgPool, project_id: Uuid, user_id: Uuid) -> Result<&'static str, ApiError> {
    let role: Option<String> = sqlx::query_scalar(
        "SELECT CASE WHEN p.user_id = $2 \
                 OR EXISTS (SELECT 1 FROM project_members pm WHERE pm.project_id = p.id AND pm.user_id = $2 AND pm.role = 'admin') \
                 OR EXISTS (SELECT 1 FROM memberships m WHERE m.org_id = p.org_id AND m.user_id = $2 AND m.status = 'active' AND m.role IN ('owner', 'admin')) \
                 THEN 'admin' \
                 WHEN EXISTS (SELECT 1 FROM project_members pm WHERE pm.project_id = p.id AND pm.user_id = $2 AND pm.role = 'viewer') THEN 'viewer' \
                 ELSE 'member' END \
         FROM projects p WHERE p.id = $1 AND can_open_project(p.id, $2)",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(internal("failed to look up project"))?;
    match role.as_deref() {
        Some("admin") => Ok("admin"),
        Some("viewer") => Ok("viewer"),
        Some(_) => Ok("member"),
        None => Err((StatusCode::NOT_FOUND, "project not found".to_string())),
    }
}

/// Someone who may change the project (its files, its chat with the crew): anyone who can open
/// it except a viewer.
pub(crate) async fn require_builder(pool: &sqlx::PgPool, project_id: Uuid, user_id: Uuid) -> Result<&'static str, ApiError> {
    match project_role(pool, project_id, user_id).await? {
        "viewer" => Err((StatusCode::FORBIDDEN, "you can view this project but not change it".to_string())),
        role => Ok(role),
    }
}

pub(crate) async fn require_admin(pool: &sqlx::PgPool, project_id: Uuid, user_id: Uuid) -> Result<(), ApiError> {
    match project_role(pool, project_id, user_id).await? {
        "admin" => Ok(()),
        _ => Err((StatusCode::FORBIDDEN, "only the project's admins can do that".to_string())),
    }
}

pub(crate) fn client(state: &impl ShipyardAccess) -> Result<Shipyard<'_>, ApiError> {
    state
        .shipyard()
        .map(|config| Shipyard::new(state.http_client(), config))
        .ok_or((StatusCode::SERVICE_UNAVAILABLE, "publishing isn't set up on this Nomi".to_string()))
}

pub(crate) async fn target(state: &impl ShipyardAccess, project_id: Uuid) -> Result<ProjectTarget, ApiError> {
    nomi_shipyard_side::load_target(state.pool(), project_id)
        .await
        .map_err(internal("failed to load project"))?
        .ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))
}

/// The Shipyard app of a project that was published before.
fn published_app(target: &ProjectTarget) -> Result<&str, ApiError> {
    target.shipyard_app.as_deref().ok_or((StatusCode::NOT_FOUND, "this project hasn't been published yet".to_string()))
}

pub(crate) fn valid_env(env: &str) -> Result<(), ApiError> {
    let ok = !env.is_empty()
        && env.len() <= 40
        && env.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !env.starts_with('-')
        && !env.ends_with('-');
    if ok {
        Ok(())
    } else {
        Err((StatusCode::BAD_REQUEST, "environment names are a-z, 0-9 and '-'".to_string()))
    }
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PublishRow {
    pub id: Uuid,
    pub environment: String,
    pub status: String,
    pub url: Option<String>,
    pub error: Option<String>,
    pub files_version: i64,
    /// The version people see; a publish from before versions were per reply shows its files_version.
    pub version: i64,
    pub rollback_of: Option<Uuid>,
    /// Whether its source was kept, so it can be rolled back to.
    pub can_roll_back: bool,
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    /// Where a failed publish broke (`shipyard::PublishFailure`), when Shipyard said.
    pub failure: Option<Value>,
    /// The `version` of the publish this one rolled back to.
    pub rollback_of_version: Option<i64>,
    /// The crew member who started it through `publish_project`, when it wasn't the person.
    pub started_by_agent: Option<String>,
    pub deploy_provider: String,
    pub build_runner: Option<String>,
    /// The step a running publish is at; afterwards, the last one it reached.
    pub step: Option<String>,
    /// The newest successful publish of its environment: what runs there now. Only the deploy
    /// overview works it out; a single publish says false.
    #[sqlx(default)]
    pub is_live: bool,
}

const PUBLISH_COLUMNS: &str = "pp.id, pp.environment, pp.status, pp.url, pp.error, pp.files_version, COALESCE(pp.version, pp.files_version) AS version, pp.rollback_of, \
     (CASE WHEN pp.deploy_provider = 'cloud_run' THEN pp.status = 'succeeded' WHEN pp.deploy_provider IN ('cloudflare', 'fly') THEN pp.artifact_key IS NOT NULL ELSE pp.source_key IS NOT NULL END) AS can_roll_back, \
     COALESCE(NULLIF(up.display_name, ''), split_part(COALESCE(w.email, g.email, ''), '@', 1)) AS created_by, \
     pp.created_at, pp.finished_at, pp.failure, COALESCE(rb.version, rb.files_version) AS rollback_of_version, pp.started_by_agent, \
     pp.deploy_provider, pp.build_runner, pp.step \
     FROM project_publishes pp \
     LEFT JOIN project_publishes rb ON rb.id = pp.rollback_of \
     LEFT JOIN user_profiles up ON up.user_id = pp.created_by \
     LEFT JOIN web_credentials w ON w.user_id = pp.created_by \
     LEFT JOIN google_identities g ON g.user_id = pp.created_by";

pub(crate) async fn publish_row_for(pool: &sqlx::PgPool, project_id: Uuid, publish_id: Uuid) -> Result<PublishRow, ApiError> {
    publish_row(pool, project_id, publish_id).await
}

async fn publish_row(pool: &sqlx::PgPool, project_id: Uuid, publish_id: Uuid) -> Result<PublishRow, ApiError> {
    sqlx::query_as(&format!("SELECT {PUBLISH_COLUMNS} WHERE pp.project_id = $1 AND pp.id = $2"))
        .bind(project_id)
        .bind(publish_id)
        .fetch_optional(pool)
        .await
        .map_err(internal("failed to load publish"))?
        .ok_or((StatusCode::NOT_FOUND, "publish not found".to_string()))
}

#[derive(Serialize)]
pub struct DeployOverview {
    /// Whether this Nomi can publish at all.
    pub available: bool,
    pub role: &'static str,
    pub app: Option<String>,
    /// postgres, sqlite or none, read from the project's files.
    pub database: &'static str,
    /// The address of the newest successful publish to production.
    pub url: Option<String>,
    pub publishes: Vec<PublishRow>,
    /// What runs in production right now, from Shipyard; null when nothing does.
    pub live: Option<Value>,
    /// The app's own production backend while it's being set up before its first publish (or
    /// when that failed); null otherwise. The publish follows by itself once it's ready.
    pub backend_setup: Option<BackendSetup>,
    /// Files changed since the newest successful publish to production (what Publish would send
    /// live); null before the first publish.
    pub unpublished_changes: Option<i64>,
}

/// How many of the project's versions/stages finished after its newest successful production publish.
pub async fn unpublished_changes(pool: &sqlx::PgPool, project_id: Uuid) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM project_versions v \
                 WHERE v.project_id = $1 AND v.created_at > last.created_at \
                   AND NOT EXISTS (SELECT 1 FROM projects p WHERE p.id = $1 AND p.status = 'building' AND p.version = v.version)) \
         FROM (SELECT created_at FROM project_publishes WHERE project_id = $1 AND environment = $2 AND status = 'succeeded' \
               ORDER BY created_at DESC LIMIT 1) last",
    )
    .bind(project_id)
    .bind(DEFAULT_ENV)
    .fetch_optional(pool)
    .await
}

#[derive(Serialize)]
pub struct BackendSetup {
    pub state: String,
    pub step: Option<String>,
    pub error: Option<String>,
    /// When the publish being prepared (`state` is `preparing`) was asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
}

/// The publish being prepared, or the project's own production backend while it's made (or when
/// that failed). One that merely sleeps is woken by the next visit or publish.
async fn backend_setup(pool: &sqlx::PgPool, project_id: Uuid) -> Result<Option<BackendSetup>, ApiError> {
    let preparing = crate::publish_start::going_on(pool, project_id, DEFAULT_ENV).await.map_err(internal("failed to check publishes"))?;
    if preparing.is_some() {
        return Ok(Some(BackendSetup { state: "preparing".to_string(), step: None, error: None, started_at: preparing }));
    }
    let stack = crate::project_relays::stack(pool, project_id, DEFAULT_ENV).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(stack
        .filter(|s| s.state == crate::project_relays::CREATING || s.state == crate::project_relays::FAILED)
        .map(|s| BackendSetup { state: s.state, step: s.step, error: s.error, started_at: None }))
}

/// The project's files, as Shipyard gets them (without excluded paths).
pub(crate) async fn project_files(state: &impl ShipyardAccess, project_id: Uuid) -> Result<Vec<(String, Vec<u8>)>, ApiError> {
    let paths: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 ORDER BY path")
        .bind(project_id)
        .fetch_all(state.pool())
        .await
        .map_err(internal("failed to list project files"))?;
    let mut files = Vec::with_capacity(paths.len());
    for path in paths {
        if nomi_shipyard::bundle::excluded(&path) {
            continue;
        }
        let key = nomi_agent_coding::project_file_key(project_id, &path);
        if let Some(bytes) = state.project_storage().get_bytes(&key).await.map_err(internal("failed to read project files"))? {
            files.push((path, bytes));
        }
    }
    Ok(files)
}

pub(crate) async fn database_kind(state: &AppState, project_id: Uuid) -> Result<manifest::Database, ApiError> {
    // Only the files that tell: the Drizzle config and package.json.
    let mut files = Vec::new();
    for path in ["drizzle.config.ts", "drizzle.config.js", "package.json"] {
        let key = nomi_agent_coding::project_file_key(project_id, path);
        if let Ok(Some(bytes)) = state.project_storage.get_bytes(&key).await {
            files.push((path.to_string(), bytes));
        }
    }
    Ok(manifest::detect_database(&files))
}

pub(crate) fn database_name(db: manifest::Database) -> &'static str {
    match db {
        manifest::Database::Postgres => "postgres",
        manifest::Database::Sqlite => "sqlite",
        manifest::Database::None => "none",
    }
}

/// The page stops waiting for the overview after 4 seconds, and needs it to offer Publish.
const LIVE_STATUS_WITHIN: std::time::Duration = std::time::Duration::from_secs(2);

/// `GET /api/projects/:id/deploy`
pub async fn overview(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<DeployOverview>, ApiError> {
    let role = project_role(&state.pool, project_id, claims.sub).await?;
    let target = target(&state, project_id).await?;
    let mut publishes: Vec<PublishRow> =
        sqlx::query_as(&format!("SELECT {PUBLISH_COLUMNS} WHERE pp.project_id = $1 ORDER BY pp.created_at DESC LIMIT 30"))
            .bind(project_id)
            .fetch_all(&state.pool)
            .await
            .map_err(internal("failed to list publishes"))?;
    mark_live(&mut publishes);
    let ctx = crate::deploy_interactor::DeployContext::from_access(&state);
    let router = crate::deploy_interactor::RoutingDeployInteractor::new();
    let publish_url = publishes
        .iter()
        .find(|p| p.environment == DEFAULT_ENV && p.status == "succeeded" && p.url.as_deref().map_or(false, |u| !crate::routes::showcase::is_relay_url(u)))
        .or_else(|| publishes.iter().find(|p| p.environment == DEFAULT_ENV && p.status == "succeeded" && p.url.is_some()))
        .and_then(|p| p.url.clone());
    let target_host = router.for_target(&target);
    let asked = target_host.live_status(&ctx, &target, DEFAULT_ENV, publish_url.as_deref());
    let live = tokio::time::timeout(LIVE_STATUS_WITHIN, asked).await.unwrap_or_else(|_| {
        tracing::warn!(%project_id, "the app's host was too slow to say how it's doing; the overview goes out without that");
        None
    });
    let is_external = crate::deploy_interactor::nomi_deploys(&target.deploy_provider);
    let live_url = if is_external {
        None
    } else {
        live.as_ref().and_then(crate::routes::showcase::live_web_url)
    };
    let url = live_url.or(publish_url);
    let available = router.any_available(&ctx).await;
    let app = match target.deploy_provider.as_str() {
        crate::cloud_run_deploy::PROVIDER_CLOUD_RUN => target.cloud_run_service.clone(),
        crate::fly_deploy::PROVIDER_FLY => target
            .fly_app_name
            .clone()
            .or_else(|| target.cf_script_name.clone())
            .or_else(|| target.shipyard_app.clone()),
        crate::cloudflare_deploy::PROVIDER_CLOUDFLARE => target
            .cf_script_name
            .clone()
            .or_else(|| target.fly_app_name.clone())
            .or_else(|| target.shipyard_app.clone()),
        _ => target
            .shipyard_app
            .clone()
            .or_else(|| target.fly_app_name.clone())
            .or_else(|| target.cf_script_name.clone()),
    };
    Ok(Json(DeployOverview {
        available,
        role,
        app,
        database: database_name(database_kind(&state, project_id).await?),
        url,
        publishes,
        live,
        backend_setup: backend_setup(&state.pool, project_id).await?,
        unpublished_changes: unpublished_changes(&state.pool, project_id).await.map_err(internal("failed to count changes"))?,
    }))
}

/// Marks the newest successful publish of each environment as live (`publishes` is newest first).
fn mark_live(publishes: &mut [PublishRow]) {
    let mut seen = std::collections::HashSet::new();
    for publish in publishes.iter_mut() {
        if publish.status == "succeeded" && seen.insert(publish.environment.clone()) {
            publish.is_live = true;
        }
    }
}

#[derive(Deserialize, Default)]
pub struct PublishRequest {
    pub environment: Option<String>,
    #[serde(default)]
    pub data_tables: Vec<String>,
}

/// Sends `source` with `manifest` and records the publish. The row is kept even when Shipyard
/// refuses it, with Shipyard's words, so the history shows what happened.
async fn send_publish(
    state: &impl ShipyardAccess,
    target: &ProjectTarget,
    app: &str,
    environment: &str,
    manifest: Value,
    source: Vec<u8>,
    rollback_of: Option<Uuid>,
    user_id: Uuid,
    agent: Option<&str>,
) -> Result<PublishRow, ApiError> {
    let client = client(state)?;
    let mut manifest = manifest;
    // Under Nomi's apps base domain the web app gets a full hostname, keeping the name it already
    // answers at (a renamed one included); without one, Shipyard picks it as before.
    if let Some(base) = crate::configuration::apps_base_domain().await {
        let label = match nomi_shipyard_side::service_host(&client, &target.org_key(), app, environment, manifest::WEB_SERVICE).await {
            Some(host) => nomi_shipyard_side::first_label(&host).to_string(),
            None => manifest::web_label(app, environment),
        };
        let label = crate::routes::domain::apply_domain_suffix(&label);
        manifest::set_domain(&mut manifest, &label, Some(&base));
    }
    let id = Uuid::new_v4();
    let source_key = format!("publishes/{}/{id}.zip", target.id);
    state
        .project_storage()
        .put_bytes(&source_key, source.clone(), "application/zip")
        .await
        .map_err(internal("failed to keep the published source"))?;
    sqlx::query(
        "INSERT INTO project_publishes (id, project_id, environment, manifest, source_key, files_version, version, rollback_of, created_by, started_by_agent) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(id)
    .bind(target.id)
    .bind(environment)
    .bind(&manifest)
    .bind(&source_key)
    .bind(target.files_version)
    .bind(target.version)
    .bind(rollback_of)
    .bind(user_id)
    .bind(agent)
    .execute(state.pool())
    .await
    .map_err(internal("failed to record the publish"))?;

    let publish_result = match state.project_storage().presign_get(&source_key, std::time::Duration::from_secs(900)).await {
        Ok(Some(source_url)) => client.publish_from_url(&target.org_key(), app, environment, &manifest, &source_url).await,
        Ok(None) => client.publish(&target.org_key(), app, environment, &manifest, Some(source)).await,
        Err(e) => {
            tracing::warn!(%source_key, error = %e, "failed to presign publish archive; falling back to multipart upload");
            client.publish(&target.org_key(), app, environment, &manifest, Some(source)).await
        }
    };

    match publish_result {
        Ok(accepted) => {
            sqlx::query("UPDATE project_publishes SET shipyard_publish_id = $2, url = $3 WHERE id = $1")
                .bind(id)
                .bind(&accepted.publish_id)
                .bind(&accepted.url)
                .execute(state.pool())
                .await
                .map_err(internal("failed to record the publish"))?;
        }
        Err(e) => {
            sqlx::query("UPDATE project_publishes SET status = 'failed', error = $2, finished_at = now() WHERE id = $1")
                .bind(id)
                .bind(e.to_string())
                .execute(state.pool())
                .await
                .map_err(internal("failed to record the publish"))?;
            return Err(shipyard_error(e));
        }
    }
    publish_row(state.pool(), target.id, id).await
}

/// `POST /api/projects/:id/deploy/publish`: zips the project (adding a Dockerfile for its stack
/// when it has none), builds the manifest (database when the app keeps data) and publishes.
pub async fn publish(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    body: Option<Json<PublishRequest>>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    let PublishRequest { environment, data_tables } = body.map(|Json(b)| b).unwrap_or_default();
    let environment = environment.unwrap_or_else(|| DEFAULT_ENV.to_string());
    valid_env(&environment)?;
    let body = match crate::publish_start::begin_within(&state, project_id, claims.sub, &environment, &data_tables, crate::publish_start::ANSWER_WITHIN).await? {
        Started::Publishing(row) => serde_json::to_value(row).map_err(internal("failed to describe the publish"))?,
        Started::Preparing(message) => json!({ "preparing": true, "message": message }),
        Started::NotSafe(NotReady { check, fixing }) => return Ok((StatusCode::CONFLICT, Json(json!({ "error": "check_failed", "check": check, "fixing": fixing })))),
    };
    Ok((StatusCode::ACCEPTED, Json(body)))
}

/// What starting a publish came to.
pub enum Started {
    Publishing(PublishRow),
    /// The app's backend is being made, woken or updated first; the publish follows by itself.
    Preparing(String),
    NotSafe(NotReady),
}

/// `start_publish`, after making the app's own production backend when it's the first publish
/// of a project with a Relay of its own.
pub(crate) async fn begin_publish(
    state: &impl ShipyardAccess,
    project_id: Uuid,
    user_id: Uuid,
    environment: &str,
    agent: Option<&str>,
    data_tables: &[String],
) -> Result<Started, ApiError> {
    if let Some(not_ready) = crate::publish_check::stands_in_the_way(state, project_id, user_id, agent.is_some()).await? {
        return Ok(Started::NotSafe(not_ready));
    }
    if let Some(message) = crate::relay_backend::prepare_for_publish(state, project_id, user_id, environment, agent, data_tables)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Ok(Started::Preparing(message));
    }
    start_publish(state, project_id, user_id, environment, agent, data_tables).await.map(Started::Publishing)
}

/// Publishes the project's current files to `environment` as `user_id` (whose right to was
/// checked by the caller): the Deploy sheet's Publish, and agents' `publish_project`.
/// `agent` is the crew member publishing for `user_id` through `publish_project`, if any.
pub(crate) async fn start_publish(
    state: &impl ShipyardAccess,
    project_id: Uuid,
    user_id: Uuid,
    environment: &str,
    agent: Option<&str>,
    data_tables: &[String],
) -> Result<PublishRow, ApiError> {
    valid_env(environment)?;
    let running: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM project_publishes WHERE project_id = $1 AND environment = $2 AND status = 'running' \
         AND created_at > now() - interval '30 minutes')",
    )
    .bind(project_id)
    .bind(environment)
    .fetch_one(state.pool())
    .await
    .map_err(internal("failed to check publishes"))?;
    if running {
        return Err(crate::publish_start::already_running());
    }

    let target = target(state, project_id).await?;
    let mut files = project_files(state, project_id).await?;
    if !files.iter().any(|(p, _)| p == "package.json" || p == "index.html") {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "there's nothing to publish yet".to_string()));
    }
    // Sync project SEO & OpenGraph meta tags into HTML files so shared links render a rich preview.
    if let Ok(seo) = crate::routes::project_seo::load_seo(state.pool(), project_id).await {
        let project_meta: Option<(String, Option<String>)> = sqlx::query_as(
            "SELECT name, description FROM projects WHERE id = $1",
        )
        .bind(project_id)
        .fetch_optional(state.pool())
        .await
        .ok()
        .flatten();
        let (proj_name, proj_desc) = project_meta.unwrap_or_else(|| (target.name.clone(), None));
        let live_url: Option<String> = sqlx::query_scalar(
            "SELECT url FROM project_publishes WHERE project_id = $1 AND environment = 'production' \
             AND status = 'succeeded' AND url IS NOT NULL ORDER BY created_at DESC LIMIT 1",
        )
        .bind(project_id)
        .fetch_optional(state.pool())
        .await
        .ok()
        .flatten();
        let app_base = crate::public_url::app_url();
        crate::routes::project_seo::with_seo_meta(
            &mut files,
            &seo,
            &proj_name,
            proj_desc.as_deref(),
            live_url.as_deref(),
            app_base.as_deref(),
        );
    }
    // A live site reports where its visits come from and the forms sent.
    if environment == DEFAULT_ENV {
        if let Some(url) = crate::routes::site_visits::report_url(project_id) {
            crate::routes::site_visits::with_beacon(&mut files, &url);
        }
    }
    let database = manifest::detect_database(&files);
    let on_relay = crate::relay_ops::on_relay(state.pool(), project_id).await.unwrap_or(false);
    let settings_key = state.settings_key();
    let relay = if on_relay {
        crate::project_relays::for_request(state.pool(), settings_key.as_ref(), project_id, "production").await?
    } else {
        None
    };

    let configured_hosting = crate::configuration::hosting_provider_for(state.pool(), settings_key.as_ref()).await;
    match crate::deploy_interactor::choose_deploy_provider(configured_hosting, &target, database, on_relay) {
        crate::deploy_interactor::DeployProviderKind::CloudRun => {
            return crate::cloud_run_deploy::start_cloud_run_publish(state, &target, environment, files, relay, user_id, agent).await;
        }
        crate::deploy_interactor::DeployProviderKind::Fly => {
            return crate::fly_deploy::start_fly_publish(
                state,
                &target,
                environment,
                files,
                relay,
                user_id,
                agent,
                None,
                data_tables,
            )
            .await;
        }
        crate::deploy_interactor::DeployProviderKind::Cloudflare => {
            return crate::cloudflare_deploy::start_cloudflare_publish(
                state,
                &target,
                environment,
                files,
                relay,
                user_id,
                agent,
                None,
                data_tables,
            )
            .await;
        }
        crate::deploy_interactor::DeployProviderKind::Shipyard => {}
    }

    let client = client(state)?;
    if !files.iter().any(|(p, _)| p == "Dockerfile") {
        let dockerfile = manifest::dockerfile(&target.stack, &files);
        files.push(("Dockerfile".to_string(), dockerfile.into_bytes()));
    }
    crate::publish_data::make_live_data_ready(state, project_id, environment, relay.as_ref(), &files, agent, data_tables).await?;
    let mut secrets = crate::routes::project_secrets::names(state.pool(), project_id).await?;
    if crate::relay_ops::on_relay(state.pool(), project_id).await.unwrap_or(false) {
        if let Some(ref relay_cfg) = relay {
            if let Ok(found) = nomi_relay_client::Relay::new(state.http_client(), relay_cfg).backend(project_id).await {
                if let Some(production) = found.environment("production") {
                    if !secrets.iter().any(|s| s == crate::relay_ops::SECRET_URL) {
                        for (name, value) in [
                            (crate::relay_ops::SECRET_URL, &production.url),
                            (crate::relay_ops::SECRET_ANON_KEY, &production.anon_key),
                            (crate::relay_ops::SECRET_SERVICE_KEY, &production.service_key),
                        ] {
                            let _ = crate::routes::project_secrets::store(state, project_id, name, value, user_id).await;
                        }
                        secrets = crate::routes::project_secrets::names(state.pool(), project_id).await?;
                    }
                    if !files.iter().any(|(p, _)| p == ".env.production") {
                        let env_prod = format!("PUBLIC_NOMI_URL={}\nPUBLIC_NOMI_KEY={}\n", production.url, production.anon_key);
                        files.push((".env.production".to_string(), env_prod.into_bytes()));
                    }
                }
            }
        }
    }
    let mut manifest = manifest::build(database, &secrets);
    if database == manifest::Database::None
        && crate::project_relays::stack(state.pool(), project_id, "production").await.ok().flatten().is_some()
    {
        manifest["database"] = json!({ "engine": "postgres" });
    }
    manifest::label(&mut manifest, &project_id.to_string(), &target.stack, target.files_version);
    let source = nomi_shipyard::bundle::zip(&files).map_err(internal("failed to pack the project"))?;

    let app = nomi_shipyard_side::ensure_app(state.pool(), &client, &target).await.map_err(ensure_error)?;
    send_publish(state, &target, &app, environment, manifest, source, None, user_id, agent).await
}

/// Falls back an in-flight Cloudflare/Fly publish to Shipyard's Nomi integration
/// (`POST /openapi/v1/integration/orgs/{org}/apps/{app}/envs/{env}/publish`), updating the
/// existing `project_publishes` row in place so Shipyard webhooks and status polling complete it.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn fallback_publish_to_shipyard(
    pool: &sqlx::PgPool,
    storage: &nomi_storage::ProjectStore,
    http: &reqwest::Client,
    shipyard: &nomi_shipyard::ShipyardConfig,
    publish_id: Uuid,
    project_id: Uuid,
    environment: &str,
    mut files: Vec<(String, Vec<u8>)>,
    public_env: &[(String, String)],
) -> Result<(), String> {
    let target = nomi_shipyard_side::load_target(pool, project_id)
        .await
        .map_err(|e| format!("failed to load project for Shipyard fallback: {e}"))?
        .ok_or_else(|| "project not found for Shipyard fallback".to_string())?;

    if !files.iter().any(|(p, _)| p == "Dockerfile") {
        let dockerfile = manifest::dockerfile(&target.stack, &files);
        files.push(("Dockerfile".to_string(), dockerfile.into_bytes()));
    }
    if !public_env.is_empty() && !files.iter().any(|(p, _)| p == ".env.production") {
        let mut env_prod = String::new();
        for (k, v) in public_env {
            env_prod.push_str(&format!("{k}={v}\n"));
        }
        files.push((".env.production".to_string(), env_prod.into_bytes()));
    }

    let database = manifest::detect_database(&files);
    let secrets = crate::routes::project_secrets::names(pool, project_id)
        .await
        .map_err(|(_, msg)| msg)?;
    let mut manifest = manifest::build(database, &secrets);
    if database == manifest::Database::None
        && crate::project_relays::stack(pool, project_id, "production")
            .await
            .ok()
            .flatten()
            .is_some()
    {
        manifest["database"] = json!({ "engine": "postgres" });
    }
    manifest::label(&mut manifest, &project_id.to_string(), &target.stack, target.files_version);

    let client = Shipyard::new(http, shipyard);
    let app = nomi_shipyard_side::ensure_app(pool, &client, &target)
        .await
        .map_err(|e| format!("Shipyard ensure_app failed: {e}"))?;

    if let Some(base) = crate::configuration::apps_base_domain_for(pool).await {
        let label = match nomi_shipyard_side::service_host(&client, &target.org_key(), &app, environment, manifest::WEB_SERVICE).await {
            Some(host) => nomi_shipyard_side::first_label(&host).to_string(),
            None => manifest::web_label(&app, environment),
        };
        let label = crate::routes::domain::apply_domain_suffix(&label);
        manifest::set_domain(&mut manifest, &label, Some(&base));
    }

    let source = nomi_shipyard::bundle::zip(&files)
        .map_err(|e| format!("failed to archive project for Shipyard fallback: {e}"))?;
    let source_key = format!("publishes/{project_id}/{publish_id}.zip");
    storage
        .put_bytes(&source_key, source.clone(), "application/zip")
        .await
        .map_err(|e| format!("failed to store source archive for Shipyard fallback: {e}"))?;

    let accepted = match storage.presign_get(&source_key, std::time::Duration::from_secs(900)).await {
        Ok(Some(source_url)) => {
            client
                .publish_from_url(&target.org_key(), &app, environment, &manifest, &source_url)
                .await
        }
        Ok(None) => {
            client
                .publish(&target.org_key(), &app, environment, &manifest, Some(source))
                .await
        }
        Err(e) => {
            tracing::warn!(%source_key, error = %e, "failed to presign fallback archive; using multipart upload");
            client
                .publish(&target.org_key(), &app, environment, &manifest, Some(source))
                .await
        }
    }
    .map_err(|e| format!("Shipyard publish failed: {e}"))?;

    // The publish and its project move together, so nobody reads one without the other.
    let unsaved = |e: sqlx::Error| format!("failed to update publish row for Shipyard fallback: {e}");
    let mut tx = pool.begin().await.map_err(unsaved)?;
    sqlx::query(
        "UPDATE project_publishes \
         SET deploy_provider = 'shipyard', shipyard_publish_id = $2, url = COALESCE($3, url), \
             manifest = $4, source_key = $5, build_runner = 'shipyard' \
         WHERE id = $1 AND status = 'running'",
    )
    .bind(publish_id)
    .bind(&accepted.publish_id)
    .bind(&accepted.url)
    .bind(&manifest)
    .bind(&source_key)
    .execute(&mut *tx)
    .await
    .map_err(unsaved)?;
    sqlx::query("UPDATE projects SET deploy_provider = 'shipyard' WHERE id = $1")
        .bind(project_id)
        .execute(&mut *tx)
        .await
        .map_err(unsaved)?;
    tx.commit().await.map_err(unsaved)?;

    crate::project_events::changed(project_id, "publish.updated");
    Ok(())
}

/// `POST /api/projects/:id/deploy/publishes/:publish_id/rollback`: publishes that publish's
/// source and manifest again, to its environment.
pub async fn rollback(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, publish_id)): Path<(Uuid, Uuid)>,
) -> Result<(StatusCode, Json<PublishRow>), ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    let old: Option<(String, String, Value, Option<String>, String, Option<String>)> = sqlx::query_as(
        "SELECT environment, status, manifest, source_key, deploy_provider, artifact_key \
         FROM project_publishes WHERE project_id = $1 AND id = $2",
    )
    .bind(project_id)
    .bind(publish_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load publish"))?;
    let (environment, status, mut manifest, source_key, deploy_provider, artifact_key) =
        old.ok_or((StatusCode::NOT_FOUND, "publish not found".to_string()))?;
    // Going back to code that never went live would only fail again.
    if status != "succeeded" {
        return Err((StatusCode::CONFLICT, "only a publish that succeeded can be rolled back to".to_string()));
    }
    let target = target(&state, project_id).await?;
    if crate::deploy_interactor::nomi_deploys(&deploy_provider)
    {
        let ctx = crate::deploy_interactor::DeployContext::from_access(&state);
        let row = crate::deploy_interactor::RoutingDeployInteractor::new()
            .for_publish_provider(&deploy_provider)
            .rollback(
                &ctx,
                &target,
                publish_id,
                &environment,
                artifact_key.as_deref(),
                source_key.as_deref(),
                claims.sub,
            )
            .await?;
        return Ok((StatusCode::ACCEPTED, Json(row)));
    }

    let client = client(&state)?;
    // The code goes back; the secrets stay as they are now.
    manifest::bind_secrets(&mut manifest, &crate::routes::project_secrets::names(&state.pool, project_id).await?);
    let source_key = source_key.ok_or((StatusCode::GONE, "that publish's source wasn't kept".to_string()))?;
    let source = state
        .project_storage
        .get_bytes(&source_key)
        .await
        .map_err(internal("failed to read the published source"))?
        .ok_or((StatusCode::GONE, "that publish's source wasn't kept".to_string()))?;
    // A Relay project's functions go back with the code; a failed check stops the rollback.
    let relay = crate::project_relays::for_request(state.pool(), state.settings_key().as_ref(), project_id, "production").await?;
    crate::relay_ops::functions_on_rollback(state.pool(), state.http_client(), relay.as_ref(), project_id, &environment, &source).await?;
    let app = nomi_shipyard_side::ensure_app(&state.pool, &client, &target).await.map_err(ensure_error)?;
    let row = send_publish(&state, &target, &app, &environment, manifest, source, Some(publish_id), claims.sub, None).await?;
    Ok((StatusCode::ACCEPTED, Json(row)))
}

#[derive(Serialize)]
pub struct PublishDetail {
    #[serde(flatten)]
    pub publish: PublishRow,
    /// `[{ service, deployment_id, status }]` from Shipyard.
    pub deployments: Vec<Value>,
}

/// `DELETE /api/projects/:id/deploy/publishes/:publish_id`: stops a running publish. Shipyard has
/// no way to abort one, so it's marked cancelled here: the webhook and the overview only update
/// publishes that are still running, so whatever Shipyard finishes later doesn't revive it, and the
/// project can be published again at once. 409 when it already finished; cancelling twice is fine.
pub async fn cancel_publish(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, publish_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<PublishRow>, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    let status: String = sqlx::query_scalar("SELECT status FROM project_publishes WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(publish_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(internal("failed to load publish"))?
        .ok_or((StatusCode::NOT_FOUND, "publish not found".to_string()))?;
    match cancel_verdict(&status) {
        CancelVerdict::TooLate => return Err((StatusCode::CONFLICT, "the publish already finished".to_string())),
        CancelVerdict::AlreadyStopped => {}
        CancelVerdict::Stop => {
            // The status in the WHERE keeps a publish that finished in the meantime finished.
            let stopped = sqlx::query("UPDATE project_publishes SET status = 'cancelled', finished_at = now() WHERE id = $1 AND project_id = $2 AND status = 'running'")
                .bind(publish_id)
                .bind(project_id)
                .execute(&state.pool)
                .await
                .map_err(internal("failed to cancel the publish"))?;
            if stopped.rows_affected() == 0 {
                let now: String = sqlx::query_scalar("SELECT status FROM project_publishes WHERE id = $1")
                    .bind(publish_id)
                    .fetch_one(&state.pool)
                    .await
                    .map_err(internal("failed to load publish"))?;
                if cancel_verdict(&now) == CancelVerdict::TooLate {
                    return Err((StatusCode::CONFLICT, "the publish already finished".to_string()));
                }
            } else {
                crate::project_events::changed(project_id, "publish.cancelled");
            }
        }
    }
    Ok(Json(publish_row(&state.pool, project_id, publish_id).await?))
}

/// `GET /api/projects/:id/deploy/publishes/:publish_id`: the publish, asking Shipyard for its
/// state while it's still running (in case a webhook went missing).
pub async fn get_publish(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, publish_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<PublishDetail>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let target = target(&state, project_id).await?;
    let (environment, shipyard_id, deploy_provider, pub_status): (String, Option<String>, String, String) =
        sqlx::query_as("SELECT environment, shipyard_publish_id, deploy_provider, status FROM project_publishes WHERE project_id = $1 AND id = $2")
            .bind(project_id)
            .bind(publish_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(internal("failed to load publish"))?
            .ok_or((StatusCode::NOT_FOUND, "publish not found".to_string()))?;
    if crate::deploy_interactor::nomi_deploys(&deploy_provider)
    {
        let publish = publish_row(&state.pool, project_id, publish_id).await?;
        let deployments = vec![json!({
            "service": "web",
            "id": publish_id.to_string(),
            "deployment_id": publish_id.to_string(),
            "status": pub_status,
            "provider": deploy_provider,
        })];
        return Ok(Json(PublishDetail { publish, deployments }));
    }
    let mut deployments = Vec::new();
    if let (Some(shipyard_id), Some(app), Ok(client)) = (shipyard_id, target.shipyard_app.as_deref(), client(&state)) {
        if let Ok(remote) = client.get_publish(&target.org_key(), app, &environment, &shipyard_id).await {
            let list = remote
                .get("deployments")
                .or_else(|| remote.get("services"))
                .and_then(Value::as_array);
            if let Some(list) = list {
                deployments = list
                    .iter()
                    .filter_map(|d| match d {
                        Value::Object(_) => {
                            let mut obj = d.clone();
                            if let Value::Object(ref mut map) = obj {
                                if let Some(id) = map.get("id").cloned() {
                                    map.entry("deployment_id".to_string()).or_insert(id);
                                } else if let Some(dep_id) = map.get("deployment_id").cloned() {
                                    map.entry("id".to_string()).or_insert(dep_id);
                                }
                                map.entry("service".to_string()).or_insert_with(|| json!("web"));
                            }
                            Some(obj)
                        }
                        Value::String(s) => Some(json!({
                            "service": "web",
                            "id": s,
                            "deployment_id": s,
                            "status": "unknown"
                        })),
                        _ => None,
                    })
                    .collect();
            }
            let status = remote.get("status").and_then(Value::as_str).unwrap_or("running");
            if status == "succeeded" || status == "failed" {
                let url = remote
                    .get("urls")
                    .and_then(Value::as_array)
                    .and_then(|urls| {
                        urls.iter()
                            .filter_map(Value::as_str)
                            .find(|u| !crate::routes::showcase::is_relay_url(u))
                            .or_else(|| urls.first().and_then(Value::as_str))
                    });
                let error = match remote.get("error") {
                    Some(Value::String(s)) => Some(s.clone()),
                    Some(Value::Null) | None => None,
                    Some(other) => Some(other.to_string()),
                };
                sqlx::query(
                    "UPDATE project_publishes SET status = $2, url = COALESCE($3, url), error = $4, \
                     finished_at = COALESCE(finished_at, now()) WHERE id = $1 AND status = 'running'",
                )
                .bind(publish_id)
                .bind(status)
                .bind(url)
                .bind(error)
                .execute(&state.pool)
                .await
                .map_err(internal("failed to update publish"))?;
            }
        }
    }
    // Fallback: If no deployments were listed on the publish, query environment's last deployments
    if deployments.is_empty() {
        if let (Some(app), Ok(client)) = (target.shipyard_app.as_deref(), client(&state)) {
            if let Ok(env_data) = client.get_env(&target.org_key(), app, &environment).await {
                if let Some(services) = env_data.get("services").and_then(Value::as_array) {
                    for s in services {
                        let name = s.get("name").and_then(Value::as_str).unwrap_or("web");
                        if let Some(last_dep) = s.get("last_deployment").filter(|d| !d.is_null()) {
                            let dep_id = last_dep.get("id").or_else(|| last_dep.get("deployment_id"));
                            if let Some(id) = dep_id {
                                deployments.push(json!({
                                    "service": name,
                                    "id": id,
                                    "deployment_id": id,
                                    "status": last_dep.get("status").unwrap_or(&json!("succeeded"))
                                }));
                            }
                        }
                    }
                }
            }
        }
    }
    let publish = publish_row(&state.pool, project_id, publish_id).await?;
    Ok(Json(PublishDetail { publish, deployments }))
}

/// What asking to cancel a publish comes to, from where it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CancelVerdict {
    /// Still running: stop it.
    Stop,
    /// Already cancelled: asking again changes nothing.
    AlreadyStopped,
    /// It finished (succeeded or failed) before the cancel: too late.
    TooLate,
}

pub(crate) fn cancel_verdict(status: &str) -> CancelVerdict {
    match status {
        "running" => CancelVerdict::Stop,
        "cancelled" => CancelVerdict::AlreadyStopped,
        _ => CancelVerdict::TooLate,
    }
}

#[derive(Deserialize)]
pub struct EnvQuery {
    pub environment: Option<String>,
}

fn env_of(query: &EnvQuery) -> Result<String, ApiError> {
    let env = query.environment.clone().unwrap_or_else(|| DEFAULT_ENV.to_string());
    valid_env(&env)?;
    Ok(env)
}

/// `GET /api/projects/:id/deploy/deployments/:deployment_id`: steps and build/deploy log.
pub async fn get_deployment(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, deployment_id)): Path<(Uuid, String)>,
    Query(query): Query<EnvQuery>,
) -> Result<Json<Value>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let target = target(&state, project_id).await?;
    if crate::deploy_interactor::nomi_deploys(&target.deploy_provider)
    {
        if let Ok(pub_id) = Uuid::parse_str(&deployment_id) {
            if let Ok(row) = publish_row(&state.pool, project_id, pub_id).await {
                let mut steps = vec![json!({
                    "name": format!("build ({})", row.build_runner.as_deref().unwrap_or("runner")),
                    "status": row.status,
                })];
                if row.status == "succeeded" {
                    let deploy_step = if target.deploy_provider == crate::fly_deploy::PROVIDER_FLY {
                        "fly_machine_deploy"
                    } else if target.deploy_provider == crate::cloud_run_deploy::PROVIDER_CLOUD_RUN {
                        "cloud_run_deploy"
                    } else {
                        "cloudflare_upload"
                    };
                    steps.push(json!({ "name": deploy_step, "status": "succeeded" }));
                }
                return Ok(Json(json!({
                    "deployment_id": deployment_id,
                    "service": "web",
                    "provider": target.deploy_provider,
                    "status": row.status,
                    "steps": steps,
                    "failure": row.failure,
                })));
            }
        }
    }
    let app = published_app(&target)?;
    let env = env_of(&query)?;
    let deployment = client(&state)?
        .get_deployment(&target.org_key(), app, &env, &deployment_id)
        .await
        .map_err(shipyard_error)?;
    Ok(Json(deployment))
}

#[derive(Deserialize)]
pub struct LogsQuery {
    pub environment: Option<String>,
    pub service: Option<String>,
    pub tail: Option<u32>,
    pub since: Option<String>,
}

/// `GET /api/projects/:id/deploy/logs`: what the running app printed.
pub async fn runtime_logs(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<LogsQuery>,
) -> Result<Json<Value>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let target = target(&state, project_id).await?;
    let env = env_of(&EnvQuery { environment: query.environment.clone() })?;
    let service = query.service.clone().unwrap_or_else(|| "web".to_string());
    let ctx = crate::deploy_interactor::DeployContext::from_access(&state);
    let logs = crate::deploy_interactor::RoutingDeployInteractor::new()
        .for_target(&target)
        .runtime_logs(&ctx, &target, &env, &service, query.tail.unwrap_or(300), query.since.as_deref())
        .await?;
    Ok(Json(logs))
}

/// `GET /api/projects/:id/deploy/usage`: CPU, memory, network and disk per container.
pub async fn usage(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<EnvQuery>,
) -> Result<Json<Value>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let target = target(&state, project_id).await?;
    let env = env_of(&query)?;
    let ctx = crate::deploy_interactor::DeployContext::from_access(&state);
    let usage = crate::deploy_interactor::RoutingDeployInteractor::new()
        .for_target(&target)
        .usage(&ctx, &target, &env)
        .await?;
    Ok(Json(usage))
}

#[derive(Deserialize)]
pub struct MetricsQuery {
    pub environment: Option<String>,
    pub range: Option<String>,
}

/// `GET /api/projects/:id/deploy/metrics`: traffic and container history over 1h, 24h or 7d.
pub async fn metrics(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<MetricsQuery>,
) -> Result<Json<Value>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let range = match query.range.as_deref() {
        None => MetricsRange::default(),
        Some(range) => MetricsRange::parse(range).ok_or((StatusCode::BAD_REQUEST, "range must be 1h, 24h or 7d".to_string()))?,
    };
    let target = target(&state, project_id).await?;
    let env = env_of(&EnvQuery { environment: query.environment.clone() })?;
    let mut metrics = if target.deploy_provider == crate::cloudflare_deploy::PROVIDER_CLOUDFLARE {
        let slug = target.cf_script_name.as_deref().ok_or((
            StatusCode::NOT_FOUND,
            "this project hasn't been published yet".to_string(),
        ))?;
        let cf_cfg = crate::configuration::cloudflare_credentials_for(&state.pool, Some(&state.settings_key))
            .await
            .ok_or((
                StatusCode::SERVICE_UNAVAILABLE,
                "Cloudflare credentials aren't configured".to_string(),
            ))?;
        let cf_range = match range {
            MetricsRange::Hour => nomi_cloudflare::MetricsRange::Hour,
            MetricsRange::Day => nomi_cloudflare::MetricsRange::Day,
            MetricsRange::Week => nomi_cloudflare::MetricsRange::Week,
        };
        let script = crate::cloudflare_deploy::script_name_for_env(slug, &env);
        nomi_cloudflare::CloudflareClient::new(&state.http_client, &cf_cfg)
            .metrics(&script, cf_range)
            .await
            .map_err(crate::cloudflare_deploy::cloudflare_error)?
    } else if target.deploy_provider == crate::fly_deploy::PROVIDER_FLY {
        let app_name = target.fly_app_name.as_deref().ok_or((
            StatusCode::NOT_FOUND,
            "this project hasn't been published yet".to_string(),
        ))?;
        json!({
            "provider": crate::fly_deploy::PROVIDER_FLY,
            "environment": env,
            "app": crate::fly_deploy::app_name_for_env(app_name, &env),
            "range": query.range.as_deref().unwrap_or("24h"),
            "series": [],
        })
    } else if target.deploy_provider == crate::cloud_run_deploy::PROVIDER_CLOUD_RUN {
        let service = target.cloud_run_service.as_deref().ok_or((
            StatusCode::NOT_FOUND,
            "this project hasn't been published yet".to_string(),
        ))?;
        json!({
            "provider": crate::cloud_run_deploy::PROVIDER_CLOUD_RUN,
            "environment": env,
            "app": crate::cloud_run_deploy::service_for_env(service, &env),
            "range": query.range.as_deref().unwrap_or("24h"),
            "series": [],
        })
    } else {
        let app = published_app(&target)?;
        client(&state)?.metrics(&target.org_key(), app, &env, range, None).await.map_err(shipyard_error)?
    };
    // Where visits came from, forms sent and uptime: what the site reported and Nomi saw.
    if env == DEFAULT_ENV {
        let extras = crate::routes::site_visits::extras(&state.pool, project_id, range).await.map_err(internal("failed to read the site's visits"))?;
        crate::routes::site_visits::merge(&mut metrics, extras);
    }
    Ok(Json(metrics))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct StoredEvent {
    pub id: String,
    #[serde(rename = "type")]
    #[sqlx(rename = "type")]
    pub kind: String,
    pub environment: Option<String>,
    pub service: Option<String>,
    pub data: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct EventsQuery {
    pub limit: Option<i64>,
}

/// `GET /api/projects/:id/deploy/events`: what Shipyard reported, newest first.
pub async fn events(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<EventsQuery>,
) -> Result<Json<Vec<StoredEvent>>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let events = sqlx::query_as(
        "SELECT id, type, environment, service, data, created_at FROM shipyard_events \
         WHERE project_id = $1 ORDER BY created_at DESC LIMIT $2",
    )
    .bind(project_id)
    .bind(query.limit.unwrap_or(100).clamp(1, 500))
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to list events"))?;
    Ok(Json(events))
}

/// `DELETE /api/projects/:id/deploy/environments/:env`: takes the environment offline, with
/// its database and data. The project and its publishes stay; publishing brings it back.
pub async fn take_offline(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, environment)): Path<(Uuid, String)>,
) -> Result<StatusCode, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    valid_env(&environment)?;
    let target = target(&state, project_id).await?;
    let ctx = crate::deploy_interactor::DeployContext::from_access(&state);
    crate::deploy_interactor::RoutingDeployInteractor::new()
        .for_target(&target)
        .take_offline(&ctx, &target, &environment)
        .await?;
    crate::routes::showcase::hide_when_offline(&state.pool, project_id, &environment).await;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /api/projects/:id`: terminates the project. Its Fly.io app, its Cloudflare Worker, its
/// Shipyard apps (the web app and its `<app>-backend` Relay), its shared dev Relay schema, and its
/// stored files go everywhere. The chat stays.
pub async fn delete_project(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    let target = target(&state, project_id).await?;
    let ctx = crate::deploy_interactor::DeployContext::from_access(&state);
    let router = crate::deploy_interactor::RoutingDeployInteractor::new();
    if target.deploy_provider == crate::cloudflare_deploy::PROVIDER_CLOUDFLARE
        || target.cf_script_name.is_some()
    {
        router
            .for_kind(crate::deploy_interactor::DeployProviderKind::Cloudflare)
            .delete_resources(&ctx, &target)
            .await;
    }
    if target.deploy_provider == crate::fly_deploy::PROVIDER_FLY
        || target.fly_app_name.is_some()
    {
        router
            .for_kind(crate::deploy_interactor::DeployProviderKind::Fly)
            .delete_resources(&ctx, &target)
            .await;
    }
    if target.cloud_run_service.is_some() {
        router
            .for_kind(crate::deploy_interactor::DeployProviderKind::CloudRun)
            .delete_resources(&ctx, &target)
            .await;
    }
    if let Some(app) = target.shipyard_app.as_deref() {
        if let Ok(shipyard) = client(&state) {
            // The web app, and the backend app holding its own databases and Relay.
            for app in [app.to_string(), crate::relay_backend::backend_app(app)] {
                match shipyard.delete_app(&target.org_key(), &app).await {
                    Ok(_) | Err(ShipyardError::NotFound(_)) => {}
                    Err(e) => return Err(shipyard_error(e)),
                }
            }
        }
    }
    if crate::relay_ops::on_relay(&state.pool, project_id).await.unwrap_or(false) {
        if let Ok(Some(shared_dev)) = crate::shared_dev_relay::config(&state.pool, Some(&state.settings_key)).await {
            match nomi_relay_client::Relay::new(&state.http_client, &shared_dev).delete_backend(project_id).await {
                Ok(_) | Err(nomi_relay_client::RelayError::NotFound(_)) => {}
                Err(e) => tracing::warn!(error = %e, %project_id, "couldn't delete project from shared development Relay"),
            }
        }
    }
    if let Err(error) = crate::shared_production_relay::forget(&state.pool, &state.http_client, &state.settings_key, project_id).await {
        tracing::warn!(%error, %project_id, "couldn't delete a project from the shared production Relay");
    }
    for prefix in [
        project_id.to_string(),
        format!("publishes/{project_id}"),
        format!("artifacts/{project_id}"),
        format!("{}/{project_id}", nomi_agent_coding::files::VERSION_BLOBS_PREFIX),
    ] {
        if let Err(e) = state.project_storage.delete_prefix(&prefix).await {
            tracing::warn!(error = %e, %prefix, "couldn't delete project storage");
        }
    }
    sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(project_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to delete project"))?;
    Ok(StatusCode::NO_CONTENT)
}

/// What a project relay's broker connections are called, after the device id.
const PROJECT_RELAY: &str = "ws-project";

/// `GET /api/projects/:id/ws`: the project's live updates (see `project_events`), for anyone
/// who can open the project.
pub async fn project_stream(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    ws: axum::extract::ws::WebSocketUpgrade,
) -> Result<axum::response::Response, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let topic = crate::project_events::topic(project_id);
    let (host, port) = (state.mqtt_broker_host.clone(), state.mqtt_broker_port);
    let pool = state.pool.clone();
    let user_id = claims.sub;
    let identity = crate::presence::RelayIdentity::relay(&headers, PROJECT_RELAY);
    Ok(ws.on_upgrade(move |socket| crate::routes::sessions::relay_project_topic(socket, pool, project_id, user_id, topic, host, port, identity)))
}

/// `POST /api/hooks/shipyard`: Shipyard's events. Signature first, then stored once and applied.
pub async fn webhook(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> StatusCode {
    let Some(config) = state.shipyard.as_ref() else { return StatusCode::NOT_FOUND };
    let secrets = nomi_shipyard_side::webhook_secrets(&state.pool, config, &state.settings_key).await;
    if secrets.is_empty() {
        tracing::warn!("a Shipyard webhook arrived but Nomi has no secret to check it with");
        return StatusCode::SERVICE_UNAVAILABLE;
    }
    let signature = headers.get("shipyard-signature").and_then(|v| v.to_str().ok()).unwrap_or_default();
    let now = Utc::now().timestamp();
    if !secrets.iter().any(|secret| nomi_shipyard::signature::verify(secret, signature, &body, now)) {
        tracing::warn!("a Shipyard webhook's signature didn't match any secret Nomi has");
        return StatusCode::UNAUTHORIZED;
    }
    let event: nomi_shipyard_side::Event = match serde_json::from_slice(&body) {
        Ok(event) => event,
        // Signed but not an event Nomi understands (e.g. `ping`): accepted, nothing to do.
        Err(_) => return StatusCode::NO_CONTENT,
    };
    // Stored before answering, so a failure here makes Shipyard deliver it again; what it
    // changes (and the notifications, which send email) happens after the reply.
    let project_id = match nomi_shipyard_side::store_event(&state.pool, &event).await {
        Ok(Some(project_id)) => project_id,
        Ok(None) => return StatusCode::NO_CONTENT,
        Err(e) => {
            tracing::error!(error = %e, event = %event.id, "failed to record a Shipyard event");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    };
    let pool = state.pool.clone();
    let http = state.http_client.clone();
    let config = config.clone();
    let settings_key = state.settings_key;
    let project_storage = state.project_storage.clone();
    tokio::spawn(async move {
        let client = Shipyard::new(&http, &config);
        if let Err(e) = nomi_shipyard_side::apply_event(&pool, Some(&client), project_id, &event).await {
            tracing::error!(error = %e, event = %event.id, "failed to apply a Shipyard event");
        }
        crate::relay_backend::finish_on_event(&pool, &http, &config, &settings_key, Some(project_storage), project_id, &event).await;
    });
    StatusCode::NO_CONTENT
}

#[derive(Serialize)]
pub struct AdminShipyard {
    pub configured: bool,
    pub can_reveal: bool,
    /// Nomi's endpoint on Shipyard, as Shipyard lists it.
    pub webhook_url: Option<String>,
    /// Whether Shipyard has an endpoint for Nomi; `None` when Shipyard couldn't be asked.
    pub webhook_registered: Option<bool>,
    /// Whether that endpoint is switched on.
    pub webhook_enabled: Option<bool>,
    /// Where "Register" would point Shipyard (`APP_URL` + /hooks/shipyard); `None` until the
    /// public address is set.
    pub webhook_target: Option<String>,
    /// SHIPYARD_WEBHOOK_SECRET is set (its endpoint was set up by hand).
    pub webhook_from_env: bool,
    pub registered_at: Option<DateTime<Utc>>,
    pub last_event_at: Option<DateTime<Utc>>,
}

async fn admin_status(state: &AppState) -> Result<AdminShipyard, ApiError> {
    let registered = nomi_shipyard_side::registered_webhook(&state.pool).await.map_err(internal("failed to read Shipyard settings"))?;
    let last_event_at: Option<DateTime<Utc>> = sqlx::query_scalar("SELECT max(received_at) FROM shipyard_events")
        .fetch_one(&state.pool)
        .await
        .map_err(internal("failed to read Shipyard settings"))?;
    // Shipyard's own list decides whether the endpoint exists: it may have been deleted there,
    // or never registered while SHIPYARD_WEBHOOK_SECRET was set.
    let listed = match client(state) {
        Ok(client) => match client.list_webhooks().await {
            Ok(endpoints) => Some(endpoints),
            Err(e) => {
                tracing::warn!(error = ?e, "couldn't list Shipyard's webhooks");
                None
            }
        },
        Err(_) => None,
    };
    let own = listed.as_ref().and_then(|endpoints| nomi_shipyard_side::own_endpoint(endpoints, registered.as_ref().map(|(id, _, _)| id.as_str())));
    Ok(AdminShipyard {
        configured: state.shipyard.is_some(),
        can_reveal: state.shipyard.as_ref().is_some_and(|c| c.reveal_key.is_some()),
        webhook_url: own.and_then(|e| e.get("url")).and_then(Value::as_str).map(str::to_string),
        webhook_registered: listed.as_ref().map(|_| own.is_some()),
        webhook_enabled: own.map(|e| e.get("enabled").and_then(Value::as_bool).unwrap_or(true)),
        webhook_target: crate::public_url::app_url().map(|url| format!("{url}{}", nomi_shipyard_side::WEBHOOK_PATH)),
        webhook_from_env: state.shipyard.as_ref().is_some_and(|c| c.webhook_secret.is_some()),
        registered_at: registered.map(|(_, _, at)| at),
        last_event_at,
    })
}

/// `GET /api/admin/shipyard`
pub async fn admin_get(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<AdminShipyard>, ApiError> {
    crate::routes::admin_access::require_admin(&claims, "integrations", "view").map_err(|(s, m)| (s, m.to_string()))?;
    Ok(Json(admin_status(&state).await?))
}

/// `POST /api/admin/shipyard/webhook`: registers Nomi's webhook endpoint at `APP_URL` again
/// (a new secret), then asks Shipyard to send it a test event.
pub async fn admin_register_webhook(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<AdminShipyard>, ApiError> {
    crate::routes::admin_access::require_admin(&claims, "integrations", "manage").map_err(|(s, m)| (s, m.to_string()))?;
    let client = client(&state)?;
    let app_url = crate::public_url::app_url()
        .ok_or((StatusCode::UNPROCESSABLE_ENTITY, "set APP_URL to Nomi's public address first".to_string()))?;
    nomi_shipyard_side::register_webhook(&state.pool, &client, &state.settings_key, &app_url).await.map_err(ensure_error)?;
    if let Ok(Some((id, _, _))) = nomi_shipyard_side::registered_webhook(&state.pool).await {
        if let Err(e) = client.test_webhook(&id).await {
            tracing::warn!(error = %e, "Shipyard's test event failed");
        }
    }
    Ok(Json(admin_status(&state).await?))
}

#[cfg(test)]
mod cancel_tests {
    use super::*;

    #[test]
    fn only_a_running_publish_can_be_stopped() {
        assert_eq!(cancel_verdict("running"), CancelVerdict::Stop);
        assert_eq!(cancel_verdict("succeeded"), CancelVerdict::TooLate);
        assert_eq!(cancel_verdict("failed"), CancelVerdict::TooLate);
        // Asking again after it was stopped is a no-op, not a conflict.
        assert_eq!(cancel_verdict("cancelled"), CancelVerdict::AlreadyStopped);
    }
}

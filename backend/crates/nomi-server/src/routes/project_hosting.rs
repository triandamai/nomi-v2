//! Where a published project runs: its app with its addresses, the Relay behind it and that Relay's
//! functions, each with its region. What the workspace's Hosting map draws. No keys in it.

use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use nomi_auth::extractor::AuthClaims;
use nomi_relay_client::{Relay, RelayConfig};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::app::AppState;
use crate::relay_ops::on_relay;
use crate::routes::deploy::{internal, project_role, ApiError};

const ENV: &str = "production";
/// The map is drawn without what Relay knows when it takes longer.
const RELAY_ANSWERS_WITHIN: Duration = Duration::from_secs(3);

#[derive(Serialize)]
pub struct HostingMap {
    /// `None` until something is live.
    pub app: Option<HostedApp>,
    /// `None` for an app without a Relay, or whose Relay isn't made yet.
    pub relay: Option<HostedRelay>,
    pub functions: Option<HostedFunctions>,
}

#[derive(Serialize)]
pub struct HostedApp {
    pub name: String,
    pub url: Option<String>,
    /// As the host calls it (`asia-southeast2`); `None` where Nomi doesn't know it.
    pub region: Option<String>,
    /// The publish's `deploy_provider`.
    pub host: String,
    pub version: i64,
    pub domains: Vec<HostedDomain>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct HostedDomain {
    pub hostname: String,
    pub ready: bool,
}

#[derive(Serialize)]
pub struct HostedRelay {
    pub url: Option<String>,
    pub region: Option<String>,
    pub state: String,
}

#[derive(Serialize)]
pub struct HostedFunctions {
    pub url: Option<String>,
    pub region: Option<String>,
    /// `None` when Relay couldn't be asked.
    pub names: Option<Vec<String>>,
}

/// `GET /api/projects/:id/hosting`
pub async fn map(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<HostingMap>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let app = app(&state, project_id).await?;
    let (relay, functions) = match on_relay(&state.pool, project_id).await? {
        true => relay(&state, project_id).await?,
        false => (None, None),
    };
    Ok(Json(HostingMap { app, relay, functions }))
}

async fn app(state: &AppState, project_id: Uuid) -> Result<Option<HostedApp>, ApiError> {
    let live: Option<(String, Option<String>, Option<String>, String, i64)> = sqlx::query_as(
        "SELECT p.name, pp.url, pp.manifest->'cloud_run'->>'region', pp.deploy_provider, COALESCE(pp.version, pp.files_version) FROM project_publishes pp JOIN projects p ON p.id = pp.project_id \
         WHERE pp.project_id = $1 AND pp.environment = $2 AND pp.status = 'succeeded' ORDER BY pp.created_at DESC LIMIT 1",
    )
    .bind(project_id)
    .bind(ENV)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load the live publish"))?;
    let Some((name, url, region, host, version)) = live else { return Ok(None) };
    let domains = sqlx::query_as("SELECT hostname, verified_at IS NOT NULL AS ready FROM project_domains WHERE project_id = $1 ORDER BY is_primary DESC, created_at, hostname")
        .bind(project_id)
        .fetch_all(&state.pool)
        .await
        .map_err(internal("failed to list domains"))?;
    Ok(Some(HostedApp { name, url, region, host, version, domains }))
}

async fn relay(state: &AppState, project_id: Uuid) -> Result<(Option<HostedRelay>, Option<HostedFunctions>), ApiError> {
    let failed = |why: String| (StatusCode::INTERNAL_SERVER_ERROR, why);
    let stack = crate::project_relays::stack(&state.pool, project_id, ENV).await.map_err(failed)?;
    let reached = crate::project_relays::for_request(&state.pool, Some(&state.settings_key), project_id, ENV).await.ok().flatten();
    if stack.is_none() && reached.is_none() {
        return Ok((None, None));
    }
    let at = stack.as_ref().and_then(|stack| stack.url.clone());
    let region = match &at {
        Some(at) => crate::shared_production_relay::region_at(&state.pool, &state.settings_key, at).await.map_err(failed)?,
        None => None,
    };
    let (own, names) = match &reached {
        Some(config) => tokio::time::timeout(RELAY_ANSWERS_WITHIN, ask(state, config, project_id)).await.unwrap_or_default(),
        None => (None, None),
    };
    let url = own.or(at);
    let functions = HostedFunctions { url: url.as_ref().map(|url| format!("{}/functions", url.trim_end_matches('/'))), region: region.clone(), names };
    let state = stack.map_or_else(|| crate::project_relays::READY.to_string(), |stack| stack.state);
    Ok((Some(HostedRelay { url, region, state }), Some(functions)))
}

/// The project's own address on its Relay, and the names of its functions.
async fn ask(state: &AppState, config: &RelayConfig, project_id: Uuid) -> (Option<String>, Option<Vec<String>>) {
    let relay = Relay::new(&state.http_client, config);
    let (backend, described) = tokio::join!(relay.backend(project_id), relay.describe(project_id, ENV));
    let url = backend.ok().and_then(|backend| backend.environment(ENV).map(|env| env.url.clone()));
    let names = described.ok().map(|described| {
        let mut names: Vec<String> = described.pointer("/functions/functions").and_then(Value::as_object).map(|all| all.keys().cloned().collect()).unwrap_or_default();
        names.sort();
        names
    });
    (url, names)
}

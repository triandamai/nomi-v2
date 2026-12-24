//! What the project page asks about a project's server-side sandbox: whether it can be used,
//! what it is doing, its preview address, the dev server's log, and starting or stopping it.

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderName, Request, Response, StatusCode};
use axum::Json;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use crate::configuration::{sandbox_config, SandboxBackend, SandboxConfig};
use crate::sandbox_store::{self as store, State as SandboxState, Status, PHASE_IDLE};
use nomi_auth::extractor::AuthClaims;
use futures_util::TryStreamExt;

/// The project runs in the user's browser (WebContainer).
pub const RUNTIME_BROWSER: &str = "browser";
/// The project runs in a server-side sandbox.
pub const RUNTIME_SANDBOX: &str = "sandbox";

type ApiError = (StatusCode, String);

fn internal(e: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %e, "project sandbox");
    (StatusCode::INTERNAL_SERVER_ERROR, "something went wrong".to_string())
}

/// The project's stored runtime and its owner, for anyone who can open it; 404 for anyone else.
async fn load_project(state: &AppState, project_id: Uuid, user_id: Uuid) -> Result<(String, Uuid), ApiError> {
    sqlx::query_as("SELECT runtime, user_id FROM projects WHERE id = $1 AND can_open_project(id, $2)")
        .bind(project_id)
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(internal)?
        .ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))
}

/// Whether the sandbox can be used for this project by this person right now: the admin switch
/// is on, the rollout reaches them (the owner of a project already in a sandbox always does), the
/// row isn't cooling down after a provider error, and the owner has minutes left this month.
/// Running out of minutes only stops new starts: a sandbox that is up idles out as usual.
pub fn sandbox_available(config: Option<&SandboxConfig>, runtime: &str, is_owner: bool, user_id: Uuid, status: Option<&Status>, within_allowance: bool) -> bool {
    let Some(config) = config else { return false };
    let reached = (runtime == RUNTIME_SANDBOX && is_owner) || config.rollout.includes(user_id);
    reached && within_allowance && !status.is_some_and(cooling_down)
}

/// A row in `error` that is held back until a later time.
fn cooling_down(status: &Status) -> bool {
    status.state == SandboxState::Error && status.retry_at.is_some_and(|at| at > Utc::now())
}

/// Whether a project's sandbox may be used by someone right now, and what was read to decide.
pub struct Availability {
    pub runtime: String,
    pub owner: Uuid,
    pub status: Option<Status>,
    /// `sandbox_available` for this project and person.
    pub available: bool,
}

/// Read what `sandbox_available` needs for this project and person (the switch and rollout from
/// `config`, the row's cooldown, the owner's allowance) and decide. `None` for a project that
/// doesn't exist. Every place that starts a sandbox, or gives it Koda's commands, asks this: the
/// page's `/sandbox` status and start, its heartbeat, and Koda's wake.
pub async fn availability(conn: &mut sqlx::PgConnection, project_id: Uuid, user_id: Option<Uuid>, config: Option<&SandboxConfig>) -> Result<Option<Availability>, sqlx::Error> {
    let found: Option<(String, Uuid)> = sqlx::query_as("SELECT runtime, user_id FROM projects WHERE id = $1").bind(project_id).fetch_optional(&mut *conn).await?;
    let Some((runtime, owner)) = found else { return Ok(None) };
    let user_id = user_id.unwrap_or(owner);
    let status = store::status(&mut *conn, project_id).await?;
    let within_allowance = match config {
        Some(cfg) => crate::sandbox_usage::within_allowance(&mut *conn, owner, cfg).await?,
        None => false,
    };
    let available = sandbox_available(config, &runtime, owner == user_id, user_id, status.as_ref(), within_allowance);
    Ok(Some(Availability { runtime, owner, status, available }))
}

#[derive(Serialize)]
pub struct SandboxResponse {
    pub runtime: String,
    pub available: bool,
    pub state: &'static str,
    pub phase: &'static str,
    /// Only while the sandbox is running.
    pub preview_url: Option<String>,
    pub error: Option<String>,
    /// Whether there is a build to preview (`BuildState::ready_to_preview`). Until then the page
    /// starts neither the sandbox nor the browser's runtime.
    pub preview_ready: bool,
    pub starter: bool,
    pub preview_version: Option<i64>,
    pub preview_ok: Option<bool>,
}

async fn describe(state: &AppState, project_id: Uuid, user_id: Uuid) -> Result<SandboxResponse, ApiError> {
    let config = sandbox_config().await;
    let (found, preview_ready, starter) = {
        let mut conn = state.pool.acquire().await.map_err(internal)?;
        let found = availability(&mut conn, project_id, Some(user_id), config.as_ref()).await.map_err(internal)?;
        let ready = match &found {
            Some(_) => nomi_agent_coding::runtime::build_state(&mut conn, project_id).await.map_err(internal)?.ready_to_preview(),
            None => false,
        };
        let starter = sqlx::query_scalar("SELECT template IS NOT NULL AND version = 0 FROM projects WHERE id = $1")
            .bind(project_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(internal)?
            .unwrap_or(false);
        (found, ready, starter)
    };
    let Availability { runtime, status, available, .. } = found.ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))?;
    let sandbox_state = status.as_ref().map_or(SandboxState::None, |s| s.state);
    let running = sandbox_state == SandboxState::Running;
    let preview_url = status.as_ref().filter(|_| running).and_then(|s| s.preview_url.clone());
    // An error, or a running sandbox whose preview failed (it still runs Koda's commands).
    let failed = sandbox_state == SandboxState::Error || running && preview_url.is_none();
    // Before the first build there is nothing that could have failed: a sandbox Koda woke for
    // his commands has no preview on purpose.
    let error = status.as_ref().filter(|_| preview_ready).and_then(|s| {
        if failed || !running {
            s.last_error.clone()
        } else {
            None
        }
    });
    Ok(SandboxResponse {
        runtime,
        available,
        state: sandbox_state.as_str(),
        phase: status.as_ref().map_or(PHASE_IDLE, |s| s.state.phase()),
        preview_url,
        error,
        preview_ready,
        starter,
        preview_version: status.as_ref().filter(|_| running).and_then(|s| s.answered_version),
        preview_ok: status.as_ref().filter(|_| running).and_then(|s| s.answered_ok),
    })
}

/// The app in this project's running server-side workspace, streamed without exposing the
/// provider URL or its organization-level credential to the browser. The project membership
/// check is repeated for each document, asset and WebSocket upgrade.
pub async fn proxy_sandbox_preview(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, path)): Path<(Uuid, String)>,
    request: Request<Body>,
) -> Result<Response<Body>, ApiError> {
    load_project(&state, project_id, claims.sub).await?;
    let status = {
        let mut conn = state.pool.acquire().await.map_err(internal)?;
        store::status(&mut conn, project_id).await.map_err(internal)?
    }
    .ok_or((StatusCode::NOT_FOUND, "workspace preview is not ready".to_string()))?;
    if status.state != SandboxState::Running {
        return Err((StatusCode::SERVICE_UNAVAILABLE, "workspace preview is not running".to_string()));
    }
    if request.headers().get(header::UPGRADE).is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"websocket")) {
        return Err((StatusCode::UPGRADE_REQUIRED, "WebSocket workspace previews are not available through this endpoint yet".to_string()));
    }
    let preview_url = status
        .preview_url
        .ok_or((StatusCode::SERVICE_UNAVAILABLE, "workspace preview is not ready".to_string()))?;
    if path.split('/').any(|segment| segment == "." || segment == "..") {
        return Err((StatusCode::BAD_REQUEST, "invalid preview path".to_string()));
    }
    nomi_sandbox::FlySpritesProvider::validate_preview_url(&preview_url)
        .map_err(|_| (StatusCode::BAD_GATEWAY, "workspace preview address is invalid".to_string()))?;
    let config = sandbox_config().await.ok_or((StatusCode::SERVICE_UNAVAILABLE, "workspace preview is unavailable".to_string()))?;
    let (api_base, api_token) = match config.backend {
        SandboxBackend::Fly { .. } => (config.api_base, config.api_key),
        _ => return Err((StatusCode::NOT_IMPLEMENTED, "authenticated workspace preview proxy is not available for this provider".to_string())),
    };
    let query = request.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
    let upstream_path = format!("/{}{}", path.trim_start_matches('/'), query);
    let method = reqwest::Method::from_bytes(request.method().as_str().as_bytes()).map_err(internal)?;
    let mut headers = reqwest::header::HeaderMap::new();
    for name in [header::ACCEPT, header::CONTENT_TYPE, header::RANGE, HeaderName::from_static("if-none-match"), HeaderName::from_static("if-modified-since")] {
        if let Some(value) = request.headers().get(&name) { headers.insert(name, value.clone()); }
    }
    let client = reqwest::Client::builder().no_proxy().build().map_err(internal)?;
    let provider = nomi_sandbox::FlySpritesProvider::new(
        nomi_sandbox::FlySpritesConfig { base_url: api_base, api_token, image: None },
        client,
    );
    let body = reqwest::Body::wrap_stream(request.into_body().into_data_stream().map_err(std::io::Error::other));
    let upstream = provider
        .preview_request(&preview_url, method, &upstream_path, headers, body)
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))?
        .send()
        .await
        .map_err(internal)?;
    let status = StatusCode::from_u16(upstream.status().as_u16()).map_err(internal)?;
    let mut response = Response::builder().status(status);
    for name in [header::CONTENT_TYPE, header::CACHE_CONTROL, header::ETAG, header::LAST_MODIFIED, header::CONTENT_RANGE, header::ACCEPT_RANGES] {
        if let Some(value) = upstream.headers().get(&name) { response = response.header(name, value); }
    }
    if let Some(location) = upstream.headers().get(header::LOCATION).and_then(|value| value.to_str().ok()) {
        if let Ok(target) = reqwest::Url::parse(location) {
            let base = reqwest::Url::parse(&preview_url).map_err(internal)?;
            if target.scheme() == "https" && target.host_str() == base.host_str() {
                response = response.header(header::LOCATION, format!("/projects/{project_id}/sandbox/preview{}", target.path()));
            }
        }
    }
    let stream = upstream.bytes_stream().map_err(std::io::Error::other);
    response.body(Body::from_stream(stream)).map_err(internal)
}

/// `GET /api/projects/:id/sandbox`
pub async fn get_sandbox(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<SandboxResponse>, ApiError> {
    load_project(&state, project_id, claims.sub).await?;
    Ok(Json(describe(&state, project_id, claims.sub).await?))
}

/// `POST /api/projects/:id/sandbox/start`: asks for the sandbox to be running. Answers 409 when
/// the project doesn't use a sandbox or the sandbox can't be used now (switch off, not in the
/// rollout, cooling down); nothing is started then.
pub async fn start_sandbox(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<SandboxResponse>, ApiError> {
    let (runtime, _) = load_project(&state, project_id, claims.sub).await?;
    let current = describe(&state, project_id, claims.sub).await?;
    if runtime != RUNTIME_SANDBOX {
        return Err((StatusCode::CONFLICT, "this project runs in the browser".to_string()));
    }
    if !current.available {
        return Err((StatusCode::CONFLICT, "the sandbox isn't available right now; the project runs in the browser".to_string()));
    }
    // Nothing to preview yet (still planned, designed or first built): nothing is started.
    if !current.preview_ready {
        return Ok(Json(current));
    }
    let mut conn = state.pool.acquire().await.map_err(internal)?;
    let provider = sandbox_config().await.map_or(SandboxBackend::Boat.name(), |c| c.backend.name());
    store::want_running(&mut conn, project_id, provider).await.map_err(internal)?;
    // A running sandbox whose preview failed: try the preview again.
    store::retry_preview(&mut conn, project_id).await.map_err(internal)?;
    drop(conn);
    Ok(Json(describe(&state, project_id, claims.sub).await?))
}

/// `POST /api/projects/:id/sandbox/stop`: asks for the sandbox to be stopped. Allowed with the
/// switch off too: stopping never starts anything.
pub async fn stop_sandbox(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<SandboxResponse>, ApiError> {
    load_project(&state, project_id, claims.sub).await?;
    let mut conn = state.pool.acquire().await.map_err(internal)?;
    store::want_stopped(&mut conn, project_id).await.map_err(internal)?;
    drop(conn);
    Ok(Json(describe(&state, project_id, claims.sub).await?))
}

#[derive(Deserialize)]
pub struct LogsQuery {
    /// How far into the log the page has read; defaults to the start.
    pub offset: Option<usize>,
}

#[derive(Serialize)]
pub struct LogsResponse {
    pub text: String,
    /// Pass this as `offset` next time to get only what came after.
    pub next_offset: usize,
}

/// `GET /api/projects/:id/sandbox/logs?offset=N`: the dev server's output from byte `offset` on.
/// An offset past the end (the log was trimmed or restarted) starts over from the beginning. The
/// output is read from the project's sandbox row, which the worker (in whichever process) writes.
pub async fn sandbox_logs(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<LogsQuery>,
) -> Result<Json<LogsResponse>, ApiError> {
    load_project(&state, project_id, claims.sub).await?;
    let log = {
        let mut conn = state.pool.acquire().await.map_err(internal)?;
        store::log_tail(&mut conn, project_id).await.map_err(internal)?
    };
    let mut from = query.offset.unwrap_or(0);
    if from > log.len() {
        from = 0;
    }
    while !log.is_char_boundary(from) {
        from += 1;
    }
    Ok(Json(LogsResponse { text: log[from..].to_string(), next_offset: log.len() }))
}

//! What the project page asks about a project's server-side sandbox: whether it can be used,
//! what it is doing, its preview address, the dev server's log, and starting or stopping it.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use crate::configuration::{sandbox_config, SandboxBackend, SandboxConfig};
use crate::sandbox_store::{self as store, Desired, State as SandboxState, Status, PHASE_IDLE};
use nomi_auth::extractor::AuthClaims;

/// The project runs in the user's browser (WebContainer).
pub const RUNTIME_BROWSER: &str = "browser";
/// The project runs in a server-side sandbox.
pub const RUNTIME_SANDBOX: &str = "sandbox";

pub const UNAVAILABLE_DISABLED: &str = "disabled";
pub const UNAVAILABLE_ROLLOUT: &str = "rollout";
pub const UNAVAILABLE_ALLOWANCE: &str = "allowance_exceeded";
pub const UNAVAILABLE_COOLING_DOWN: &str = "cooling_down";

/// What the person reads when the sandbox can't be started now.
const CANT_START: &str = "The app's environment can't start right now. Your files are saved. Try again in a few minutes.";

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
pub fn sandbox_available(config: Option<&SandboxConfig>, runtime: &str, _is_owner: bool, user_id: Uuid, status: Option<&Status>, within_allowance: bool) -> bool {
    let Some(config) = config else { return false };
    let reached = runtime == RUNTIME_SANDBOX || config.rollout.includes(user_id);
    reached && within_allowance && !status.is_some_and(cooling_down)
}

fn unavailable_reason(config: Option<&SandboxConfig>, runtime: &str, user_id: Uuid, status: Option<&Status>, within_allowance: bool) -> Option<&'static str> {
    let Some(config) = config else { return Some(UNAVAILABLE_DISABLED) };
    if runtime != RUNTIME_SANDBOX && !config.rollout.includes(user_id) {
        return Some(UNAVAILABLE_ROLLOUT);
    }
    if !within_allowance {
        return Some(UNAVAILABLE_ALLOWANCE);
    }
    if status.is_some_and(cooling_down) {
        return Some(UNAVAILABLE_COOLING_DOWN);
    }
    None
}

/// Whether the project's sandbox is up with a preview its people can look at, though its owner has
/// no minutes left for a new start. Everyone who opens the project joins it until it idles out.
fn joinable(config: Option<&SandboxConfig>, runtime: &str, status: Option<&Status>, reason: Option<&'static str>) -> bool {
    config.is_some()
        && runtime == RUNTIME_SANDBOX
        && reason == Some(UNAVAILABLE_ALLOWANCE)
        && status.is_some_and(|s| s.desired == Desired::Running && s.state == SandboxState::Running && s.preview_url.is_some())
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
    pub unavailable_reason: Option<&'static str>,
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
    let unavailable_reason = unavailable_reason(config, &runtime, user_id, status.as_ref(), within_allowance);
    Ok(Some(Availability { runtime, owner, status, available, unavailable_reason }))
}

/// `availability` for the owner, whom Koda works for, after moving a project that was made without
/// a sandbox into the one it may use now. Static sites stay as they are (see `move_in`).
pub async fn availability_for_koda(conn: &mut sqlx::PgConnection, project_id: Uuid, config: Option<&SandboxConfig>) -> Result<Option<Availability>, sqlx::Error> {
    let Some(mut found) = availability(&mut *conn, project_id, None, config).await? else { return Ok(None) };
    if found.available && found.runtime == RUNTIME_BROWSER {
        let moved = sqlx::query("UPDATE projects SET runtime = $2 WHERE id = $1 AND runtime = $3 AND stack <> 'static'")
            .bind(project_id)
            .bind(RUNTIME_SANDBOX)
            .bind(RUNTIME_BROWSER)
            .execute(&mut *conn)
            .await?;
        if moved.rows_affected() > 0 {
            tracing::info!(%project_id, "sandbox: an older project moved out of the browser for Koda");
            found.runtime = RUNTIME_SANDBOX.to_string();
        }
    }
    Ok(Some(found))
}

#[derive(Serialize)]
pub struct SandboxResponse {
    pub runtime: String,
    /// It may be used now: started, or joined while it is up (`joinable`).
    pub available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<&'static str>,
    pub state: &'static str,
    pub phase: &'static str,
    /// Only while the sandbox is running.
    pub preview_url: Option<String>,
    /// Opens the preview through Nomi (`routes::sandbox_preview`) when `preview_url` is private to
    /// the provider; without it the address is opened as it is.
    pub preview_grant: Option<String>,
    pub error: Option<String>,
    /// Whether there is a build to preview (`BuildState::ready_to_preview`). Until then the page
    /// starts neither the sandbox nor the browser's runtime.
    pub preview_ready: bool,
    pub starter: bool,
    pub preview_version: Option<i64>,
    pub preview_ok: Option<bool>,
}

/// The project's sandbox as `user_id` sees it; 404 for someone who can't open the project.
pub(super) async fn describe(state: &AppState, project_id: Uuid, user_id: Uuid) -> Result<SandboxResponse, ApiError> {
    Ok(look(state, project_id, user_id).await?.0)
}

/// `describe`, and whether the sandbox may be started or kept awake now rather than only joined.
async fn look(state: &AppState, project_id: Uuid, user_id: Uuid) -> Result<(SandboxResponse, bool), ApiError> {
    load_project(state, project_id, user_id).await?;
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
    let Availability { runtime, status, available, unavailable_reason, .. } = found.ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))?;
    let joined = joinable(config.as_ref(), &runtime, status.as_ref(), unavailable_reason);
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
    let response = SandboxResponse {
        runtime,
        available: available || joined,
        unavailable_reason: unavailable_reason.filter(|_| !joined),
        state: sandbox_state.as_str(),
        phase: status.as_ref().map_or(PHASE_IDLE, |s| s.state.phase()),
        preview_grant: preview_url
            .as_ref()
            .filter(|_| super::sandbox_preview::is_private(config.as_ref()))
            .map(|_| super::sandbox_preview::mint_grant(&state.settings_key, project_id, user_id, Utc::now().timestamp())),
        preview_url,
        error,
        preview_ready,
        starter,
        preview_version: status.as_ref().filter(|_| running).and_then(|s| s.answered_version),
        preview_ok: status.as_ref().filter(|_| running).and_then(|s| s.answered_ok),
    };
    Ok((response, available))
}

/// Moves a project made while its owner had no sandbox into one, now that a new project of theirs
/// or an opening collaborator would get it. Static sites stay as they are: they are previewed without a server.
async fn move_in(state: &AppState, project_id: Uuid, runtime: &str, owner: Uuid, viewer: Uuid) -> Result<(), ApiError> {
    if runtime != RUNTIME_BROWSER {
        return Ok(());
    }
    let owner_ready = nomi_settings::config::new_project_runtime(owner).await == RUNTIME_SANDBOX;
    let viewer_ready = viewer != owner && nomi_settings::config::new_project_runtime(viewer).await == RUNTIME_SANDBOX;
    if !owner_ready && !viewer_ready {
        return Ok(());
    }
    let moved = sqlx::query("UPDATE projects SET runtime = $2 WHERE id = $1 AND runtime = $3 AND stack <> 'static'")
        .bind(project_id)
        .bind(RUNTIME_SANDBOX)
        .bind(RUNTIME_BROWSER)
        .execute(&state.pool)
        .await
        .map_err(internal)?;
    if moved.rows_affected() > 0 {
        tracing::info!(%project_id, "sandbox: an older project moved out of the browser");
    }
    Ok(())
}

/// `GET /api/projects/:id/sandbox`: what the project page asks first, so an older project moves
/// into a sandbox here (`move_in`).
pub async fn get_sandbox(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<SandboxResponse>, ApiError> {
    let (runtime, owner) = load_project(&state, project_id, claims.sub).await?;
    move_in(&state, project_id, &runtime, owner, claims.sub).await?;
    Ok(Json(describe(&state, project_id, claims.sub).await?))
}

/// Asks the reconciler for a running sandbox with a preview. The caller has checked that it may
/// be used now (`SandboxResponse::available` and `preview_ready`).
pub(super) async fn wake(state: &AppState, project_id: Uuid) -> Result<(), sqlx::Error> {
    let provider = sandbox_config().await.map_or(SandboxBackend::Boat.name(), |c| c.backend.name());
    let mut conn = state.pool.acquire().await?;
    store::want_running(&mut conn, project_id, provider).await?;
    // A running sandbox whose preview failed: try the preview again.
    store::retry_preview(&mut conn, project_id).await
}

pub(super) async fn wake_now(state: &AppState, project_id: Uuid) -> Result<(), sqlx::Error> {
    let provider = sandbox_config().await.map_or(SandboxBackend::Boat.name(), |c| c.backend.name());
    let mut conn = state.pool.acquire().await?;
    store::wake_now(&mut conn, project_id, provider).await
}

#[derive(Deserialize, Default)]
pub struct StartQuery {
    #[serde(default)]
    pub retry: bool,
}

/// `POST /api/projects/:id/sandbox/start`: asks for the sandbox to be running. Answers 409 when
/// the project doesn't use a sandbox or the sandbox can't be used now (switch off, not in the
/// rollout, over allowance, or cooling down unless `retry=true`); nothing is started then.
pub async fn start_sandbox(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<StartQuery>,
) -> Result<Json<SandboxResponse>, ApiError> {
    let (runtime, owner) = load_project(&state, project_id, claims.sub).await?;
    move_in(&state, project_id, &runtime, owner, claims.sub).await?;
    let (current, startable) = look(&state, project_id, claims.sub).await?;
    if current.runtime != RUNTIME_SANDBOX {
        return Err((StatusCode::CONFLICT, CANT_START.to_string()));
    }
    let retry_cooldown = query.retry && current.unavailable_reason == Some(UNAVAILABLE_COOLING_DOWN);
    if !current.available && !retry_cooldown {
        return Err((StatusCode::CONFLICT, CANT_START.to_string()));
    }
    // Nothing to preview yet (still planned, designed or first built), or one that is only joined
    // while it is up: nothing is started.
    if !current.preview_ready || !startable && !retry_cooldown {
        return Ok(Json(current));
    }
    if query.retry {
        wake_now(&state, project_id).await.map_err(internal)?;
    } else {
        wake(&state, project_id).await.map_err(internal)?;
    }
    Ok(Json(describe(&state, project_id, claims.sub).await?))
}

/// `POST /api/projects/:id/sandbox/stop`: asks for the sandbox to be stopped. Allowed with the
/// switch off too: stopping never starts anything. Everyone in the project shares its one sandbox, so
/// it is left running while someone else has the project open; it idles out once they all leave.
pub async fn stop_sandbox(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<SandboxResponse>, ApiError> {
    load_project(&state, project_id, claims.sub).await?;
    let mut conn = state.pool.acquire().await.map_err(internal)?;
    if super::project_presence::someone_else_is_here(&mut conn, project_id, claims.sub).await.map_err(internal)? {
        tracing::info!(%project_id, "sandbox: left running, someone else has the project open");
    } else {
        store::want_stopped(&mut conn, project_id).await.map_err(internal)?;
        tracing::info!(%project_id, "sandbox: stop asked for by the last person here");
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration::{ReaperMode, Rollout, SandboxBackend, SandboxConfig};
    use nomi_sandbox::Size;

    fn canary_config(allowed: Uuid) -> SandboxConfig {
        SandboxConfig {
            backend: SandboxBackend::Boat,
            api_base: "https://sandbox.test".to_string(),
            api_key: "key".to_string(),
            network_policy: None,
            size: Size::Small,
            idle_stop_secs: 600,
            auto_stop_secs: 1800,
            rollout: Rollout::Allowlist(vec![allowed]),
            starts_per_minute: 10,
            starts_per_hour: 60,
            monthly_minutes_per_user: 600,
            reaper_mode: ReaperMode::DryRun,
            lanes: 4,
            warm_min: 0,
        }
    }

    #[test]
    fn non_owner_participant_uses_shared_sandbox_when_project_is_already_on_sandbox() {
        let owner = Uuid::new_v4();
        let participant = Uuid::new_v4();
        let cfg = canary_config(owner);

        assert!(
            sandbox_available(Some(&cfg), RUNTIME_SANDBOX, false, participant, None, true),
            "another participant opening a sandbox project must share the same sandbox and preview"
        );
        assert!(
            !sandbox_available(Some(&cfg), RUNTIME_BROWSER, false, participant, None, true),
            "a browser-runtime project still respects rollout for non-allowlisted users"
        );
    }
}

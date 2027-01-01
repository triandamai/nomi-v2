//! Making a project's own Relay on Shipyard: a second app, `<app>-backend`, with one environment
//! per Relay (`dev` when the project is made, `production` at its first publish), each running
//! Relay, PostgREST and, with functions, the functions runtime next to its own Postgres.
//!
//! The job is a list of steps that each check before they change anything, so it can be run
//! again after any failure (the **Try again** button) and picks up where it stopped. Its state
//! is the row in `project_relays`; the setup step it's on, or failed at, is written there too.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use nomi_relay_client::{Relay, RelayConfig, RelayError};
use nomi_settings::config;
use chrono::{DateTime, Utc};
use nomi_shipyard::manifest::{self, Images, BACKEND_SUFFIX, DEFAULT_POSTGREST_IMAGE, DEFAULT_RELAY_VERSION, secret_name, SECRET_CONTROL_KEY, SECRET_ENCRYPTION_KEY, SECRET_FUNCTIONS_SECRET, SECRET_PGRST_PASSWORD};
use nomi_shipyard::{Shipyard, ShipyardConfig};
use nomi_storage::ProjectStore;
use rand::RngCore;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::project_relays::{self, CREATING, FAILED, READY, SLEEPING, WAKING};

use crate::project_ops::ShipyardAccess;
use crate::publish_start::{keep_stopped, Stopped};
use nomi_agent_core::relay_ops::RelayPackages;
use crate::relay_ops::{SECRET_ANON_KEY, SECRET_SERVICE_KEY, SECRET_URL};

pub const DEV: &str = "dev";
pub const PRODUCTION: &str = "production";

/// Where previews run (WebContainers): the origins a dev backend answers from the browser.
pub const DEFAULT_PREVIEW_ORIGINS: [&str; 1] = [".webcontainer-api.io"];

/// How often a publish or a starting Relay is asked about, and how long each may take.
pub const POLL_EVERY: Duration = Duration::from_secs(3);
pub(crate) const PUBLISH_WAIT: Duration = Duration::from_secs(600);
const HEALTH_WAIT: Duration = Duration::from_secs(180);
const CONTROL_KEY_BYTES: usize = 32;
/// A development backend nobody has used for this long is shut down (its data stays).
pub const DEV_IDLE_AFTER: Duration = Duration::from_secs(60 * 60);
/// A Free-tier production Relay nobody has used or visited for this long is scaled to 0
/// (preserving its Postgres volume); Paid-tier production Relays stay Always-On 24/7.
pub const PROD_FREE_IDLE_AFTER: Duration = Duration::from_secs(6 * 60 * 60);
/// How often Nomi looks for idle development and Free-tier production backends.
pub const IDLE_CHECK_EVERY: Duration = Duration::from_secs(5 * 60);
/// How long a caller waits for a sleeping backend to wake before saying it's still waking.
pub const BACKEND_READY_WAIT: Duration = Duration::from_secs(120);
/// How long Koda's reads of a backend (its tables, its types) wait for a new one to finish being
/// set up: writes don't wait at all, they're sent to it once it's ready.
pub const BACKEND_SETUP_WAIT: Duration = Duration::from_secs(300);
const STEP_WAKE: &str = "waking the backend";
/// How much of an unexpected answer goes into an error.
const MAX_DETAIL_CHARS: usize = 300;

pub(crate) const STEP_IMAGES: &str = "finding Relay's images";
pub(crate) const STEP_APP: &str = "preparing the backend app";
pub(crate) const STEP_SECRETS: &str = "setting its secrets";
pub(crate) const STEP_DEPLOY: &str = "starting its database and Relay";
pub(crate) const STEP_WAIT: &str = "waiting for it to start";
pub(crate) const STEP_SETUP: &str = "setting it up";

/// What the job needs: Nomi's database, Shipyard, and the key that seals Relay's control keys.
pub struct Deps<'a> {
    pub pool: &'a PgPool,
    pub http: &'a reqwest::Client,
    pub shipyard: &'a ShipyardConfig,
    pub settings_key: &'a [u8; 32],
}

/// A step that went wrong: which, and what to tell the person.
struct Failed {
    step: &'static str,
    message: String,
}

fn fail<E: std::fmt::Display>(step: &'static str) -> impl Fn(E) -> Failed {
    move |e| Failed { step, message: e.to_string() }
}

pub(crate) fn clip(text: &str) -> String {
    text.chars().take(MAX_DETAIL_CHARS).collect()
}

/// A new control key: what Nomi calls this Relay with.
pub(crate) fn new_control_key() -> String {
    let mut bytes = [0u8; CONTROL_KEY_BYTES];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// Where Relay's images are, from admin's Configuration → Relay (or the environment). Relay's
/// and its functions runtime's repositories have no default: they're in the registry only the
/// person who runs Nomi knows.
pub async fn images(pool: &PgPool, settings_key: &[u8; 32]) -> Result<Images, String> {
    let section = config::load(pool, Some(settings_key), &config::RELAY).await.map_err(|e| e.to_string())?.with_env(|name| std::env::var(name).ok());
    let need = |field: &str| {
        section.get(field).ok_or_else(|| "Relay's images aren't set: add where they are under Admin → Configuration → Relay.".to_string())
    };
    Ok(Images {
        relay: need("relay_image")?.trim_end_matches('/').to_string(),
        functions: need("functions_image")?.trim_end_matches('/').to_string(),
        postgrest: section.get("postgrest_image").unwrap_or_else(|| DEFAULT_POSTGREST_IMAGE.to_string()),
        version: section.get("version").unwrap_or_else(|| DEFAULT_RELAY_VERSION.to_string()),
    })
}

/// The npm packages new projects use for Relay, as Admin → Configuration → Relay names them.
pub async fn packages(pool: &PgPool, settings_key: &[u8; 32]) -> RelayPackages {
    let defaults = RelayPackages::default();
    let Ok(section) = config::load(pool, Some(settings_key), &config::RELAY).await else { return defaults };
    let section = section.with_env(|name| std::env::var(name).ok());
    let pick = |field: &str, default: String| section.get(field).unwrap_or(default);
    RelayPackages {
        sdk: pick("sdk_package", defaults.sdk),
        sdk_version: pick("sdk_version", defaults.sdk_version),
        cli: pick("cli_package", defaults.cli),
        cli_version: pick("cli_version", defaults.cli_version),
    }
}

/// Whether Relay's images are set, so a backend can be made.
pub async fn images_set(pool: &PgPool, settings_key: &[u8; 32]) -> bool {
    images(pool, settings_key).await.is_ok()
}

/// The Shipyard app a project's backend lives in.
pub fn backend_app(app: &str) -> String {
    format!("{app}{BACKEND_SUFFIX}")
}

/// How long `save_settings` / `ensure_backend` retries while PostgREST or the functions runtime
/// finishes starting next to Relay.
const SETUP_RETRY_WAIT: Duration = Duration::from_secs(60);

fn active_setups() -> &'static std::sync::Mutex<std::collections::HashSet<(Uuid, String)>> {
    static ACTIVE: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<(Uuid, String)>>> = std::sync::OnceLock::new();
    ACTIVE.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
}

fn publish_notify() -> &'static tokio::sync::Notify {
    static NOTIFY: std::sync::OnceLock<tokio::sync::Notify> = std::sync::OnceLock::new();
    NOTIFY.get_or_init(tokio::sync::Notify::new)
}

struct ActiveGuard(Uuid, String);

impl ActiveGuard {
    fn enter(project_id: Uuid, env: &str) -> Self {
        let key = (project_id, env.to_string());
        if let Ok(mut set) = active_setups().lock() {
            set.insert(key.clone());
        }
        Self(key.0, key.1)
    }
}

impl Drop for ActiveGuard {
    fn drop(&mut self) {
        if let Ok(mut set) = active_setups().lock() {
            set.remove(&(self.0, self.1.clone()));
        }
    }
}

fn is_active_setup(project_id: Uuid, env: &str) -> bool {
    active_setups()
        .lock()
        .map(|set| set.contains(&(project_id, env.to_string())))
        .unwrap_or(false)
}

/// Sets up the project's `env` Relay, recording where it is and how it went. On a failure the
/// row says which step and why, and the project's admins are told. Safe to run again. Answers
/// whether it's ready.
pub async fn run(deps: &Deps<'_>, project_id: Uuid, env: &str, has_functions: bool) -> bool {
    let _guard = ActiveGuard::enter(project_id, env);
    finish_run(deps, project_id, env, set_up(deps, project_id, env, has_functions).await).await
}

async fn finish_run(deps: &Deps<'_>, project_id: Uuid, env: &str, outcome: Result<(), Failed>) -> bool {
    match outcome {
        Ok(()) => {
            if let Err(e) = project_relays::set_state(deps.pool, project_id, env, READY, None, None).await {
                tracing::error!(error = %e, %project_id, env, "couldn't mark a backend ready");
                return false;
            }
            tracing::info!(%project_id, env, "backend ready");
            true
        }
        Err(Failed { step, message }) => {
            tracing::warn!(%project_id, env, step, %message, "a backend couldn't be set up");
            if let Err(e) = project_relays::set_state(deps.pool, project_id, env, FAILED, Some(step), Some(&message)).await {
                tracing::error!(error = %e, %project_id, env, "couldn't record a backend failure");
            }
            crate::shipyard::notify_admins(deps.pool, project_id, "backend_setup_failed", &format!("It stopped while {step}: {message}.")).await;
            false
        }
    }
}

async fn at(deps: &Deps<'_>, project_id: Uuid, env: &str, step: &'static str) -> Result<(), Failed> {
    project_relays::set_state(deps.pool, project_id, env, CREATING, Some(step), None).await.map_err(fail(step))
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct AutoconfigDevDbOutcome {
    pub url: String,
    pub relay_project_id: Uuid,
    pub already_connected: bool,
}

/// Returns `true` when the project expects a database — either `projects.backend = 'relay'`
/// or its source files reference Postgres/Drizzle/Relay.
pub async fn project_needs_database(pool: &PgPool, storage: &ProjectStore, project_id: Uuid) -> bool {
    if crate::relay_ops::on_relay(pool, project_id).await.unwrap_or(false) {
        return true;
    }
    let candidate_paths: [&str; 3] = ["drizzle.config.ts", "drizzle.config.js", "package.json"];
    let fetched = futures_util::future::join_all(candidate_paths.into_iter().map(|path| async move {
        let key = nomi_agent_coding::project_file_key(project_id, path);
        match storage.get_bytes(&key).await {
            Ok(Some(bytes)) => Some((path.to_string(), bytes)),
            _ => None,
        }
    }))
    .await;
    let files: Vec<(String, Vec<u8>)> = fetched.into_iter().flatten().collect();
    if files.is_empty() {
        return false;
    }
    if manifest::detect_database(&files) != manifest::Database::None {
        return true;
    }
    files.iter().any(|(path, bytes)| {
        path == "package.json"
            && String::from_utf8_lossy(bytes).contains("@nomi-relay/")
    })
}

/// Provisions or reconnects a project's development database on the shared dev Relay instance.
/// Safe to call repeatedly (idempotent).
pub async fn autoconfig_shared_dev_db(
    pool: &PgPool,
    http: &reqwest::Client,
    settings_key: &[u8; 32],
    project_id: Uuid,
) -> Result<AutoconfigDevDbOutcome, String> {
    let shared_dev = crate::shared_dev_relay::config(pool, Some(settings_key))
        .await
        .map_err(|e| format!("failed to load shared dev Relay settings: {e}"))?
        .ok_or_else(|| {
            "Shared dev Relay isn't configured on this Nomi (Admin → Configuration → Relay)."
                .to_string()
        })?;

    let existing_stack = project_relays::stack(pool, project_id, DEV)
        .await
        .map_err(|e| format!("failed to inspect project Relay state: {e}"))?;
    let existing_relay_id: Option<Uuid> =
        sqlx::query_scalar("SELECT relay_project_id FROM projects WHERE id = $1")
            .bind(project_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("failed to load project: {e}"))?
            .flatten();

    let already_connected = existing_stack.as_ref().is_some_and(|s| {
        s.state == READY
            && s.url.as_deref().map(|u| u.trim_end_matches('/'))
                == Some(shared_dev.control_url.trim_end_matches('/'))
    }) && existing_relay_id.is_some();

    let target = crate::shipyard::load_target(pool, project_id)
        .await
        .map_err(|e| format!("failed to load project: {e}"))?
        .ok_or_else(|| "the project no longer exists".to_string())?;

    let relay = Relay::new(http, &shared_dev);
    let made = ensure_backend_with_retry(&relay, project_id, &target.name)
        .await
        .map_err(|e| format!("failed to connect project to shared dev database: {}", describe(&e)))?;

    sqlx::query("UPDATE projects SET backend = 'relay', relay_project_id = $1, updated_at = now() WHERE id = $2")
        .bind(made.id)
        .bind(project_id)
        .execute(pool)
        .await
        .map_err(|e| format!("failed to save project Relay link: {e}"))?;

    project_relays::upsert_shared_ready(
        pool,
        settings_key,
        project_id,
        DEV,
        &shared_dev.control_url,
        &shared_dev.control_key,
    )
    .await
    .map_err(|e| format!("failed to record shared dev Relay state: {e}"))?;

    if !already_connected {
        let cleared = sqlx::query(
            "UPDATE project_sandboxes SET preview_url = NULL, last_error = NULL, retry_at = NULL, updated_at = now() \
             WHERE project_id = $1 AND state = 'running' AND preview_url IS NOT NULL",
        )
        .bind(project_id)
        .execute(pool)
        .await;
        if let Ok(done) = cleared {
            if done.rows_affected() > 0 {
                let _ = sqlx::query("SELECT pg_notify('sandbox_events_channel', $1)")
                    .bind(project_id.to_string())
                    .execute(pool)
                    .await;
            }
        }
    }

    crate::project_events::changed(project_id, "relay.ready");

    Ok(AutoconfigDevDbOutcome {
        url: shared_dev.control_url,
        relay_project_id: made.id,
        already_connected,
    })
}

/// Auto-configures the shared dev database when opening a project that expects a DB
/// but isn't connected to the shared dev Relay yet. Best-effort: logs and returns `false` on error.
pub async fn maybe_autoconfig_shared_dev_db(
    pool: &PgPool,
    http: &reqwest::Client,
    settings_key: &[u8; 32],
    storage: &ProjectStore,
    project_id: Uuid,
) -> bool {
    let Ok(Some(shared_dev)) = crate::shared_dev_relay::config(pool, Some(settings_key)).await else {
        return false;
    };
    let existing_stack = project_relays::stack(pool, project_id, DEV).await.ok().flatten();
    let already_ready = existing_stack.as_ref().is_some_and(|s| {
        s.state == READY
            && s.url.as_deref().map(|u| u.trim_end_matches('/'))
                == Some(shared_dev.control_url.trim_end_matches('/'))
    });
    if already_ready {
        return false;
    }
    if !project_needs_database(pool, storage, project_id).await {
        return false;
    }
    match autoconfig_shared_dev_db(pool, http, settings_key, project_id).await {
        Ok(outcome) => {
            tracing::info!(
                %project_id,
                relay_project_id = %outcome.relay_project_id,
                "auto-configured project dev database on shared dev Relay"
            );
            true
        }
        Err(err) => {
            tracing::warn!(%project_id, error = %err, "auto-configuring shared dev database failed");
            false
        }
    }
}

async fn set_up(deps: &Deps<'_>, project_id: Uuid, env: &str, has_functions: bool) -> Result<(), Failed> {
    if env == DEV {
        if let Ok(Some(shared_dev)) = crate::shared_dev_relay::config(deps.pool, Some(deps.settings_key)).await {
            let target = crate::shipyard::load_target(deps.pool, project_id)
                .await
                .map_err(fail(STEP_SETUP))?
                .ok_or_else(|| Failed { step: STEP_SETUP, message: "the project no longer exists".to_string() })?;
            let relay = Relay::new(deps.http, &shared_dev);
            let made = ensure_backend_with_retry(&relay, project_id, &target.name)
                .await
                .map_err(|e| Failed { step: STEP_SETUP, message: describe(&e) })?;
            sqlx::query("UPDATE projects SET relay_project_id = $1, updated_at = now() WHERE id = $2")
                .bind(made.id)
                .bind(project_id)
                .execute(deps.pool)
                .await
                .map_err(fail(STEP_SETUP))?;
            project_relays::upsert_shared_ready(
                deps.pool,
                deps.settings_key,
                project_id,
                DEV,
                &shared_dev.control_url,
                &shared_dev.control_key,
            )
            .await
            .map_err(fail(STEP_SETUP))?;
            return Ok(());
        }
    }

    let client = Shipyard::new(deps.http, deps.shipyard);

    let images = match images(deps.pool, deps.settings_key).await {
        Ok(images) => images,
        Err(message) => {
            project_relays::begin(deps.pool, deps.settings_key, project_id, env, &new_control_key(), DEFAULT_RELAY_VERSION).await.map_err(fail(STEP_IMAGES))?;
            return Err(Failed { step: STEP_IMAGES, message });
        }
    };
    project_relays::begin(deps.pool, deps.settings_key, project_id, env, &new_control_key(), &images.version).await.map_err(fail(STEP_APP))?;
    at(deps, project_id, env, STEP_APP).await?;
    let target = crate::shipyard::load_target(deps.pool, project_id)
        .await
        .map_err(fail(STEP_APP))?
        .ok_or_else(|| Failed { step: STEP_APP, message: "the project no longer exists".to_string() })?;
    let app = crate::shipyard::ensure_app(deps.pool, &client, &target).await.map_err(fail(STEP_APP))?;
    let org = target.org_key();

    at(deps, project_id, env, STEP_SECRETS).await?;
    let control_key = project_relays::control_key(deps.pool, deps.settings_key, project_id, env)
        .await
        .map_err(fail(STEP_SECRETS))?
        .ok_or_else(|| Failed { step: STEP_SECRETS, message: "the backend's key is missing".to_string() })?;
    ensure_relay_secrets(&client, &org, &app, env, &control_key).await.map_err(fail(STEP_SECRETS))?;
    if !project_relays::secrets_made(deps.pool, project_id, env).await.map_err(fail(STEP_SECRETS))? {
        project_relays::mark_secrets_made(deps.pool, project_id, env).await.map_err(fail(STEP_SECRETS))?;
    }

    at(deps, project_id, env, STEP_DEPLOY).await?;
    let base_domain = crate::configuration::apps_base_domain().await;
    let manifest = manifest::relay_backend_for_app(&app, &project_id.to_string(), env, has_functions, &images.version, base_domain.as_deref());
    let source = manifest::backend_source(&images, has_functions).map_err(fail(STEP_DEPLOY))?;
    let accepted = client.publish(&org, &app, env, &manifest, Some(source)).await.map_err(fail(STEP_DEPLOY))?;

    at(deps, project_id, env, STEP_WAIT).await?;
    let url = wait_for_publish(deps.pool, &client, project_id, &org, &app, env, &accepted.publish_id, accepted.url.clone())
        .await
        .map_err(fail(STEP_WAIT))?;
    configure_deployed_relay(deps, &client, &target, &app, &org, project_id, env, &url).await
}

#[allow(clippy::too_many_arguments)]
async fn configure_deployed_relay(
    deps: &Deps<'_>,
    client: &Shipyard<'_>,
    target: &crate::shipyard::ProjectTarget,
    app: &str,
    org: &str,
    project_id: Uuid,
    env: &str,
    url: &str,
) -> Result<(), Failed> {
    project_relays::set_url(deps.pool, project_id, env, url).await.map_err(fail(STEP_WAIT))?;
    let control_key = project_relays::control_key(deps.pool, deps.settings_key, project_id, env)
        .await
        .map_err(fail(STEP_WAIT))?
        .ok_or_else(|| Failed { step: STEP_WAIT, message: "the backend's key is missing".to_string() })?;
    let config = RelayConfig::from_values(Some(url), Some(&control_key)).ok_or_else(|| Failed { step: STEP_WAIT, message: "the backend has no address".to_string() })?;
    wait_for_relay(deps.http, &config).await.map_err(fail(STEP_WAIT))?;

    at(deps, project_id, env, STEP_SETUP).await?;
    let relay = Relay::new(deps.http, &config);
    let settings = relay_settings(deps.pool, deps.settings_key, url, env).await.map_err(fail(STEP_SETUP))?;
    save_settings_with_retry(&relay, settings).await.map_err(|e| Failed { step: STEP_SETUP, message: describe(&e) })?;
    let made = ensure_backend_with_retry(&relay, project_id, &target.name).await.map_err(|e| Failed { step: STEP_SETUP, message: describe(&e) })?;
    if env == PRODUCTION {
        // The published app finds its backend through these, bound by name on every publish.
        let production = made.environment(PRODUCTION).ok_or_else(|| Failed { step: STEP_SETUP, message: "Relay answered without a production environment".to_string() })?;
        let keys = [(SECRET_URL, &production.url), (SECRET_ANON_KEY, &production.anon_key), (SECRET_SERVICE_KEY, &production.service_key)];
        for (name, value) in keys {
            client.set_secret(org, app, name, Some(value), None).await.map_err(fail(STEP_SETUP))?;
            sqlx::query(
                "INSERT INTO project_secrets (project_id, name, updated_by) VALUES ($1, $2, $3) \
                 ON CONFLICT (project_id, name) DO UPDATE SET updated_by = $3, updated_at = now()",
            )
            .bind(project_id)
            .bind(name)
            .bind(target.user_id)
            .execute(deps.pool)
            .await
            .map_err(fail(STEP_SETUP))?;
        }
    }
    let left_behind = bring_saved_secrets(deps, client, &relay, org, app, project_id, env).await.map_err(fail(STEP_SETUP))?;
    if !left_behind.is_empty() {
        tracing::warn!(%project_id, env, names = ?left_behind, "saved secrets couldn't be read back for the new backend");
        crate::shipyard::notify_admins(deps.pool, project_id, "secrets_left_behind", &left_behind.join(", ")).await;
    }
    Ok(())
}

async fn bring_saved_secrets(
    deps: &Deps<'_>,
    client: &Shipyard<'_>,
    relay: &Relay<'_>,
    org: &str,
    app: &str,
    project_id: Uuid,
    env: &str,
) -> Result<Vec<String>, String> {
    let saved: Vec<String> = sqlx::query_scalar("SELECT name FROM project_secrets WHERE project_id = $1 AND name <> ALL($2) ORDER BY name")
        .bind(project_id)
        .bind([SECRET_URL, SECRET_ANON_KEY, SECRET_SERVICE_KEY])
        .fetch_all(deps.pool)
        .await
        .map_err(|e| e.to_string())?;
    if saved.is_empty() {
        return Ok(saved);
    }
    let listed = client.list_secrets(org, app).await.unwrap_or(Value::Null);
    let mut left_behind = Vec::new();
    for name in saved {
        let value = match secret_reference(&listed, &name, env) {
            Some(reference) => client.reveal(reference).await.ok(),
            None => None,
        };
        let brought = match value {
            Some(value) => relay.put_secret(project_id, &name, Some(&value)).await.is_ok(),
            None => false,
        };
        if !brought {
            left_behind.push(name);
        }
    }
    Ok(left_behind)
}

fn secret_reference<'a>(listed: &'a Value, name: &str, env: &str) -> Option<&'a str> {
    let entries = listed.as_array().or_else(|| listed.get("secrets").and_then(Value::as_array))?;
    let named = |wanted: Option<&str>| {
        entries
            .iter()
            .find(|entry| entry.get("name").and_then(Value::as_str) == Some(name) && entry.get("environment").and_then(Value::as_str) == wanted)
            .and_then(|entry| entry.get("ref").and_then(Value::as_str))
    };
    named(Some(env)).or_else(|| named(None))
}

fn existing_secret_names(value: &Value, env: &str) -> std::collections::HashSet<String> {
    value
        .as_array()
        .or_else(|| value.get("secrets").and_then(Value::as_array))
        .into_iter()
        .flatten()
        .filter(|entry| match entry.get("environment") {
            None | Some(Value::Null) => true,
            Some(Value::String(s)) => s == env,
            _ => false,
        })
        .filter_map(|entry| entry.get("name").and_then(Value::as_str).map(str::to_string))
        .collect()
}

/// Ensures the Relay secrets exist on Shipyard for `env`, creating only missing ones so existing
/// generated keys (like the encryption key) are never rotated.
pub(crate) async fn ensure_relay_secrets(
    client: &Shipyard<'_>,
    org: &str,
    app: &str,
    env: &str,
    control_key: &str,
) -> Result<(), nomi_shipyard::ShipyardError> {
    let listed = client.list_secrets(org, app).await?;
    let existing = existing_secret_names(&listed, env);
    let control_name = secret_name(SECRET_CONTROL_KEY, env);
    if !existing.contains(&control_name) {
        client.set_secret(org, app, &control_name, Some(control_key), None).await?;
    }
    for name in [SECRET_ENCRYPTION_KEY, SECRET_PGRST_PASSWORD, SECRET_FUNCTIONS_SECRET] {
        let full = secret_name(name, env);
        if !existing.contains(&full) {
            client.generate_secret(org, app, &full, "hex32", None).await?;
        }
    }
    Ok(())
}

pub(crate) async fn save_settings_with_retry(relay: &Relay<'_>, mut settings: Value) -> Result<Value, RelayError> {
    let deadline = tokio::time::Instant::now() + SETUP_RETRY_WAIT;
    loop {
        match relay.save_settings(&settings).await {
            Ok(saved) => return Ok(saved),
            Err(RelayError::Rejected { status, code, message, details }) => {
                let mut stripped = false;
                if message.contains("shared sender") && settings.get("shared_smtp").is_some() {
                    if let Some(obj) = settings.as_object_mut() {
                        obj.remove("shared_smtp");
                        stripped = true;
                    }
                }
                if message.contains("file storage") && settings.get("storage").is_some() {
                    if let Some(obj) = settings.as_object_mut() {
                        obj.remove("storage");
                        stripped = true;
                    }
                }
                if stripped {
                    tracing::warn!(%message, "Relay backend couldn't reach optional shared SMTP/storage; saving core settings without them");
                    continue;
                }
                let transient = message.contains("PostgREST") || message.contains("functions runtime") || message.contains("database");
                if !transient || tokio::time::Instant::now() >= deadline {
                    return Err(RelayError::Rejected { status, code, message, details });
                }
            }
            Err(RelayError::Unavailable(ref message)) => {
                if tokio::time::Instant::now() >= deadline {
                    return Err(RelayError::Unavailable(message.clone()));
                }
            }
            Err(other) => return Err(other),
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
}

pub(crate) async fn ensure_backend_with_retry(
    relay: &Relay<'_>,
    project_id: Uuid,
    name: &str,
) -> Result<nomi_relay_client::Backend, RelayError> {
    let deadline = tokio::time::Instant::now() + SETUP_RETRY_WAIT;
    loop {
        match relay.ensure_backend(project_id, name).await {
            Ok(made) => return Ok(made),
            Err(RelayError::Unavailable(message)) if tokio::time::Instant::now() < deadline => {
                tracing::debug!(%project_id, %message, "waiting to ensure backend on Relay");
            }
            Err(other) => return Err(other),
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
}

pub(crate) fn describe(e: &RelayError) -> String {
    match e {
        RelayError::Rejected { message, .. } | RelayError::NotFound(message) | RelayError::Unavailable(message) | RelayError::Unauthorized(message) => clip(message),
    }
}

/// Resolves an environment's URL on Shipyard when a publish response or event didn't carry `urls`.
pub(crate) async fn resolve_env_url(client: &Shipyard<'_>, org: &str, app: &str, env: &str) -> Option<String> {
    let env_data = client.get_env(org, app, env).await.ok();
    if let Some(relay_url) = env_data
        .as_ref()
        .and_then(|d| d.get("services"))
        .and_then(Value::as_array)
        .and_then(|services| {
            services
                .iter()
                .find(|s| s.get("name").and_then(Value::as_str) == Some("relay"))
                .and_then(|s| {
                    s.get("url").and_then(Value::as_str).or_else(|| {
                        s.get("urls")
                            .and_then(Value::as_array)
                            .and_then(|u| u.first())
                            .and_then(Value::as_str)
                    })
                })
        })
        .filter(|u| !u.is_empty())
    {
        return Some(relay_url.to_string());
    }
    if let Ok(domain) = client.get_domain(org, app, env).await {
        if let Some(url) = domain.get("url").and_then(Value::as_str).filter(|u| !u.is_empty()) {
            return Some(url.to_string());
        }
    }
    let env_data = env_data?;
    env_data
        .get("url")
        .and_then(Value::as_str)
        .or_else(|| {
            env_data
                .get("last_publish")
                .and_then(|p| p.get("urls"))
                .and_then(Value::as_array)
                .and_then(|u| u.first())
                .and_then(Value::as_str)
        })
        .or_else(|| {
            env_data
                .get("services")
                .and_then(Value::as_array)
                .and_then(|services| {
                    services.iter().find_map(|s| {
                        s.get("url").and_then(Value::as_str).or_else(|| {
                            s.get("urls")
                                .and_then(Value::as_array)
                                .and_then(|u| u.first())
                                .and_then(Value::as_str)
                        })
                    })
                })
        })
        .filter(|u| !u.is_empty())
        .map(str::to_string)
}

/// Follows a publish until Shipyard says it succeeded or failed (via webhook or polling); answers
/// the environment's address.
#[allow(clippy::too_many_arguments)]
async fn wait_for_publish(
    pool: &PgPool,
    client: &Shipyard<'_>,
    project_id: Uuid,
    org: &str,
    app: &str,
    env: &str,
    publish_id: &str,
    accepted_url: Option<String>,
) -> Result<String, String> {
    let deadline = tokio::time::Instant::now() + PUBLISH_WAIT;
    loop {
        if let Ok(Some(stack)) = project_relays::stack(pool, project_id, env).await {
            if let Some(url) = stack.url.filter(|u| !u.is_empty()) {
                return Ok(url);
            }
            if stack.state == FAILED {
                return Err(stack.error.unwrap_or_else(|| "Shipyard stopped the deploy".to_string()));
            }
        }
        match client.get_publish(org, app, env, publish_id).await {
            Ok(publish) => match publish.get("status").and_then(Value::as_str).unwrap_or("running") {
                "succeeded" => {
                    let mut url = publish
                        .get("urls")
                        .and_then(Value::as_array)
                        .and_then(|urls| urls.first())
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .or_else(|| accepted_url.clone());
                    if url.is_none() {
                        url = resolve_env_url(client, org, app, env).await;
                    }
                    return url.ok_or_else(|| "Shipyard gave the backend no address".to_string());
                }
                "failed" => {
                    let why = match publish.get("error") {
                        Some(Value::String(s)) => s.clone(),
                        Some(Value::Null) | None => "Shipyard didn't say why".to_string(),
                        Some(other) => other.to_string(),
                    };
                    return Err(format!("Shipyard stopped the deploy: {}", clip(&why)));
                }
                _ => {}
            },
            // On Shipyard, an environment doesn't exist until its first deploy creates it, so
            // asking for the publish while the environment is still being provisioned can return
            // 404 NotFound or a transient Unavailable; keep waiting for it or for the webhook.
            Err(nomi_shipyard::ShipyardError::NotFound(_) | nomi_shipyard::ShipyardError::Unavailable(_)) => {
                tracing::debug!(%project_id, app, env, publish_id, "publish not visible yet on Shipyard; waiting");
            }
            Err(e) => return Err(e.to_string()),
        }
        if tokio::time::Instant::now() >= deadline {
            return Err("it took longer than ten minutes to start".to_string());
        }
        let notified = publish_notify().notified();
        tokio::select! {
            _ = tokio::time::sleep(POLL_EVERY) => {}
            _ = notified => {}
        }
    }
}

/// Records the URL or failure from a Shipyard `publish.succeeded` / `publish.failed` event for
/// `<app>-backend` and wakes any running [`wait_for_publish`].
pub async fn record_publish_event(
    pool: &PgPool,
    client: Option<&Shipyard<'_>>,
    project_id: Uuid,
    event: &crate::shipyard::Event,
) {
    let env = event.environment.as_deref().unwrap_or(DEV);
    match event.kind.as_str() {
        "publish.succeeded" => {
            let mut url = event
                .data
                .get("urls")
                .and_then(Value::as_array)
                .and_then(|u| u.first())
                .and_then(Value::as_str)
                .filter(|u| !u.is_empty())
                .map(str::to_string);
            if url.is_none() {
                if let (Some(client), Some(event_app)) = (client, event.app.as_deref()) {
                    if let Ok(Some(target)) = crate::shipyard::load_target(pool, project_id).await {
                        url = resolve_env_url(client, &target.org_key(), event_app, env).await;
                    }
                }
            }
            if let Some(url) = url {
                let _ = project_relays::set_url(pool, project_id, env, &url).await;
            }
            publish_notify().notify_waiters();
        }
        "publish.failed" => {
            let why = crate::shipyard::error_text(&event.data).unwrap_or_else(|| "Shipyard didn't say why".to_string());
            if matches!(project_relays::stack(pool, project_id, env).await, Ok(Some(stack)) if stack.state != READY) {
                let message = format!("Shipyard stopped the deploy: {}", clip(&why));
                let _ = project_relays::set_state(pool, project_id, env, FAILED, Some(STEP_WAIT), Some(&message)).await;
            }
            publish_notify().notify_waiters();
        }
        _ => {}
    }
}

/// When Shipyard delivers `publish.succeeded` for `<app>-backend` and no in-process [`run`] is
/// actively waiting on it (for instance, polling failed earlier or Nomi restarted while Shipyard
/// was building), finishes configuring the Relay backend and syncing `nomi/` files.
pub async fn finish_on_event(
    pool: &PgPool,
    http: &reqwest::Client,
    shipyard: &ShipyardConfig,
    settings_key: &[u8; 32],
    project_storage: Option<ProjectStore>,
    project_id: Uuid,
    event: &crate::shipyard::Event,
) {
    if event.kind != "publish.succeeded" {
        return;
    }
    if !crate::shipyard::is_backend_event(pool, project_id, event).await.unwrap_or(false) {
        return;
    }
    let env = event.environment.as_deref().unwrap_or(DEV);
    if is_active_setup(project_id, env) {
        return;
    }
    let Ok(Some(stack)) = project_relays::stack(pool, project_id, env).await else {
        return;
    };
    if stack.state == READY {
        return;
    }
    let _guard = ActiveGuard::enter(project_id, env);
    let deps = Deps { pool, http, shipyard, settings_key };
    let outcome = async {
        at(&deps, project_id, env, STEP_WAIT).await?;
        let client = Shipyard::new(http, shipyard);
        let target = crate::shipyard::load_target(pool, project_id)
            .await
            .map_err(fail(STEP_WAIT))?
            .ok_or_else(|| Failed { step: STEP_WAIT, message: "the project no longer exists".to_string() })?;
        let app = target
            .shipyard_app
            .clone()
            .ok_or_else(|| Failed { step: STEP_WAIT, message: "the project has no app on Shipyard".to_string() })?;
        let org = target.org_key();
        let event_app = event.app.as_deref().unwrap_or(&app);
        let url = stack
            .url
            .filter(|u| !u.is_empty())
            .or_else(|| {
                event
                    .data
                    .get("urls")
                    .and_then(Value::as_array)
                    .and_then(|u| u.first())
                    .and_then(Value::as_str)
                    .filter(|u| !u.is_empty())
                    .map(str::to_string)
            });
        let url = match url {
            Some(url) => url,
            None => resolve_env_url(&client, &org, event_app, env)
                .await
                .ok_or_else(|| Failed { step: STEP_WAIT, message: "Shipyard gave the backend no address".to_string() })?,
        };
        configure_deployed_relay(&deps, &client, &target, &app, &org, project_id, env, &url).await
    }
    .await;
    if finish_run(&deps, project_id, env, outcome).await && env == DEV {
        if let Some(storage) = project_storage {
            send_project_files(pool.clone(), http.clone(), shipyard.clone(), *settings_key, storage, project_id).await;
        }
    }
}

/// Waits until the new Relay answers its health check.
pub(crate) async fn wait_for_relay(http: &reqwest::Client, config: &RelayConfig) -> Result<(), String> {
    let deadline = tokio::time::Instant::now() + HEALTH_WAIT;
    let url = format!("{}/health", config.control_url);
    loop {
        if http.get(&url).timeout(POLL_EVERY).send().await.map(|r| r.status().is_success()).unwrap_or(false) {
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            return Err("Relay didn't answer after it started".to_string());
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
}

const ORIGIN_SYNC_TIMEOUT: Duration = Duration::from_secs(10);
static SYNCED_DEV_ORIGINS: LazyLock<Mutex<HashSet<(String, String)>>> = LazyLock::new(Default::default);
static SYNCED_PROJECT_ORIGINS: LazyLock<Mutex<HashSet<(Uuid, String)>>> = LazyLock::new(Default::default);

fn push_unique(out: &mut Vec<String>, value: String) {
    if !out.contains(&value) {
        out.push(value);
    }
}

pub(crate) fn normalize_preview_suffix(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    let without_port = match trimmed.rsplit_once(':') {
        Some((before, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => before,
        _ => trimmed.as_str(),
    };
    if without_port.is_empty() || !(without_port.starts_with('-') || without_port.starts_with('.')) {
        return None;
    }
    if !without_port.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-') {
        return None;
    }
    if without_port == ".localhost" {
        return Some(without_port.to_string());
    }
    if !without_port[1..].contains('.') || without_port.contains("..") || without_port.ends_with('.') || without_port.ends_with('-') {
        return None;
    }
    Some(without_port.to_string())
}

fn base_domain_from_app_url(app_url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(app_url.trim()).ok()?;
    let host = parsed.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host == "localhost" || host.ends_with(".localhost") || host.parse::<std::net::IpAddr>().is_ok() {
        return None;
    }
    let (_, rest) = host.split_once('.')?;
    if rest.contains('.') {
        Some(rest.to_string())
    } else {
        Some(host)
    }
}

pub(crate) fn preview_host_suffix_from_app_url(app_url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(app_url.trim()).ok()?;
    let host = parsed.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    if host == "localhost" || host.ends_with(".localhost") {
        return Some(".localhost".to_string());
    }
    if host.parse::<std::net::IpAddr>().is_ok() {
        return None;
    }
    let (first, rest) = host.split_once('.')?;
    if rest.contains('.') {
        if first == "app" || first == "api" {
            Some(format!("-preview.{rest}"))
        } else if let Some(env) = first.strip_prefix("app-").or_else(|| first.strip_prefix("api-")).filter(|e| !e.is_empty()) {
            Some(format!("-preview-{env}.{rest}"))
        } else if first == "staging" {
            Some(format!("-preview-staging.{rest}"))
        } else {
            Some(format!("-preview.{rest}"))
        }
    } else {
        Some(format!("-preview.{host}"))
    }
}

pub(crate) fn validated_observed_preview_suffix(
    project_id: Uuid,
    header_url: &str,
    explicit_suffix: Option<&str>,
    app_url: Option<&str>,
) -> Option<String> {
    let parsed = reqwest::Url::parse(header_url.trim()).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let host = parsed.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    let project_prefix = project_id.simple().to_string();
    let rest = host.strip_prefix(&project_prefix)?;
    let suffix = normalize_preview_suffix(rest)?;
    if explicit_suffix.and_then(normalize_preview_suffix).as_deref() == Some(suffix.as_str()) {
        return Some(suffix);
    }
    if suffix == ".localhost" {
        return Some(suffix);
    }
    let base = app_url.and_then(base_domain_from_app_url)?;
    let tail = format!(".{base}");
    let prefix = suffix.strip_suffix(&tail)?;
    if prefix.starts_with("-preview") || prefix.starts_with(".preview") {
        Some(suffix)
    } else {
        None
    }
}

pub(crate) fn sandbox_preview_origins(
    sandbox: &config::Section,
    hosting: &config::Section,
    explicit_suffix: Option<&str>,
    app_url: Option<&str>,
) -> Vec<String> {
    let mut origins = Vec::new();
    if let Some(suffix) = explicit_suffix.and_then(normalize_preview_suffix) {
        push_unique(&mut origins, suffix);
    }
    if config::sandbox_setup(sandbox) == config::SandboxSetup::Ready {
        match config::sandbox_provider(sandbox) {
            config::SandboxProvider::Fly => {
                push_unique(&mut origins, ".sprites.app".to_string());
                if let Some(derived) = app_url.and_then(preview_host_suffix_from_app_url) {
                    push_unique(&mut origins, derived);
                }
            }
            config::SandboxProvider::Boat => {
                push_unique(&mut origins, ".on.boat.dev".to_string());
            }
        }
    }
    if let Some(domain) = hosting.get("share_domain").filter(|d| !d.trim().is_empty()) {
        let candidate = format!(".{}", domain.trim().trim_start_matches('.').to_ascii_lowercase());
        if let Some(normalized) = normalize_preview_suffix(&candidate) {
            push_unique(&mut origins, normalized);
        }
    }
    origins
}

pub(crate) fn is_project_origin_synced(project_id: Uuid, suffix: &str) -> bool {
    let Some(normalized) = normalize_preview_suffix(suffix) else { return false };
    SYNCED_PROJECT_ORIGINS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .contains(&(project_id, normalized))
}

pub async fn ensure_dev_preview_origins(
    http: &reqwest::Client,
    config: &RelayConfig,
    extra_origins: &[String],
) -> bool {
    let mut normalized = Vec::new();
    for raw in extra_origins {
        if let Some(suffix) = normalize_preview_suffix(raw) {
            push_unique(&mut normalized, suffix);
        }
    }
    if normalized.is_empty() {
        return true;
    }
    let missing: Vec<String> = {
        let synced = SYNCED_DEV_ORIGINS.lock().unwrap_or_else(|e| e.into_inner());
        normalized
            .iter()
            .filter(|s| !synced.contains(&(config.control_url.clone(), (*s).clone())))
            .cloned()
            .collect()
    };
    if missing.is_empty() {
        return true;
    }
    let relay = Relay::new(http, config);
    let result = tokio::time::timeout(ORIGIN_SYNC_TIMEOUT, async {
        let view = relay.settings().await?;
        if view.get("configured").and_then(Value::as_bool) != Some(true) {
            return Err(RelayError::Unavailable("Relay isn't configured yet".to_string()));
        }
        let public_domain = view
            .get("public_domain")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| RelayError::Unavailable("Relay has no public_domain".to_string()))?;
        let postgrest_dev_url = view.get("postgrest_dev_url").and_then(Value::as_str).unwrap_or_default();
        let postgrest_production_url = view.get("postgrest_production_url").and_then(Value::as_str).unwrap_or_default();
        let existing: Vec<String> = view
            .get("preview_origins")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        let mut merged = existing.clone();
        for suffix in &missing {
            if !merged.iter().any(|entry| entry.trim().eq_ignore_ascii_case(suffix)) {
                merged.push(suffix.clone());
            }
        }
        if merged.len() > existing.len() {
            let payload = json!({
                "public_domain": public_domain,
                "postgrest_dev_url": postgrest_dev_url,
                "postgrest_production_url": postgrest_production_url,
                "preview_origins": merged,
            });
            relay.save_settings(&payload).await?;
            tracing::info!(control_url = %config.control_url, added = ?missing, "synced dev Relay preview origins");
        }
        Ok::<(), RelayError>(())
    })
    .await;
    match result {
        Ok(Ok(())) => {
            let mut synced = SYNCED_DEV_ORIGINS.lock().unwrap_or_else(|e| e.into_inner());
            for suffix in normalized {
                synced.insert((config.control_url.clone(), suffix));
            }
            true
        }
        Ok(Err(e)) => {
            tracing::warn!(control_url = %config.control_url, error = %e, "couldn't sync dev Relay preview origins");
            false
        }
        Err(_) => {
            tracing::warn!(control_url = %config.control_url, "timed out syncing dev Relay preview origins");
            false
        }
    }
}

pub async fn sync_dev_preview_origins_for_project(
    pool: &PgPool,
    http: &reqwest::Client,
    settings_key: Option<&[u8; 32]>,
    relay_override: Option<&RelayConfig>,
    project_id: Uuid,
    observed_suffix: Option<&str>,
) {
    if !crate::relay_ops::on_relay(pool, project_id).await.unwrap_or(false) {
        return;
    }
    let env_var = |name: &str| std::env::var(name).ok();
    let sandbox = config::load(pool, settings_key, &config::SANDBOX).await.map(|s| s.with_env(env_var)).unwrap_or_default();
    let hosting = config::load(pool, settings_key, &config::HOSTING).await.map(|s| s.with_env(env_var)).unwrap_or_default();
    let mut origins = sandbox_preview_origins(
        &sandbox,
        &hosting,
        env_var("PREVIEW_HOST_SUFFIX").as_deref(),
        crate::public_url::app_url().as_deref(),
    );
    let observed = observed_suffix.and_then(normalize_preview_suffix);
    if let Some(suffix) = &observed {
        push_unique(&mut origins, suffix.clone());
    }
    if origins.is_empty() {
        return;
    }
    let cfg = match relay_override {
        Some(cfg) => Some(cfg.clone()),
        None => crate::project_relays::for_request(pool, settings_key, project_id, DEV).await.ok().flatten(),
    };
    let Some(cfg) = cfg else { return };
    if ensure_dev_preview_origins(http, &cfg, &origins).await {
        if let Some(suffix) = observed {
            SYNCED_PROJECT_ORIGINS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert((project_id, suffix));
        }
    }
}

pub async fn refresh_shared_dev_origins(pool: &PgPool, http: &reqwest::Client, settings_key: Option<&[u8; 32]>) {
    let env_var = |name: &str| std::env::var(name).ok();
    let Ok(sandbox) = config::load(pool, settings_key, &config::SANDBOX).await.map(|s| s.with_env(env_var)) else {
        return;
    };
    let Ok(hosting) = config::load(pool, settings_key, &config::HOSTING).await.map(|s| s.with_env(env_var)) else {
        return;
    };
    let origins = sandbox_preview_origins(
        &sandbox,
        &hosting,
        env_var("PREVIEW_HOST_SUFFIX").as_deref(),
        crate::public_url::app_url().as_deref(),
    );
    if origins.is_empty() {
        return;
    }
    let shared = match crate::shared_dev_relay::config(pool, settings_key).await {
        Ok(Some(cfg)) => Some(cfg),
        _ => crate::relay_connection::load(pool, settings_key).await,
    };
    if let Some(cfg) = shared {
        SYNCED_DEV_ORIGINS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|(url, _)| url != &cfg.control_url);
        ensure_dev_preview_origins(http, &cfg, &origins).await;
    }
}

/// What Relay is told about itself: its own address, who may call it from a browser, and the
/// sign-in code sender and file storage from Nomi's Configuration, when those are set.
pub(crate) async fn relay_settings(pool: &PgPool, settings_key: &[u8; 32], url: &str, env: &str) -> Result<Value, String> {
    let host = reqwest::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_string)).ok_or_else(|| format!("{url} isn't an address"))?;
    let env_var = |name: &str| std::env::var(name).ok();
    let hosting = config::load(pool, Some(settings_key), &config::HOSTING)
        .await
        .map_err(|e| e.to_string())?
        .with_env(env_var);
    let domains = config::load(pool, Some(settings_key), &config::DOMAINS)
        .await
        .map_err(|e| e.to_string())?
        .with_env(env_var);
    let mut origins: Vec<String> = if env == DEV {
        DEFAULT_PREVIEW_ORIGINS.iter().map(|s| (*s).to_string()).collect()
    } else {
        Vec::new()
    };
    if env == DEV {
        let sandbox = config::load(pool, Some(settings_key), &config::SANDBOX)
            .await
            .map_err(|e| e.to_string())?
            .with_env(env_var);
        for origin in sandbox_preview_origins(
            &sandbox,
            &hosting,
            env_var("PREVIEW_HOST_SUFFIX").as_deref(),
            crate::public_url::app_url().as_deref(),
        ) {
            push_unique(&mut origins, origin);
        }
    }
    match config::hosting_provider(&hosting) {
        // An app on Cloud Run is under the same domain, or at Google's address without one.
        config::HostingProvider::CloudRun => {
            origins.push(domains.get("apps_base_domain").filter(|b| !b.is_empty()).map_or(".run.app".to_string(), |base| format!(".{base}")));
        }
        config::HostingProvider::Cloudflare => {
            if let Some(base) = domains.get("apps_base_domain").filter(|b| !b.is_empty()) {
                let dot_base = format!(".{base}");
                if !origins.contains(&dot_base) {
                    origins.push(dot_base);
                }
            }
        }
        config::HostingProvider::Fly => {
            let dot_fly = ".fly.dev".to_string();
            if !origins.contains(&dot_fly) {
                origins.push(dot_fly);
            }
        }
        config::HostingProvider::Shipyard => {}
    }
    let mut settings = json!({
        "public_domain": host,
        "postgrest_dev_url": "",
        "postgrest_production_url": "",
        "preview_origins": origins,
    });
    let smtp = config::load(pool, Some(settings_key), &config::SMTP).await.map_err(|e| e.to_string())?.with_env(env_var);
    if let (Some(host), Some(from)) = (smtp.get("host"), smtp.get("from")) {
        settings["shared_smtp"] = json!({
            "host": host,
            "port": smtp.number("port").unwrap_or(587),
            "user": smtp.get("username").unwrap_or_default(),
            "password": smtp.get("password").unwrap_or_default(),
            "from": from,
            "security": smtp.get("security").unwrap_or_default(),
        });
    }
    let storage = config::load(pool, Some(settings_key), &config::STORAGE).await.map_err(|e| e.to_string())?.with_env(env_var);
    if let (Some(bucket), Some(key), Some(secret)) = (storage.get("bucket"), storage.get("access_key_id"), storage.get("secret_access_key")) {
        settings["storage"] = json!({
            "endpoint": storage.get("endpoint_url").unwrap_or_default(),
            "region": storage.get("region").unwrap_or_default(),
            "bucket": bucket,
            "access_key_id": key,
            "secret_access_key": secret,
            // Self-hosted S3 stores (an endpoint is set) serve `endpoint/bucket/key`.
            "path_style": storage.get("endpoint_url").is_some(),
        });
    }
    Ok(settings)
}

/// Lets a page at `origin` call the Relay these settings are for.
pub(crate) fn allow_origin(settings: &mut Value, origin: &str) {
    if let Some(origins) = settings.get_mut("preview_origins").and_then(Value::as_array_mut) {
        let host = origin.trim_start_matches("https://");
        if !origins.iter().any(|known| known == origin || known == host) {
            origins.push(json!(origin));
        }
    }
}

/// The custom domains of every project whose live backend is the Relay at `url`: saving its
/// settings replaces them, so one project's alone would shut the others out.
pub(crate) async fn verified_domains_on(pool: &PgPool, url: &str) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT d.hostname FROM project_domains d JOIN project_relays r ON r.project_id = d.project_id AND r.env = 'production' \
         WHERE r.url = $1 AND d.verified_at IS NOT NULL ORDER BY d.hostname",
    )
    .bind(url)
    .fetch_all(pool)
    .await
}

/// Refreshes a project's production Relay `preview_origins` so browser traffic from
/// `https://<slug>.<apps_base_domain>` and any verified custom domains (`project_domains`) can call
/// `<app>-backend` across origins when the web app runs on Cloudflare.
pub async fn refresh_production_origins(
    pool: &PgPool,
    http: &reqwest::Client,
    settings_key: &[u8; 32],
    project_id: Uuid,
) {
    let Ok(Some(stack)) = project_relays::stack(pool, project_id, PRODUCTION).await else {
        return;
    };
    let Some(url) = stack.url.filter(|u| !u.is_empty()) else {
        return;
    };
    let Ok(Some(control_key)) = project_relays::control_key(pool, settings_key, project_id, PRODUCTION).await else {
        return;
    };
    let Some(relay_cfg) = RelayConfig::from_values(Some(&url), Some(&control_key)) else {
        return;
    };
    let settings = match crate::shared_production_relay::settings_at(pool, settings_key, &url).await {
        Ok(None) => relay_settings(pool, settings_key, &url, PRODUCTION).await,
        shared => shared.map(Option::unwrap_or_default),
    };
    let Ok(mut settings) = settings else {
        return;
    };
    for host in verified_domains_on(pool, &url).await.unwrap_or_default() {
        allow_origin(&mut settings, &format!("https://{host}"));
    }
    let relay = Relay::new(http, &relay_cfg);
    if let Err(e) = save_settings_with_retry(&relay, settings).await {
        tracing::warn!(%project_id, error = ?e, "failed to refresh production Relay CORS origins");
    }
}

/// Starts the job for the project's `env` Relay in the background: records it as being made first,
/// so a call a moment later hears "still being set up" instead of reaching the shared Relay. A
/// development backend then gets what Koda wrote under `nomi/` while it was being made.
#[allow(clippy::too_many_arguments)]
pub async fn start(
    pool: PgPool,
    http: reqwest::Client,
    shipyard: ShipyardConfig,
    settings_key: [u8; 32],
    project_storage: ProjectStore,
    project_id: Uuid,
    env: &'static str,
    has_functions: bool,
) -> Result<(), String> {
    project_relays::begin(&pool, &settings_key, project_id, env, &new_control_key(), DEFAULT_RELAY_VERSION).await?;
    tokio::spawn(async move {
        let ready = run(&Deps { pool: &pool, http: &http, shipyard: &shipyard, settings_key: &settings_key }, project_id, env, has_functions).await;
        if ready && env == DEV {
            send_project_files(pool, http, shipyard, settings_key, project_storage, project_id).await;
        }
    });
    Ok(())
}

/// Sends the project's `nomi/` (migrations, `backend.json`, functions) to its development backend,
/// as its owner. What fails stays for Koda: his next write there applies the migrations again
/// and says what's wrong.
async fn send_project_files(pool: PgPool, http: reqwest::Client, shipyard: ShipyardConfig, settings_key: [u8; 32], project_storage: ProjectStore, project_id: Uuid) {
    let owner: Option<Uuid> = match sqlx::query_scalar("SELECT user_id FROM projects WHERE id = $1").bind(project_id).fetch_optional(&pool).await {
        Ok(owner) => owner,
        Err(e) => {
            tracing::warn!(error = %e, %project_id, "couldn't read a project to send its files to its backend");
            return;
        }
    };
    let Some(owner) = owner else { return };
    let ops = crate::relay_ops::ServerRelayOps::stored(pool.clone(), http, Some(settings_key), RelayConfig::from_env()).with_shipyard(project_storage.clone(), shipyard);
    match nomi_agent_coding::relay::sync_to_dev(&pool, &project_storage, &ops, owner, project_id).await {
        Ok(said) => tracing::info!(%project_id, said = %said.join(" | "), "sent the project's nomi/ files to its new backend"),
        Err(e) => tracing::warn!(error = %e, %project_id, "couldn't send the project's nomi/ files to its new backend"),
    }
}

/// The org and app a project's Relay lives in on Shipyard.
async fn backend_target(pool: &PgPool, project_id: Uuid) -> Result<(String, String), String> {
    let target = crate::shipyard::load_target(pool, project_id).await.map_err(|e| e.to_string())?.ok_or("the project no longer exists")?;
    let app = target.shipyard_app.clone().ok_or("the project has no app on Shipyard")?;
    Ok((target.org_key(), app))
}

/// Whether a plan is Paid (Always-On 24/7 production Relay) rather than Free (auto-sleep on idle).
pub fn is_paid_plan(plan: &nomi_usage::plans::PlanRow) -> bool {
    plan.price_idr.is_some_and(|price| price > 0)
}

/// Shuts down the development backends nobody has used for `idle_after`: every service scaled to
/// nothing, the database's data kept. Skips projects backed by the shared multi-tenant dev Relay.
/// Answers how many it stopped. A Shipyard that can't scale yet (`NotFound`) leaves them all running.
pub async fn sleep_idle(deps: &Deps<'_>, idle_after: Duration) -> Result<usize, String> {
    let client = Shipyard::new(deps.http, deps.shipyard);
    let shared_url = crate::shared_dev_relay::shared_url(deps.pool, Some(deps.settings_key)).await;
    let mut stopped = 0;
    for project_id in project_relays::idle_dev(deps.pool, idle_after.as_secs() as i64).await? {
        if let Some(ref shared) = shared_url {
            if let Ok(Some(stack)) = project_relays::stack(deps.pool, project_id, DEV).await {
                if stack.url.as_deref() == Some(shared.as_str()) {
                    continue;
                }
            }
        }
        let Ok((org, backend)) = backend_target(deps.pool, project_id).await else {
            continue;
        };
        match client.scale_env(&org, &backend, DEV, 0).await {
            Ok(_) => {
                project_relays::set_state(deps.pool, project_id, DEV, SLEEPING, None, None).await?;
                stopped += 1;
                tracing::info!(%project_id, "an idle development backend was shut down");
            }
            Err(nomi_shipyard::ShipyardError::NotFound(_)) => {
                return Err("Shipyard can't scale an environment yet, so idle backends keep running".to_string());
            }
            Err(e) => tracing::warn!(error = ?e, %project_id, "couldn't shut down an idle development backend"),
        }
    }
    Ok(stopped)
}

/// Scales idle Free-tier `production` Relays to 0 replicas (preserving their Postgres volume) so
/// Shipyard VPS RAM is reserved for active apps; Paid-tier `production` Relays stay Always-On 24/7.
pub async fn sleep_idle_free_production(deps: &Deps<'_>, idle_after: Duration) -> Result<usize, String> {
    let client = Shipyard::new(deps.http, deps.shipyard);
    let mut stopped = 0;
    for (project_id, owner_id) in project_relays::idle_production(deps.pool, idle_after.as_secs() as i64).await? {
        let sub = match nomi_usage::plans::subscription_for(deps.pool, owner_id).await {
            Ok(sub) => sub,
            Err(e) => {
                tracing::warn!(error = %e, %project_id, %owner_id, "couldn't check owner plan for production Relay sleep policy");
                continue;
            }
        };
        if is_paid_plan(&sub.plan) {
            continue;
        }
        let Ok((org, backend)) = backend_target(deps.pool, project_id).await else {
            continue;
        };
        match client.scale_env(&org, &backend, PRODUCTION, 0).await {
            Ok(_) => {
                project_relays::set_state(deps.pool, project_id, PRODUCTION, SLEEPING, None, None).await?;
                stopped += 1;
                tracing::info!(%project_id, "an idle Free-tier production Relay was scaled to sleep");
            }
            Err(nomi_shipyard::ShipyardError::NotFound(_)) => {
                return Err("Shipyard can't scale an environment yet, so idle production backends keep running".to_string());
            }
            Err(e) => tracing::warn!(error = ?e, %project_id, "couldn't sleep an idle Free-tier production Relay"),
        }
    }
    Ok(stopped)
}

/// Checks for idle development and Free-tier production backends every `IDLE_CHECK_EVERY`, for as
/// long as Nomi runs.
pub async fn sleep_loop(pool: PgPool, http: reqwest::Client, shipyard: ShipyardConfig, settings_key: [u8; 32]) {
    let mut said_so = false;
    loop {
        tokio::time::sleep(IDLE_CHECK_EVERY).await;
        let deps = Deps { pool: &pool, http: &http, shipyard: &shipyard, settings_key: &settings_key };
        match sleep_idle(&deps, DEV_IDLE_AFTER).await {
            Ok(_) => said_so = false,
            // Said once, not every five minutes, until it works.
            Err(e) if !said_so => {
                tracing::warn!(error = %e, "idle development backends weren't shut down");
                said_so = true;
            }
            Err(_) => {}
        }
        if let Err(e) = sleep_idle_free_production(&deps, PROD_FREE_IDLE_AFTER).await {
            tracing::debug!(error = %e, "idle Free-tier production Relay sweep skipped");
        }
    }
}

/// Starts a sleeping backend for `env` and waits for Relay to answer again. Only the caller that
/// wins the claim does the work; the rest just see `waking`.
async fn wake_env(deps: &Deps<'_>, project_id: Uuid, env: &str) {
    let started = async {
        let (org, backend) = backend_target(deps.pool, project_id).await?;
        let client = Shipyard::new(deps.http, deps.shipyard);
        client.scale_env(&org, &backend, env, 1).await.map_err(|e| e.to_string())?;
        let stack = project_relays::stack(deps.pool, project_id, env).await?.ok_or("the backend is gone")?;
        let control_key = project_relays::control_key(deps.pool, deps.settings_key, project_id, env).await?.ok_or("the backend's key is missing")?;
        let config = RelayConfig::from_values(stack.url.as_deref(), Some(&control_key)).ok_or("the backend has no address")?;
        wait_for_relay(deps.http, &config).await
    }
    .await;
    let outcome = match started {
        Ok(()) => project_relays::set_state(deps.pool, project_id, env, READY, None, None).await,
        Err(message) => project_relays::set_state(deps.pool, project_id, env, FAILED, Some(STEP_WAKE), Some(&message)).await,
    };
    if let Err(e) = outcome {
        tracing::error!(error = %e, %project_id, env, "couldn't record a backend waking");
    }
}

/// Wakes the project's development backend if it's asleep, without waiting: the Relay sheet and
/// the preview show it waking.
pub fn wake_in_background(pool: PgPool, http: reqwest::Client, shipyard: ShipyardConfig, settings_key: [u8; 32], project_id: Uuid) {
    tokio::spawn(async move {
        if matches!(project_relays::claim_wake(&pool, project_id, DEV).await, Ok(true)) {
            wake_env(&Deps { pool: &pool, http: &http, shipyard: &shipyard, settings_key: &settings_key }, project_id, DEV).await;
        }
    });
}

/// Wakes the project's development backend if it's asleep and waits, up to `BACKEND_READY_WAIT`,
/// until it's ready (also while it's still being set up): for callers that can't show "waking"
/// (Koda's tools, the preview). `Ok` when it's ready
/// or has no sleeping backend; the reason in words otherwise.
pub async fn ensure_awake(deps: &Deps<'_>, project_id: Uuid) -> Result<(), String> {
    wait_until_ready_env(deps, project_id, DEV, BACKEND_READY_WAIT).await
}

/// Wakes a sleeping `env` (`dev` or Free-tier `production`) Relay and waits up to `BACKEND_READY_WAIT`.
pub async fn ensure_awake_env(deps: &Deps<'_>, project_id: Uuid, env: &str) -> Result<(), String> {
    wait_until_ready_env(deps, project_id, env, BACKEND_READY_WAIT).await
}

/// `ensure_awake`, waiting up to `wait`.
pub async fn wait_until_ready(deps: &Deps<'_>, project_id: Uuid, wait: Duration) -> Result<(), String> {
    wait_until_ready_env(deps, project_id, DEV, wait).await
}

async fn wait_until_ready_env(deps: &Deps<'_>, project_id: Uuid, env: &str, wait: Duration) -> Result<(), String> {
    if project_relays::claim_wake(deps.pool, project_id, env).await? {
        wake_env(deps, project_id, env).await;
    }
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        match project_relays::stack(deps.pool, project_id, env).await? {
            Some(stack) if stack.state == WAKING || stack.state == CREATING => {}
            Some(stack) if stack.state == FAILED => return Err(project_relays::unavailable(&stack)),
            _ => return Ok(()),
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(STILL_STARTING.to_string());
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
}

/// What a backend call answers when the project's development backend is still being set up or
/// woken after `BACKEND_READY_WAIT`.
pub const STILL_STARTING: &str = "This project's backend is still starting (it's set up in the background and takes a few minutes).";

/// A backend still marked `creating` after this long was left by a Nomi that stopped mid-job.
pub(crate) const STALE_AFTER_SECS: i64 = 20 * 60;

/// Before a project's first publish to production: when the project is on Relay (either its own
/// development backend or the shared development Relay) and has no dedicated production backend
/// yet, sets the dedicated production backend up first, then publishes by itself when it's ready.
/// Answers what to tell the person when it did; `None` when the publish can go ahead now.
pub(crate) async fn prepare_for_publish(
    state: &impl ShipyardAccess,
    project_id: Uuid,
    user_id: Uuid,
    environment: &str,
    agent: Option<&str>,
    data_tables: &[String],
) -> Result<Option<String>, String> {
    if environment != PRODUCTION {
        return Ok(None);
    }
    let pool = state.pool();
    let Some(settings_key) = state.settings_key() else { return Ok(None) };
    let has_dev_stack = project_relays::stack(pool, project_id, DEV).await?.is_some();
    let uses_shared_dev = !has_dev_stack
        && crate::relay_ops::on_relay(pool, project_id).await.unwrap_or(false)
        && crate::shared_dev_relay::is_configured_or_provisioned(pool, Some(&settings_key)).await;
    if !has_dev_stack && !uses_shared_dev {
        return Ok(None);
    }
    let fresh_creating = |stack: &project_relays::Stack| stack.state == CREATING;
    if let Some(stack) = project_relays::stack(pool, project_id, PRODUCTION).await? {
        if stack.state == READY {
            return Ok(None);
        }
        if stack.state == SLEEPING || stack.state == WAKING {
            if let Some(shipyard) = state.shipyard() {
                let deps = Deps { pool, http: state.http_client(), shipyard, settings_key: &settings_key };
                ensure_awake_env(&deps, project_id, PRODUCTION).await?;
                return Ok(None);
            }
        }
        let age: Option<i64> = sqlx::query_scalar("SELECT extract(epoch FROM now() - updated_at)::bigint FROM project_relays WHERE project_id = $1 AND env = $2")
            .bind(project_id)
            .bind(PRODUCTION)
            .fetch_optional(pool)
            .await
            .map_err(|e| e.to_string())?;
        if fresh_creating(&stack) && age.unwrap_or(i64::MAX) < STALE_AFTER_SECS {
            return Ok(Some(WAITING.to_string()));
        }
    }
    if crate::shared_production_relay::join(pool, state.http_client(), &settings_key, project_id).await? {
        return Ok(None);
    }
    let handle = crate::relay_ops::ShipyardHandle::of(state).ok_or_else(|| "publishing isn't set up on this Nomi".to_string())?;
    let files = crate::routes::deploy::project_files(state, project_id).await.map_err(|(_, message)| message)?;
    let has_functions = files.iter().any(|(path, _)| path.starts_with("nomi/functions/"));
    project_relays::begin(pool, &settings_key, project_id, PRODUCTION, &new_control_key(), DEFAULT_RELAY_VERSION).await?;
    let (agent, data_tables) = (agent.map(str::to_string), data_tables.to_vec());
    tokio::spawn(async move {
        let deps = Deps { pool: handle.pool(), http: handle.http_client(), shipyard: &handle.config, settings_key: &settings_key };
        let since: DateTime<Utc> = sqlx::query_scalar("SELECT now()").fetch_one(deps.pool).await.unwrap_or_else(|_| Utc::now());
        run(&deps, project_id, PRODUCTION, has_functions).await;
        let stack = project_relays::stack(deps.pool, project_id, PRODUCTION).await.ok().flatten();
        let stopped = |step, why, log| Stopped { project_id, environment: PRODUCTION, user_id, agent: agent.as_deref(), since, step, why, log };
        if !stack.as_ref().is_some_and(|stack| stack.state == READY) {
            // `run` already told the admins why.
            let (step, log) = stack.map(|stack| (stack.step, stack.error)).unwrap_or_default();
            let why = crate::shipyard::project_locale(deps.pool, project_id).await.t("deploy.backend_not_made");
            let log = format!("{}: {}", step.as_deref().unwrap_or(STEP_SETUP), log.as_deref().unwrap_or_default());
            keep_stopped(deps.pool, stopped("backend", &why, &log)).await;
            return;
        }
        if let Err((_, message)) = crate::routes::deploy::start_publish(&handle, project_id, user_id, PRODUCTION, agent.as_deref(), &data_tables).await {
            tracing::warn!(%project_id, %message, "the publish after the backend was set up didn't start");
            crate::shipyard::notify_admins(deps.pool, project_id, "backend_failed", &message).await;
            keep_stopped(deps.pool, stopped("preparing", &message, "")).await;
        }
    });
    Ok(Some(PREPARING.to_string()))
}

const PREPARING: &str = "Setting up this app's own database and backend first, which takes a few minutes. Publishing starts by itself when it's ready.";
const WAITING: &str = "This app's backend is still being set up. Publishing starts by itself when it's ready.";

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn save_settings_strips_unreachable_optional_storage_and_smtp_without_failing() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/control/settings"))
            .respond_with(ResponseTemplate::new(422).set_body_json(json!({
                "data": null,
                "error": { "code": "SETTINGS_INVALID", "message": "These didn't work: shared sender, file storage" }
            })))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path("/control/settings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "configured": true }, "error": null })))
            .mount(&server)
            .await;

        let http = reqwest::Client::new();
        let config = RelayConfig::from_values(Some(&server.uri()), Some("key")).unwrap();
        let relay = Relay::new(&http, &config);
        let settings = json!({
            "public_domain": "backend.apps.test",
            "postgrest_dev_url": "",
            "postgrest_production_url": "",
            "preview_origins": [".webcontainer-api.io"],
            "shared_smtp": { "host": "localhost", "from": "noreply@test" },
            "storage": { "bucket": "local", "endpoint": "http://localhost:9000" }
        });

        let saved = save_settings_with_retry(&relay, settings).await.unwrap();
        assert_eq!(saved["configured"], true);
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 2);
        let second: Value = serde_json::from_slice(&requests[1].body).unwrap();
        assert!(second.get("shared_smtp").is_none());
        assert!(second.get("storage").is_none());
    }

    #[tokio::test]
    async fn resolve_env_url_falls_back_to_domain_or_env_when_publish_omits_urls() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/orgs/org-1/apps/todo-backend/envs/dev/domain"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "url": "https://todo-backend-dev.apps.test" },
                "error": null
            })))
            .mount(&server)
            .await;

        let http = reqwest::Client::new();
        let cfg = ShipyardConfig { base_url: server.uri(), key: "k".into(), reveal_key: None, webhook_secret: None };
        let client = Shipyard::new(&http, &cfg);
        let resolved = resolve_env_url(&client, "org-1", "todo-backend", "dev").await;
        assert_eq!(resolved.as_deref(), Some("https://todo-backend-dev.apps.test"));
    }

    #[test]
    fn existing_secret_names_handles_array_object_and_env_scoping() {
        let array_shape = json!([
            { "name": "DEV_RELAY_CONTROL_KEY", "environment": null },
            { "name": "DEV_RELAY_ENCRYPTION_KEY", "environment": "dev" },
            { "name": "DEV_RELAY_PGRST_PASSWORD" },
            { "name": "RELAY_FUNCTIONS_SECRET", "environment": "production" },
            { "name": "IGNORED_NON_STRING_ENV", "environment": 42 }
        ]);
        let found = existing_secret_names(&array_shape, DEV);
        assert!(found.contains("DEV_RELAY_CONTROL_KEY"));
        assert!(found.contains("DEV_RELAY_ENCRYPTION_KEY"));
        assert!(found.contains("DEV_RELAY_PGRST_PASSWORD"));
        assert!(!found.contains("RELAY_FUNCTIONS_SECRET"));
        assert!(!found.contains("IGNORED_NON_STRING_ENV"));

        let object_shape = json!({
            "secrets": [
                { "name": "RELAY_CONTROL_KEY", "environment": null },
                { "name": "RELAY_ENCRYPTION_KEY", "environment": "production" },
                { "name": "DEV_ONLY", "environment": "dev" }
            ]
        });
        let prod = existing_secret_names(&object_shape, PRODUCTION);
        assert!(prod.contains("RELAY_CONTROL_KEY"));
        assert!(prod.contains("RELAY_ENCRYPTION_KEY"));
        assert!(!prod.contains("DEV_ONLY"));
    }

    #[test]
    fn preview_host_suffix_is_derived_from_app_url() {
        assert_eq!(preview_host_suffix_from_app_url("https://app.nomi.build").as_deref(), Some("-preview.nomi.build"));
        assert_eq!(preview_host_suffix_from_app_url("https://app-staging.nomi.build").as_deref(), Some("-preview-staging.nomi.build"));
        assert_eq!(preview_host_suffix_from_app_url("https://staging.nomi.build").as_deref(), Some("-preview-staging.nomi.build"));
        assert_eq!(preview_host_suffix_from_app_url("https://nomi.build").as_deref(), Some("-preview.nomi.build"));
        assert_eq!(preview_host_suffix_from_app_url("https://api-staging.nomi.build").as_deref(), Some("-preview-staging.nomi.build"));
        assert_eq!(preview_host_suffix_from_app_url("http://localhost:5173").as_deref(), Some(".localhost"));
        assert_eq!(preview_host_suffix_from_app_url("http://127.0.0.1:5173"), None);
    }

    #[test]
    fn observed_preview_suffix_validates_project_prefix_and_allowed_domain() {
        let project = Uuid::parse_str("11111111-2222-3333-4444-555555555555").unwrap();
        let other = Uuid::parse_str("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee").unwrap();
        assert_eq!(
            validated_observed_preview_suffix(project, "https://11111111222233334444555555555555-preview.nomi.build/menu", None, Some("https://app.nomi.build")).as_deref(),
            Some("-preview.nomi.build")
        );
        assert_eq!(
            validated_observed_preview_suffix(project, "https://11111111222233334444555555555555-preview-staging.nomi.build", None, Some("https://app.nomi.build")).as_deref(),
            Some("-preview-staging.nomi.build")
        );
        assert_eq!(
            validated_observed_preview_suffix(project, "https://11111111222233334444555555555555-custom.example.org", Some("-custom.example.org"), Some("https://app.nomi.build")).as_deref(),
            Some("-custom.example.org")
        );
        assert_eq!(
            validated_observed_preview_suffix(project, "http://11111111222233334444555555555555.localhost:5173/", None, None).as_deref(),
            Some(".localhost")
        );
        assert_eq!(
            validated_observed_preview_suffix(other, "https://11111111222233334444555555555555-preview.nomi.build", None, Some("https://app.nomi.build")),
            None
        );
        assert_eq!(
            validated_observed_preview_suffix(project, "https://11111111222233334444555555555555.evil.com", None, Some("https://app.nomi.build")),
            None
        );
        assert_eq!(
            validated_observed_preview_suffix(project, "https://11111111222233334444555555555555.nomi.build", None, Some("https://app.nomi.build")),
            None
        );
    }

    #[test]
    fn sandbox_preview_origins_includes_active_provider_explicit_suffix_and_share_domain() {
        let empty = config::Section::default();
        assert!(sandbox_preview_origins(&empty, &empty, None, Some("https://app.nomi.build")).is_empty());

        let fly = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "fly"),
            ("fly_enabled", "on"),
            ("fly_api_token", "tok"),
            ("fly_egress_domains", "registry.npmjs.org"),
        ]);
        let origins = sandbox_preview_origins(&fly, &empty, None, Some("https://app-staging.nomi.build"));
        assert_eq!(origins, vec![".sprites.app", "-preview-staging.nomi.build"]);

        let boat = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "boat"),
            ("boat_enabled", "on"),
            ("api_key", "tok"),
        ]);
        let hosting = config::Section::from_pairs([("share_domain", "share.nomi.fun")]);
        assert_eq!(sandbox_preview_origins(&boat, &hosting, Some(".on.boat.dev"), None), vec![".on.boat.dev", ".share.nomi.fun"]);
    }

    #[tokio::test]
    async fn ensure_dev_preview_origins_merges_without_clobbering_secrets_and_caches() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/control/settings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "configured": true,
                    "public_domain": "relay.nomi.test",
                    "postgrest_dev_url": "http://postgrest:3000",
                    "postgrest_production_url": "http://postgrest:3000",
                    "preview_origins": [".webcontainer-api.io"]
                },
                "error": null
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path("/control/settings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "configured": true },
                "error": null
            })))
            .expect(1)
            .mount(&server)
            .await;

        let http = reqwest::Client::new();
        let cfg = RelayConfig::from_values(Some(&server.uri()), Some("control-key")).unwrap();
        let extras = vec!["-preview.nomi.build".to_string(), ".sprites.app".to_string()];

        assert!(ensure_dev_preview_origins(&http, &cfg, &extras).await);
        assert!(ensure_dev_preview_origins(&http, &cfg, &extras).await);

        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 2);
        let saved: Value = serde_json::from_slice(&requests[1].body).unwrap();
        assert_eq!(saved["public_domain"], "relay.nomi.test");
        assert_eq!(saved["postgrest_dev_url"], "http://postgrest:3000");
        assert_eq!(saved["postgrest_production_url"], "http://postgrest:3000");
        assert_eq!(saved["preview_origins"], json!([".webcontainer-api.io", "-preview.nomi.build", ".sprites.app"]));
        for forbidden in ["shared_dev_url", "shared_production_url", "postgrest_role", "shared_smtp", "storage", "functions"] {
            assert!(saved.get(forbidden).is_none(), "{forbidden} must be omitted so Relay keeps stored values");
        }
    }
}

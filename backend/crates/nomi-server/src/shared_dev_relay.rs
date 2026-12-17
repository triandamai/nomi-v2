//! The single shared development Relay stack on Shipyard: one Postgres, one PostgREST, one
//! Relay (without `RELAY_PROJECT`, path-routed at `/p/<slug>`) and one functions runtime shared by
//! every project in dev mode. An admin provisions it once from Admin → Configuration → Relay;
//! after that, creating a project creates its isolated schema and DB roles inside this shared
//! Relay instead of spinning up a Shipyard stack per user/project. Production publishes still
//! provision dedicated per-project Shipyard backends (`relay_backend`).

use std::sync::atomic::{AtomicBool, Ordering};

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use nomi_relay_client::{Relay, RelayConfig};
use nomi_settings::config as app_config;
use nomi_settings::crypto::{decrypt, encrypt};
use nomi_shipyard::manifest::{
    self, secret_name, DEFAULT_RELAY_VERSION, SECRET_CONTROL_KEY, SECRET_ENCRYPTION_KEY, SECRET_FUNCTIONS_SECRET, SECRET_PGRST_PASSWORD, SHARED_DEV_APP, SHARED_DEV_APP_NAME, SHARED_DEV_ORG,
    SHARED_DEV_ORG_NAME,
};
use nomi_shipyard::{Shipyard, ShipyardConfig};
use serde::Serialize;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::relay_backend::{
    clip, describe, images, new_control_key, relay_settings, resolve_env_url, save_settings_with_retry, wait_for_relay, Deps, DEV, POLL_EVERY, PUBLISH_WAIT, STALE_AFTER_SECS, STEP_APP,
    STEP_DEPLOY, STEP_IMAGES, STEP_SECRETS, STEP_SETUP, STEP_WAIT,
};

pub const NOT_PROVISIONED: &str = "not_provisioned";
pub const CREATING: &str = "creating";
pub const READY: &str = "ready";
pub const FAILED: &str = "failed";

pub const STILL_PROVISIONING: &str = "The shared development Relay is still being provisioned in Admin → Configuration → Relay.";

/// What Nomi has recorded for the single shared development Relay stack.
#[derive(Debug, Clone, PartialEq)]
pub struct Stack {
    pub shipyard_org: String,
    pub shipyard_app: String,
    pub url: Option<String>,
    pub version: String,
    pub state: String,
    pub step: Option<String>,
    pub error: Option<String>,
    pub secrets_made: bool,
    pub updated_at: DateTime<Utc>,
}

/// What Admin → Configuration → Relay shows for the shared development Relay.
#[derive(Debug, Clone, Serialize)]
pub struct AdminView {
    pub shipyard_configured: bool,
    pub images_configured: bool,
    pub can_provision: bool,
    pub state: String,
    pub url: Option<String>,
    pub version: Option<String>,
    pub shipyard_org: String,
    pub shipyard_app: String,
    pub step: Option<String>,
    pub error: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
}

type Row = (String, String, Option<String>, Vec<u8>, String, String, Option<String>, Option<String>, bool, DateTime<Utc>);

async fn row(pool: &PgPool) -> Result<Option<Row>, String> {
    sqlx::query_as(
        "SELECT shipyard_org, shipyard_app, url, control_key, version, state, step, error, secrets_made, updated_at \
         FROM shared_dev_relay WHERE id = true",
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("couldn't read the shared development Relay: {e}"))
}

fn to_stack(row: Row) -> Stack {
    let (shipyard_org, shipyard_app, url, _, version, state, step, error, secrets_made, updated_at) = row;
    Stack { shipyard_org, shipyard_app, url, version, state, step, error, secrets_made, updated_at }
}

/// The recorded shared development Relay stack, if an admin has started or finished provisioning it.
pub async fn stack(pool: &PgPool) -> Result<Option<Stack>, String> {
    Ok(row(pool).await?.map(to_stack))
}

/// Why the shared development Relay can't be called right now.
pub fn unavailable(stack: &Stack) -> String {
    match stack.state.as_str() {
        CREATING => STILL_PROVISIONING.to_string(),
        _ => {
            let step = stack.step.as_deref().map(|s| format!(" at \"{s}\"")).unwrap_or_default();
            match stack.error.as_deref() {
                Some(error) => format!("The shared development Relay couldn't be provisioned{step}: {error}"),
                None => format!("The shared development Relay couldn't be provisioned{step}."),
            }
        }
    }
}

/// Direct shared dev Relay configured via Admin → Configuration → Relay (`shared_dev_url` +
/// `shared_dev_control_key`, or `RELAY_SHARED_DEV_URL` / `RELAY_SHARED_DEV_CONTROL_KEY`).
pub async fn configured_override(
    pool: &PgPool,
    settings_key: Option<&[u8; 32]>,
) -> Option<RelayConfig> {
    let key_env = app_config::settings_key();
    let key = settings_key.or(key_env.as_ref());
    let section = match app_config::load(pool, key, &app_config::RELAY).await {
        Ok(saved) => saved.with_env(|k| std::env::var(k).ok()),
        Err(_) => return None,
    };
    let url = section.get("shared_dev_url")?;
    let control_key = section.get("shared_dev_control_key")?;
    RelayConfig::from_values(Some(&url), Some(&control_key))
}

/// Whether a shared development Relay is available either via direct `RELAY` configuration or via
/// the provisioned `shared_dev_relay` stack.
pub async fn is_configured_or_provisioned(
    pool: &PgPool,
    settings_key: Option<&[u8; 32]>,
) -> bool {
    if configured_override(pool, settings_key).await.is_some() {
        return true;
    }
    matches!(stack(pool).await, Ok(Some(_)))
}

/// Public URL of the active shared development Relay (if configured or provisioned).
pub async fn shared_url(
    pool: &PgPool,
    settings_key: Option<&[u8; 32]>,
) -> Option<String> {
    if let Some(cfg) = configured_override(pool, settings_key).await {
        return Some(cfg.control_url);
    }
    stack(pool)
        .await
        .ok()
        .flatten()
        .and_then(|s| s.url)
        .map(|u| u.trim_end_matches('/').to_string())
        .filter(|u| !u.is_empty())
}

/// How to call the shared development Relay when it has been configured (`config::RELAY`
/// `shared_dev_url` + `shared_dev_control_key`) or provisioned and is ready; `Ok(None)` when
/// neither is set; `Err(reason)` when the provisioned stack is still creating or failed.
pub async fn config(pool: &PgPool, settings_key: Option<&[u8; 32]>) -> Result<Option<RelayConfig>, String> {
    if let Some(cfg) = configured_override(pool, settings_key).await {
        return Ok(Some(cfg));
    }
    let Some(r) = row(pool).await? else { return Ok(None) };
    let sealed = r.3.clone();
    let stack = to_stack(r);
    if stack.state != READY {
        return Err(unavailable(&stack));
    }
    let key = settings_key.ok_or_else(|| "this Nomi can't read its shared Relay key: SETTINGS_ENCRYPTION_KEY isn't set".to_string())?;
    let control_key = decrypt(key, &sealed).map_err(|_| "the shared development Relay key can't be decrypted with this settings key".to_string())?;
    RelayConfig::from_values(stack.url.as_deref(), Some(&control_key))
        .map(Some)
        .ok_or_else(|| "the shared development Relay has no address yet".to_string())
}

/// Records the shared dev Relay about to be provisioned (or updated): seals `control_key` on
/// first insert and preserves the existing key and `secrets_made` on retry/upgrade.
pub async fn begin(
    pool: &PgPool,
    settings_key: &[u8; 32],
    org: &str,
    app: &str,
    control_key: &str,
    version: &str,
    updated_by: Option<Uuid>,
) -> Result<(), String> {
    sqlx::query(
        "INSERT INTO shared_dev_relay (id, shipyard_org, shipyard_app, control_key, version, state, step, error, updated_by) \
         VALUES (true, $1, $2, $3, $4, $5, NULL, NULL, $6) \
         ON CONFLICT (id) DO UPDATE SET shipyard_org = EXCLUDED.shipyard_org, shipyard_app = EXCLUDED.shipyard_app, \
         version = EXCLUDED.version, state = EXCLUDED.state, step = NULL, error = NULL, updated_by = COALESCE(EXCLUDED.updated_by, shared_dev_relay.updated_by), updated_at = now()",
    )
    .bind(org)
    .bind(app)
    .bind(encrypt(settings_key, control_key))
    .bind(version)
    .bind(CREATING)
    .bind(updated_by)
    .execute(pool)
    .await
    .map_err(|e| format!("couldn't record the shared development Relay: {e}"))?;
    Ok(())
}

pub async fn control_key(pool: &PgPool, settings_key: &[u8; 32]) -> Result<Option<String>, String> {
    match row(pool).await? {
        Some(r) => decrypt(settings_key, &r.3).map(Some).map_err(|_| "the shared development Relay key can't be decrypted with this settings key".to_string()),
        None => Ok(None),
    }
}

pub async fn set_state(pool: &PgPool, state: &str, step: Option<&str>, error: Option<&str>) -> Result<(), String> {
    sqlx::query("UPDATE shared_dev_relay SET state = $1, step = $2, error = $3, updated_at = now() WHERE id = true")
        .bind(state)
        .bind(step)
        .bind(error)
        .execute(pool)
        .await
        .map_err(|e| format!("couldn't update the shared development Relay: {e}"))?;
    Ok(())
}

pub async fn set_url(pool: &PgPool, url: &str) -> Result<(), String> {
    sqlx::query("UPDATE shared_dev_relay SET url = $1, updated_at = now() WHERE id = true")
        .bind(url.trim_end_matches('/'))
        .execute(pool)
        .await
        .map_err(|e| format!("couldn't update the shared development Relay address: {e}"))?;
    Ok(())
}

pub async fn secrets_made(pool: &PgPool) -> Result<bool, String> {
    sqlx::query_scalar("SELECT secrets_made FROM shared_dev_relay WHERE id = true")
        .fetch_optional(pool)
        .await
        .map(|made| made.unwrap_or(false))
        .map_err(|e| format!("couldn't read the shared development Relay: {e}"))
}

pub async fn mark_secrets_made(pool: &PgPool) -> Result<(), String> {
    sqlx::query("UPDATE shared_dev_relay SET secrets_made = true, updated_at = now() WHERE id = true")
        .execute(pool)
        .await
        .map_err(|e| format!("couldn't update the shared development Relay: {e}"))?;
    Ok(())
}

/// What the admin configuration page renders for the shared dev Relay.
pub async fn admin_view(pool: &PgPool, settings_key: &[u8; 32], shipyard_configured: bool) -> Result<AdminView, String> {
    let images_configured = crate::relay_backend::images_set(pool, settings_key).await;
    if let Some(configured) = configured_override(pool, Some(settings_key)).await {
        return Ok(AdminView {
            shipyard_configured,
            images_configured,
            can_provision: shipyard_configured && images_configured,
            state: READY.to_string(),
            url: Some(configured.control_url),
            version: Some("shared".to_string()),
            shipyard_org: SHARED_DEV_ORG.to_string(),
            shipyard_app: SHARED_DEV_APP.to_string(),
            step: None,
            error: None,
            updated_at: None,
        });
    }
    let stack = stack(pool).await?;
    Ok(match stack {
        Some(s) => AdminView {
            shipyard_configured,
            images_configured,
            can_provision: shipyard_configured && images_configured,
            state: s.state,
            url: s.url,
            version: Some(s.version),
            shipyard_org: s.shipyard_org,
            shipyard_app: s.shipyard_app,
            step: s.step,
            error: s.error,
            updated_at: Some(s.updated_at),
        },
        None => AdminView {
            shipyard_configured,
            images_configured,
            can_provision: shipyard_configured && images_configured,
            state: NOT_PROVISIONED.to_string(),
            url: None,
            version: None,
            shipyard_org: SHARED_DEV_ORG.to_string(),
            shipyard_app: SHARED_DEV_APP.to_string(),
            step: None,
            error: None,
            updated_at: None,
        },
    })
}

static PROVISIONING: AtomicBool = AtomicBool::new(false);

struct ProvisionGuard;

impl ProvisionGuard {
    fn try_enter() -> Option<Self> {
        PROVISIONING.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).ok().map(|_| Self)
    }
}

impl Drop for ProvisionGuard {
    fn drop(&mut self) {
        PROVISIONING.store(false, Ordering::Release);
    }
}

struct Failed {
    step: &'static str,
    message: String,
}

fn fail<E: std::fmt::Display>(step: &'static str) -> impl Fn(E) -> Failed {
    move |e| Failed { step, message: e.to_string() }
}

async fn at(pool: &PgPool, step: &'static str) -> Result<(), Failed> {
    set_state(pool, CREATING, Some(step), None).await.map_err(fail(step))
}

async fn wait_for_publish(client: &Shipyard<'_>, org: &str, app: &str, publish_id: &str, accepted_url: Option<String>) -> Result<String, String> {
    let deadline = tokio::time::Instant::now() + PUBLISH_WAIT;
    loop {
        match client.get_publish(org, app, DEV, publish_id).await {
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
                        url = resolve_env_url(client, org, app, DEV).await;
                    }
                    return url.ok_or_else(|| "Shipyard gave the shared development Relay no address".to_string());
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
            Err(nomi_shipyard::ShipyardError::NotFound(_) | nomi_shipyard::ShipyardError::Unavailable(_)) => {
                tracing::debug!(app, publish_id, "shared dev Relay publish not visible yet on Shipyard; waiting");
            }
            Err(e) => return Err(format!("{e:?}")),
        }
        if tokio::time::Instant::now() >= deadline {
            return Err("it took longer than ten minutes to start".to_string());
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
}

async fn provision(deps: &Deps<'_>, updated_by: Option<Uuid>) -> Result<(), Failed> {
    let client = Shipyard::new(deps.http, deps.shipyard);
    let org = SHARED_DEV_ORG;
    let app = SHARED_DEV_APP;

    let images = match images(deps.pool, deps.settings_key).await {
        Ok(images) => images,
        Err(message) => {
            begin(deps.pool, deps.settings_key, org, app, &new_control_key(), DEFAULT_RELAY_VERSION, updated_by)
                .await
                .map_err(fail(STEP_IMAGES))?;
            return Err(Failed { step: STEP_IMAGES, message });
        }
    };
    begin(deps.pool, deps.settings_key, org, app, &new_control_key(), &images.version, updated_by)
        .await
        .map_err(fail(STEP_APP))?;

    at(deps.pool, STEP_APP).await?;
    client.put_org(org, SHARED_DEV_ORG_NAME).await.map_err(|e| Failed { step: STEP_APP, message: format!("{e:?}") })?;
    client.put_app(org, app, SHARED_DEV_APP_NAME, false).await.map_err(|e| Failed { step: STEP_APP, message: format!("{e:?}") })?;

    at(deps.pool, STEP_SECRETS).await?;
    if !secrets_made(deps.pool).await.map_err(fail(STEP_SECRETS))? {
        let key = control_key(deps.pool, deps.settings_key)
            .await
            .map_err(fail(STEP_SECRETS))?
            .ok_or_else(|| Failed { step: STEP_SECRETS, message: "the shared development Relay's key is missing".to_string() })?;
        client.set_secret(org, app, &secret_name(SECRET_CONTROL_KEY, DEV), Some(&key), None).await.map_err(fail(STEP_SECRETS))?;
        for name in [SECRET_ENCRYPTION_KEY, SECRET_PGRST_PASSWORD, SECRET_FUNCTIONS_SECRET] {
            client.generate_secret(org, app, &secret_name(name, DEV), "hex32", None).await.map_err(fail(STEP_SECRETS))?;
        }
        mark_secrets_made(deps.pool).await.map_err(fail(STEP_SECRETS))?;
    }

    at(deps.pool, STEP_DEPLOY).await?;
    let base_domain = crate::configuration::apps_base_domain().await;
    let manifest = manifest::shared_dev_relay_for_app(app, &images.version, base_domain.as_deref());
    let source = manifest::backend_source(&images, true).map_err(fail(STEP_DEPLOY))?;
    let accepted = client.publish(org, app, DEV, &manifest, Some(source)).await.map_err(fail(STEP_DEPLOY))?;

    at(deps.pool, STEP_WAIT).await?;
    let url = wait_for_publish(&client, org, app, &accepted.publish_id, accepted.url.clone()).await.map_err(fail(STEP_WAIT))?;
    set_url(deps.pool, &url).await.map_err(fail(STEP_WAIT))?;
    let key = control_key(deps.pool, deps.settings_key)
        .await
        .map_err(fail(STEP_WAIT))?
        .ok_or_else(|| Failed { step: STEP_WAIT, message: "the shared development Relay's key is missing".to_string() })?;
    let config = RelayConfig::from_values(Some(&url), Some(&key)).ok_or_else(|| Failed { step: STEP_WAIT, message: "the shared development Relay has no address".to_string() })?;
    wait_for_relay(deps.http, &config).await.map_err(fail(STEP_WAIT))?;

    at(deps.pool, STEP_SETUP).await?;
    let relay = Relay::new(deps.http, &config);
    let settings = relay_settings(deps, &url, DEV).await.map_err(fail(STEP_SETUP))?;
    save_settings_with_retry(&relay, settings).await.map_err(|e| Failed { step: STEP_SETUP, message: describe(&e) })?;
    Ok(())
}

/// Provisions (or updates) the shared development Relay on Shipyard and records its state.
/// Idempotent and safe to retry after a failure. Returns whether it ended `ready`.
pub async fn run(deps: &Deps<'_>, updated_by: Option<Uuid>) -> bool {
    let outcome = provision(deps, updated_by).await;
    match outcome {
        Ok(()) => {
            if let Err(e) = set_state(deps.pool, READY, None, None).await {
                tracing::error!(error = %e, "couldn't mark shared development Relay ready");
                return false;
            }
            tracing::info!("shared development Relay ready");
            true
        }
        Err(Failed { step, message }) => {
            tracing::warn!(step, %message, "shared development Relay provisioning failed");
            if let Err(e) = set_state(deps.pool, FAILED, Some(step), Some(&message)).await {
                tracing::error!(error = %e, "couldn't record shared development Relay failure");
            }
            false
        }
    }
}

/// Starts provisioning the shared development Relay in the background from the admin panel.
/// Returns the updated `AdminView` immediately (with `state = "creating"`).
pub async fn start_provision(
    pool: PgPool,
    http: reqwest::Client,
    shipyard: ShipyardConfig,
    settings_key: [u8; 32],
    updated_by: Uuid,
) -> Result<AdminView, (StatusCode, String)> {
    let images = images(&pool, &settings_key).await.map_err(|msg| (StatusCode::UNPROCESSABLE_ENTITY, msg))?;
    if let Some(existing) = stack(&pool).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))? {
        let age_secs = (Utc::now() - existing.updated_at).num_seconds();
        if existing.state == CREATING && age_secs < STALE_AFTER_SECS {
            return admin_view(&pool, &settings_key, true).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e));
        }
    }
    let Some(guard) = ProvisionGuard::try_enter() else {
        return admin_view(&pool, &settings_key, true).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e));
    };
    begin(&pool, &settings_key, SHARED_DEV_ORG, SHARED_DEV_APP, &new_control_key(), &images.version, Some(updated_by))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let view = admin_view(&pool, &settings_key, true).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    tokio::spawn(async move {
        let _guard = guard;
        let deps = Deps { pool: &pool, http: &http, shipyard: &shipyard, settings_key: &settings_key };
        run(&deps, Some(updated_by)).await;
    });
    Ok(view)
}

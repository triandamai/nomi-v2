//! The one Relay at Google Cloud that published apps share: Relay and PostgREST in a Cloud Run
//! service that never sleeps, their database on the shared server set in Admin, and the functions runtime in a
//! service of its own. Functions are people's code with the network open, so that service runs as
//! an identity that may do nothing and can't reach the private network.
//!
//! The first publish that needs it sets it up, or an operator does in Admin. Like the shared Relay of
//! development, it serves every project, wherever the app itself is hosted. One whose live data is
//! already elsewhere stays there.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use nomi_cloudrun::{in_cloud, CloudRunClient, CloudRunConfig, ContainerSpec, SystemSpec};
use nomi_relay_client::{Relay, RelayConfig};
use nomi_settings::config::{self, HostingProvider};
use nomi_settings::crypto::{decrypt, encrypt};
use nomi_shipyard::manifest::{Database, AUTHENTICATOR};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::cloud_run_deploy::{mark_of, secret_id};
use crate::deploy_interactor::{choose_deploy_provider, DeployProviderKind};
use crate::google_databases::{self, new_password, Server};
use crate::project_relays;
use crate::relay_backend::{
    allow_origin, describe, ensure_backend_with_retry, images, new_control_key, relay_settings, save_settings_with_retry, wait_for_relay, PRODUCTION, STALE_AFTER_SECS, STEP_APP, STEP_DEPLOY,
    STEP_IMAGES, STEP_SECRETS, STEP_SETUP, STEP_WAIT,
};
use crate::shared_dev_relay::{CREATING, FAILED, NOT_PROVISIONED, READY};

/// The service, its identity, its database and that database's login all go by this.
const SERVICE: &str = "nomi-relay";
const FUNCTIONS: &str = "nomi-relay-functions";
const DATABASE: &str = "nomi_relay";
const MOST_CONNECTIONS: u32 = 40;
const MEMORY_MB: u64 = 512;
/// How long a publish waits for it to be set up, and how often it looks.
const READY_WITHIN: Duration = Duration::from_secs(12 * 60);
const LOOK_EVERY: Duration = Duration::from_secs(1);
const RELAY_PORT: u16 = 8080;
const FUNCTIONS_PORT: u16 = 8000;
const STEP_DATABASE: &str = "making its database";

const MISSING: &str = "Set Google Cloud Run, the shared database (App databases) and Relay's images first.";
/// The first version that runs on a database server whose administrator isn't a superuser.
const FIRST_VERSION: [u32; 3] = [0, 1, 6];
const TOO_OLD: &str = "Relay has to be version 0.1.6 or newer to run at Google. Once that image is in the registry, set the image version above and try again.";
const NOT_SET_UP: &str = "Apps publish to Google here, but what their backend needs isn't set yet: Google Cloud Run, the shared database or Relay's images. A Nomi operator can see which in Admin → Configuration → Relay.";
const STILL_SETTING_UP: &str = "The backend for published apps is still being set up. Try again in a few minutes.";
const NOT_WORKING: &str = "The backend for published apps couldn't be set up. A Nomi operator has to look at it in Admin → Configuration → Relay.";

/// Whether `version` is known to be too old. One that isn't three numbers is the operator's call.
fn too_old(version: &str) -> bool {
    let numbers: Option<Vec<u32>> = version.trim_start_matches('v').split('.').map(|part| part.parse().ok()).collect();
    numbers.is_some_and(|numbers| numbers.len() == 3 && numbers.as_slice() < FIRST_VERSION.as_slice())
}

#[derive(Serialize, Deserialize)]
struct Keys {
    control: String,
    encryption: String,
    postgrest: String,
    functions: String,
    database: String,
}

impl Keys {
    fn new() -> Self {
        Self { control: new_control_key(), encryption: new_control_key(), postgrest: new_control_key(), functions: new_control_key(), database: new_password() }
    }

    /// Tells this Nomi's Relay from another's without giving a key away.
    fn mark(&self) -> String {
        hex::encode(&Sha256::digest(self.encryption.as_bytes())[..8])
    }

    fn open(settings_key: &[u8; 32], sealed: &[u8]) -> Result<Self, String> {
        let text = decrypt(settings_key, sealed).map_err(|_| "its keys can't be read with this settings key".to_string())?;
        serde_json::from_str(&text).map_err(|_| "its keys can't be read".to_string())
    }
}

#[derive(sqlx::FromRow)]
struct Row {
    url: Option<String>,
    keys: Vec<u8>,
    version: String,
    state: String,
    step: Option<String>,
    error: Option<String>,
    updated_at: DateTime<Utc>,
}

/// What Admin → Configuration → Relay shows.
#[derive(Debug, Clone, Serialize)]
pub struct AdminView {
    pub google_configured: bool,
    pub database_configured: bool,
    pub images_configured: bool,
    pub can_provision: bool,
    pub state: String,
    pub url: Option<String>,
    pub version: Option<String>,
    pub step: Option<String>,
    pub error: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
    /// Projects whose live backend is here.
    pub projects: i64,
}

async fn row(pool: &PgPool) -> Result<Option<Row>, String> {
    sqlx::query_as("SELECT url, keys, version, state, step, error, updated_at FROM shared_production_relay")
        .fetch_optional(pool)
        .await
        .map_err(|e| format!("couldn't read the shared production Relay: {e}"))
}

async fn begin(pool: &PgPool, settings_key: &[u8; 32], version: &str, by: Uuid) -> Result<(), String> {
    let keys = serde_json::to_string(&Keys::new()).map_err(|e| e.to_string())?;
    sqlx::query(
        "INSERT INTO shared_production_relay (keys, version, state, updated_by) VALUES ($1, $2, 'creating', $3) \
         ON CONFLICT (id) DO UPDATE SET version = $2, state = 'creating', step = NULL, error = NULL, updated_by = $3, updated_at = now()",
    )
    .bind(encrypt(settings_key, &keys))
    .bind(version)
    .bind(by)
    .execute(pool)
    .await
    .map(|_| ())
    .map_err(|e| format!("couldn't record the shared production Relay: {e}"))
}

async fn record(pool: &PgPool, state: &str, step: Option<&str>, error: Option<&str>) -> Result<(), String> {
    sqlx::query("UPDATE shared_production_relay SET state = $1, step = $2, error = $3, updated_at = now()")
        .bind(state)
        .bind(step)
        .bind(error)
        .execute(pool)
        .await
        .map(|_| ())
        .map_err(|e| format!("couldn't update the shared production Relay: {e}"))
}

pub async fn admin_view(pool: &PgPool, settings_key: &[u8; 32]) -> Result<AdminView, String> {
    let google_configured = crate::configuration::cloud_run_for(pool, Some(settings_key)).await.is_some();
    let database_configured = google_databases::server(pool, settings_key).await?.is_some();
    let images_configured = crate::relay_backend::images_set(pool, settings_key).await;
    let row = row(pool).await?;
    let url = row.as_ref().and_then(|row| row.url.clone());
    let projects = sqlx::query_scalar("SELECT count(*) FROM project_relays WHERE env = 'production' AND url = $1").bind(&url).fetch_one(pool).await.map_err(|e| e.to_string())?;
    let (state, version, step, error, updated_at) = match row {
        Some(row) => (row.state, Some(row.version), row.step, row.error, Some(row.updated_at)),
        None => (NOT_PROVISIONED.to_string(), None, None, None, None),
    };
    let can_provision = google_configured && database_configured && images_configured;
    Ok(AdminView { google_configured, database_configured, images_configured, can_provision, state, url, version, step, error, updated_at, projects })
}

struct Failed {
    step: &'static str,
    message: String,
}

fn fail<E: std::fmt::Display>(step: &'static str) -> impl Fn(E) -> Failed {
    move |e| Failed { step, message: e.to_string() }
}

struct Setup {
    pool: PgPool,
    http: reqwest::Client,
    settings_key: [u8; 32],
    config: CloudRunConfig,
    server: Server,
}

impl Setup {
    async fn at(&self, step: &'static str) -> Result<(), Failed> {
        record(&self.pool, CREATING, Some(step), None).await.map_err(fail(step))
    }

    async fn run(&self) -> Result<(), Failed> {
        let images = images(&self.pool, &self.settings_key).await.map_err(fail(STEP_IMAGES))?;
        let sealed = row(&self.pool).await.map_err(fail(STEP_SECRETS))?.ok_or_else(|| fail(STEP_SECRETS)("its record is gone"))?.keys;
        let keys = Keys::open(&self.settings_key, &sealed).map_err(fail(STEP_SECRETS))?;

        self.at(STEP_DATABASE).await?;
        let database = self.server.ensure_for_relay(DATABASE, &keys.database, MOST_CONNECTIONS, &keys.mark()).await.map_err(fail(STEP_DATABASE))?;

        self.at(STEP_APP).await?;
        let client = CloudRunClient::new(&self.http, &self.config);
        let identity = client.ensure_identity(SERVICE, "Nomi: Relay for published apps").await.map_err(fail(STEP_APP))?;
        let nobody = client.ensure_identity(FUNCTIONS, "Nomi: published apps' functions, allowed nothing").await.map_err(fail(STEP_APP))?;

        self.at(STEP_SECRETS).await?;
        let mut kept = BTreeMap::new();
        for (name, value) in [
            ("RELAY_DATABASE_URL", database.inside.as_str()),
            ("RELAY_ENCRYPTION_KEY", &keys.encryption),
            ("RELAY_CONTROL_KEY", &keys.control),
            ("RELAY_PGRST_PASSWORD", &keys.postgrest),
            ("RELAY_FUNCTIONS_SECRET", &keys.functions),
        ] {
            let id = format!("{SERVICE}-{name}");
            let version = client.put_secret(&id, value, &identity, &mark_of(&self.settings_key, &id, value)).await.map_err(fail(STEP_SECRETS))?;
            kept.insert(name.to_string(), (id, version));
        }

        self.at(STEP_DEPLOY).await?;
        let image = |image: &str| in_cloud(&self.config.image_repository, image);
        let functions = SystemSpec {
            service: FUNCTIONS.into(),
            identity: nobody,
            containers: vec![ContainerSpec {
                name: "functions".into(),
                image: image(&format!("{}:{}", images.functions, images.version)),
                port: Some(FUNCTIONS_PORT),
                // It answers nobody without the secret, its health check included.
                ready_at: None,
                // Not from Secret Manager: reading it there would take a permission people's code would have too.
                env: [("RELAY_FUNCTIONS_SECRET".to_string(), keys.functions.clone())].into(),
                secrets: BTreeMap::new(),
                after: Vec::new(),
            }],
            always_on: false,
            private_network: false,
            memory_mb: MEMORY_MB,
        };
        let functions_url = client.deploy_system(&functions).await.map_err(fail(STEP_DEPLOY))?.uri;

        let text = |pairs: &[(&str, String)]| pairs.iter().map(|(name, value)| (name.to_string(), value.clone())).collect::<BTreeMap<_, _>>();
        let mut postgrest = text(&[
            ("PGRST_DB_URI", "postgresql://".into()),
            ("PGRST_DB_PRE_CONFIG", "nomi_postgrest.pre_config".into()),
            ("PGHOST", database.inside.host_str().unwrap_or_default().into()),
            ("PGPORT", database.inside.port().unwrap_or(5432).to_string()),
            ("PGDATABASE", DATABASE.into()),
            ("PGUSER", AUTHENTICATOR.into()),
        ]);
        if !self.server.has_private_address() {
            postgrest.insert("PGSSLMODE".into(), self.server.ssl_mode());
        }
        let relay = SystemSpec {
            service: SERVICE.into(),
            identity,
            containers: vec![
                ContainerSpec {
                    name: "relay".into(),
                    image: image(&format!("{}:{}", images.relay, images.version)),
                    port: Some(RELAY_PORT),
                    ready_at: Some("/health".into()),
                    env: text(&[
                        ("RELAY_ENV", PRODUCTION.into()),
                        ("RELAY_ROUTING", "path".into()),
                        ("RELAY_POSTGREST_URL", "http://127.0.0.1:3000".into()),
                        ("RELAY_FUNCTIONS_URL", functions_url.trim_end_matches('/').into()),
                    ]),
                    secrets: kept.clone(),
                    after: Vec::new(),
                },
                ContainerSpec {
                    name: "postgrest".into(),
                    image: image(&images.postgrest),
                    port: None,
                    ready_at: None,
                    env: postgrest,
                    secrets: [("PGPASSWORD".to_string(), kept["RELAY_PGRST_PASSWORD"].clone())].into(),
                    // It stops for good when the login Relay makes for it isn't there yet.
                    after: vec!["relay".into()],
                },
            ],
            always_on: true,
            private_network: true,
            memory_mb: MEMORY_MB,
        };
        let url = client.deploy_system(&relay).await.map_err(fail(STEP_DEPLOY))?.uri;

        self.at(STEP_WAIT).await?;
        let reached = RelayConfig::from_values(Some(&url), Some(&keys.control)).ok_or_else(|| fail(STEP_WAIT)("Google gave it no address"))?;
        wait_for_relay(&self.http, &reached).await.map_err(fail(STEP_WAIT))?;

        self.at(STEP_SETUP).await?;
        let settings = settings(&self.pool, &self.settings_key, &reached.control_url).await.map_err(fail(STEP_SETUP))?;
        save_settings_with_retry(&Relay::new(&self.http, &reached), settings).await.map_err(|e| Failed { step: STEP_SETUP, message: describe(&e) })?;
        sqlx::query("UPDATE shared_production_relay SET url = $1, region = $2").bind(reached.control_url.trim_end_matches('/')).bind(&self.config.region).execute(&self.pool).await.map_err(fail(STEP_SETUP))?;
        Ok(())
    }

    async fn finish(self) {
        let recorded = match self.run().await {
            Ok(()) => {
                tracing::info!("the shared production Relay is ready");
                record(&self.pool, READY, None, None).await
            }
            Err(Failed { step, message }) => {
                tracing::error!(step, %message, "the shared production Relay couldn't be set up");
                record(&self.pool, FAILED, Some(step), Some(&message)).await
            }
        };
        if let Err(e) = recorded {
            tracing::error!(error = %e, "couldn't record how the shared production Relay's setup ended");
        }
    }
}

/// The Google region it runs in when it's the Relay at `url`, `None` when that's another one.
pub(crate) async fn region_at(pool: &PgPool, settings_key: &[u8; 32], url: &str) -> Result<Option<String>, String> {
    let own: Option<Option<String>> = sqlx::query_scalar("SELECT region FROM shared_production_relay WHERE url = $1")
        .bind(url)
        .fetch_optional(pool)
        .await
        .map_err(|e| format!("couldn't read the shared production Relay: {e}"))?;
    match own {
        None => Ok(None),
        Some(Some(region)) => Ok(Some(region)),
        Some(None) => Ok(crate::configuration::cloud_run_for(pool, Some(settings_key)).await.map(|config| config.region)),
    }
}

/// Its settings when it's the Relay at `url`, `None` when that's another one.
pub(crate) async fn settings_at(pool: &PgPool, settings_key: &[u8; 32], url: &str) -> Result<Option<Value>, String> {
    match row(pool).await?.and_then(|row| row.url) {
        Some(own) if own == url => settings(pool, settings_key, url).await.map(Some),
        _ => Ok(None),
    }
}

/// Its settings. Apps on Cloud Run call it from their own addresses whatever hosting is active now.
async fn settings(pool: &PgPool, settings_key: &[u8; 32], url: &str) -> Result<Value, String> {
    let mut settings = relay_settings(pool, settings_key, url, PRODUCTION).await?;
    let base = crate::configuration::apps_base_domain_for(pool).await;
    allow_origin(&mut settings, &base.map_or(".run.app".to_string(), |base| format!(".{base}")));
    let hosting = config::load(pool, Some(settings_key), &config::HOSTING).await.map_err(|e| e.to_string())?.with_env(|name| std::env::var(name).ok());
    if hosting.get("fly_api_token").is_some_and(|token| !token.is_empty()) {
        allow_origin(&mut settings, ".fly.dev");
    }
    for host in crate::relay_backend::verified_domains_on(pool, url).await.map_err(|e| e.to_string())? {
        allow_origin(&mut settings, &format!("https://{host}"));
    }
    Ok(settings)
}

static SETTING_UP: AtomicBool = AtomicBool::new(false);

struct Turn;

impl Turn {
    fn take() -> Option<Self> {
        SETTING_UP.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).ok().map(|_| Self)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        SETTING_UP.store(false, Ordering::Release);
    }
}

/// Starts setting it up (or updating it) in the background and answers how it stands.
pub async fn start_provision(pool: PgPool, http: reqwest::Client, settings_key: [u8; 32], by: Uuid) -> Result<AdminView, (StatusCode, String)> {
    let internal = |e: String| (StatusCode::INTERNAL_SERVER_ERROR, e);
    let incomplete = || (StatusCode::UNPROCESSABLE_ENTITY, MISSING.to_string());
    let images = images(&pool, &settings_key).await.map_err(|_| incomplete())?;
    if too_old(&images.version) {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, TOO_OLD.to_string()));
    }
    let mut config = crate::configuration::cloud_run_for(&pool, Some(&settings_key)).await.ok_or_else(incomplete)?;
    let server = google_databases::server(&pool, &settings_key).await.map_err(internal)?.ok_or_else(incomplete)?;
    if !server.has_private_address() {
        config.network = None;
    }
    let under_way = row(&pool).await.map_err(internal)?.is_some_and(|row| row.state == CREATING && (Utc::now() - row.updated_at).num_seconds() < STALE_AFTER_SECS);
    let turn = if under_way { None } else { Turn::take() };
    if let Some(turn) = turn {
        begin(&pool, &settings_key, &images.version, by).await.map_err(internal)?;
        let setup = Setup { pool: pool.clone(), http, settings_key, config, server };
        tokio::spawn(async move {
            let _turn = turn;
            setup.finish().await;
        });
    }
    admin_view(&pool, &settings_key).await.map_err(internal)
}

/// How to call it, when it's ready.
async fn reached(row: &Row, settings_key: &[u8; 32]) -> Result<RelayConfig, String> {
    match row.state.as_str() {
        READY => {}
        CREATING => return Err(STILL_SETTING_UP.to_string()),
        _ => return Err(NOT_WORKING.to_string()),
    }
    let keys = Keys::open(settings_key, &row.keys)?;
    RelayConfig::from_values(row.url.as_deref(), Some(&keys.control)).ok_or_else(|| NOT_WORKING.to_string())
}

/// How to call it, set up first when it isn't there or its last setup failed. A publish waits for
/// that; whoever pressed Publish has had an answer long before.
async fn ready(pool: &PgPool, http: &reqwest::Client, settings_key: &[u8; 32], by: Uuid) -> Result<RelayConfig, String> {
    if let Some(row) = row(pool).await?.filter(|row| row.state == READY) {
        return reached(&row, settings_key).await;
    }
    if !admin_view(pool, settings_key).await?.can_provision {
        return Err(NOT_SET_UP.to_string());
    }
    start_provision(pool.clone(), http.clone(), *settings_key, by).await.map_err(|(_, why)| {
        tracing::error!(%why, "the shared production Relay couldn't be started for a publish");
        NOT_WORKING.to_string()
    })?;
    let until = tokio::time::Instant::now() + READY_WITHIN;
    loop {
        let now = row(pool).await?.ok_or(NOT_WORKING)?;
        if now.state != CREATING || tokio::time::Instant::now() >= until {
            return reached(&now, settings_key).await;
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
}

/// Whether the project's live backend, and maybe people's data, is already somewhere. A first try
/// at Shipyard that never worked leaves an address too, but with no app ever online there's nothing
/// behind it.
async fn lives_elsewhere(pool: &PgPool, project_id: Uuid) -> Result<bool, String> {
    let Some(stack) = project_relays::stack(pool, project_id, PRODUCTION).await? else { return Ok(false) };
    if stack.url.is_none() {
        return Ok(false);
    }
    if stack.state != project_relays::FAILED && stack.state != project_relays::CREATING {
        return Ok(true);
    }
    sqlx::query_scalar(
        "SELECT r.version = $3 OR EXISTS (SELECT 1 FROM project_publishes p WHERE p.project_id = $1 AND p.environment = $2 AND p.status = 'succeeded') \
         FROM project_relays r WHERE r.project_id = $1 AND r.env = $2",
    )
    .bind(project_id)
    .bind(PRODUCTION)
    .bind(project_relays::SHARED_DEV_VERSION)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("couldn't read the project's backend: {e}"))
}

/// Gives the project its live backend here unless it has one already. Answers whether it has one here
/// now. Only an app that isn't for Cloud Run, on a Nomi where this can't be set up, gets one of its
/// own at Shipyard instead; for Cloud Run, its publish says what's missing.
pub(crate) async fn join(pool: &PgPool, http: &reqwest::Client, settings_key: &[u8; 32], project_id: Uuid) -> Result<bool, String> {
    if lives_elsewhere(pool, project_id).await? {
        return Ok(false);
    }
    let target = crate::shipyard::load_target(pool, project_id).await.map_err(|e| e.to_string())?.ok_or("the project no longer exists")?;
    let hosting = config::load(pool, Some(settings_key), &config::HOSTING).await.map_err(|e| e.to_string())?.with_env(|name| std::env::var(name).ok());
    let configured: HostingProvider = config::hosting_provider(&hosting);
    let on_cloud_run = choose_deploy_provider(configured, &target, Database::None, true) == DeployProviderKind::CloudRun;
    if !on_cloud_run && !admin_view(pool, settings_key).await?.can_provision {
        return Ok(false);
    }
    let shared = ready(pool, http, settings_key, target.user_id).await?;
    let relay = Relay::new(http, &shared);
    ensure_backend_with_retry(&relay, project_id, &target.name).await.map_err(|e| {
        tracing::error!(%project_id, error = %describe(&e), "couldn't add a project to the shared production Relay");
        "The app's backend couldn't be set up just now. Publish again in a moment.".to_string()
    })?;
    bring_secrets(pool, http, settings_key, &relay, project_id).await;
    project_relays::upsert_shared_ready(pool, settings_key, project_id, PRODUCTION, &shared.control_url, &shared.control_key).await?;
    tracing::info!(%project_id, "a project's live backend is on the shared production Relay");
    Ok(true)
}

/// The project's own secrets, for its functions here. One kept somewhere else has to be set again,
/// which the publish itself asks for too.
async fn bring_secrets(pool: &PgPool, http: &reqwest::Client, settings_key: &[u8; 32], relay: &Relay<'_>, project_id: Uuid) {
    let names = crate::routes::project_secrets::names(pool, project_id).await.unwrap_or_default();
    let Some(config) = crate::configuration::cloud_run_for(pool, Some(settings_key)).await else { return };
    let client = CloudRunClient::new(http, &config);
    let of_relay = [crate::relay_ops::SECRET_URL, crate::relay_ops::SECRET_ANON_KEY, crate::relay_ops::SECRET_SERVICE_KEY];
    for name in names.iter().filter(|name| !of_relay.contains(&name.as_str())) {
        match client.secret_value(&secret_id(project_id, name)).await {
            Ok(Some(value)) => {
                if let Err(e) = relay.put_secret(project_id, name, Some(&value)).await {
                    tracing::warn!(%project_id, name, error = %describe(&e), "couldn't give a secret to the project's live functions");
                }
            }
            Ok(None) => {}
            Err(e) => tracing::warn!(%project_id, name, error = %e, "couldn't read a secret for the project's live functions"),
        }
    }
}

/// Removes a deleted project's live data, when it was here.
pub(crate) async fn forget(pool: &PgPool, http: &reqwest::Client, settings_key: &[u8; 32], project_id: Uuid) -> Result<(), String> {
    let Some(row) = row(pool).await? else { return Ok(()) };
    let here = project_relays::stack(pool, project_id, PRODUCTION).await?.and_then(|stack| stack.url).is_some_and(|url| Some(url) == row.url);
    if !here {
        return Ok(());
    }
    let shared = reached(&row, settings_key).await?;
    match Relay::new(http, &shared).delete_backend(project_id).await {
        Ok(_) | Err(nomi_relay_client::RelayError::NotFound(_)) => Ok(()),
        Err(e) => Err(describe(&e)),
    }
}

#[cfg(test)]
mod tests {
    use super::too_old;

    #[test]
    fn the_version_used_when_none_is_set_runs_at_google() {
        assert!(too_old("0.1.5"));
        assert!(!too_old(nomi_shipyard::manifest::DEFAULT_RELAY_VERSION));
    }
}

//! Admin → Configuration: attachments, file storage, Google, email and the agent loop, saved in
//! Nomi's database instead of the server's environment (which stays the fallback). Seeing it takes
//! the `configuration` area; changing it takes `manage`, since it holds secrets.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use nomi_auth::catalog::{MANAGE, VIEW};
use nomi_auth::extractor::AuthClaims;
use nomi_settings::config::{self, ConfigError, FieldView, SectionDef};

use crate::app::AppState;
use crate::routes::admin_access::require_admin_owned;
use crate::routes::deploy::ApiError;
use crate::sandbox_check::{self, Reason, Step};

const AREA: &str = "configuration";

#[derive(Serialize)]
pub struct SectionView {
    pub name: &'static str,
    pub fields: Vec<FieldView>,
}

#[derive(Serialize)]
pub struct ConfigurationView {
    pub sections: Vec<SectionView>,
    pub can_manage: bool,
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

async fn section_view(state: &AppState, def: &'static SectionDef) -> Result<SectionView, ApiError> {
    let fields = config::view(&state.pool, Some(&state.settings_key), def, env)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("couldn't read the configuration: {e}")))?;
    Ok(SectionView { name: def.name, fields })
}

/// `GET /api/admin/configuration`: every section, with where each value comes from.
pub async fn get(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<ConfigurationView>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let mut sections = Vec::new();
    for def in config::SECTIONS {
        sections.push(section_view(&state, def).await?);
    }
    Ok(Json(ConfigurationView { sections, can_manage: claims.has_permission("admin", AREA, MANAGE) }))
}

#[derive(Deserialize)]
pub struct SaveRequest {
    /// Field → value. An empty value goes back to the environment; an empty secret keeps the
    /// saved one.
    #[serde(deserialize_with = "text_values")]
    pub values: BTreeMap<String, String>,
}

/// Each value as text: a number or true/false sent as itself (a form's number input does) is
/// taken as written, and null as empty.
fn text_values<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BTreeMap<String, String>, D::Error> {
    BTreeMap::<String, Value>::deserialize(deserializer)?
        .into_iter()
        .map(|(field, value)| {
            let text = match value {
                Value::String(text) => text,
                Value::Number(number) => number.to_string(),
                Value::Bool(flag) => flag.to_string(),
                Value::Null => String::new(),
                other => return Err(D::Error::custom(format!("{field}: expected text, a number or true/false, got {other}"))),
            };
            Ok((field, text))
        })
        .collect()
}

/// Why storage can't be saved as `changes` asks, if it can't: a bucket needs both keys, whether
/// they're saved here or come from the environment. `saved` answers what's saved for a field;
/// `env` what the environment has for it (a field that's cleared falls back to the environment).
fn storage_problem(saved: impl Fn(&str) -> Option<String>, env: impl Fn(&str) -> Option<String>, changes: &BTreeMap<String, String>) -> Option<&'static str> {
    let after = |field: &str| match changes.get(field).map(|v| v.trim()) {
        Some("") if field != "secret_access_key" => env(field),
        Some("") | None => saved(field).or_else(|| env(field)),
        Some(value) => Some(value.to_string()),
    };
    (after("bucket").is_some() && (after("access_key_id").is_none() || after("secret_access_key").is_none()))
        .then_some("a bucket needs an access key ID and a secret access key")
}

/// What's wrong with the production database's addresses in `changes`, if anything. `has_direct`:
/// whether the direct one is set already.
fn production_database_problem(has_direct: bool, changes: &BTreeMap<String, String>) -> Option<&'static str> {
    let typed = |field: &str| changes.get(field).map(|value| value.trim()).filter(|value| !value.is_empty());
    let (pooler, direct) = (typed("prod_transaction_pooler_url"), typed("prod_direct_url"));
    if [pooler, direct].into_iter().flatten().any(|address| crate::app_database::checked(address).is_none()) {
        return Some("a production address has to look like postgres://login:password@host:5432/database");
    }
    (pooler.is_some() && direct.is_none() && !has_direct).then_some("add the production database's direct address too; the pooler isn't used without it")
}

/// What a section needs as a whole, beyond each field being valid on its own.
async fn check_whole(state: &AppState, def: &'static SectionDef, values: &BTreeMap<String, String>) -> Result<(), ApiError> {
    if def.name == config::SUMOPOD.name {
        let set = crate::app_database::shared_server(&state.pool, &state.settings_key)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("couldn't read the configuration: {e}")))?;
        return match production_database_problem(set.get("prod_direct_url").is_some(), values) {
            Some(why) => Err((StatusCode::UNPROCESSABLE_ENTITY, why.to_string())),
            None => Ok(()),
        };
    }
    if def.name != config::STORAGE.name {
        return Ok(());
    }
    let saved = config::load(&state.pool, Some(&state.settings_key), def)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("couldn't read the configuration: {e}")))?
        .with_env(|_| None);
    let from_env = |field: &str| def.fields.iter().find(|f| f.name == field).and_then(|f| f.env.and_then(env)).filter(|v| !v.trim().is_empty());
    match storage_problem(|field| saved.get(field), from_env, values) {
        Some(why) => Err((StatusCode::UNPROCESSABLE_ENTITY, why.to_string())),
        None => Ok(()),
    }
}

/// `PUT /api/admin/configuration/:section`: saves the section's changed fields, all or nothing.
pub async fn save(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(section): Path<String>,
    Json(req): Json<SaveRequest>,
) -> Result<Json<SectionView>, ApiError> {
    require_admin_owned(&claims, AREA, MANAGE)?;
    let def = config::section_named(&section).ok_or((StatusCode::NOT_FOUND, format!("there's no {section} section")))?;
    check_whole(&state, def, &req.values).await?;
    config::save(&state.pool, &state.settings_key, def, &req.values, claims.sub).await.map_err(|e| match e {
        ConfigError::Invalid(why) => (StatusCode::UNPROCESSABLE_ENTITY, why),
        ConfigError::NoKey => (StatusCode::SERVICE_UNAVAILABLE, e.to_string()),
        ConfigError::Db(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("couldn't save the configuration: {e}")),
    })?;
    tracing::info!(user = %claims.sub, section = def.name, fields = ?req.values.keys().collect::<Vec<_>>(), "configuration saved");

    if def.name == config::STORAGE.name {
        let s3 = crate::configuration::storage().await;
        if let Some(s3) = &s3 {
            tracing::info!(bucket = %s3.bucket(), "reloaded S3 storage configuration from database");
        } else {
            tracing::info!("storage reset to disk");
        }
        state.project_storage.reload(s3.clone());
        nomi_storage::blob::update_attachment_store(s3.clone());
        nomi_soul::reload_s3(s3);
        tokio::spawn(async {
            let _ = nomi_soul::global().boot_sync().await;
        });
    }

    if def.name == config::SANDBOX.name || def.name == config::HOSTING.name || def.name == config::RELAY.name {
        let pool = state.pool.clone();
        let http = state.http_client.clone();
        let key = state.settings_key;
        tokio::spawn(async move {
            crate::relay_backend::refresh_shared_dev_origins(&pool, &http, Some(&key)).await;
        });
    }

    Ok(Json(section_view(&state, def).await?))
}

#[derive(Deserialize, Default)]
pub struct TestStorageRequest {
    #[serde(default, deserialize_with = "text_values")]
    pub values: BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct TestStorageResponse {
    pub success: bool,
    pub message: String,
    /// What else a publish needs, for hosting made of several parts.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<crate::google_readiness::Check>,
}

/// `POST /api/admin/configuration/storage/test`: tests the S3 connection with provided or saved credentials.
pub async fn test_storage(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<TestStorageRequest>,
) -> Result<Json<TestStorageResponse>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;

    let def = &config::STORAGE;
    let saved = config::load(&state.pool, Some(&state.settings_key), def)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("couldn't read storage configuration: {e}")))?
        .with_env(env);

    let get_val = |field: &str| {
        if let Some(val) = req.values.get(field) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        saved.get(field)
    };

    let s3 = nomi_storage::build_from(get_val).await;
    let Some(s3) = s3 else {
        return Ok(Json(TestStorageResponse {
            success: false,
            message: "Storage configuration is incomplete. Bucket, Access Key ID, and Secret Access Key are required.".to_string(), checks: Vec::new() }));
    };

    match s3.test_connection().await {
        Ok(()) => Ok(Json(TestStorageResponse {
            success: true,
            message: format!("Successfully verified read, write, and delete permissions on bucket '{}'.", s3.bucket()), checks: Vec::new() })),
        Err(err) => Ok(Json(TestStorageResponse {
            success: false,
            message: err, checks: Vec::new() })),
    }
}

/// `GET /api/admin/configuration/relay/dev`: status of the single shared development Relay stack
/// on Shipyard (whether it is provisioned, creating, ready or failed, and its public URL).
pub async fn get_shared_dev_relay(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<crate::shared_dev_relay::AdminView>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let view = crate::shared_dev_relay::admin_view(&state.pool, &state.settings_key, state.shipyard.is_some())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(view))
}

/// `POST /api/admin/configuration/relay/dev/provision`: provisions (or updates/retries) the single
/// shared development Relay stack on Shipyard in the background and returns its updated status.
pub async fn provision_shared_dev_relay(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<(StatusCode, Json<crate::shared_dev_relay::AdminView>), ApiError> {
    require_admin_owned(&claims, AREA, MANAGE)?;
    let shipyard = state
        .shipyard
        .clone()
        .ok_or((StatusCode::UNPROCESSABLE_ENTITY, "Shipyard isn't configured on this Nomi.".to_string()))?;
    let view = crate::shared_dev_relay::start_provision(state.pool.clone(), state.http_client.clone(), shipyard, state.settings_key, claims.sub).await?;
    tracing::info!(user = %claims.sub, state = %view.state, "shared development Relay provisioning triggered");
    Ok((StatusCode::ACCEPTED, Json(view)))
}

/// `GET /api/admin/configuration/relay/production`: how the Relay that published apps share at
/// Google Cloud stands.
pub async fn get_shared_production_relay(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<crate::shared_production_relay::AdminView>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let view = crate::shared_production_relay::admin_view(&state.pool, &state.settings_key).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(view))
}

/// `POST /api/admin/configuration/relay/production/provision`: sets it up, or updates it, in the
/// background.
pub async fn provision_shared_production_relay(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<(StatusCode, Json<crate::shared_production_relay::AdminView>), ApiError> {
    require_admin_owned(&claims, AREA, MANAGE)?;
    let view = crate::shared_production_relay::start_provision(state.pool.clone(), state.http_client.clone(), state.settings_key, claims.sub).await?;
    tracing::info!(user = %claims.sub, state = %view.state, "shared production Relay setup triggered");
    Ok((StatusCode::ACCEPTED, Json(view)))
}

/// `GET /api/admin/configuration/hosting/google`: how setting up Google Cloud stands.
pub async fn get_google_setup(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<crate::google_setup::View>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    crate::google_setup::view(&state.pool, &state.settings_key).await.map(Json).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))
}

/// `POST /api/admin/configuration/hosting/google/setup`: sets it up in the background.
pub async fn start_google_setup(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<crate::google_setup::Request>,
) -> Result<(StatusCode, Json<crate::google_setup::View>), ApiError> {
    require_admin_owned(&claims, AREA, MANAGE)?;
    let view = crate::google_setup::start(state.pool.clone(), state.http_client.clone(), state.settings_key, claims.sub, req).await?;
    tracing::info!(user = %claims.sub, state = %view.state, "Google Cloud setup triggered");
    Ok((StatusCode::ACCEPTED, Json(view)))
}

/// `POST /api/admin/configuration/hosting/test`: verifies Cloudflare Workers for Platforms
/// credentials and Dispatch Namespace access using provided or saved values.
pub async fn test_hosting(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<TestStorageRequest>,
) -> Result<Json<TestStorageResponse>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;

    let saved = config::load(&state.pool, Some(&state.settings_key), &config::HOSTING)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("couldn't read hosting configuration: {e}")))?
        .with_env(env);

    let mut merged = BTreeMap::new();
    for field in config::HOSTING.fields {
        let val = req
            .values
            .get(field.name)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .or_else(|| saved.get(field.name));
        if let Some(val) = val {
            merged.insert(field.name, val);
        }
    }
    let section = config::Section::from_pairs(merged);
    match config::hosting_provider(&section) {
        config::HostingProvider::Fly => {
            let Some(fly_cfg) = crate::configuration::fly_from_section(&section, false) else {
                return Ok(Json(TestStorageResponse {
                    success: false,
                    message: "Fly.io API Token and Org Slug are required.".to_string(), checks: Vec::new() }));
            };
            let client = nomi_fly::FlyClient::new(&state.http_client, &fly_cfg);
            match client.verify_access().await {
                Ok(list) => Ok(Json(TestStorageResponse {
                    success: true,
                    message: format!(
                        "Connected to Fly.io organization '{}' ({} app(s)).",
                        fly_cfg.org_slug, list.total_apps
                    ), checks: Vec::new() })),
                Err(err) => Ok(Json(TestStorageResponse {
                    success: false,
                    message: err.to_string(), checks: Vec::new() })),
            }
        }
        config::HostingProvider::CloudRun => {
            let refused = |message: String| Ok(Json(TestStorageResponse { success: false, message, checks: Vec::new() }));
            if let Some(Err(why)) = section.get("gcp_service_account_key").map(|key| nomi_cloudrun::ServiceAccountKey::parse(&key)) {
                return refused(why.to_string());
            }
            let Some(cfg) = crate::configuration::cloud_run_from_section(&section) else {
                return refused("A Google service account key and an Artifact Registry repository are required.".to_string());
            };
            let checks = crate::google_readiness::checks(&state, &section, &cfg).await;
            let waiting = checks.iter().filter(|check| !check.ok).count();
            let message = match waiting {
                0 => "Everything a publish to Google needs is ready.".to_string(),
                1 => "1 part isn't ready yet.".to_string(),
                more => format!("{more} parts aren't ready yet."),
            };
            Ok(Json(TestStorageResponse { success: waiting == 0, message, checks }))
        }
        config::HostingProvider::Cloudflare => {
            let Some(cf_cfg) = crate::configuration::cloudflare_from_section(&section, false) else {
                return Ok(Json(TestStorageResponse {
                    success: false,
                    message: "Cloudflare Account ID and API Token are required.".to_string(), checks: Vec::new() }));
            };

            let client = nomi_cloudflare::CloudflareClient::new(&state.http_client, &cf_cfg);
            match client.verify_namespace().await {
                Ok(_) => Ok(Json(TestStorageResponse {
                    success: true,
                    message: format!(
                        "Connected to Cloudflare Workers for Platforms dispatch namespace '{}'.",
                        cf_cfg.dispatch_namespace
                    ), checks: Vec::new() })),
                Err(err) => Ok(Json(TestStorageResponse {
                    success: false,
                    message: err.to_string(), checks: Vec::new() })),
            }
        }
        config::HostingProvider::Shipyard => {
            if state.shipyard.is_some() {
                Ok(Json(TestStorageResponse {
                    success: true,
                    message: "Shipyard hosting is configured on this server.".to_string(), checks: Vec::new() }))
            } else {
                Ok(Json(TestStorageResponse {
                    success: false,
                    message: "Shipyard isn't configured on this server.".to_string(), checks: Vec::new() }))
            }
        }
    }
}

#[derive(Serialize)]
pub struct TestSandboxResponse {
    pub success: bool,
    pub message: String,
    pub provider: String,
    pub step: Option<Step>,
    pub reason: Option<Reason>,
    /// What the provider or the command answered, without its codes.
    pub said: Option<String>,
    /// Fields to fill in before it can be tested.
    pub missing: Vec<&'static str>,
    /// The test sandbox, when it could not be deleted.
    pub left_behind: Option<String>,
}

/// `POST /api/admin/configuration/sandbox/test`: makes a real sandbox with the provided or saved
/// values, uses it and deletes it. It costs money at the provider, so it takes `manage`.
pub async fn test_sandbox(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<TestStorageRequest>,
) -> Result<Json<TestSandboxResponse>, ApiError> {
    require_admin_owned(&claims, AREA, MANAGE)?;
    let read = |def| config::load(&state.pool, Some(&state.settings_key), def);
    let unreadable = |e: sqlx::Error| (StatusCode::INTERNAL_SERVER_ERROR, format!("couldn't read the sandbox configuration: {e}"));
    let saved = read(&config::SANDBOX).await.map_err(unreadable)?.with_env(env);
    let shared = read(&config::SUMOPOD).await.map_err(unreadable)?.with_env(env);
    let section = config::Section::from_pairs(config::SANDBOX.fields.iter().filter_map(|field| {
        let typed = req.values.get(field.name).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        typed.or_else(|| saved.get(field.name)).map(|value| (field.name, value))
    }));
    let provider_name = config::sandbox_provider(&section).to_string();
    let cfg = match crate::configuration::sandbox_to_test(&section, &shared) {
        Ok(cfg) => cfg,
        Err(missing) => {
            return Ok(Json(TestSandboxResponse {
                success: false,
                message: "Some settings are still empty.".to_string(),
                provider: provider_name,
                step: None,
                reason: Some(Reason::NotSetUp),
                said: None,
                missing,
                left_behind: None,
            }))
        }
    };
    tracing::info!(user = %claims.sub, provider = %provider_name, "sandbox test: started");
    // On its own task, so a closed tab can't stop it before the sandbox is deleted.
    let outcome = tokio::spawn(async move {
        let provider = crate::configuration::build_sandbox_provider(&cfg, &state.http_client);
        sandbox_check::run(&state.pool, provider.as_ref(), &cfg).await
    })
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("the sandbox test stopped: {e}")))?;
    let success = outcome.failure.is_none();
    tracing::info!(provider = %provider_name, success, failure = ?outcome.failure, left_behind = ?outcome.left_behind, "sandbox test: finished");
    let (step, reason, said) = outcome.failure.map_or((None, None, None), |f| (Some(f.step), Some(f.reason), f.said));
    Ok(Json(TestSandboxResponse {
        success,
        message: if success { "The test sandbox worked." } else { "The test sandbox didn't work." }.to_string(),
        provider: provider_name,
        step,
        reason,
        said,
        missing: Vec::new(),
        left_behind: outcome.left_behind.map(|id| id.0),
    }))
}

/// `GET /api/admin/configuration/build_runner/shipyard`: status of the Shipyard sandbox build
/// runner container (`nomi-platform / nomi-build-runner`).
pub async fn get_shipyard_builder(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<crate::shipyard_builder::ShipyardBuilderStatus>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let status = crate::shipyard_builder::status_view(
        &state.pool,
        &state.settings_key,
        state.shipyard.is_some(),
    )
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(status))
}

/// `POST /api/admin/configuration/build_runner/shipyard/provision`: provisions or updates the
/// Shipyard sandbox build runner container (`nomi-platform / nomi-build-runner`) and saves its URL
/// and secret key in `BUILD_RUNNER`.
pub async fn provision_shipyard_builder(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<crate::shipyard_builder::ShipyardBuilderStatus>, ApiError> {
    require_admin_owned(&claims, AREA, MANAGE)?;
    let shipyard = state
        .shipyard
        .clone()
        .ok_or((StatusCode::UNPROCESSABLE_ENTITY, "Shipyard isn't configured on this Nomi.".to_string()))?;
    crate::shipyard_builder::provision_now(
        &state.pool,
        &state.http_client,
        &shipyard,
        &state.settings_key,
        Some(claims.sub),
    )
    .await
    .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
    let status = crate::shipyard_builder::status_view(&state.pool, &state.settings_key, true)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(status))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changes(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    fn keys(field: &str) -> Option<String> {
        matches!(field, "access_key_id" | "secret_access_key").then(|| format!("{field}-value"))
    }

    #[test]
    fn a_bucket_needs_both_keys_from_here_or_the_environment() {
        let nothing = |_: &str| None;
        assert!(storage_problem(nothing, nothing, &changes(&[("bucket", "files")])).is_some());
        assert!(storage_problem(nothing, nothing, &changes(&[("bucket", "files"), ("access_key_id", "id")])).is_some());
        assert!(storage_problem(nothing, nothing, &changes(&[("bucket", "files"), ("access_key_id", "id"), ("secret_access_key", "s")])).is_none());
        assert!(storage_problem(keys, nothing, &changes(&[("bucket", "files")])).is_none(), "keys saved before");
        assert!(storage_problem(nothing, keys, &changes(&[("bucket", "files")])).is_none(), "keys in the environment");
        assert!(storage_problem(nothing, nothing, &changes(&[("region", "eu-west-1")])).is_none(), "no bucket, nothing needed");
    }

    #[test]
    fn a_cleared_key_falls_back_to_the_environment_and_an_empty_secret_keeps_the_saved_one() {
        let nothing = |_: &str| None;
        let cleared = changes(&[("bucket", "files"), ("access_key_id", ""), ("secret_access_key", "")]);
        assert!(storage_problem(keys, nothing, &cleared).is_some(), "the saved ID is gone and the environment has none");
        assert!(storage_problem(keys, keys, &cleared).is_none(), "the environment's ID takes over");
    }

    #[test]
    fn numbers_and_flags_are_saved_as_the_text_they_were_typed_as() {
        let req: SaveRequest = serde_json::from_str(r#"{"values":{"host":"smtp.example.com","port":587,"tls":true,"from":null}}"#).unwrap();
        assert_eq!(req.values, changes(&[("host", "smtp.example.com"), ("port", "587"), ("tls", "true"), ("from", "")]));
        assert!(serde_json::from_str::<SaveRequest>(r#"{"values":{"port":[587]}}"#).is_err(), "a list isn't a value");
    }
}

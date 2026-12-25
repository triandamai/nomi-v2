//! Fly.io Machines app deployment orchestration: compiles user projects into Node/static
//! `.tar.gz` bundles via `RoutingBuildRunner`, stores artifacts in `project_storage`, provisions
//! isolated scale-to-zero Fly Machines (`shared-cpu-1x`, 256MB RAM, `autostop: "stop"`,
//! `autostart: true`, `min_machines_running: 0`, free `shared_v4` + `v6`), serves artifacts over
//! scoped HMAC-authenticated URLs, and supports instant zero-rebuild rollbacks.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::IntoResponse;
use nomi_fly::{
    build_machine_config, sign_artifact_token, verify_artifact_token, FlyAppsConfig, FlyClient,
    FlyError, FlyMachineSpec,
};
use nomi_shipyard::ShipyardConfig;
use nomi_storage::ProjectStore;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::app::AppState;
use crate::build_runner::{BuildError, BuildRequest, RoutingBuildRunner};
use crate::project_ops::ShipyardAccess;
use crate::routes::deploy::{internal, publish_row_for, ApiError, PublishRow};
use crate::shipyard::{announce_publish_outcome, ProjectTarget, PublishFailure};

pub const PROVIDER_FLY: &str = "fly";
const DEFAULT_ENV: &str = "production";
/// How long building and pushing a publish's image may take in all.
const IMAGE_TIMEOUT: Duration = Duration::from_secs(15 * 60);
const MAX_FLY_APP_NAME_LEN: usize = 63;

pub fn fly_error(e: FlyError) -> ApiError {
    match e {
        FlyError::Rejected { status: 409, message } => (StatusCode::CONFLICT, message),
        FlyError::Rejected { message, .. } => (StatusCode::UNPROCESSABLE_ENTITY, message),
        FlyError::NotFound(message) => (StatusCode::NOT_FOUND, message),
        FlyError::Unauthorized(message) => {
            tracing::error!(%message, "Fly.io rejected Nomi's API token");
            (
                StatusCode::BAD_GATEWAY,
                "Fly.io rejected Nomi's API token".to_string(),
            )
        }
        FlyError::Unavailable(message) => {
            tracing::warn!(%message, "Fly.io API unavailable");
            (
                StatusCode::BAD_GATEWAY,
                "Fly.io couldn't be reached. Try again in a moment.".to_string(),
            )
        }
    }
}

pub fn fly_app_url(app_name: &str) -> String {
    format!("https://{app_name}.fly.dev")
}

pub fn app_name_for_env(base_name: &str, environment: &str) -> String {
    if environment == DEFAULT_ENV {
        return clamp_fly_name(base_name);
    }
    clamp_fly_name(&format!("{base_name}-{environment}"))
}

fn clamp_fly_name(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.to_ascii_lowercase().chars() {
        let mapped = if ch.is_ascii_alphanumeric() || ch == '-' {
            ch
        } else {
            '-'
        };
        if mapped == '-' && prev_dash {
            continue;
        }
        prev_dash = mapped == '-';
        out.push(mapped);
    }
    let trimmed = out.trim_matches('-');
    let mut clamped: String = trimmed.chars().take(MAX_FLY_APP_NAME_LEN).collect();
    clamped = clamped.trim_end_matches('-').to_string();
    if clamped.is_empty() {
        "nomi-app".to_string()
    } else {
        clamped
    }
}

pub fn generate_fly_app_name(prefix: &str, project_name: &str, project_id: Uuid) -> String {
    let slug = nomi_shipyard::app_slug(project_name, &project_id.to_string());
    let short_id = &project_id.simple().to_string()[..8];
    let with_env = crate::routes::domain::apply_domain_suffix(&format!("{prefix}-{slug}-{short_id}"));
    clamp_fly_name(&with_env)
}

pub fn artifact_base_url() -> Result<String, ApiError> {
    let from_env = |name: &str| {
        std::env::var(name)
            .ok()
            .map(|v| v.trim().trim_end_matches('/').to_string())
            .filter(|v| !v.is_empty())
    };
    from_env("FLY_ARTIFACT_BASE_URL")
        .or_else(|| from_env("PUBLIC_API_URL"))
        .or_else(crate::public_url::app_url)
        .ok_or((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Set FLY_ARTIFACT_BASE_URL, PUBLIC_API_URL, or APP_URL so Fly.io Machines can download built app bundles.".to_string(),
        ))
}

async fn require_fly_hosting(
    pool: &PgPool,
    settings_key: Option<&[u8; 32]>,
) -> Result<FlyAppsConfig, ApiError> {
    crate::configuration::fly_hosting_for(pool, settings_key)
        .await
        .or(crate::configuration::fly_credentials_for(pool, settings_key).await)
        .ok_or((
            StatusCode::SERVICE_UNAVAILABLE,
            "Fly.io hosting isn't configured yet. Set API Token and Org Slug under Admin → Configuration → Hosting.".to_string(),
        ))
}

pub async fn ensure_fly_app_name(
    pool: &PgPool,
    target: &ProjectTarget,
    prefix: &str,
) -> Result<String, ApiError> {
    if let Some(existing) = target.fly_app_name.as_deref().filter(|s| !s.is_empty()) {
        if target.deploy_provider != PROVIDER_FLY {
            sqlx::query("UPDATE projects SET deploy_provider = 'fly' WHERE id = $1")
                .bind(target.id)
                .execute(pool)
                .await
                .map_err(internal("failed to mark project deploy provider"))?;
        }
        return Ok(existing.to_string());
    }

    let base_candidate = generate_fly_app_name(prefix, &target.name, target.id);
    for attempt in 0..8u32 {
        let candidate = if attempt == 0 {
            base_candidate.clone()
        } else {
            let short = &Uuid::new_v4().simple().to_string()[..4];
            clamp_fly_name(&format!("{}-{short}", &base_candidate[..base_candidate.len().min(58)]))
        };
        let updated = sqlx::query(
            "UPDATE projects SET fly_app_name = $2, deploy_provider = 'fly', updated_at = now() \
             WHERE id = $1 AND NOT EXISTS (SELECT 1 FROM projects p2 WHERE p2.fly_app_name = $2 AND p2.id <> $1)",
        )
        .bind(target.id)
        .bind(&candidate)
        .execute(pool)
        .await
        .map_err(internal("failed to reserve Fly.io app name"))?;

        if updated.rows_affected() == 1 {
            return Ok(candidate);
        }
    }

    Err((
        StatusCode::CONFLICT,
        "couldn't reserve a unique Fly.io app name; try renaming the project".to_string(),
    ))
}

/// What an app on Relay reads to reach its production backend: the values its build may show
/// anyone, and the ones only the server gets.
pub(crate) async fn relay_env(
    state: &impl ShipyardAccess,
    project_id: Uuid,
    relay: Option<&nomi_relay_client::RelayConfig>,
    user_id: Uuid,
) -> (Vec<(String, String)>, Vec<(String, String)>) {
    let mut public_env = Vec::new();
    let mut app_secrets = Vec::new();
    if crate::relay_ops::on_relay(state.pool(), project_id)
        .await
        .unwrap_or(false)
    {
        if let Some(relay_cfg) = relay {
            if let Ok(found) = nomi_relay_client::Relay::new(state.http_client(), relay_cfg)
                .backend(project_id)
                .await
            {
                if let Some(prod) = found.environment(DEFAULT_ENV) {
                    public_env.push(("PUBLIC_NOMI_URL".to_string(), prod.url.clone()));
                    public_env.push(("PUBLIC_NOMI_KEY".to_string(), prod.anon_key.clone()));
                    app_secrets.push(("PUBLIC_NOMI_URL".to_string(), prod.url.clone()));
                    app_secrets.push(("PUBLIC_NOMI_KEY".to_string(), prod.anon_key.clone()));
                    app_secrets.push((crate::relay_ops::SECRET_URL.to_string(), prod.url.clone()));
                    app_secrets.push((
                        crate::relay_ops::SECRET_ANON_KEY.to_string(),
                        prod.anon_key.clone(),
                    ));
                    app_secrets.push((
                        crate::relay_ops::SECRET_SERVICE_KEY.to_string(),
                        prod.service_key.clone(),
                    ));
                    for name in [
                        crate::relay_ops::SECRET_URL,
                        crate::relay_ops::SECRET_ANON_KEY,
                        crate::relay_ops::SECRET_SERVICE_KEY,
                    ] {
                        let _ = sqlx::query(
                            "INSERT INTO project_secrets (project_id, name, updated_by) VALUES ($1, $2, $3) \
                             ON CONFLICT (project_id, name) DO UPDATE SET updated_by = $3, updated_at = now()",
                        )
                        .bind(project_id)
                        .bind(name)
                        .bind(user_id)
                        .execute(state.pool())
                        .await;
                    }
                }
            }
        }
    }
    (public_env, app_secrets)
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn start_fly_publish(
    state: &impl ShipyardAccess,
    target: &ProjectTarget,
    environment: &str,
    files: Vec<(String, Vec<u8>)>,
    relay: Option<nomi_relay_client::RelayConfig>,
    user_id: Uuid,
    agent: Option<&str>,
    custom_runner: Option<Arc<RoutingBuildRunner>>,
) -> Result<PublishRow, ApiError> {
    let settings_key = state.settings_key();
    let fly_cfg = require_fly_hosting(state.pool(), settings_key.as_ref()).await?;
    let artifact_base = artifact_base_url()?;
    let signing_key = settings_key.ok_or((
        StatusCode::SERVICE_UNAVAILABLE,
        "SETTINGS_ENCRYPTION_KEY must be set to sign Fly.io artifact downloads.".to_string(),
    ))?;

    if let Err(refused) = crate::relay_ops::apply_before_publish(
        state.pool(),
        state.http_client(),
        relay.as_ref(),
        target.id,
        &files,
    )
    .await
    {
        if agent.is_some() {
            crate::shipyard::notify_admins(state.pool(), target.id, "backend_failed", &refused.1)
                .await;
        }
        return Err(refused);
    }

    let (public_env, app_secrets) = relay_env(state, target.id, relay.as_ref(), user_id).await;

    let base_app_name = ensure_fly_app_name(state.pool(), target, &fly_cfg.app_prefix).await?;
    let app_name = app_name_for_env(&base_app_name, environment);
    let live_url = fly_app_url(&app_name);

    let publish_id = Uuid::new_v4();
    let source_snapshot = crate::source_snapshot::build(target.id, target.files_version, &files)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, format!("failed to create immutable source snapshot: {error}")))?;
    let stored_snapshot = crate::source_snapshot::store(state.project_storage(), &source_snapshot)
        .await
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, format!("failed to store immutable source snapshot: {error}")))?;
    let source_key = stored_snapshot.storage_key.clone();

    let manifest_json = json!({
        "provider": PROVIDER_FLY,
        "source_snapshot": {
            "sha256": stored_snapshot.sha256,
            "files_version": stored_snapshot.files_version,
            "included_files": stored_snapshot.included_files,
            "excluded_files": stored_snapshot.excluded_files,
        },
        "fly_app_name": app_name,
        "region": fly_cfg.region,
        "stack": target.stack,
    });

    sqlx::query(
        "INSERT INTO project_publishes (id, project_id, environment, status, url, manifest, source_key, \
         files_version, version, created_by, started_by_agent, deploy_provider) \
         VALUES ($1, $2, $3, 'running', $4, $5, $6, $7, $8, $9, $10, 'fly')",
    )
    .bind(publish_id)
    .bind(target.id)
    .bind(environment)
    .bind(&live_url)
    .bind(&manifest_json)
    .bind(&source_key)
    .bind(target.files_version)
    .bind(target.version)
    .bind(user_id)
    .bind(agent)
    .execute(state.pool())
    .await
    .map_err(internal("failed to record Fly.io publish"))?;

    let runner = custom_runner.unwrap_or_else(|| {
        Arc::new(RoutingBuildRunner::from_state(
            state.pool().clone(),
            state.http_client().clone(),
            state.shipyard().cloned(),
            state.settings_key(),
        ))
    });

    let job = FlyPublishJob {
        pool: state.pool().clone(),
        storage: state.project_storage().clone(),
        http: state.http_client().clone(),
        shipyard: state.shipyard().cloned(),
        signing_key,
        fly_cfg,
        runner,
        artifact_base,
        publish_id,
        project_id: target.id,
        existing_machine_id: target.fly_machine_id.clone(),
        stack: target.stack.clone(),
        environment: environment.to_string(),
        app_name,
        live_url,
        files: source_snapshot.files,
        public_env,
        app_secrets,
    };

    tokio::spawn(async move {
        execute_publish_job(job).await;
    });

    publish_row_for(state.pool(), target.id, publish_id).await
}

pub struct FlyPublishJob {
    pub pool: PgPool,
    pub storage: ProjectStore,
    pub http: reqwest::Client,
    pub shipyard: Option<ShipyardConfig>,
    pub signing_key: [u8; 32],
    pub fly_cfg: FlyAppsConfig,
    pub runner: Arc<RoutingBuildRunner>,
    pub artifact_base: String,
    pub publish_id: Uuid,
    pub project_id: Uuid,
    pub existing_machine_id: Option<String>,
    pub stack: String,
    pub environment: String,
    pub app_name: String,
    pub live_url: String,
    pub files: Vec<(String, Vec<u8>)>,
    pub public_env: Vec<(String, String)>,
    pub app_secrets: Vec<(String, String)>,
}

pub async fn execute_publish_job(job: FlyPublishJob) {
    let build_settings = crate::configuration::build_runner_settings_for(
        &job.pool,
        Some(&job.signing_key),
    )
    .await;
    let fallback_files = job.files.clone();
    let fallback_public_env = job.public_env.clone();
    let build_req = BuildRequest {
        project_id: job.project_id,
        stack: job.stack.clone(),
        files: job.files.clone(),
        public_env: job.public_env.clone(),
        timeout: Duration::from_secs(build_settings.timeout_secs),
    };

    let artifact = match job.runner.build_node_project(&build_req).await {
        Ok(art) => art,
        Err(BuildError::Unavailable(reason))
            if job.shipyard.is_some()
                && build_settings
                    .order
                    .contains(&nomi_settings::config::BuildRunnerKind::Shipyard) =>
        {
            let shipyard = job.shipyard.as_ref().expect("checked is_some");
            match crate::routes::deploy::fallback_publish_to_shipyard(
                &job.pool,
                &job.storage,
                &job.http,
                shipyard,
                job.publish_id,
                job.project_id,
                &job.environment,
                fallback_files,
                &fallback_public_env,
            )
            .await
            {
                Ok(()) => {
                    tracing::info!(
                        publish_id = %job.publish_id,
                        project_id = %job.project_id,
                        %reason,
                        "build runners unavailable; fell back to Shipyard integration publish"
                    );
                    return;
                }
                Err(fallback_err) => {
                    let combined = format!("{reason}; Shipyard integration fallback failed: {fallback_err}");
                    let failure = PublishFailure {
                        service: "web".to_string(),
                        deployment_id: job.publish_id.to_string(),
                        step: "build_runner".to_string(),
                        phase: "build".to_string(),
                        message: combined.clone(),
                        tail: Vec::new(),
                        runtime_logs: Vec::new(),
                    };
                    record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &combined, &failure).await;
                    return;
                }
            }
        }
        Err(err) => {
            let (why, failure) = build_failure(job.publish_id, err);
            record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &why, &failure).await;
            return;
        }
    };

    let still_running: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM project_publishes WHERE id = $1 AND status = 'running')",
    )
    .bind(job.publish_id)
    .fetch_one(&job.pool)
    .await
    .unwrap_or(false);
    if !still_running {
        return;
    }

    let artifact_key = format!("artifacts/{}/{}.flybundle.tar.gz", job.project_id, job.publish_id);
    if let Err(e) = job
        .storage
        .put_bytes(&artifact_key, artifact.tar_gz.clone(), "application/gzip")
        .await
    {
        let why = format!("failed to store Fly.io artifact bundle: {e}");
        let failure = PublishFailure {
            service: "web".to_string(),
            deployment_id: job.publish_id.to_string(),
            step: "artifact_upload".to_string(),
            phase: "deploy".to_string(),
            message: why.clone(),
            tail: Vec::new(),
            runtime_logs: Vec::new(),
        };
        record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &why, &failure).await;
        return;
    }

    let runner_used = artifact.runner_used.as_deref();
    if let Err(e) = sqlx::query(
        "UPDATE project_publishes SET artifact_key = $2, build_runner = $3 \
         WHERE id = $1 AND status = 'running'",
    )
    .bind(job.publish_id)
    .bind(&artifact_key)
    .bind(runner_used)
    .execute(&job.pool)
    .await
    {
        let why = format!("failed to record Fly.io artifact metadata: {e}");
        let failure = deploy_failure(job.publish_id, "artifact_upload", &why);
        record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &why, &failure).await;
        return;
    }

    let fly = FlyClient::new(&job.http, &job.fly_cfg);
    if let Err(err) = fly.ensure_app(&job.app_name).await {
        let why = err.to_string();
        let failure = deploy_failure(job.publish_id, "fly_ensure_app", &why);
        record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &why, &failure).await;
        return;
    }
    if let Err(err) = fly.ensure_free_ips(&job.app_name).await {
        let why = err.to_string();
        let failure = deploy_failure(job.publish_id, "fly_allocate_ips", &why);
        record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &why, &failure).await;
        return;
    }

    let mut min_secrets_version: Option<u64> = None;
    for (name, value) in &job.app_secrets {
        match fly.set_secret(&job.app_name, name, value).await {
            Ok(Some(v)) => {
                min_secrets_version = Some(min_secrets_version.map_or(v, |prev| prev.max(v)));
            }
            Ok(None) => {}
            Err(err) => {
                let why = format!("failed to set secret {name}: {err}");
                let failure = deploy_failure(job.publish_id, "fly_secrets", &why);
                record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &why, &failure).await;
                return;
            }
        }
    }

    let token = sign_artifact_token(
        &job.signing_key,
        &job.project_id.to_string(),
        &job.publish_id.to_string(),
    );
    let artifact_url = format!(
        "{}/api/deploy/fly-artifacts/{}/{}",
        job.artifact_base, job.project_id, job.publish_id
    );
    let mut env = BTreeMap::new();
    env.insert("NODE_ENV".to_string(), "production".to_string());
    env.insert("PORT".to_string(), nomi_fly::INTERNAL_PORT.to_string());
    env.insert("NOMI_PUBLISH_ID".to_string(), job.publish_id.to_string());
    env.insert("NOMI_ARTIFACT_URL".to_string(), artifact_url);
    env.insert("NOMI_ARTIFACT_TOKEN".to_string(), token);
    env.insert("NOMI_STATIC_DIR".to_string(), artifact.static_dir.clone());
    if let Some(entry) = &artifact.entrypoint {
        env.insert("NOMI_ENTRYPOINT".to_string(), entry.clone());
    }
    let metadata = BTreeMap::from([
        ("nomi_project".to_string(), job.project_id.to_string()),
        ("nomi_env".to_string(), job.environment.clone()),
        ("nomi_publish_id".to_string(), job.publish_id.to_string()),
    ]);
    let machine_cfg = build_machine_config(&FlyMachineSpec {
        image: job.fly_cfg.runtime_image.clone(),
        memory_mb: job.fly_cfg.memory_mb,
        env,
        metadata,
    });

    let target_machine_id = if job.environment == DEFAULT_ENV {
        job.existing_machine_id.clone()
    } else {
        None
    };
    let existing_id = match target_machine_id {
        Some(id) => Some(id),
        None => fly
            .list_machines(&job.app_name)
            .await
            .ok()
            .and_then(|list| list.into_iter().next().map(|m| m.id)),
    };

    let machine = match existing_id {
        Some(id) => {
            fly.update_machine(
                &job.app_name,
                &id,
                &job.fly_cfg.region,
                &machine_cfg,
                min_secrets_version,
            )
            .await
        }
        None => {
            fly.create_machine(
                &job.app_name,
                &job.fly_cfg.region,
                &machine_cfg,
                min_secrets_version,
            )
            .await
        }
    };

    let machine = match machine {
        Ok(m) => m,
        Err(err) => {
            let why = err.to_string();
            let failure = deploy_failure(job.publish_id, "fly_machine_deploy", &why);
            record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &why, &failure).await;
            return;
        }
    };

    if job.environment == DEFAULT_ENV {
        let _ = sqlx::query("UPDATE projects SET fly_machine_id = $2 WHERE id = $1")
            .bind(job.project_id)
            .bind(&machine.id)
            .execute(&job.pool)
            .await;
    }

    if let Err(err) = fly
        .wait_machine(
            &job.app_name,
            &machine.id,
            "started",
            machine.instance_id.as_deref(),
            60,
        )
        .await
    {
        tracing::warn!(project_id = %job.project_id, app = %job.app_name, error = %err, "Fly.io machine wait timed out; marking live with warning");
    }

    let updated = sqlx::query(
        "UPDATE project_publishes \
         SET status = 'succeeded', build_runner = $2, artifact_key = $3, finished_at = now() \
         WHERE id = $1 AND status = 'running'",
    )
    .bind(job.publish_id)
    .bind(runner_used)
    .bind(&artifact_key)
    .execute(&job.pool)
    .await;

    if updated.is_ok_and(|r| r.rows_affected() == 1) {
        if let Some(shipyard) = job.shipyard.as_ref() {
            crate::relay_backend::refresh_production_origins(
                &job.pool,
                &job.http,
                shipyard,
                &job.signing_key,
                job.project_id,
            )
            .await;
        }
        announce_publish_outcome(
            &job.pool,
            job.project_id,
            &job.environment,
            Some(&job.live_url),
            None,
            None,
        )
        .await;
        record_image(&job, &build_settings, &artifact).await;
    }
}

/// Pushes the live build as a container image, when a registry is set up, and records on the
/// publish exactly which image that is, or why there is none. The app is already live: neither
/// changes that.
async fn record_image(job: &FlyPublishJob, settings: &crate::configuration::BuildRunnerSettings, artifact: &nomi_fly::FlyBuildArtifact) {
    let Some(target) = crate::oci_build::RegistryTarget::configured(settings) else { return };
    let pushed = async {
        let target = target.map_err(|e| e.to_string())?;
        let source: Option<String> = sqlx::query_scalar("SELECT manifest->'source_snapshot'->>'sha256' FROM project_publishes WHERE id = $1")
            .bind(job.publish_id)
            .fetch_one(&job.pool)
            .await
            .map_err(|_| "the source snapshot couldn't be read".to_string())?;
        let mut secrets: Vec<String> = job
            .app_secrets
            .iter()
            .filter(|(name, _)| !name.starts_with("PUBLIC_") && name != crate::relay_ops::SECRET_URL && name != crate::relay_ops::SECRET_ANON_KEY)
            .map(|(_, value)| value.clone())
            .collect();
        secrets.extend([job.fly_cfg.api_token.clone(), hex::encode(job.signing_key)]);
        secrets.extend(settings.shipyard_builder_key.clone());
        let request = crate::oci_build::ImageRequest {
            base_image: job.fly_cfg.runtime_image.clone(),
            project_id: job.project_id,
            publish_id: job.publish_id,
            source_digest: source.unwrap_or_default(),
            artifact,
            secrets: &secrets,
        };
        match tokio::time::timeout(IMAGE_TIMEOUT, crate::oci_build::publish_image(&target, request)).await {
            Ok(pushed) => pushed.map_err(|e| e.to_string()),
            Err(_) => Err("the registry took too long".to_string()),
        }
    }
    .await;
    let image = match pushed {
        Ok(image) => json!({
            "status": "pushed",
            "reference": image.reference,
            "digest": image.digest,
            "tag": image.tag,
            "base_image": image.base_image,
            "base_digest": image.base_digest,
        }),
        Err(reason) => {
            tracing::warn!(publish_id = %job.publish_id, project_id = %job.project_id, %reason, "publish image not pushed");
            json!({ "status": "failed", "reason": reason })
        }
    };
    let saved = sqlx::query("UPDATE project_publishes SET manifest = manifest || jsonb_build_object('oci_image', $2::jsonb) WHERE id = $1")
        .bind(job.publish_id)
        .bind(image)
        .execute(&job.pool)
        .await;
    if let Err(error) = saved {
        tracing::error!(publish_id = %job.publish_id, %error, "publish image not recorded");
    }
}

/// Why a build failed, for the publish and for its details.
pub(crate) fn build_failure(publish_id: Uuid, error: BuildError) -> (String, PublishFailure) {
    let (step, message, tail) = match error {
        BuildError::CompileFailed { runner, message, log_tail } => (format!("build ({runner})"), message, log_tail),
        BuildError::Unavailable(reason) => ("build_runner".to_string(), reason, Vec::new()),
    };
    let failure = PublishFailure {
        service: "web".to_string(),
        deployment_id: publish_id.to_string(),
        step,
        phase: "build".to_string(),
        message: message.clone(),
        tail,
        runtime_logs: Vec::new(),
    };
    (message, failure)
}

pub(crate) fn deploy_failure(publish_id: Uuid, step: &str, why: &str) -> PublishFailure {
    PublishFailure {
        service: "web".to_string(),
        deployment_id: publish_id.to_string(),
        step: step.to_string(),
        phase: "deploy".to_string(),
        message: why.to_string(),
        tail: Vec::new(),
        runtime_logs: Vec::new(),
    }
}

pub(crate) async fn record_failure(
    pool: &PgPool,
    publish_id: Uuid,
    project_id: Uuid,
    environment: &str,
    why: &str,
    failure: &PublishFailure,
) {
    let failure_json = serde_json::to_value(failure).unwrap_or_default();
    let updated = sqlx::query(
        "UPDATE project_publishes \
         SET status = 'failed', error = $2, failure = $3, finished_at = now() \
         WHERE id = $1 AND status = 'running'",
    )
    .bind(publish_id)
    .bind(why)
    .bind(failure_json)
    .execute(pool)
    .await;

    if updated.is_ok_and(|r| r.rows_affected() == 1) {
        announce_publish_outcome(pool, project_id, environment, None, Some(why), Some(failure)).await;
    }
}

/// `GET /api/deploy/fly-artifacts/:project_id/:publish_id`: serves a project's built `.tar.gz`
/// bundle to its Fly.io Machine on boot, authenticated with a permanent per-artifact HMAC token.
pub async fn serve_fly_artifact(
    State(state): State<AppState>,
    Path((project_id, publish_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|raw| raw.strip_prefix("Bearer ").or_else(|| raw.strip_prefix("bearer ")))
        .ok_or((StatusCode::UNAUTHORIZED, "missing bearer token".to_string()))?;

    if !verify_artifact_token(
        &state.settings_key,
        &project_id.to_string(),
        &publish_id.to_string(),
        token,
    ) {
        return Err((StatusCode::UNAUTHORIZED, "invalid artifact token".to_string()));
    }

    let artifact_key: Option<String> = sqlx::query_scalar(
        "SELECT artifact_key FROM project_publishes \
         WHERE project_id = $1 AND id = $2 AND deploy_provider = 'fly'",
    )
    .bind(project_id)
    .bind(publish_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to look up Fly.io artifact"))?
    .flatten();

    let key = artifact_key.ok_or((StatusCode::NOT_FOUND, "artifact not found".to_string()))?;
    let bytes = state
        .project_storage
        .get_bytes(&key)
        .await
        .map_err(internal("failed to read Fly.io artifact"))?
        .ok_or((StatusCode::NOT_FOUND, "artifact not found".to_string()))?;

    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/gzip")],
        bytes,
    ))
}

/// A Relay project's functions go back with the code, from that publish's source.
pub(crate) async fn functions_back(
    state: &impl ShipyardAccess,
    project_id: Uuid,
    environment: &str,
    source_key: Option<&str>,
) -> Result<(), ApiError> {
    if let Some(src_key) = source_key {
        if let Ok(Some(source_zip)) = state.project_storage().get_bytes(src_key).await {
            let relay = crate::project_relays::for_request(
                state.pool(),
                state.settings_key().as_ref(),
                project_id,
                DEFAULT_ENV,
            )
            .await?;
            crate::relay_ops::functions_on_rollback(
                state.pool(),
                state.http_client(),
                relay.as_ref(),
                project_id,
                environment,
                &source_zip,
            )
            .await?;
        }
    }
    Ok(())
}

pub(crate) async fn rollback_fly_publish(
    state: &impl ShipyardAccess,
    target: &ProjectTarget,
    old_publish_id: Uuid,
    environment: &str,
    artifact_key: Option<&str>,
    source_key: Option<&str>,
    user_id: Uuid,
) -> Result<PublishRow, ApiError> {
    let settings_key = state.settings_key();
    let fly_cfg = require_fly_hosting(state.pool(), settings_key.as_ref()).await?;
    let signing_key = settings_key.ok_or((
        StatusCode::SERVICE_UNAVAILABLE,
        "SETTINGS_ENCRYPTION_KEY must be set to roll back Fly.io deploys.".to_string(),
    ))?;
    let artifact_base = artifact_base_url()?;
    let art_key = artifact_key.ok_or((
        StatusCode::GONE,
        "that publish's Fly.io bundle wasn't kept".to_string(),
    ))?;
    let packed = state
        .project_storage()
        .get_bytes(art_key)
        .await
        .map_err(internal("failed to read Fly.io bundle"))?
        .ok_or((
            StatusCode::GONE,
            "that publish's Fly.io bundle wasn't kept".to_string(),
        ))?;
    let artifact = nomi_fly::FlyBuildArtifact::from_tar_gz(&target.stack, packed)
        .map_err(internal("failed to inspect Fly.io bundle"))?;

    functions_back(state, target.id, environment, source_key).await?;

    let base_app_name = ensure_fly_app_name(state.pool(), target, &fly_cfg.app_prefix).await?;
    let app_name = app_name_for_env(&base_app_name, environment);
    let live_url = fly_app_url(&app_name);
    let fly = FlyClient::new(state.http_client(), &fly_cfg);

    let token = sign_artifact_token(
        &signing_key,
        &target.id.to_string(),
        &old_publish_id.to_string(),
    );
    let artifact_url = format!(
        "{artifact_base}/api/deploy/fly-artifacts/{}/{old_publish_id}",
        target.id
    );
    let mut env = BTreeMap::new();
    env.insert("NODE_ENV".to_string(), "production".to_string());
    env.insert("PORT".to_string(), nomi_fly::INTERNAL_PORT.to_string());
    env.insert("NOMI_PUBLISH_ID".to_string(), old_publish_id.to_string());
    env.insert("NOMI_ARTIFACT_URL".to_string(), artifact_url);
    env.insert("NOMI_ARTIFACT_TOKEN".to_string(), token);
    env.insert("NOMI_STATIC_DIR".to_string(), artifact.static_dir);
    if let Some(entry) = artifact.entrypoint {
        env.insert("NOMI_ENTRYPOINT".to_string(), entry);
    }
    let metadata = BTreeMap::from([
        ("nomi_project".to_string(), target.id.to_string()),
        ("nomi_env".to_string(), environment.to_string()),
        ("nomi_publish_id".to_string(), old_publish_id.to_string()),
    ]);
    let machine_cfg = build_machine_config(&FlyMachineSpec {
        image: fly_cfg.runtime_image.clone(),
        memory_mb: fly_cfg.memory_mb,
        env,
        metadata,
    });

    fly.ensure_app(&app_name).await.map_err(fly_error)?;
    fly.ensure_free_ips(&app_name).await.map_err(fly_error)?;
    let existing_id = if environment == DEFAULT_ENV {
        target.fly_machine_id.clone()
    } else {
        None
    };
    let existing_id = match existing_id {
        Some(id) => Some(id),
        None => fly
            .list_machines(&app_name)
            .await
            .ok()
            .and_then(|list| list.into_iter().next().map(|m| m.id)),
    };
    let machine = match existing_id {
        Some(id) => fly
            .update_machine(&app_name, &id, &fly_cfg.region, &machine_cfg, None)
            .await
            .map_err(fly_error)?,
        None => fly
            .create_machine(&app_name, &fly_cfg.region, &machine_cfg, None)
            .await
            .map_err(fly_error)?,
    };
    if environment == DEFAULT_ENV {
        let _ = sqlx::query("UPDATE projects SET fly_machine_id = $2 WHERE id = $1")
            .bind(target.id)
            .bind(&machine.id)
            .execute(state.pool())
            .await;
    }
    let _ = fly
        .wait_machine(
            &app_name,
            &machine.id,
            "started",
            machine.instance_id.as_deref(),
            60,
        )
        .await;

    let new_id = Uuid::new_v4();
    let mut manifest_json = json!({
        "provider": PROVIDER_FLY,
        "fly_app_name": app_name,
        "region": fly_cfg.region,
        "stack": target.stack,
    });
    let image: Option<Value> = sqlx::query_scalar("SELECT manifest->'oci_image' FROM project_publishes WHERE id = $1")
        .bind(old_publish_id)
        .fetch_one(state.pool())
        .await
        .map_err(internal("failed to read the publish's image"))?;
    if let Some(image) = image {
        manifest_json["oci_image"] = image;
    }

    sqlx::query(
        "INSERT INTO project_publishes (id, project_id, environment, status, url, manifest, source_key, \
         artifact_key, build_runner, files_version, version, rollback_of, created_by, finished_at, deploy_provider) \
         VALUES ($1, $2, $3, 'succeeded', $4, $5, $6, $7, $8, $9, $10, $11, $12, now(), 'fly')",
    )
    .bind(new_id)
    .bind(target.id)
    .bind(environment)
    .bind(&live_url)
    .bind(&manifest_json)
    .bind(source_key)
    .bind(art_key)
    .bind(artifact.runner_used.as_deref())
    .bind(target.files_version)
    .bind(target.version)
    .bind(old_publish_id)
    .bind(user_id)
    .execute(state.pool())
    .await
    .map_err(internal("failed to record Fly.io rollback"))?;

    announce_publish_outcome(state.pool(), target.id, environment, Some(&live_url), None, None).await;
    publish_row_for(state.pool(), target.id, new_id).await
}

pub(crate) async fn take_offline_fly(
    state: &impl ShipyardAccess,
    target: &ProjectTarget,
    environment: &str,
) -> Result<(), ApiError> {
    let base_app = target.fly_app_name.as_deref().ok_or((
        StatusCode::NOT_FOUND,
        "this project hasn't been published yet".to_string(),
    ))?;
    let key = state.settings_key();
    let fly_cfg = crate::configuration::fly_credentials_for(state.pool(), key.as_ref())
        .await
        .ok_or((
            StatusCode::SERVICE_UNAVAILABLE,
            "Fly.io credentials aren't configured".to_string(),
        ))?;
    let app_name = app_name_for_env(base_app, environment);
    let fly = FlyClient::new(state.http_client(), &fly_cfg);
    for machine in fly.list_machines(&app_name).await.map_err(fly_error)? {
        fly.stop_machine(&app_name, &machine.id).await.map_err(fly_error)?;
    }
    Ok(())
}

pub async fn delete_fly_resources(
    pool: &PgPool,
    http: &reqwest::Client,
    settings_key: Option<&[u8; 32]>,
    fly_app_name: Option<&str>,
) {
    let Some(base_app) = fly_app_name.filter(|s| !s.is_empty()) else {
        return;
    };
    let Some(fly_cfg) = crate::configuration::fly_credentials_for(pool, settings_key).await else {
        return;
    };
    let fly = FlyClient::new(http, &fly_cfg);
    let _ = fly.delete_app(base_app, true).await;
}

pub async fn fly_runtime_logs(
    pool: &PgPool,
    http: &reqwest::Client,
    settings_key: Option<&[u8; 32]>,
    target: &ProjectTarget,
    environment: &str,
    service: &str,
) -> Result<Value, ApiError> {
    let base_app = target.fly_app_name.as_deref().ok_or((
        StatusCode::NOT_FOUND,
        "this project hasn't been published yet".to_string(),
    ))?;
    let app_name = app_name_for_env(base_app, environment);
    let mut lines = Vec::new();
    if let Some(fly_cfg) = crate::configuration::fly_credentials_for(pool, settings_key).await {
        let fly = FlyClient::new(http, &fly_cfg);
        if let Ok(machines) = fly.list_machines(&app_name).await {
            if let Some(first) = machines.first() {
                if let Ok(events) = fly.machine_events(&app_name, &first.id).await {
                    for ev in events.into_iter().take(50) {
                        let ty = ev["type"].as_str().unwrap_or("event");
                        let st = ev["status"].as_str().unwrap_or("");
                        lines.push(format!("{ty}: {st}"));
                    }
                }
            }
        }
    }
    Ok(json!({
        "service": service,
        "provider": PROVIDER_FLY,
        "app": app_name,
        "lines": lines,
    }))
}

pub async fn fly_usage(
    pool: &PgPool,
    http: &reqwest::Client,
    settings_key: Option<&[u8; 32]>,
    target: &ProjectTarget,
    environment: &str,
) -> Result<Value, ApiError> {
    let base_app = target.fly_app_name.as_deref().ok_or((
        StatusCode::NOT_FOUND,
        "this project hasn't been published yet".to_string(),
    ))?;
    let app_name = app_name_for_env(base_app, environment);
    let mut status = "stopped".to_string();
    if let Some(fly_cfg) = crate::configuration::fly_credentials_for(pool, settings_key).await {
        let fly = FlyClient::new(http, &fly_cfg);
        if let Ok(machines) = fly.list_machines(&app_name).await {
            if let Some(first) = machines.first() {
                status = first.state.clone();
            }
        }
    }
    Ok(json!({
        "provider": PROVIDER_FLY,
        "environment": environment,
        "app": app_name,
        "services": [{
            "name": "web",
            "kind": "machine",
            "status": status,
        }]
    }))
}

pub async fn check_fly_app_name(
    pool: &PgPool,
    project_id: Uuid,
    name: &str,
) -> Result<Value, ApiError> {
    let clean = clamp_fly_name(name);
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM projects WHERE id <> $1 AND fly_app_name = $2)",
    )
    .bind(project_id)
    .bind(&clean)
    .fetch_one(pool)
    .await
    .map_err(internal("failed to check Fly.io app name"))?;
    let hostname = format!("{clean}.fly.dev");
    if !taken {
        return Ok(json!({
            "available": true,
            "subdomain": clean,
            "hostname": hostname,
        }));
    }
    Ok(json!({
        "available": false,
        "subdomain": clean,
        "hostname": hostname,
        "reason": "taken",
        "message": format!("{clean} is already taken by another app"),
        "suggestions": [format!("{clean}-app"), format!("{clean}-web"), format!("{clean}-2")],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fly_app_names_and_errors_are_normalized() {
        let id = Uuid::new_v4();
        let name = generate_fly_app_name("nomi-app", "My Coffee Shop!!", id);
        assert!(name.len() <= MAX_FLY_APP_NAME_LEN);
        assert!(!name.contains("--"));
        assert!(!name.starts_with('-') && !name.ends_with('-'));
        assert_eq!(app_name_for_env("nomi-demo", "production"), "nomi-demo");
        assert_eq!(app_name_for_env("nomi-demo", "staging"), "nomi-demo-staging");
        assert_eq!(fly_app_url("nomi-demo"), "https://nomi-demo.fly.dev");

        assert_eq!(
            fly_error(FlyError::Rejected { status: 409, message: "dup".into() }).0,
            StatusCode::CONFLICT
        );
        assert_eq!(
            fly_error(FlyError::NotFound("gone".into())).0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            fly_error(FlyError::Unauthorized("bad".into())).0,
            StatusCode::BAD_GATEWAY
        );
        assert_eq!(
            fly_error(FlyError::Unavailable("down".into())).0,
            StatusCode::BAD_GATEWAY
        );
    }
}

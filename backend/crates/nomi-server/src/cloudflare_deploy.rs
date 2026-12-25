//! Cloudflare Workers for Platforms app deployment orchestration: builds user projects through
//! `RoutingBuildRunner` (`Boat` / `Nirvana` / `Shipyard`), uploads the compiled Worker + Static
//! Assets into the Dispatch Namespace, stores compressed `BuildArtifact` bundles in
//! `project_storage` for 1-second zero-rebuild rollbacks, and manages `<slug>.<apps_base_domain>`
//! subdomains and KV offline/custom-domain routing.

use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use nomi_cloudflare::{
    BuildArtifact, CloudflareAppsConfig, CloudflareClient, CloudflareError,
};
use nomi_settings::config::HostingProvider;
use nomi_shipyard::{manifest, ShipyardConfig};
use nomi_storage::ProjectStore;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::build_runner::{BuildError, BuildRequest, RoutingBuildRunner};
use crate::project_ops::ShipyardAccess;
use crate::routes::deploy::{internal, publish_row_for, ApiError, PublishRow};
use crate::shipyard::{announce_publish_outcome, ProjectTarget, PublishFailure};

pub const PROVIDER_CLOUDFLARE: &str = "cloudflare";
const DEFAULT_ENV: &str = "production";

pub fn cloudflare_error(e: CloudflareError) -> ApiError {
    match e {
        CloudflareError::Rejected { status: 409, message, .. } => (StatusCode::CONFLICT, message),
        CloudflareError::Rejected { status: 413, message, .. } => (
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("The built app exceeds Cloudflare Workers size limits: {message}"),
        ),
        CloudflareError::Rejected { message, .. } => (StatusCode::UNPROCESSABLE_ENTITY, message),
        CloudflareError::NotFound(message) => (StatusCode::NOT_FOUND, message),
        CloudflareError::Unauthorized(message) => {
            tracing::error!(%message, "Cloudflare rejected Nomi's API token");
            (
                StatusCode::BAD_GATEWAY,
                "Cloudflare rejected Nomi's API token".to_string(),
            )
        }
        CloudflareError::Unavailable(message) => {
            tracing::warn!(%message, "Cloudflare API unavailable");
            (
                StatusCode::BAD_GATEWAY,
                "Cloudflare couldn't be reached. Try again in a moment.".to_string(),
            )
        }
    }
}

/// Decides whether a project should publish to Cloudflare Workers for Platforms.
///
/// Legacy non-Relay SQLite projects require a persistent container disk (`/data/app.db`) and stay
/// on Shipyard; every Relay or stateless project uses Cloudflare when `hosting.provider ==
/// "cloudflare"` (or when the project is already deployed on Cloudflare).
pub async fn should_use_cloudflare(
    pool: &PgPool,
    settings_key: Option<&[u8; 32]>,
    target: &ProjectTarget,
    database: manifest::Database,
    on_relay: bool,
) -> bool {
    if database == manifest::Database::Sqlite && !on_relay {
        return false;
    }
    if target.deploy_provider == PROVIDER_CLOUDFLARE {
        return true;
    }
    if database == manifest::Database::Postgres && !on_relay && target.shipyard_app.is_some() {
        return false;
    }
    crate::configuration::hosting_provider_for(pool, settings_key).await == HostingProvider::Cloudflare
}

pub fn script_name_for_env(base_slug: &str, environment: &str) -> String {
    if environment == DEFAULT_ENV {
        base_slug.to_string()
    } else {
        let combined = format!("{base_slug}-{environment}");
        combined.chars().take(63).collect::<String>().trim_end_matches('-').to_string()
    }
}

/// Assigns and persists a unique Cloudflare Worker script slug for `target` if it doesn't have one.
pub async fn ensure_cf_slug(pool: &PgPool, target: &ProjectTarget) -> Result<String, ApiError> {
    if let Some(existing) = target.cf_script_name.as_deref().filter(|s| !s.is_empty()) {
        if target.deploy_provider != PROVIDER_CLOUDFLARE {
            sqlx::query("UPDATE projects SET deploy_provider = 'cloudflare' WHERE id = $1")
                .bind(target.id)
                .execute(pool)
                .await
                .map_err(internal("failed to mark project deploy provider"))?;
        }
        return Ok(existing.to_string());
    }

    let base_candidate = crate::routes::domain::apply_domain_suffix(&nomi_shipyard::app_slug(
        &target.name,
        &target.id.to_string(),
    ));

    for attempt in 0..8u32 {
        let candidate = if attempt == 0 {
            base_candidate.clone()
        } else {
            let short = &Uuid::new_v4().simple().to_string()[..4];
            let prefix: String = base_candidate.chars().take(58).collect();
            format!("{}-{short}", prefix.trim_end_matches('-'))
        };

        let updated = sqlx::query(
            "UPDATE projects SET cf_script_name = $2, deploy_provider = 'cloudflare', updated_at = now() \
             WHERE id = $1 AND NOT EXISTS (SELECT 1 FROM projects p2 WHERE (p2.cf_script_name = $2 OR p2.cloud_run_service = $2) AND p2.id <> $1)",
        )
        .bind(target.id)
        .bind(&candidate)
        .execute(pool)
        .await
        .map_err(internal("failed to assign Cloudflare app slug"))?;

        if updated.rows_affected() == 1 {
            return Ok(candidate);
        }
    }

    Err((
        StatusCode::CONFLICT,
        "couldn't reserve a unique app subdomain; try renaming the project".to_string(),
    ))
}

async fn require_cf_and_domain(
    pool: &PgPool,
    settings_key: Option<&[u8; 32]>,
) -> Result<(CloudflareAppsConfig, String), ApiError> {
    let cf_cfg = crate::configuration::cloudflare_hosting_for(pool, settings_key)
        .await
        .or(crate::configuration::cloudflare_credentials_for(pool, settings_key).await)
        .ok_or((
            StatusCode::SERVICE_UNAVAILABLE,
            "Cloudflare hosting isn't configured yet. Set Account ID and API Token under Admin → Configuration → Hosting.".to_string(),
        ))?;
    let base_domain = crate::configuration::apps_base_domain_for(pool).await.ok_or((
        StatusCode::UNPROCESSABLE_ENTITY,
        "Apps Base Domain isn't set. Add your base domain (e.g. nomiapp.wb.id) under Admin → Configuration → Domains.".to_string(),
    ))?;
    Ok((cf_cfg, base_domain))
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn start_cloudflare_publish(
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
    let (cf_cfg, base_domain) = require_cf_and_domain(state.pool(), settings_key.as_ref()).await?;

    // Apply production Relay migrations + functions before the new web Worker goes out.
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

    let mut public_env = Vec::new();
    let mut worker_secrets = Vec::new();
    if crate::relay_ops::on_relay(state.pool(), target.id)
        .await
        .unwrap_or(false)
    {
        if let Some(ref relay_cfg) = relay {
            if let Ok(found) = nomi_relay_client::Relay::new(state.http_client(), relay_cfg)
                .backend(target.id)
                .await
            {
                if let Some(prod) = found.environment(DEFAULT_ENV) {
                    public_env.push(("PUBLIC_NOMI_URL".to_string(), prod.url.clone()));
                    public_env.push(("PUBLIC_NOMI_KEY".to_string(), prod.anon_key.clone()));
                    worker_secrets.push(("PUBLIC_NOMI_URL".to_string(), prod.url.clone()));
                    worker_secrets.push(("PUBLIC_NOMI_KEY".to_string(), prod.anon_key.clone()));
                    worker_secrets.push((crate::relay_ops::SECRET_URL.to_string(), prod.url.clone()));
                    worker_secrets.push((
                        crate::relay_ops::SECRET_ANON_KEY.to_string(),
                        prod.anon_key.clone(),
                    ));
                    worker_secrets.push((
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
                        .bind(target.id)
                        .bind(name)
                        .bind(user_id)
                        .execute(state.pool())
                        .await;
                    }
                }
            }
        }
    }

    let base_slug = ensure_cf_slug(state.pool(), target).await?;
    let script_name = script_name_for_env(&base_slug, environment);
    let live_url = format!("https://{script_name}.{base_domain}");

    let publish_id = Uuid::new_v4();
    let source_snapshot = crate::source_snapshot::build(target.id, target.files_version, &files)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, format!("failed to create immutable source snapshot: {error}")))?;
    let stored_snapshot = crate::source_snapshot::store(state.project_storage(), &source_snapshot)
        .await
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, format!("failed to store immutable source snapshot: {error}")))?;
    let source_key = stored_snapshot.storage_key.clone();

    let manifest_json = json!({
        "provider": PROVIDER_CLOUDFLARE,
        "source_snapshot": {
            "sha256": stored_snapshot.sha256,
            "files_version": stored_snapshot.files_version,
            "included_files": stored_snapshot.included_files,
            "excluded_files": stored_snapshot.excluded_files,
        },
        "script_name": script_name,
        "dispatch_namespace": cf_cfg.dispatch_namespace,
        "stack": target.stack,
        "hostname": format!("{script_name}.{base_domain}"),
    });

    sqlx::query(
        "INSERT INTO project_publishes (id, project_id, environment, status, url, manifest, source_key, \
         files_version, version, created_by, started_by_agent, deploy_provider) \
         VALUES ($1, $2, $3, 'running', $4, $5, $6, $7, $8, $9, $10, 'cloudflare')",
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
    .map_err(internal("failed to record Cloudflare publish"))?;

    let runner = custom_runner.unwrap_or_else(|| {
        Arc::new(RoutingBuildRunner::from_state(
            state.pool().clone(),
            state.http_client().clone(),
            state.shipyard().cloned(),
            state.settings_key(),
        ))
    });

    let job = CloudflarePublishJob {
        pool: state.pool().clone(),
        storage: state.project_storage().clone(),
        http: state.http_client().clone(),
        shipyard: state.shipyard().cloned(),
        settings_key: state.settings_key(),
        cf_cfg,
        runner,
        publish_id,
        project_id: target.id,
        stack: target.stack.clone(),
        environment: environment.to_string(),
        script_name,
        live_url,
        files: source_snapshot.files,
        public_env,
        worker_secrets,
    };

    tokio::spawn(async move {
        execute_publish_job(job).await;
    });

    publish_row_for(state.pool(), target.id, publish_id).await
}

pub struct CloudflarePublishJob {
    pub pool: PgPool,
    pub storage: ProjectStore,
    pub http: reqwest::Client,
    pub shipyard: Option<ShipyardConfig>,
    pub settings_key: Option<[u8; 32]>,
    pub cf_cfg: CloudflareAppsConfig,
    pub runner: Arc<RoutingBuildRunner>,
    pub publish_id: Uuid,
    pub project_id: Uuid,
    pub stack: String,
    pub environment: String,
    pub script_name: String,
    pub live_url: String,
    pub files: Vec<(String, Vec<u8>)>,
    pub public_env: Vec<(String, String)>,
    pub worker_secrets: Vec<(String, String)>,
}

pub async fn execute_publish_job(job: CloudflarePublishJob) {
    let build_settings = crate::configuration::build_runner_settings_for(
        &job.pool,
        job.settings_key.as_ref(),
    )
    .await;
    let fallback_files = job.files.clone();
    let fallback_public_env = job.public_env.clone();
    let build_req = BuildRequest {
        project_id: job.project_id,
        stack: job.stack.clone(),
        files: job.files,
        public_env: job.public_env,
        timeout: Duration::from_secs(build_settings.timeout_secs),
    };

    let artifact = match job.runner.build_project(&build_req).await {
        Ok(artifact) => artifact,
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
            let (why, failure) = match err {
                BuildError::CompileFailed {
                    runner,
                    message,
                    log_tail,
                } => (
                    message.clone(),
                    PublishFailure {
                        service: "web".to_string(),
                        deployment_id: job.publish_id.to_string(),
                        step: format!("build ({runner})"),
                        phase: "build".to_string(),
                        message,
                        tail: log_tail,
                        runtime_logs: Vec::new(),
                    },
                ),
                BuildError::Unavailable(reason) => (
                    reason.clone(),
                    PublishFailure {
                        service: "web".to_string(),
                        deployment_id: job.publish_id.to_string(),
                        step: "build_runner".to_string(),
                        phase: "build".to_string(),
                        message: reason,
                        tail: Vec::new(),
                        runtime_logs: Vec::new(),
                    },
                ),
            };
            record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &why, &failure).await;
            return;
        }
    };

    // Respect user cancellation while the build was running.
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

    let artifact_key = match artifact.pack() {
        Ok(packed) => {
            let key = format!("artifacts/{}/{}.cfbundle.gz", job.project_id, job.publish_id);
            match job.storage.put_bytes(&key, packed, "application/gzip").await {
                Ok(()) => Some(key),
                Err(e) => {
                    tracing::warn!(error = %e, %key, "failed to persist Cloudflare artifact bundle for rollback");
                    None
                }
            }
        }
        Err(e) => {
            tracing::warn!(error = %e, "failed to compress Cloudflare artifact bundle");
            None
        }
    };

    let cf_client = CloudflareClient::new(&job.http, &job.cf_cfg);
    let tags = vec![
        "nomi".to_string(),
        format!("project:{}", job.project_id),
        format!("stack:{}", job.stack),
    ];

    if let Err(err) = cf_client
        .deploy_worker(&job.script_name, &artifact, &job.worker_secrets, &tags)
        .await
    {
        let why = err.to_string();
        let failure = PublishFailure {
            service: "web".to_string(),
            deployment_id: job.publish_id.to_string(),
            step: "cloudflare_upload".to_string(),
            phase: "deploy".to_string(),
            message: why.clone(),
            tail: Vec::new(),
            runtime_logs: Vec::new(),
        };
        record_failure(&job.pool, job.publish_id, job.project_id, &job.environment, &why, &failure).await;
        return;
    }

    let _ = cf_client.set_app_offline(&job.script_name, false).await;

    // Ensure verified custom domains point to this slug in KV `APP_ROUTES`.
    if job.environment == DEFAULT_ENV {
        if let Ok(domains) = sqlx::query_scalar::<_, String>(
            "SELECT hostname FROM project_domains WHERE project_id = $1 AND verified_at IS NOT NULL",
        )
        .bind(job.project_id)
        .fetch_all(&job.pool)
        .await
        {
            for host in domains {
                let _ = cf_client.put_domain_route(&host, &job.script_name).await;
            }
        }
    }

    let runner_used = artifact.runner_used.as_deref();
    let updated = sqlx::query(
        "UPDATE project_publishes \
         SET status = 'succeeded', build_runner = $2, artifact_key = $3, finished_at = now() \
         WHERE id = $1 AND status = 'running'",
    )
    .bind(job.publish_id)
    .bind(runner_used)
    .bind(artifact_key.as_deref())
    .execute(&job.pool)
    .await;

    if updated.is_ok_and(|r| r.rows_affected() == 1) {
        // Refresh Relay production CORS origins if needed so `<slug>.<apps_base_domain>` is allowed.
        if let (Some(shipyard), Some(settings_key)) = (job.shipyard.as_ref(), job.settings_key.as_ref()) {
            crate::relay_backend::refresh_production_origins(
                &job.pool,
                &job.http,
                shipyard,
                settings_key,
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
    }
}

async fn record_failure(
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

/// Rolls a Cloudflare-deployed project back to `publish_id` in ~1s by unpacking its stored
/// `BuildArtifact` from `project_storage` and re-uploading to Cloudflare without rebuilding.
pub(crate) async fn rollback_cloudflare_publish(
    state: &impl ShipyardAccess,
    target: &ProjectTarget,
    old_publish_id: Uuid,
    environment: &str,
    artifact_key: Option<&str>,
    source_key: Option<&str>,
    user_id: Uuid,
) -> Result<PublishRow, ApiError> {
    let settings_key = state.settings_key();
    let (cf_cfg, base_domain) = require_cf_and_domain(state.pool(), settings_key.as_ref()).await?;

    if let Some(src_key) = source_key {
        if let Ok(Some(source_zip)) = state.project_storage().get_bytes(src_key).await {
            let relay = crate::project_relays::for_request(
                state.pool(),
                state.settings_key().as_ref(),
                target.id,
                DEFAULT_ENV,
            )
            .await?;
            crate::relay_ops::functions_on_rollback(
                state.pool(),
                state.http_client(),
                relay.as_ref(),
                target.id,
                environment,
                &source_zip,
            )
            .await?;
        }
    }

    let art_key = artifact_key.ok_or((
        StatusCode::GONE,
        "that publish's compiled Cloudflare bundle wasn't kept".to_string(),
    ))?;
    let packed = state
        .project_storage()
        .get_bytes(art_key)
        .await
        .map_err(internal("failed to read stored Cloudflare bundle"))?
        .ok_or((
            StatusCode::GONE,
            "that publish's compiled Cloudflare bundle wasn't kept".to_string(),
        ))?;
    let artifact = BuildArtifact::unpack(&packed)
        .map_err(internal("failed to unpack stored Cloudflare bundle"))?;

    let mut worker_secrets = Vec::new();
    if crate::relay_ops::on_relay(state.pool(), target.id)
        .await
        .unwrap_or(false)
    {
        if let Ok(Some(relay_cfg)) = crate::project_relays::for_request(
            state.pool(),
            state.settings_key().as_ref(),
            target.id,
            DEFAULT_ENV,
        )
        .await
        {
            if let Ok(found) = nomi_relay_client::Relay::new(state.http_client(), &relay_cfg)
                .backend(target.id)
                .await
            {
                if let Some(prod) = found.environment(DEFAULT_ENV) {
                    worker_secrets.push((crate::relay_ops::SECRET_URL.to_string(), prod.url.clone()));
                    worker_secrets.push((
                        crate::relay_ops::SECRET_ANON_KEY.to_string(),
                        prod.anon_key.clone(),
                    ));
                    worker_secrets.push((
                        crate::relay_ops::SECRET_SERVICE_KEY.to_string(),
                        prod.service_key.clone(),
                    ));
                }
            }
        }
    }

    let base_slug = ensure_cf_slug(state.pool(), target).await?;
    let script_name = script_name_for_env(&base_slug, environment);
    let live_url = format!("https://{script_name}.{base_domain}");
    let cf_client = CloudflareClient::new(state.http_client(), &cf_cfg);
    let tags = vec![
        "nomi".to_string(),
        format!("project:{}", target.id),
        "rollback".to_string(),
    ];

    cf_client
        .deploy_worker(&script_name, &artifact, &worker_secrets, &tags)
        .await
        .map_err(cloudflare_error)?;
    let _ = cf_client.set_app_offline(&script_name, false).await;

    let new_id = Uuid::new_v4();
    let manifest_json = json!({
        "provider": PROVIDER_CLOUDFLARE,
        "script_name": script_name,
        "dispatch_namespace": cf_cfg.dispatch_namespace,
        "stack": target.stack,
        "hostname": format!("{script_name}.{base_domain}"),
    });

    sqlx::query(
        "INSERT INTO project_publishes (id, project_id, environment, status, url, manifest, source_key, \
         artifact_key, build_runner, files_version, version, rollback_of, created_by, finished_at, deploy_provider) \
         VALUES ($1, $2, $3, 'succeeded', $4, $5, $6, $7, $8, $9, $10, $11, $12, now(), 'cloudflare')",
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
    .map_err(internal("failed to record Cloudflare rollback"))?;

    announce_publish_outcome(state.pool(), target.id, environment, Some(&live_url), None, None)
        .await;
    publish_row_for(state.pool(), target.id, new_id).await
}

pub(crate) async fn take_offline_cloudflare(
    state: &impl ShipyardAccess,
    target: &ProjectTarget,
    environment: &str,
) -> Result<(), ApiError> {
    let base_slug = target.cf_script_name.as_deref().ok_or((
        StatusCode::NOT_FOUND,
        "this project hasn't been published yet".to_string(),
    ))?;
    let key = state.settings_key();
    let cf_cfg = crate::configuration::cloudflare_credentials_for(state.pool(), key.as_ref())
        .await
        .ok_or((
            StatusCode::SERVICE_UNAVAILABLE,
            "Cloudflare credentials aren't configured".to_string(),
        ))?;
    let script_name = script_name_for_env(base_slug, environment);
    let cf_client = CloudflareClient::new(state.http_client(), &cf_cfg);
    if cf_cfg.kv_namespace_id.is_some() {
        cf_client
            .set_app_offline(&script_name, true)
            .await
            .map_err(cloudflare_error)?;
    } else {
        cf_client
            .delete_worker(&script_name)
            .await
            .map_err(cloudflare_error)?;
    }
    Ok(())
}

pub async fn delete_cloudflare_resources(
    pool: &PgPool,
    http: &reqwest::Client,
    settings_key: Option<&[u8; 32]>,
    project_id: Uuid,
    cf_script_name: Option<&str>,
) {
    let Some(cf_cfg) = crate::configuration::cloudflare_credentials_for(pool, settings_key).await else {
        return;
    };
    let cf_client = CloudflareClient::new(http, &cf_cfg);
    if let Some(slug) = cf_script_name {
        let _ = cf_client.delete_worker(slug).await;
        let _ = cf_client.set_app_offline(slug, false).await;
    }
    if let Ok(domains) = sqlx::query_scalar::<_, String>(
        "SELECT hostname FROM project_domains WHERE project_id = $1",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
    {
        for host in domains {
            let _ = cf_client.delete_domain_route(&host).await;
            let _ = cf_client.delete_custom_hostname(&host).await;
        }
    }
}

/// Checks subdomain availability and returns suggestions for Cloudflare-hosted projects.
pub async fn check_subdomain(
    pool: &PgPool,
    project_id: Uuid,
    name: &str,
    base_domain: Option<&str>,
) -> Result<Value, ApiError> {
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM projects WHERE id <> $1 AND (cf_script_name = $2 OR shipyard_app = $2 OR cloud_run_service = $2))",
    )
    .bind(project_id)
    .bind(name)
    .fetch_one(pool)
    .await
    .map_err(internal("failed to check subdomain"))?;

    let hostname = base_domain.map(|b| format!("{name}.{b}"));
    if !taken {
        return Ok(json!({
            "available": true,
            "subdomain": name,
            "hostname": hostname,
        }));
    }

    let mut suggestions = Vec::new();
    for suffix in ["app", "live", "web", "2", "hq"] {
        let cand = crate::routes::domain::apply_domain_suffix(&format!(
            "{}-{suffix}",
            name.trim_end_matches("-staging")
        ));
        if cand.len() <= 63 {
            let cand_taken: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM projects WHERE cf_script_name = $1 OR shipyard_app = $1 OR cloud_run_service = $1)",
            )
            .bind(&cand)
            .fetch_one(pool)
            .await
            .unwrap_or(true);
            if !cand_taken {
                suggestions.push(cand);
            }
        }
        if suggestions.len() >= 3 {
            break;
        }
    }

    Ok(json!({
        "available": false,
        "subdomain": name,
        "hostname": hostname,
        "reason": "taken",
        "message": format!("{name} is already taken by another app"),
        "suggestions": suggestions,
    }))
}

/// Renames a live Cloudflare-deployed project's subdomain (`<old_slug>` -> `<new_slug>`).
pub(crate) async fn rename_subdomain(
    state: &impl ShipyardAccess,
    target: &ProjectTarget,
    new_slug: &str,
) -> Result<Result<Value, Value>, ApiError> {
    let old_slug = target.cf_script_name.as_deref().ok_or((
        StatusCode::CONFLICT,
        "publish the app first: it gets an address on its first publish".to_string(),
    ))?;
    let settings_key = state.settings_key();
    let (cf_cfg, base_domain) = require_cf_and_domain(state.pool(), settings_key.as_ref()).await?;

    if old_slug == new_slug {
        let hostname = format!("{new_slug}.{base_domain}");
        let url = format!("https://{hostname}");
        return Ok(Ok(json!({
            "subdomain": new_slug,
            "hostname": hostname,
            "url": url,
        })));
    }

    let check = check_subdomain(state.pool(), target.id, new_slug, Some(&base_domain)).await?;
    if check.get("available").and_then(Value::as_bool) != Some(true) {
        return Ok(Err(check));
    }

    let latest_art_key: Option<String> = sqlx::query_scalar(
        "SELECT artifact_key FROM project_publishes \
         WHERE project_id = $1 AND environment = 'production' AND status = 'succeeded' AND artifact_key IS NOT NULL \
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(target.id)
    .fetch_optional(state.pool())
    .await
    .map_err(internal("failed to load latest published bundle"))?;

    let art_key = latest_art_key.ok_or((
        StatusCode::CONFLICT,
        "republish the app once before changing its Cloudflare subdomain".to_string(),
    ))?;
    let packed = state
        .project_storage()
        .get_bytes(&art_key)
        .await
        .map_err(internal("failed to read stored Cloudflare bundle"))?
        .ok_or((
            StatusCode::GONE,
            "the latest published bundle is missing from storage".to_string(),
        ))?;
    let artifact = BuildArtifact::unpack(&packed)
        .map_err(internal("failed to unpack Cloudflare bundle"))?;

    let cf_client = CloudflareClient::new(state.http_client(), &cf_cfg);
    let mut worker_secrets = Vec::new();
    if crate::relay_ops::on_relay(state.pool(), target.id)
        .await
        .unwrap_or(false)
    {
        if let Ok(Some(relay_cfg)) = crate::project_relays::for_request(
            state.pool(),
            state.settings_key().as_ref(),
            target.id,
            DEFAULT_ENV,
        )
        .await
        {
            if let Ok(found) = nomi_relay_client::Relay::new(state.http_client(), &relay_cfg)
                .backend(target.id)
                .await
            {
                if let Some(prod) = found.environment(DEFAULT_ENV) {
                    worker_secrets.push((crate::relay_ops::SECRET_URL.to_string(), prod.url.clone()));
                    worker_secrets.push((
                        crate::relay_ops::SECRET_ANON_KEY.to_string(),
                        prod.anon_key.clone(),
                    ));
                    worker_secrets.push((
                        crate::relay_ops::SECRET_SERVICE_KEY.to_string(),
                        prod.service_key.clone(),
                    ));
                }
            }
        }
    }

    cf_client
        .deploy_worker(
            new_slug,
            &artifact,
            &worker_secrets,
            &["nomi".into(), format!("project:{}", target.id)],
        )
        .await
        .map_err(cloudflare_error)?;

    let updated = sqlx::query(
        "UPDATE projects SET cf_script_name = $2, updated_at = now() \
         WHERE id = $1 AND NOT EXISTS (SELECT 1 FROM projects p2 WHERE (p2.cf_script_name = $2 OR p2.cloud_run_service = $2) AND p2.id <> $1)",
    )
    .bind(target.id)
    .bind(new_slug)
    .execute(state.pool())
    .await
    .map_err(internal("failed to update Cloudflare subdomain"))?;

    if updated.rows_affected() == 0 {
        let _ = cf_client.delete_worker(new_slug).await;
        let conflict = check_subdomain(state.pool(), target.id, new_slug, Some(&base_domain)).await?;
        return Ok(Err(conflict));
    }

    if let Ok(domains) = sqlx::query_scalar::<_, String>(
        "SELECT hostname FROM project_domains WHERE project_id = $1 AND verified_at IS NOT NULL",
    )
    .bind(target.id)
    .fetch_all(state.pool())
    .await
    {
        for host in domains {
            let _ = cf_client.put_domain_route(&host, new_slug).await;
        }
    }

    let _ = cf_client.delete_worker(old_slug).await;

    let hostname = format!("{new_slug}.{base_domain}");
    let url = format!("https://{hostname}");
    Ok(Ok(json!({
        "subdomain": new_slug,
        "hostname": hostname,
        "url": url,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_cloudflare_errors_and_env_script_names_within_dns_limits() {
        assert_eq!(script_name_for_env("kopi-1a2b3c", "production"), "kopi-1a2b3c");
        assert_eq!(script_name_for_env("kopi-1a2b3c", "staging"), "kopi-1a2b3c-staging");
        let long = script_name_for_env(&"a".repeat(60), "staging");
        assert!(long.len() <= 63);

        assert_eq!(
            cloudflare_error(CloudflareError::Rejected {
                status: 409,
                code: 1,
                message: "conflict".into(),
            })
            .0,
            StatusCode::CONFLICT
        );
        assert_eq!(
            cloudflare_error(CloudflareError::Rejected {
                status: 413,
                code: 1,
                message: "too big".into(),
            })
            .0,
            StatusCode::PAYLOAD_TOO_LARGE
        );
        assert_eq!(
            cloudflare_error(CloudflareError::Rejected {
                status: 400,
                code: 1,
                message: "bad".into(),
            })
            .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            cloudflare_error(CloudflareError::NotFound("gone".into())).0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            cloudflare_error(CloudflareError::Unauthorized("bad key".into())).0,
            StatusCode::BAD_GATEWAY
        );
        assert_eq!(
            cloudflare_error(CloudflareError::Unavailable("down".into())).0,
            StatusCode::BAD_GATEWAY
        );
    }
}

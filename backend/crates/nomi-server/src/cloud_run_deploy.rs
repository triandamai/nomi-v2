//! Publishing to Google Cloud Run. A publish becomes a container image, the app's new migrations
//! run on its own production database, and a new revision starts beside the one that serves.
//! Visitors move to it only after it has answered; going back moves them to a revision that's
//! still there. Secrets live in Google's Secret Manager, read by that app's identity alone.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use hmac::{Hmac, Mac};
use nomi_cloudrun::{CloudRunClient, CloudRunConfig, CloudRunError, Service, ServiceSpec, Traffic, MAX_SERVICE_NAME};
use nomi_shipyard::manifest;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::app_database::{self, AppConnection};
use crate::build_runner::{BuildRequest, RoutingBuildRunner};
use crate::configuration::BuildRunnerSettings;
use crate::fly_deploy::{build_failure, deploy_failure, functions_back, record_failure, relay_env};
use crate::oci_build::{ImageRequest, PushedImage, RegistryTarget};
use crate::project_ops::ShipyardAccess;
use crate::routes::deploy::{internal, publish_row_for, ApiError, PublishRow};
use crate::shipyard::{announce_publish_outcome, ProjectTarget, PublishFailure};

pub const PROVIDER_CLOUD_RUN: &str = "cloud_run";
const DEFAULT_ENV: &str = "production";
const DATABASE_URL: &str = "DATABASE_URL";
const IMAGE_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// A first answer may take as long as the app takes to wake.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
const ANSWER_ATTEMPTS: u32 = 3;
const ANSWER_PAUSE: Duration = Duration::from_millis(1500);
/// What a version that didn't start printed takes Google a moment to hand over.
const PRINTED_ATTEMPTS: u32 = 4;
const PRINTED_LINES: u32 = 60;

pub fn cloud_run_error(e: CloudRunError) -> ApiError {
    tracing::error!(error = %e, "Google Cloud Run");
    let said = match e {
        CloudRunError::Unauthorized(_) | CloudRunError::Key(_) => "Google Cloud didn't accept Nomi's service account. A Nomi operator has to check it.",
        _ => "Google Cloud couldn't do that right now. Try again in a moment.",
    };
    (StatusCode::BAD_GATEWAY, said.to_string())
}

/// `name` cut to what Cloud Run takes, still different from any other name that was cut.
fn fitted(name: &str) -> String {
    if name.len() <= MAX_SERVICE_NAME {
        return name.trim_end_matches('-').to_string();
    }
    let mark = hex::encode(Sha256::digest(name.as_bytes()));
    let kept: String = name.chars().take(MAX_SERVICE_NAME - 9).collect();
    format!("{}-{}", kept.trim_end_matches('-'), &mark[..8])
}

fn base_service_name(project_name: &str, project_id: Uuid) -> String {
    let slug = nomi_shipyard::app_slug(project_name, &project_id.to_string());
    let mut slug: String = slug.chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-').take(24).collect();
    if !slug.starts_with(|c: char| c.is_ascii_lowercase()) {
        slug = format!("app-{slug}");
    }
    let short_id = &project_id.simple().to_string()[..8];
    fitted(&crate::routes::domain::apply_domain_suffix(&format!("{}-{short_id}", slug.trim_matches('-'))))
}

pub fn service_for_env(base: &str, environment: &str) -> String {
    if environment == DEFAULT_ENV {
        return base.to_string();
    }
    fitted(&format!("{base}-{environment}"))
}

/// The identity an app runs as: 6 to 30 characters, starting with a letter.
fn identity_id(project_id: Uuid) -> String {
    format!("nomi-{}", &project_id.simple().to_string()[..24])
}

/// Where a project's secret `name` is kept.
pub(crate) fn secret_id(project_id: Uuid, name: &str) -> String {
    format!("nomi-{}-{name}", project_id.simple())
}

fn database_secret(environment: &str) -> String {
    format!("database-{environment}")
}

/// Stands for a value without telling it, so an unchanged one isn't stored again.
pub(crate) fn mark_of(settings_key: &[u8; 32], id: &str, value: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(settings_key).expect("any key length works");
    mac.update(format!("secret|{id}|{value}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

async fn require_config(pool: &PgPool, settings_key: Option<&[u8; 32]>) -> Result<CloudRunConfig, ApiError> {
    crate::configuration::cloud_run_for(pool, settings_key).await.ok_or((
        StatusCode::SERVICE_UNAVAILABLE,
        "Google Cloud Run isn't set up yet. A Nomi operator can do that in Admin → Configuration → Hosting.".to_string(),
    ))
}

async fn ensure_service_name(pool: &PgPool, target: &ProjectTarget) -> Result<String, ApiError> {
    if let Some(existing) = target.cloud_run_service.as_deref().filter(|s| !s.is_empty()) {
        sqlx::query("UPDATE projects SET deploy_provider = 'cloud_run' WHERE id = $1 AND deploy_provider <> 'cloud_run'")
            .bind(target.id)
            .execute(pool)
            .await
            .map_err(internal("failed to mark the project's hosting"))?;
        return Ok(existing.to_string());
    }
    let name = base_service_name(&target.name, target.id);
    let reserved = sqlx::query(
        "UPDATE projects SET cloud_run_service = $2, deploy_provider = 'cloud_run', updated_at = now() WHERE id = $1 \
         AND NOT EXISTS (SELECT 1 FROM projects o WHERE o.id <> $1 AND (o.cloud_run_service = $2 OR o.cf_script_name = $2))",
    )
    .bind(target.id)
    .bind(&name)
    .execute(pool)
    .await
    .map_err(internal("failed to reserve the app's name"))?;
    if reserved.rows_affected() == 0 {
        return Err((StatusCode::CONFLICT, "another app has this name; rename the project and publish again".to_string()));
    }
    Ok(name)
}

/// Keeps `value` in Secret Manager for the project, for its next publish.
pub(crate) async fn store_secret(state: &impl ShipyardAccess, target: &ProjectTarget, name: &str, value: &str) -> Result<(), ApiError> {
    let key = state.settings_key();
    let config = require_config(state.pool(), key.as_ref()).await?;
    let key = key.ok_or((StatusCode::SERVICE_UNAVAILABLE, "this Nomi has no settings key".to_string()))?;
    // From here the project has something at Google, which deleting it has to find.
    ensure_service_name(state.pool(), target).await?;
    let client = CloudRunClient::new(state.http_client(), &config);
    let reader = client.ensure_identity(&identity_id(target.id), &target.name).await.map_err(cloud_run_error)?;
    let id = secret_id(target.id, name);
    client.put_secret(&id, value, &reader, &mark_of(&key, &id, value)).await.map_err(cloud_run_error)?;
    Ok(())
}

struct Job {
    pool: PgPool,
    http: reqwest::Client,
    settings_key: [u8; 32],
    config: CloudRunConfig,
    settings: BuildRunnerSettings,
    registry: RegistryTarget,
    runner: Arc<RoutingBuildRunner>,
    publish_id: Uuid,
    project_id: Uuid,
    project_name: String,
    stack: String,
    environment: String,
    service: String,
    revision: String,
    source_digest: String,
    files: Vec<(String, Vec<u8>)>,
    public_env: Vec<(String, String)>,
    relay_secrets: Vec<(String, String)>,
    database: Option<AppConnection>,
}

/// Why a publish stopped: for people, with the step for the publish's details.
struct Stopped {
    step: &'static str,
    why: String,
    failure: Option<PublishFailure>,
}

impl Stopped {
    fn at(step: &'static str) -> impl Fn(String) -> Self {
        move |why| Self { step, why, failure: None }
    }

    fn google(step: &'static str) -> impl Fn(CloudRunError) -> Self {
        move |e| Self::at(step)(cloud_run_error(e).1)
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn start_cloud_run_publish(
    state: &impl ShipyardAccess,
    target: &ProjectTarget,
    environment: &str,
    files: Vec<(String, Vec<u8>)>,
    relay: Option<nomi_relay_client::RelayConfig>,
    user_id: Uuid,
    agent: Option<&str>,
) -> Result<PublishRow, ApiError> {
    let settings_key = state.settings_key().ok_or((StatusCode::SERVICE_UNAVAILABLE, "this Nomi has no settings key".to_string()))?;
    let mut config = require_config(state.pool(), Some(&settings_key)).await?;
    within_limits(state.pool(), &settings_key, target).await?;
    let settings = crate::configuration::build_runner_settings_for(state.pool(), Some(&settings_key)).await;
    let registry = RegistryTarget::configured(&settings).and_then(Result::ok).ok_or((
        StatusCode::SERVICE_UNAVAILABLE,
        "Cloud Run needs an image registry. A Nomi operator can set it in Admin → Configuration → Build Runner.".to_string(),
    ))?;
    let on_relay = crate::relay_ops::on_relay(state.pool(), target.id).await.unwrap_or(false);
    let mut database = app_database::connection(state.pool(), &settings_key, target.id, environment)
        .await
        .map_err(|why| (StatusCode::CONFLICT, why))?;
    if database.is_none() && !on_relay && manifest::detect_database(&files) == manifest::Database::Postgres {
        database = crate::google_databases::assign(state.pool(), &settings_key, target.id, environment).await.map_err(|why| {
            tracing::error!(project_id = %target.id, %why, "an app's own database couldn't be made at Google");
            (StatusCode::BAD_GATEWAY, "the app's database couldn't be made just now. Publish again in a moment.".to_string())
        })?;
    }
    if database.is_none() && !on_relay && manifest::detect_database(&files) == manifest::Database::Postgres {
        return Err((
            StatusCode::CONFLICT,
            format!("this app keeps data, so it needs its own {environment} database first. Ask a Nomi operator to add one."),
        ));
    }
    let private = match &database {
        Some(database) => crate::google_databases::is_private(state.pool(), &settings_key, &database.pooler_url).await,
        None => false,
    };
    if !private {
        config.network = None;
    }
    if let Err(refused) = crate::relay_ops::apply_before_publish(state.pool(), state.http_client(), relay.as_ref(), target.id, &files).await {
        if agent.is_some() {
            crate::shipyard::notify_admins(state.pool(), target.id, "backend_failed", &refused.1).await;
        }
        return Err(refused);
    }
    let (public_env, relay_secrets) = relay_env(state, target.id, relay.as_ref(), user_id).await;
    let service = service_for_env(&ensure_service_name(state.pool(), target).await?, environment);

    let publish_id = Uuid::new_v4();
    let revision = format!("{service}-{}", &publish_id.simple().to_string()[..12]);
    let snapshot = crate::source_snapshot::build(target.id, target.files_version, &files).map_err(internal("failed to snapshot the project"))?;
    let stored = crate::source_snapshot::store(state.project_storage(), &snapshot).await.map_err(internal("failed to keep the project's snapshot"))?;
    let manifest = json!({
        "provider": PROVIDER_CLOUD_RUN,
        "stack": target.stack,
        "source_snapshot": {
            "sha256": stored.sha256,
            "files_version": stored.files_version,
            "included_files": stored.included_files,
            "excluded_files": stored.excluded_files,
        },
        "cloud_run": { "service": service, "revision": revision, "region": config.region },
    });
    sqlx::query(
        "INSERT INTO project_publishes (id, project_id, environment, status, manifest, source_key, files_version, version, \
         created_by, started_by_agent, deploy_provider) VALUES ($1, $2, $3, 'running', $4, $5, $6, $7, $8, $9, 'cloud_run')",
    )
    .bind(publish_id)
    .bind(target.id)
    .bind(environment)
    .bind(&manifest)
    .bind(&stored.storage_key)
    .bind(target.files_version)
    .bind(target.version)
    .bind(user_id)
    .bind(agent)
    .execute(state.pool())
    .await
    .map_err(internal("failed to record the publish"))?;
    crate::project_events::changed(target.id, "publish.started");

    let runner = Arc::new(RoutingBuildRunner::from_state(
        state.pool().clone(),
        state.http_client().clone(),
        state.shipyard().cloned(),
        Some(settings_key),
    ));
    let job = Job {
        pool: state.pool().clone(),
        http: state.http_client().clone(),
        settings_key,
        config,
        settings,
        registry,
        runner,
        publish_id,
        project_id: target.id,
        project_name: target.name.clone(),
        stack: target.stack.clone(),
        environment: environment.to_string(),
        service,
        revision,
        source_digest: stored.sha256,
        files: snapshot.files,
        public_env,
        relay_secrets,
        database,
    };
    tokio::spawn(async move { job.publish().await });
    publish_row_for(state.pool(), target.id, publish_id).await
}

/// What a publish came to, for its record.
struct Live {
    url: String,
    runner: Option<String>,
    details: Value,
    secrets: BTreeSet<String>,
}

impl Job {
    async fn publish(self) {
        match self.run().await {
            Ok(Some(live)) => self.finish(live).await,
            // It was cancelled while it ran: its record already says so.
            Ok(None) => {}
            Err(stopped) => {
                let failure = stopped.failure.unwrap_or_else(|| deploy_failure(self.publish_id, stopped.step, &stopped.why));
                record_failure(&self.pool, self.publish_id, self.project_id, &self.environment, &stopped.why, &failure).await;
            }
        }
    }

    /// Notes the step it's at, for the people watching. Not worth stopping a publish over.
    async fn at(&self, step: &'static str) {
        let noted = sqlx::query("UPDATE project_publishes SET step = $2 WHERE id = $1 AND status = 'running'").bind(self.publish_id).bind(step).execute(&self.pool).await;
        match noted {
            Ok(_) => crate::project_events::publish_step(self.project_id, self.publish_id, step),
            Err(e) => tracing::warn!(error = %e, publish_id = %self.publish_id, step, "couldn't note the step a publish is at"),
        }
    }

    async fn still_wanted(&self) -> bool {
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM project_publishes WHERE id = $1 AND status = 'running')")
            .bind(self.publish_id)
            .fetch_one(&self.pool)
            .await
            .unwrap_or(false)
    }

    async fn run(&self) -> Result<Option<Live>, Stopped> {
        let client = CloudRunClient::new(&self.http, &self.config);
        // First, so Google knows the app may read its secrets by the time it starts.
        self.at("cloud_run_identity").await;
        let identity = client.ensure_identity(&identity_id(self.project_id), &self.project_name).await.map_err(Stopped::google("cloud_run_identity"))?;
        self.at("cloud_run_secrets").await;
        let secrets = self.secrets(&client, &identity).await?;

        let build = BuildRequest {
            project_id: self.project_id,
            stack: self.stack.clone(),
            files: self.files.clone(),
            public_env: self.public_env.clone(),
            timeout: Duration::from_secs(self.settings.timeout_secs),
        };
        self.at("build").await;
        let artifact = self.runner.build_node_project(&build).await.map_err(|e| {
            let (why, failure) = build_failure(self.publish_id, e);
            Stopped { step: "build", why, failure: Some(failure) }
        })?;
        self.at("image").await;
        let pushed = self.push(&artifact).await?;
        let image = nomi_cloudrun::image_path(&self.config.image_repository, &pushed.reference)
            .ok_or_else(|| Stopped::at("image")("the registry didn't say which image it kept".into()))?;

        if !self.still_wanted().await {
            return Ok(None);
        }
        let mut details = json!({ "oci_image": {
            "status": "pushed",
            "reference": pushed.reference,
            "digest": pushed.digest,
            "tag": pushed.tag,
            "base_image": pushed.base_image,
            "base_digest": pushed.base_digest,
        } });
        if let Some(database) = &self.database {
            self.at("migrations").await;
            let ran = app_database::migrate(&database.direct_url, &self.files).await.map_err(|e| Stopped::at("migrations")(e.to_string()))?;
            details["database"] = json!({ "migrations_run": ran });
            if ran > 0 {
                tracing::info!(project_id = %self.project_id, environment = %self.environment, ran, event = "migration.completed", "the app's migrations ran");
                crate::project_events::changed(self.project_id, "migration.completed");
            }
        }

        self.at("cloud_run_deploy").await;
        let before = client.service(&self.service).await.map_err(Stopped::google("cloud_run_deploy"))?;
        // An app that's offline has no visitors to keep.
        let serving = before.as_ref().filter(|s| s.status() != "stopped").and_then(Service::serving_revision).filter(|r| *r != self.revision);
        let mut env: BTreeMap<String, String> = self.public_env.iter().cloned().collect();
        for (name, value) in [("NODE_ENV", "production"), ("PROTOCOL_HEADER", "x-forwarded-proto"), ("HOST_HEADER", "x-forwarded-host")] {
            env.insert(name.into(), value.into());
        }
        let bound: BTreeSet<String> = secrets.values().map(|(id, _)| id.clone()).collect();
        let spec = ServiceSpec {
            service: self.service.clone(),
            revision: self.revision.clone(),
            image,
            identity,
            env,
            secrets,
            labels: [("nomi-project".to_string(), self.project_id.to_string()), ("nomi-publish".to_string(), self.publish_id.to_string())].into(),
            serving: serving.map(str::to_string),
        };
        let kept = if serving.is_some() { "; the previous version is still live" } else { "" };
        if let Err(e) = client.deploy(&spec).await {
            tracing::warn!(publish_id = %self.publish_id, error = %e, "Cloud Run revision not ready");
            let step = "cloud_run_deploy";
            let (why, reason) = match &e {
                CloudRunError::Rejected(said) => (format!("the new version didn't start{kept}. Check that the app starts without errors, then publish again."), Some(said.as_str())),
                CloudRunError::TimedOut => (format!("the new version didn't start{kept}. Check that the app starts without errors, then publish again."), None),
                _ => return Err(Stopped::at(step)(cloud_run_error(e).1)),
            };
            let failure = PublishFailure {
                tail: reason.and_then(|said| without_links(said, &self.config.project)).into_iter().collect(),
                runtime_logs: self.printed(&client).await,
                ..deploy_failure(self.publish_id, step, &why)
            };
            return Err(Stopped { step, why, failure: Some(failure) });
        }
        if !self.still_wanted().await {
            return Ok(None);
        }
        self.at("cloud_run_check").await;
        let service = go_live(&client, &self.service, &self.revision, serving).await.map_err(Stopped::at("cloud_run_check"))?;
        let url = address(&self.pool, &self.http, Some(&self.settings_key), &self.service, &service.uri).await;
        details["cloud_run"] = json!({ "service": self.service, "revision": self.revision, "region": self.config.region, "secrets": bound });
        Ok(Some(Live { url, runner: artifact.runner_used, details, secrets: bound }))
    }

    /// Every variable the app reads from Secret Manager, at the version it has now.
    async fn secrets(&self, client: &CloudRunClient<'_>, identity: &str) -> Result<BTreeMap<String, (String, String)>, Stopped> {
        let step = "cloud_run_secrets";
        let mut bound = BTreeMap::new();
        let database = self.database.as_ref().map(|d| (DATABASE_URL.to_string(), database_secret(&self.environment), d.pooler_url.clone()));
        // Google refuses a name that's both a value and a secret; what visitors get anyway is a value.
        let public = |name: &str| self.public_env.iter().any(|(public, _)| public == name);
        let relay = self.relay_secrets.iter().filter(|(name, _)| !public(name)).map(|(name, value)| (name.clone(), name.clone(), value.clone()));
        for (variable, kept_as, value) in relay.chain(database) {
            let id = secret_id(self.project_id, &kept_as);
            let version = client.put_secret(&id, &value, identity, &mark_of(&self.settings_key, &id, &value)).await.map_err(Stopped::google(step))?;
            bound.insert(variable, (id, version));
        }
        let names = crate::routes::project_secrets::names(&self.pool, self.project_id).await.map_err(|(_, why)| Stopped::at(step)(why))?;
        let mut unknown = Vec::new();
        for name in names {
            if bound.contains_key(&name) || public(&name) {
                continue;
            }
            let id = secret_id(self.project_id, &name);
            match client.secret_version(&id).await.map_err(Stopped::google(step))? {
                Some(version) => {
                    bound.insert(name, (id, version));
                }
                None => unknown.push(name),
            }
        }
        if !unknown.is_empty() {
            return Err(Stopped::at(step)(format!("set these secrets again before publishing, they were kept at the previous hosting: {}", unknown.join(", "))));
        }
        Ok(bound)
    }

    /// What the version that didn't start printed; nothing when it never got that far.
    async fn printed(&self, client: &CloudRunClient<'_>) -> Vec<String> {
        for attempt in 1..=PRINTED_ATTEMPTS {
            match client.revision_logs(&self.service, &self.revision, PRINTED_LINES).await {
                Ok(lines) if lines.is_empty() && attempt < PRINTED_ATTEMPTS => tokio::time::sleep(ANSWER_PAUSE).await,
                Ok(lines) => return lines,
                Err(error) => {
                    tracing::warn!(publish_id = %self.publish_id, %error, "couldn't read what the new version printed");
                    break;
                }
            }
        }
        Vec::new()
    }

    async fn push(&self, artifact: &nomi_fly::FlyBuildArtifact) -> Result<PushedImage, Stopped> {
        let mut never: Vec<String> = self.relay_secrets.iter().map(|(_, value)| value.clone()).collect();
        never.extend(self.database.iter().flat_map(|d| [d.pooler_url.clone(), d.direct_url.clone()]));
        never.push(hex::encode(self.settings_key));
        never.extend(self.settings.shipyard_builder_key.clone());
        never.extend(self.settings.shipyard_registry_key.clone());
        let request = ImageRequest {
            base_image: self.config.runtime_image.clone(),
            project_id: self.project_id,
            publish_id: self.publish_id,
            source_digest: self.source_digest.clone(),
            artifact,
            secrets: &never,
        };
        let stopped = Stopped::at("image");
        match tokio::time::timeout(IMAGE_TIMEOUT, crate::oci_build::publish_image(&self.registry, request)).await {
            Ok(pushed) => pushed.map_err(|e| stopped(format!("the app's image wasn't published: {e}"))),
            Err(_) => Err(stopped("the app's image wasn't published: the registry took too long".into())),
        }
    }

    async fn finish(&self, live: Live) {
        let updated = sqlx::query(
            "UPDATE project_publishes SET status = 'succeeded', url = $2, build_runner = $3, manifest = manifest || $4, finished_at = now() \
             WHERE id = $1 AND status = 'running'",
        )
        .bind(self.publish_id)
        .bind(&live.url)
        .bind(&live.runner)
        .bind(&live.details)
        .execute(&self.pool)
        .await;
        match updated {
            Ok(done) if done.rows_affected() == 1 => {}
            Ok(_) => return,
            Err(error) => return tracing::error!(publish_id = %self.publish_id, %error, "publish is live but not recorded"),
        }
        crate::relay_backend::refresh_production_origins(&self.pool, &self.http, &self.settings_key, self.project_id).await;
        announce_publish_outcome(&self.pool, self.project_id, &self.environment, Some(&live.url), None, None).await;
        self.forget_unused_secrets(&live.secrets).await;
    }

    /// Deletes what an earlier publish read and nothing wants any more. Not when the secret is
    /// removed: the version serving then still reads it each time it wakes.
    async fn forget_unused_secrets(&self, bound: &BTreeSet<String>) {
        let Ok(used) = used_secrets(&self.pool, self.project_id).await else { return };
        let Ok(names) = crate::routes::project_secrets::names(&self.pool, self.project_id).await else { return };
        let wanted: BTreeSet<String> = names.iter().map(|name| secret_id(self.project_id, name)).collect();
        let databases = secret_id(self.project_id, &database_secret(""));
        let client = CloudRunClient::new(&self.http, &self.config);
        for id in used.iter().filter(|id| !bound.contains(*id) && !wanted.contains(*id) && !id.starts_with(&databases)) {
            if let Err(error) = client.delete_secret(id).await {
                tracing::warn!(project_id = %self.project_id, %error, "an unused secret wasn't deleted");
            }
        }
    }
}

/// The ids of every secret a publish of the project ever read.
async fn used_secrets(pool: &PgPool, project_id: Uuid) -> Result<BTreeSet<String>, sqlx::Error> {
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT jsonb_array_elements_text(manifest->'cloud_run'->'secrets') FROM project_publishes \
         WHERE project_id = $1 AND deploy_provider = 'cloud_run' AND jsonb_typeof(manifest->'cloud_run'->'secrets') = 'array'",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(ids.into_iter().collect())
}

/// What Google said, without where the operator's project is.
fn without_links(said: &str, project: &str) -> Option<String> {
    let words: Vec<String> = said.split_whitespace().filter(|word| !word.contains("://")).map(|word| word.replace(project, "…")).collect();
    let said = words.join(" ");
    let said = said.trim_end_matches(" Logs:").trim();
    (!said.is_empty()).then(|| said.to_string())
}

/// Whether the app answers at `uri` with anything but an error of its own. A redirect or a
/// sign-in page is an answer.
async fn answers(uri: &str) -> bool {
    let Ok(http) = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(ANSWER_TIMEOUT).build() else {
        return false;
    };
    for attempt in 1..=ANSWER_ATTEMPTS {
        match http.get(uri).send().await {
            Ok(answer) if !answer.status().is_server_error() => return true,
            Ok(answer) => tracing::info!(status = answer.status().as_u16(), attempt, "a new Cloud Run revision answered with an error"),
            Err(error) => tracing::info!(error = %error.without_url(), attempt, "a new Cloud Run revision didn't answer"),
        }
        if attempt < ANSWER_ATTEMPTS {
            tokio::time::sleep(ANSWER_PAUSE).await;
        }
    }
    false
}

/// Moves visitors to `revision` once it has answered. With another one serving, it's tried at an
/// address of its own first and nothing changes for visitors when it fails; without one, a
/// revision that fails is taken offline again.
async fn go_live(client: &CloudRunClient<'_>, service: &str, revision: &str, serving: Option<&str>) -> Result<Service, String> {
    let google = |e: CloudRunError| cloud_run_error(e).1;
    let Some(serving) = serving else {
        let live = client.set_traffic(service, &[Traffic::serve(revision)]).await.map_err(google)?;
        if answers(&live.uri).await {
            return Ok(live);
        }
        if let Err(error) = client.close(service).await {
            tracing::error!(%service, %error, "a version that doesn't work couldn't be taken offline");
        }
        return Err("the app started but answered with an error, so it wasn't put online. Fix it, then publish again.".into());
    };
    let trying = client.set_traffic(service, &[Traffic::serve(serving), Traffic::check(revision)]).await.map_err(google)?;
    let works = match trying.check_uri() {
        Some(uri) => answers(uri).await,
        None => false,
    };
    if works {
        return client.set_traffic(service, &[Traffic::serve(revision)]).await.map_err(google);
    }
    if let Err(error) = client.set_traffic(service, &[Traffic::serve(serving)]).await {
        tracing::warn!(%service, %error, "the address for trying a version wasn't removed");
    }
    Err("that version answered with an error, so the previous one is still live.".into())
}

/// The app's address: under Nomi's apps domain when Cloudflare routes there, else Google's.
async fn address(pool: &PgPool, http: &reqwest::Client, settings_key: Option<&[u8; 32]>, service: &str, origin: &str) -> String {
    let base = crate::configuration::apps_base_domain_for(pool).await;
    let cloudflare = crate::configuration::cloudflare_credentials_for(pool, settings_key).await;
    if let (Some(base), Some(cloudflare)) = (base, cloudflare) {
        match nomi_cloudflare::CloudflareClient::new(http, &cloudflare).put_app_origin(service, origin, false).await {
            Ok(true) => return format!("https://{service}.{base}"),
            Ok(false) => {}
            Err(error) => tracing::error!(%service, %error, "Cloudflare route not written; the app keeps Google's address"),
        }
    }
    origin.to_string()
}

pub(crate) async fn rollback_cloud_run_publish(
    state: &impl ShipyardAccess,
    target: &ProjectTarget,
    old_publish_id: Uuid,
    environment: &str,
    source_key: Option<&str>,
    user_id: Uuid,
) -> Result<PublishRow, ApiError> {
    let gone = || (StatusCode::GONE, "that version isn't kept any more. Publish the project again instead.".to_string());
    let key = state.settings_key();
    let config = require_config(state.pool(), key.as_ref()).await?;
    let client = CloudRunClient::new(state.http_client(), &config);
    let manifest: Value = sqlx::query_scalar("SELECT manifest FROM project_publishes WHERE id = $1")
        .bind(old_publish_id)
        .fetch_one(state.pool())
        .await
        .map_err(internal("failed to load the publish"))?;
    let (service, revision) = match (manifest["cloud_run"]["service"].as_str(), manifest["cloud_run"]["revision"].as_str()) {
        (Some(service), Some(revision)) => (service, revision),
        _ => return Err(gone()),
    };
    let now = client.service(service).await.map_err(cloud_run_error)?.ok_or_else(gone)?;
    functions_back(state, target.id, environment, source_key).await?;
    let serving = Some(&now).filter(|s| s.status() != "stopped").and_then(Service::serving_revision).filter(|r| *r != revision);
    let live = go_live(&client, service, revision, serving).await.map_err(|why| (StatusCode::CONFLICT, why))?;
    let url = address(state.pool(), state.http_client(), key.as_ref(), service, &live.uri).await;

    let id = Uuid::new_v4();
    let mut kept = json!({ "provider": PROVIDER_CLOUD_RUN, "stack": target.stack, "cloud_run": manifest["cloud_run"] });
    if let Some(image) = manifest.get("oci_image") {
        kept["oci_image"] = image.clone();
    }
    sqlx::query(
        "INSERT INTO project_publishes (id, project_id, environment, status, url, manifest, source_key, files_version, version, \
         rollback_of, created_by, finished_at, deploy_provider) \
         SELECT $1, project_id, environment, 'succeeded', $3, $4, source_key, files_version, version, id, $5, now(), 'cloud_run' \
         FROM project_publishes WHERE id = $2",
    )
    .bind(id)
    .bind(old_publish_id)
    .bind(&url)
    .bind(&kept)
    .bind(user_id)
    .execute(state.pool())
    .await
    .map_err(internal("failed to record the rollback"))?;
    announce_publish_outcome(state.pool(), target.id, environment, Some(&url), None, None).await;
    publish_row_for(state.pool(), target.id, id).await
}

fn published_service(target: &ProjectTarget, environment: &str) -> Result<String, ApiError> {
    let base = target.cloud_run_service.as_deref().ok_or((StatusCode::NOT_FOUND, "this project hasn't been published yet".to_string()))?;
    Ok(service_for_env(base, environment))
}

pub(crate) async fn take_offline_cloud_run(state: &impl ShipyardAccess, target: &ProjectTarget, environment: &str) -> Result<(), ApiError> {
    let service = published_service(target, environment)?;
    let key = state.settings_key();
    let config = require_config(state.pool(), key.as_ref()).await?;
    let client = CloudRunClient::new(state.http_client(), &config);
    let Some(now) = client.service(&service).await.map_err(cloud_run_error)? else {
        return Err((StatusCode::NOT_FOUND, "this project hasn't been published yet".to_string()));
    };
    client.close(&service).await.map_err(cloud_run_error)?;
    // Closed already: this only makes the page visitors see say so.
    if let Some(cloudflare) = crate::configuration::cloudflare_credentials_for(state.pool(), key.as_ref()).await {
        if let Err(error) = nomi_cloudflare::CloudflareClient::new(state.http_client(), &cloudflare).put_app_origin(&service, &now.uri, true).await {
            tracing::warn!(%service, %error, "Cloudflare doesn't know the app is offline");
        }
    }
    Ok(())
}

/// Deletes everything the project has at Google and its Cloudflare routes, now rather than at the
/// worker's next pass. What fails is only logged: `app_cleanup` tries again once the project is gone.
pub(crate) async fn delete_cloud_run_resources(pool: &PgPool, http: &reqwest::Client, settings_key: Option<&[u8; 32]>, target: &ProjectTarget) {
    let Some(config) = crate::configuration::cloud_run_for(pool, settings_key).await else { return };
    let Some(base) = target.cloud_run_service.as_deref() else { return };
    let project_id = target.id;
    let environments: Vec<String> = sqlx::query_scalar(
        "SELECT environment FROM project_publishes WHERE project_id = $1 AND deploy_provider = 'cloud_run' \
         UNION SELECT environment FROM project_databases WHERE project_id = $1 UNION SELECT 'production'",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
    .unwrap_or_else(|_| vec![DEFAULT_ENV.to_string()]);
    let mut secrets = used_secrets(pool, project_id).await.unwrap_or_default();
    secrets.extend(crate::routes::project_secrets::names(pool, project_id).await.unwrap_or_default().iter().map(|name| secret_id(project_id, name)));
    secrets.extend(environments.iter().map(|environment| secret_id(project_id, &database_secret(environment))));
    let secrets: Vec<String> = secrets.into_iter().collect();
    let cloudflare = crate::configuration::cloudflare_credentials_for(pool, settings_key).await;
    if let Err(error) = take_down(http, &config, cloudflare.as_ref(), project_id, base, &environments, &secrets).await {
        tracing::warn!(%project_id, %error, "some of the app is still at Google");
    }
}

/// Deletes an app's services, routes, secrets and identity. Each part is tried even when another
/// fails, and doing it twice is fine.
pub(crate) async fn take_down(
    http: &reqwest::Client,
    config: &CloudRunConfig,
    cloudflare: Option<&nomi_cloudflare::CloudflareAppsConfig>,
    project_id: Uuid,
    base: &str,
    environments: &[String],
    secrets: &[String],
) -> Result<(), String> {
    let client = CloudRunClient::new(http, config);
    let mut left = Vec::new();
    for environment in environments {
        let service = service_for_env(base, environment);
        if let Err(e) = client.delete_service(&service).await {
            left.push(format!("service {service}: {e}"));
        }
        if let Some(cloudflare) = cloudflare {
            if let Err(e) = nomi_cloudflare::CloudflareClient::new(http, cloudflare).delete_app_origin(&service).await {
                left.push(format!("route {service}: {e}"));
            }
        }
    }
    for id in secrets {
        if let Err(e) = client.delete_secret(id).await {
            left.push(format!("a secret: {e}"));
        }
    }
    if let Err(e) = client.delete_identity(&identity_id(project_id)).await {
        left.push(format!("identity: {e}"));
    }
    if left.is_empty() {
        Ok(())
    } else {
        Err(left.join("; "))
    }
}

/// Apps that take one of the project's Google service accounts, deleted ones still being taken
/// down included.
pub(crate) async fn apps_in_use(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM projects WHERE cloud_run_service IS NOT NULL) \
              + (SELECT count(*) FROM app_deletions WHERE cloud_run_service IS NOT NULL)",
    )
    .fetch_one(pool)
    .await
}

/// Refuses a publish past the operator's limits. A rollback isn't one: getting back to a version
/// that worked is always possible.
async fn within_limits(pool: &PgPool, settings_key: &[u8; 32], target: &ProjectTarget) -> Result<(), ApiError> {
    let limits = crate::configuration::cloud_run_limits_for(pool, Some(settings_key)).await;
    if target.cloud_run_service.is_none() && apps_in_use(pool).await.map_err(internal("failed to count the apps"))? >= limits.max_apps {
        return Err((StatusCode::CONFLICT, "there's no room for another app right now. Ask a Nomi operator to make some.".to_string()));
    }
    let today: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_publishes WHERE project_id = $1 AND deploy_provider = 'cloud_run' AND rollback_of IS NULL \
         AND created_at > now() - interval '24 hours'",
    )
    .bind(target.id)
    .fetch_one(pool)
    .await
    .map_err(internal("failed to count the publishes"))?;
    if today >= limits.publishes_per_day {
        return Err((StatusCode::TOO_MANY_REQUESTS, format!("this project was published {today} times in the last day; try again later")));
    }
    Ok(())
}

/// What the running app printed.
pub(crate) async fn cloud_run_logs(
    pool: &PgPool,
    http: &reqwest::Client,
    settings_key: Option<&[u8; 32]>,
    target: &ProjectTarget,
    environment: &str,
    tail: u32,
    since: Option<&str>,
) -> Result<Value, ApiError> {
    let service = published_service(target, environment)?;
    let config = require_config(pool, settings_key).await?;
    let since = since.and_then(|raw| chrono::DateTime::parse_from_rfc3339(raw).ok()).map(|at| at.to_rfc3339());
    let lines = CloudRunClient::new(http, &config).logs(&service, tail, since.as_deref()).await.map_err(cloud_run_error)?;
    Ok(json!({ "service": "web", "provider": PROVIDER_CLOUD_RUN, "app": service, "lines": lines }))
}

pub(crate) async fn cloud_run_usage(pool: &PgPool, http: &reqwest::Client, settings_key: Option<&[u8; 32]>, target: &ProjectTarget, environment: &str) -> Result<Value, ApiError> {
    let service = published_service(target, environment)?;
    let config = require_config(pool, settings_key).await?;
    let found = CloudRunClient::new(http, &config).service(&service).await.map_err(cloud_run_error)?;
    Ok(json!({
        "provider": PROVIDER_CLOUD_RUN,
        "environment": environment,
        "app": service,
        "services": [{ "name": "web", "kind": "service", "status": found.map_or("stopped", |s| s.status()) }],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_fit_what_google_takes_and_stay_apart() {
        let id = Uuid::parse_str("0a1b2c3d-0000-4000-8000-000000000001").unwrap();
        for name in ["Kopi Senja", "99 Problems", "!!!", "an extremely long project name that goes on for ever and ever"] {
            let service = base_service_name(name, id);
            assert!(service.len() <= MAX_SERVICE_NAME && service.contains("0a1b2c3d"), "{service}");
            assert!(service.starts_with(|c: char| c.is_ascii_lowercase()) && !service.ends_with('-'), "{service}");
        }
        assert_eq!(service_for_env("kopi-0a1b2c3d", "production"), "kopi-0a1b2c3d");
        assert_eq!(service_for_env("kopi-0a1b2c3d", "staging"), "kopi-0a1b2c3d-staging");
        let long = "x".repeat(39);
        let (a, b) = (service_for_env("kopi-0a1b2c3d", &format!("{long}a")), service_for_env("kopi-0a1b2c3d", &format!("{long}b")));
        assert!(a != b && a.len() <= MAX_SERVICE_NAME && b.len() <= MAX_SERVICE_NAME);
        assert_eq!(identity_id(id).len(), 29);
    }

    #[test]
    fn a_mark_tells_a_changed_value_without_the_value() {
        let key = [7; 32];
        assert_eq!(mark_of(&key, "a", "sk_live"), mark_of(&key, "a", "sk_live"));
        assert_ne!(mark_of(&key, "a", "sk_live"), mark_of(&key, "a", "sk_new"));
        assert_ne!(mark_of(&key, "a", "sk_live"), mark_of(&[8; 32], "a", "sk_live"));
    }
}

//! Keeps providers free of apps nobody owns, and publishes from hanging. Deleting a project, in any
//! way, leaves what it had online in `app_deletions` (a database trigger on `projects`); `drain`
//! takes that down, a part at a time, and tries again later when a provider doesn't answer.

use std::time::Duration;

use nomi_cloudflare::CloudflareClient;
use nomi_fly::FlyClient;
use nomi_sandbox::plan::backoff;
use sqlx::PgPool;
use uuid::Uuid;

use crate::fly_deploy::{deploy_failure, record_failure};

/// Most deleted projects worked in one pass.
const BATCH: i64 = 10;
const RETRY_BASE: Duration = Duration::from_secs(60);
const RETRY_CAP: Duration = Duration::from_secs(24 * 60 * 60);
/// How long to wait for a provider that isn't set up (any more).
const UNCONFIGURED_WAIT: Duration = Duration::from_secs(60 * 60);
/// From here on a failure is an error in the logs, for an operator to look at.
const WORRYING_ATTEMPTS: i32 = 5;
/// A publish still running after this was cut off: Nomi restarted, or its process died.
pub const ABANDONED_AFTER_MINUTES: i32 = 30;

/// What one pass came to.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Pass {
    pub done: usize,
    pub failed: usize,
    /// Left for a provider that isn't set up.
    pub waiting: usize,
}

#[derive(sqlx::FromRow)]
struct Deletion {
    project_id: Uuid,
    cf_script_name: Option<String>,
    fly_app_name: Option<String>,
    cloud_run_service: Option<String>,
    environments: Vec<String>,
    secrets: Vec<String>,
    domains: Vec<String>,
    databases: Vec<String>,
    attempts: i32,
}

/// The providers as Admin has them now.
struct Providers<'a> {
    http: &'a reqwest::Client,
    cloudflare: Option<nomi_cloudflare::CloudflareAppsConfig>,
    fly: Option<nomi_fly::FlyAppsConfig>,
    cloud_run: Option<nomi_cloudrun::CloudRunConfig>,
}

impl Deletion {
    /// Takes down what's left, emptying each part that's gone. Says what went wrong, and whether a
    /// provider was missing.
    async fn work(&mut self, providers: &Providers<'_>) -> (Vec<String>, bool) {
        let (mut wrong, mut missing) = (Vec::new(), false);
        if let Some(service) = self.cloud_run_service.clone() {
            match &providers.cloud_run {
                None => missing = true,
                Some(config) => {
                    let cloudflare = providers.cloudflare.as_ref();
                    match crate::cloud_run_deploy::take_down(providers.http, config, cloudflare, self.project_id, &service, &self.environments, &self.secrets).await {
                        Ok(()) => self.cloud_run_service = None,
                        Err(why) => wrong.push(why),
                    }
                }
            }
        }
        if let Some(app) = self.fly_app_name.clone() {
            match &providers.fly {
                None => missing = true,
                Some(config) => match fly_down(&FlyClient::new(providers.http, config), &app, &self.environments).await {
                    Ok(()) => self.fly_app_name = None,
                    Err(e) => wrong.push(format!("Fly.io: {e}")),
                },
            }
        }
        if self.cf_script_name.is_some() || !self.domains.is_empty() {
            match &providers.cloudflare {
                None => missing = true,
                Some(config) => {
                    let client = CloudflareClient::new(providers.http, config);
                    match cloudflare_down(&client, self.cf_script_name.as_deref(), &self.environments, &self.domains).await {
                        Ok(()) => {
                            self.cf_script_name = None;
                            self.domains.clear();
                        }
                        Err(e) => wrong.push(format!("Cloudflare: {e}")),
                    }
                }
            }
        }
        (wrong, missing)
    }
}

async fn fly_down(client: &FlyClient<'_>, app: &str, environments: &[String]) -> Result<(), nomi_fly::FlyError> {
    for environment in environments {
        client.delete_app(&crate::fly_deploy::app_name_for_env(app, environment), true).await?;
    }
    Ok(())
}

async fn cloudflare_down(client: &CloudflareClient<'_>, script: Option<&str>, environments: &[String], domains: &[String]) -> Result<(), nomi_cloudflare::CloudflareError> {
    for environment in environments.iter().filter(|_| script.is_some()) {
        let name = crate::cloudflare_deploy::script_name_for_env(script.unwrap_or_default(), environment);
        client.delete_worker(&name).await?;
        client.set_app_offline(&name, false).await?;
    }
    for host in domains {
        client.delete_domain_route(host).await?;
        client.delete_custom_hostname(host).await?;
    }
    Ok(())
}

/// Works off the deletions that are due.
pub async fn drain(pool: &PgPool, http: &reqwest::Client, settings_key: &[u8; 32]) -> Result<Pass, sqlx::Error> {
    // The row locks keep a second worker from taking the same rows while providers are called.
    let mut tx = pool.begin().await?;
    let due: Vec<Deletion> = sqlx::query_as(
        "SELECT project_id, cf_script_name, fly_app_name, cloud_run_service, environments, secrets, domains, databases, attempts FROM app_deletions \
         WHERE (cf_script_name IS NOT NULL OR fly_app_name IS NOT NULL OR cloud_run_service IS NOT NULL OR domains <> '{}') \
         AND (retry_at IS NULL OR retry_at <= now()) ORDER BY created_at LIMIT $1 FOR UPDATE SKIP LOCKED",
    )
    .bind(BATCH)
    .fetch_all(&mut *tx)
    .await?;
    let mut pass = Pass::default();
    if due.is_empty() {
        return Ok(pass);
    }
    let key = Some(settings_key);
    let providers = Providers {
        http,
        cloudflare: crate::configuration::cloudflare_credentials_for(pool, key).await,
        fly: crate::configuration::fly_credentials_for(pool, key).await,
        cloud_run: crate::configuration::cloud_run_for(pool, key).await,
    };
    for mut row in due {
        let project_id = row.project_id;
        let (wrong, missing) = row.work(&providers).await;
        if wrong.is_empty() && !missing {
            pass.done += 1;
            tracing::info!(%project_id, "app cleanup: a deleted project's app is down");
            if row.databases.is_empty() {
                sqlx::query("DELETE FROM app_deletions WHERE project_id = $1").bind(project_id).execute(&mut *tx).await?;
                continue;
            }
        }
        let why = wrong.join("; ");
        let wait = if wrong.is_empty() { UNCONFIGURED_WAIT } else { backoff(row.attempts.max(0) as u32, RETRY_BASE, RETRY_CAP) };
        if !wrong.is_empty() {
            pass.failed += 1;
            row.attempts += 1;
            if row.attempts >= WORRYING_ATTEMPTS {
                tracing::error!(%project_id, attempts = row.attempts, error = %why, "app cleanup: a deleted project's app is still online");
            } else {
                tracing::warn!(%project_id, attempts = row.attempts, error = %why, "app cleanup: failed; will retry");
            }
        } else if missing {
            pass.waiting += 1;
            tracing::warn!(%project_id, "app cleanup: waiting for a hosting provider that isn't set up");
        }
        sqlx::query(
            "UPDATE app_deletions SET cf_script_name = $2, fly_app_name = $3, cloud_run_service = $4, domains = $5, attempts = $6, \
             retry_at = now() + make_interval(secs => $7), last_error = NULLIF($8, '') WHERE project_id = $1",
        )
        .bind(project_id)
        .bind(&row.cf_script_name)
        .bind(&row.fly_app_name)
        .bind(&row.cloud_run_service)
        .bind(&row.domains)
        .bind(row.attempts)
        .bind(wait.as_secs_f64())
        .bind(&why)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(pass)
}

/// Closes publishes that Nomi itself ran and that were cut off, so their people hear about it and
/// can publish again. Shipyard tells how its own ended.
pub async fn close_abandoned_publishes(pool: &PgPool) -> Result<usize, sqlx::Error> {
    let abandoned: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT id, project_id, environment FROM project_publishes WHERE status = 'running' AND deploy_provider <> 'shipyard' \
         AND created_at < now() - make_interval(mins => $1) ORDER BY created_at LIMIT 100",
    )
    .bind(ABANDONED_AFTER_MINUTES)
    .fetch_all(pool)
    .await?;
    let why = "the publish was cut off before it finished; publish again";
    for (publish_id, project_id, environment) in &abandoned {
        tracing::warn!(%publish_id, %project_id, "app cleanup: closing a publish that was cut off");
        record_failure(pool, *publish_id, *project_id, environment, why, &deploy_failure(*publish_id, "interrupted", why)).await;
    }
    Ok(abandoned.len() + crate::publish_start::close_cut_off(pool).await?)
}

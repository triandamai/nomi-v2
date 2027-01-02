//! Sets Google Cloud up for published apps from Admin: finds the router's routing table, puts a
//! repository in front of Nomi's registry, makes the bucket for builds and the database server,
//! and starts the Relay apps share. Each part that's set already is left alone, so a try that
//! stopped goes on from there.
//!
//! Nomi never hands out rights: the two commands an operator runs in Cloud Shell do that, one
//! before and one after.

use std::collections::BTreeMap;
use std::time::Duration;

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use nomi_cloudrun::{CloudRunClient, CloudRunConfig, SqlSpec};
use nomi_settings::config::{self, Section, SectionDef};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::cloud_run_deploy::mark_of;
use crate::google_databases::{self, new_password};
use crate::shared_dev_relay::{CREATING, READY};
use crate::shared_production_relay;

const ROUTER: &str = "nomi-app-router";
const MIRROR: &str = "nomi-images";
const REGISTRY_SECRET: &str = "nomi-registry-key";
/// Any name does; the registry looks at the key.
const REGISTRY_USER: &str = "ci";
const SQL_SERVER: &str = "nomi-apps";
const DEFAULT_NETWORK: &str = "default";
const ADDRESS_ECHO: &str = "https://cloudflare.com";
const RUNNING: &str = "running";
const FAILED: &str = "failed";
const NOT_STARTED: &str = "not_started";
/// A running setup says so this often; one that's been silent for longer died with its server.
const HEARTBEAT: Duration = Duration::from_secs(20);
const SILENT_AFTER_SECS: i32 = 90;
const LOOK_EVERY: Duration = Duration::from_secs(2);
const RELAY_WITHIN: Duration = Duration::from_secs(20 * 60);
const DATABASE_TRIES: u32 = 4;

/// What Nomi's service account needs all the time.
const ROLES: &[&str] = &[
    "run.admin",
    "iam.serviceAccountAdmin",
    "iam.serviceAccountUser",
    "secretmanager.admin",
    "artifactregistry.reader",
    "logging.viewer",
    "cloudbuild.builds.editor",
    "compute.networkUser",
];
/// What it needs only while this runs.
const SETUP_ROLES: &[&str] = &["storage.admin", "artifactregistry.admin", "cloudsql.admin", "compute.networkAdmin", "servicenetworking.networksAdmin"];
const APIS: &[&str] = &["run", "secretmanager", "iam", "artifactregistry", "logging", "cloudbuild", "storage", "sqladmin", "compute", "servicenetworking"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    Small,
    Standard,
}

impl Size {
    fn tier(self) -> (&'static str, u32) {
        match self {
            Self::Small => ("db-g1-small", 100),
            Self::Standard => ("db-custom-1-3840", 200),
        }
    }
}

#[derive(Deserialize)]
pub struct Request {
    pub database: Size,
    #[serde(default)]
    pub registry_key: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct View {
    pub google_configured: bool,
    pub cloudflare_configured: bool,
    pub relay_images_configured: bool,
    /// The registry Relay's images are in hasn't given its key yet.
    pub needs_registry_key: bool,
    /// There's no database server yet, so its size is still to choose.
    pub needs_database: bool,
    pub project: Option<String>,
    pub region: Option<String>,
    pub allow_command: Option<String>,
    pub revoke_command: Option<String>,
    pub state: String,
    pub step: Option<String>,
    pub error: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
}

fn plain(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._:@".contains(&b))
}

/// One line for Cloud Shell. Nothing when a name in it could mean something to the shell.
fn commands(config: &CloudRunConfig) -> Option<(String, String)> {
    let (project, account) = (config.project.as_str(), config.account());
    if !plain(project) || !plain(account) {
        return None;
    }
    let each = |roles: &[&str], verb: &str| {
        format!("for R in {}; do gcloud projects {verb}-iam-policy-binding {project} --member=serviceAccount:{account} --role=roles/$R --condition=None --quiet >/dev/null || echo \"failed: $R\"; done", roles.join(" "))
    };
    let builder = format!("{}@{project}.iam.gserviceaccount.com", crate::cloud_build::IDENTITY);
    let apis: Vec<String> = APIS.iter().map(|name| format!("{name}.googleapis.com")).collect();
    let allow = [
        format!("gcloud services enable {} --project={project}", apis.join(" ")),
        format!("gcloud beta services identity create --service=artifactregistry.googleapis.com --project={project} --quiet"),
        format!("(gcloud iam service-accounts describe {builder} --project={project} >/dev/null 2>&1 || gcloud iam service-accounts create {} --project={project})", crate::cloud_build::IDENTITY),
        format!("gcloud projects add-iam-policy-binding {project} --member=serviceAccount:{builder} --role=roles/logging.logWriter --condition=None --quiet >/dev/null"),
        each(&[ROLES, SETUP_ROLES].concat(), "add"),
        "echo Done".to_string(),
    ];
    Some((allow.join(" && "), format!("{} && echo Done", each(SETUP_ROLES, "remove"))))
}

/// The registry Relay's images are in, and where apps' images go next to them.
fn registry_of(relay_image: &str) -> Option<(String, String)> {
    let (host, path) = relay_image.trim().split_once('/')?;
    let beside = path.rsplit_once('/').map_or_else(|| "nomi-apps".to_string(), |(before, _)| format!("{before}/nomi-apps"));
    (host.contains('.') || host.contains(':')).then(|| (host.to_string(), beside))
}

fn set(section: &Section, field: &str) -> Option<String> {
    section.get(field).map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
}

#[derive(sqlx::FromRow)]
struct Row {
    state: String,
    step: Option<String>,
    error: Option<String>,
    updated_at: DateTime<Utc>,
}

struct Setup {
    pool: PgPool,
    http: reqwest::Client,
    settings_key: [u8; 32],
    by: Uuid,
    size: Size,
}

type Step<T = ()> = Result<T, String>;

async fn section(pool: &PgPool, settings_key: &[u8; 32], def: &'static SectionDef) -> Step<Section> {
    let saved = config::load(pool, Some(settings_key), def).await.map_err(|_| "the settings couldn't be read".to_string())?;
    Ok(saved.with_env(|name| std::env::var(name).ok()))
}

pub async fn view(pool: &PgPool, settings_key: &[u8; 32]) -> Step<View> {
    let hosting = section(pool, settings_key, &config::HOSTING).await?;
    let builds = section(pool, settings_key, &config::BUILD_RUNNER).await?;
    let google = crate::configuration::google_from_section(&hosting);
    let (allow_command, revoke_command) = google.as_ref().and_then(commands).unzip();
    let row: Option<Row> = sqlx::query_as("SELECT CASE WHEN state = 'running' AND updated_at < now() - make_interval(secs => $1) THEN 'failed' ELSE state END AS state, step, error, updated_at FROM google_setup")
        .bind(f64::from(SILENT_AFTER_SECS))
        .fetch_optional(pool)
        .await
        .map_err(|_| "how the setup stands couldn't be read".to_string())?;
    let (state, step, error, updated_at) = row.map_or((NOT_STARTED.to_string(), None, None, None), |row| {
        let cut_off = (row.state == FAILED && row.error.is_none()).then(|| "Nomi restarted before it was done. Set it up again to go on from here.".to_string());
        (row.state, row.step, row.error.or(cut_off), Some(row.updated_at))
    });
    Ok(View {
        cloudflare_configured: crate::configuration::cloudflare_from_section(&hosting, false).is_some(),
        relay_images_configured: crate::relay_backend::images_set(pool, settings_key).await,
        needs_registry_key: set(&builds, "shipyard_registry_key").is_none(),
        needs_database: google_databases::from_section(&hosting).is_none_or(|server| !server.has_private_address()),
        project: google.as_ref().map(|google| google.project.clone()),
        region: google.as_ref().map(|google| google.region.clone()),
        google_configured: google.is_some(),
        allow_command,
        revoke_command,
        state,
        step,
        error,
        updated_at,
    })
}

impl Setup {
    async fn save(&self, def: &'static SectionDef, values: &[(&str, &str)]) -> Step {
        let values: BTreeMap<String, String> = values.iter().map(|(field, value)| (field.to_string(), value.to_string())).collect();
        config::save(&self.pool, &self.settings_key, def, &values, self.by).await.map_err(|e| format!("what was made couldn't be saved: {e}"))
    }

    async fn section(&self, def: &'static SectionDef) -> Step<Section> {
        section(&self.pool, &self.settings_key, def).await
    }

    async fn google(&self) -> Step<CloudRunConfig> {
        crate::configuration::google_from_section(&self.section(&config::HOSTING).await?).ok_or_else(|| "Google's service account key is missing.".to_string())
    }

    /// The router's routing table, and the key for shared links in it.
    async fn address(&self) -> Step {
        let hosting = self.section(&config::HOSTING).await?;
        let cloudflare = crate::configuration::cloudflare_from_section(&hosting, false).ok_or("Add Cloudflare's account ID and token on the Cloudflare tab.")?;
        if cloudflare.kv_namespace_id.is_none() {
            let found = nomi_cloudflare::CloudflareClient::new(&self.http, &cloudflare)
                .router_routes(ROUTER)
                .await
                .map_err(|e| format!("Cloudflare didn't show the router's settings: {e}. The token needs Workers Scripts and Workers KV rights, or put the routes KV ID on the Cloudflare tab yourself."))?;
            let id = found.ok_or("The router isn't in this Cloudflare account. Check the account ID.")?;
            self.save(&config::HOSTING, &[("cf_kv_namespace_id", &id)]).await?;
        }
        let hosting = self.section(&config::HOSTING).await?;
        let cloudflare = crate::configuration::cloudflare_from_section(&hosting, false).ok_or("Cloudflare's settings are gone.")?;
        crate::routes::preview_shares::give_the_router_its_key(&self.http, &cloudflare, &self.settings_key)
            .await
            .map(|_| ())
            .map_err(|e| format!("Cloudflare refused to save a route: {e}. The token needs Workers KV rights."))
    }

    /// The bucket builds go through. Answers the project's number.
    async fn builds(&self, google: &CloudRunConfig) -> Step<String> {
        let kept = set(&self.section(&config::BUILD_RUNNER).await?, "cloud_build_bucket");
        let bucket = kept.map_or_else(|| format!("{}-nomi-builds", google.project.replace([':', '.'], "-")), |kept| kept.trim_start_matches("gs://").trim_matches('/').to_string());
        let number = CloudRunClient::new(&self.http, google).ensure_build_bucket(&bucket, google.account()).await.map_err(|e| e.to_string())?;
        self.save(&config::BUILD_RUNNER, &[("cloud_build_bucket", &bucket), ("primary", "cloud_build")]).await?;
        Ok(number)
    }

    async fn registry(&self, google: &CloudRunConfig, project_number: &str) -> Step {
        let builds = self.section(&config::BUILD_RUNNER).await?;
        let key = set(&builds, "shipyard_registry_key").ok_or("The registry's key is missing.")?;
        let relay = set(&self.section(&config::RELAY).await?, "relay_image").ok_or("Add where Relay's images are under Relay.")?;
        let (host, beside) = registry_of(&relay).ok_or("Relay's image has to name its registry, like registry.example.com/nomi/relay.")?;
        if set(&builds, "shipyard_registry_url").is_none() {
            self.save(&config::BUILD_RUNNER, &[("shipyard_registry_url", &host)]).await?;
        }
        if set(&builds, "shipyard_registry_repository").is_none() {
            self.save(&config::BUILD_RUNNER, &[("shipyard_registry_repository", &beside)]).await?;
        }
        if !google.image_repository.is_empty() {
            return Ok(());
        }
        let client = CloudRunClient::new(&self.http, google);
        let reader = format!("service-{project_number}@gcp-sa-artifactregistry.iam.gserviceaccount.com");
        let version = client.put_secret(REGISTRY_SECRET, &key, &reader, &mark_of(&self.settings_key, REGISTRY_SECRET, &key)).await.map_err(|e| e.to_string())?;
        let secret = format!("projects/{}/secrets/{REGISTRY_SECRET}/versions/{version}", google.project);
        let path = client.ensure_registry_mirror(MIRROR, &format!("https://{host}"), REGISTRY_USER, &secret).await.map_err(|e| e.to_string())?;
        self.save(&config::HOSTING, &[("gcp_image_repository", &path)]).await
    }

    /// The IPv4 address Nomi calls out from: the only one the database server opens to.
    async fn own_address(&self) -> Step<String> {
        let unknown = || "Nomi couldn't find out its own public address.".to_string();
        let base = set(&self.section(&config::HOSTING).await?, "gcp_api_base").unwrap_or_else(|| ADDRESS_ECHO.to_string());
        let http = reqwest::Client::builder().local_address(std::net::IpAddr::from([0, 0, 0, 0])).timeout(Duration::from_secs(15)).build().map_err(|_| unknown())?;
        let said = http.get(format!("{}/cdn-cgi/trace", base.trim_end_matches('/'))).send().await.map_err(|_| unknown())?.text().await.map_err(|_| unknown())?;
        let ip = said.lines().find_map(|line| line.strip_prefix("ip=")).and_then(|ip| ip.trim().parse::<std::net::Ipv4Addr>().ok());
        ip.map(|ip| ip.to_string()).ok_or_else(unknown)
    }

    async fn database(&self, google: &CloudRunConfig, project_number: &str) -> Step {
        let hosting = self.section(&config::HOSTING).await?;
        if google_databases::from_section(&hosting).is_none_or(|server| !server.has_private_address()) {
            let network = set(&hosting, "gcp_vpc_network").unwrap_or_else(|| DEFAULT_NETWORK.to_string());
            let allowed_from = self.own_address().await?;
            let client = CloudRunClient::new(&self.http, google);
            client.ensure_private_network(&network, project_number).await.map_err(|e| format!("The private network {network}: {e}"))?;
            let (tier, max_connections) = self.size.tier();
            let password = new_password();
            let spec = SqlSpec { name: SQL_SERVER, tier, max_connections, network: &network, allowed_from: &allowed_from, password: &password };
            let server = client.ensure_sql(&spec).await.map_err(|e| format!("The database server {SQL_SERVER}: {e}"))?;
            if !server.new {
                client.set_sql_password(SQL_SERVER, &password).await.map_err(|e| format!("The database server {SQL_SERVER}: {e}"))?;
            }
            let admin = format!("postgres://postgres:{password}@{}:5432/postgres?sslmode=require", server.public);
            self.save(&config::HOSTING, &[("gcp_sql_admin_url", &admin), ("gcp_sql_private_host", &server.private), ("gcp_vpc_network", &network)]).await?;
        }
        let server = google_databases::from_section(&self.section(&config::HOSTING).await?).ok_or("The database server's address can't be used.")?;
        let mut tried = 1;
        loop {
            match server.check().await {
                Ok(()) => return Ok(()),
                Err(why) if tried >= DATABASE_TRIES => return Err(why),
                Err(_) => tokio::time::sleep(LOOK_EVERY).await,
            }
            tried += 1;
        }
    }

    async fn relay(&self) -> Step {
        let look = || shared_production_relay::admin_view(&self.pool, &self.settings_key);
        if look().await?.state == READY {
            return Ok(());
        }
        shared_production_relay::start_provision(self.pool.clone(), self.http.clone(), self.settings_key, self.by).await.map_err(|(_, why)| why)?;
        let waiting = async {
            loop {
                let now = look().await?;
                match now.state.as_str() {
                    READY => return Ok(()),
                    CREATING => tokio::time::sleep(LOOK_EVERY).await,
                    _ => return Err(format!("It stopped while {}: {}", now.step.unwrap_or_else(|| "starting".into()), now.error.unwrap_or_default())),
                }
            }
        };
        tokio::time::timeout(RELAY_WITHIN, waiting).await.unwrap_or_else(|_| Err("It took too long. Look at it under Relay.".into()))
    }

    async fn at(&self, step: &'static str) -> Result<(), (&'static str, String)> {
        record(&self.pool, RUNNING, Some(step), None).await.map_err(|why| (step, why))
    }

    async fn run(&self) -> Result<(), (&'static str, String)> {
        let on = |step: &'static str| move |why: String| (step, why);
        self.at("address").await?;
        self.address().await.map_err(on("address"))?;
        self.at("builds").await?;
        let google = self.google().await.map_err(on("builds"))?;
        let project_number = self.builds(&google).await.map_err(on("builds"))?;
        self.at("registry").await?;
        self.registry(&google, &project_number).await.map_err(on("registry"))?;
        self.at("database").await?;
        self.database(&google, &project_number).await.map_err(on("database"))?;
        self.at("relay").await?;
        self.relay().await.map_err(on("relay"))
    }

    async fn finish(self) {
        let beating = async {
            loop {
                tokio::time::sleep(HEARTBEAT).await;
                let _ = sqlx::query("UPDATE google_setup SET updated_at = now() WHERE state = 'running'").execute(&self.pool).await;
            }
        };
        let ended = tokio::select! {
            ended = self.run() => ended,
            () = beating => return,
        };
        let recorded = match ended {
            Ok(()) => {
                tracing::info!("Google Cloud is set up for published apps");
                record(&self.pool, READY, None, None).await
            }
            Err((step, why)) => {
                tracing::error!(step, %why, "Google Cloud couldn't be set up for published apps");
                record(&self.pool, FAILED, Some(step), Some(&why)).await
            }
        };
        if let Err(why) = recorded {
            tracing::error!(%why, "couldn't record how setting up Google Cloud ended");
        }
    }
}

async fn record(pool: &PgPool, state: &str, step: Option<&str>, error: Option<&str>) -> Step {
    sqlx::query("UPDATE google_setup SET state = $1, step = $2, error = $3, updated_at = now()")
        .bind(state)
        .bind(step)
        .bind(error)
        .execute(pool)
        .await
        .map(|_| ())
        .map_err(|_| "how the setup stands couldn't be saved".to_string())
}

/// Starts it in the background, unless it's running, and answers how it stands.
pub async fn start(pool: PgPool, http: reqwest::Client, settings_key: [u8; 32], by: Uuid, request: Request) -> Result<View, (StatusCode, String)> {
    let internal = |why: String| (StatusCode::INTERNAL_SERVER_ERROR, why);
    let incomplete = |why: &str| Err((StatusCode::UNPROCESSABLE_ENTITY, why.to_string()));
    let now = view(&pool, &settings_key).await.map_err(internal)?;
    let key = request.registry_key.as_deref().map(str::trim).filter(|key| !key.is_empty());
    if !now.google_configured {
        return incomplete("Save Google's service account key first.");
    }
    if !now.cloudflare_configured {
        return incomplete("Save Cloudflare's account ID and token on the Cloudflare tab first.");
    }
    if !now.relay_images_configured {
        return incomplete("Add where Relay's images are under Relay first.");
    }
    if now.needs_registry_key && key.is_none() {
        return incomplete("Paste the registry's key.");
    }
    let mine = sqlx::query(
        "INSERT INTO google_setup (state, updated_by) VALUES ('running', $1) \
         ON CONFLICT (id) DO UPDATE SET state = 'running', step = NULL, error = NULL, updated_by = $1, updated_at = now() \
         WHERE google_setup.state <> 'running' OR google_setup.updated_at < now() - make_interval(secs => $2)",
    )
    .bind(by)
    .bind(f64::from(SILENT_AFTER_SECS))
    .execute(&pool)
    .await
    .map_err(|_| internal("the setup couldn't be started".into()))?;
    if mine.rows_affected() == 1 {
        let setup = Setup { pool: pool.clone(), http, settings_key, by, size: request.database };
        if let Some(key) = key {
            if let Err(why) = setup.save(&config::BUILD_RUNNER, &[("shipyard_registry_key", key)]).await {
                let _ = record(&pool, FAILED, Some("registry"), Some(&why)).await;
                return Err((StatusCode::UNPROCESSABLE_ENTITY, why));
            }
        }
        tokio::spawn(setup.finish());
    }
    view(&pool, &settings_key).await.map_err(internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_images_go_next_to_relays() {
        assert_eq!(registry_of("registry.example.com/acme/relay"), Some(("registry.example.com".into(), "acme/nomi-apps".into())));
        assert_eq!(registry_of("registry.example.com/relay"), Some(("registry.example.com".into(), "nomi-apps".into())));
        assert_eq!(registry_of("acme/relay"), None, "Docker Hub isn't where Nomi pushes");
    }

    #[test]
    fn a_name_that_means_something_to_a_shell_gets_no_command() {
        assert!(plain("deployer@nomi-prod.iam.gserviceaccount.com"));
        for odd in ["", "a b", "a;b", "$(x)", "`x`", "a|b", "a\nb"] {
            assert!(!plain(odd), "{odd:?}");
        }
    }
}

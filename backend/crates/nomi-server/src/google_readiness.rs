//! Everything a publish to Google needs, tried one by one: what Admin → App hosting → Test
//! connection shows, so a missing step is found there and not by someone's publish.

use std::time::Duration;

use nomi_cloudrun::{CloudRunClient, CloudRunConfig};
use nomi_settings::config::{BuildRunnerKind, Section};
use serde::Serialize;

use crate::app::AppState;
use crate::cloud_build::CloudBuildRunner;
use crate::oci_build::RegistryTarget;
use crate::shared_dev_relay::{CREATING, NOT_PROVISIONED, READY};

const EACH_WITHIN: Duration = Duration::from_secs(25);
const ROUTER_WITHIN: Duration = Duration::from_secs(10);

#[derive(Debug, Serialize)]
pub struct Check {
    pub part: &'static str,
    pub ok: bool,
    pub message: String,
}

type Found = Result<String, String>;

async fn check(part: &'static str, looking: impl std::future::Future<Output = Found>) -> Check {
    let found = tokio::time::timeout(EACH_WITHIN, looking).await.unwrap_or_else(|_| Err("It took too long to answer.".into()));
    let (ok, message) = match found {
        Ok(said) => (true, said),
        Err(why) => (false, why),
    };
    Check { part, ok, message }
}

pub(crate) async fn checks(state: &AppState, hosting: &Section, config: &CloudRunConfig) -> Vec<Check> {
    let (run, build, registry, database, relay, address) = tokio::join!(
        check("run", run(state, config)),
        check("build", build(state)),
        check("registry", registry(state)),
        check("database", database(state)),
        check("relay", relay(state)),
        check("address", address(state, hosting)),
    );
    vec![run, build, registry, database, relay, address]
}

async fn run(state: &AppState, config: &CloudRunConfig) -> Found {
    CloudRunClient::new(&state.http_client, config).verify_access().await.map_err(|e| e.to_string())?;
    Ok(format!("Connected to Cloud Run in '{}', {}.", config.project, config.region))
}

fn builder_name(kind: BuildRunnerKind) -> &'static str {
    match kind {
        BuildRunnerKind::CloudBuild => "Google Cloud Build",
        BuildRunnerKind::Shipyard => "Shipyard",
        BuildRunnerKind::Boat => "boat.dev",
        BuildRunnerKind::Fly => "Fly",
    }
}

async fn build(state: &AppState) -> Found {
    let settings = crate::configuration::build_runner_settings_for(&state.pool, Some(&state.settings_key)).await;
    match settings.order.first() {
        Some(BuildRunnerKind::CloudBuild) => {}
        Some(other) => return Err(format!("{} builds first. Choose Google Cloud Build as the primary runner in App build runner.", builder_name(*other))),
        None => return Err("Every build runner is off. Choose Google Cloud Build as the primary runner in App build runner.".into()),
    }
    if settings.cloud_build_bucket.is_none() {
        return Err("Add Cloud Build's bucket in App build runner.".into());
    }
    CloudBuildRunner::new(state.pool.clone(), Some(state.settings_key), state.http_client.clone()).check().await?;
    Ok(match settings.order.get(1) {
        Some(next) => format!("Google Cloud Build builds first. If it can't start a build, {} takes over.", builder_name(*next)),
        None => "Google Cloud Build builds every app.".into(),
    })
}

async fn registry(state: &AppState) -> Found {
    let settings = crate::configuration::build_runner_settings_for(&state.pool, Some(&state.settings_key)).await;
    match RegistryTarget::configured(&settings) {
        Some(Ok(_)) => Ok("The image registry is set. Whether Google can copy from it shows at the first publish.".into()),
        Some(Err(why)) => Err(why.to_string()),
        None => Err("Add the registry's address, repository and key in App build runner.".into()),
    }
}

async fn database(state: &AppState) -> Found {
    let server = crate::google_databases::server(&state.pool, &state.settings_key).await?.ok_or(crate::google_databases::NO_SERVER)?;
    server.check().await?;
    Ok("The database server answers and can make databases.".into())
}

async fn relay(state: &AppState) -> Found {
    let view = crate::shared_production_relay::admin_view(&state.pool, &state.settings_key).await?;
    match view.state.as_str() {
        READY => Ok(format!("Relay {} is ready.", view.version.unwrap_or_default())),
        NOT_PROVISIONED => Err("It isn't set up. The first publish does that, or press Set up in Relay → Backend for published apps.".into()),
        CREATING => Err("It's still being set up. Look again in a few minutes.".into()),
        _ => Err(format!("Setting it up failed while {}: {}", view.step.unwrap_or_else(|| "starting".into()), view.error.unwrap_or_default())),
    }
}

async fn address(state: &AppState, hosting: &Section) -> Found {
    let base = crate::configuration::apps_base_domain_for(&state.pool).await.ok_or("Set the apps domain in Domains.")?;
    let cloudflare = crate::configuration::cloudflare_from_section(hosting, false).ok_or("Add Cloudflare's account ID, token and routes KV on the Cloudflare tab. Apps and shared previews get their addresses there.")?;
    match crate::routes::preview_shares::give_the_router_its_key(&state.http_client, &cloudflare, &state.settings_key).await {
        Ok(true) => {}
        Ok(false) => return Err("Add the routes KV's ID on the Cloudflare tab. Without it the router knows no app and no shared preview.".into()),
        Err(why) => return Err(format!("Cloudflare refused to save a route: {why}")),
    }
    let not_there = || format!("The router doesn't answer at *.{base}. Deploy infra/cf-app-router to Cloudflare; a release does that too.");
    let answer = state.http_client.get(format!("https://router-check.{base}/__nomi_router_health")).timeout(ROUTER_WITHIN).send().await.map_err(|_| not_there())?;
    let opens_previews = answer.headers().contains_key("x-nomi-router-previews");
    let said: serde_json::Value = answer.json().await.map_err(|_| not_there())?;
    if said["status"] != "ok" {
        return Err(not_there());
    }
    if !opens_previews {
        return Err(format!("The router at *.{base} is an old version that can't open shared previews. Deploy infra/cf-app-router again."));
    }
    Ok(format!("The router answers at *.{base} and knows Nomi's routes."))
}

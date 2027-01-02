//! Building published apps on Google Cloud Build, so neither Nomi's server nor Shipyard does the
//! work. The source goes up and the result comes back through a bucket, by addresses signed for
//! that one build: the app's own code never sees them, and what it runs as may only write logs.

use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use nomi_cloudflare::BuildArtifact;
use nomi_cloudrun::{BuildEnd, BuildSpec, BuildStep, CloudRunClient, CloudRunConfig};
use nomi_fly::FlyBuildArtifact;
use nomi_sandbox::plan::build_archive;
use nomi_settings::config::BuildRunnerKind;
use sqlx::PgPool;
use uuid::Uuid;

use crate::build_runner::{forced_install_command, install_command, tail_lines, unpack_tar_gz, AppBuildRunner, BuildError, BuildRequest, CHOOSE_NODE, CHOOSE_WORKER};
use crate::sandbox_sync::shell_quote;

/// The service account builds run as. An operator makes it, with Logs Writer and nothing else.
pub const IDENTITY: &str = "nomi-builder";
const RUNNER: &str = "cloud_build";
const IMAGE: &str = "node:22-bookworm";
const TRANSFER_TIMEOUT: Duration = Duration::from_secs(5 * 60);
/// Fetching the source and sending the result, on top of the app's own time.
const AROUND: Duration = Duration::from_secs(3 * 60);
/// Waiting for a machine counts against a signed address too.
const ADDRESS_SPARE: Duration = Duration::from_secs(15 * 60);
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);
const MOST_RESULT_BYTES: u64 = 512 * 1024 * 1024;
const LOG_LINES: usize = 30;
const DONE: &str = "done";

const FETCH: &str = r#"#!/bin/bash
set -euo pipefail
mkdir -p /workspace/app /workspace/out
curl -fsSL --retry 3 -o /tmp/source.tar.gz "$SOURCE_URL"
tar -xzf /tmp/source.tar.gz -C /workspace/app
"#;

const SEND: &str = r#"#!/bin/bash
set -euo pipefail
cd /workspace/out
tail -c 20000 log > log.tail 2>/dev/null || true
tar -czf /tmp/result.tar.gz $(ls ended log.tail app.tar.gz 2>/dev/null)
curl -fsS --retry 3 -T /tmp/result.tar.gz "$RESULT_URL"
"#;

#[derive(Clone, Copy)]
enum Target {
    Node,
    Worker,
}

pub struct CloudBuildRunner {
    pool: PgPool,
    settings_key: Option<[u8; 32]>,
    http: reqwest::Client,
}

struct Place {
    config: CloudRunConfig,
    bucket: String,
    region: Option<String>,
}

/// Installs, builds and packs the app, and writes down how that ended. It never fails itself, so
/// the next step can always bring the answer back.
fn build_script(req: &BuildRequest, target: Target) -> String {
    let (deploy_target, choose, expected) = match target {
        Target::Node => ("node", CHOOSE_NODE, "build/index.js, dist/server/entry.mjs, dist, or build"),
        Target::Worker => ("cloudflare", CHOOSE_WORKER, ".svelte-kit/cloudflare, dist, or build"),
    };
    let mut script = String::from(
        "#!/bin/bash\nset -o pipefail\nOUT_DIR=/workspace/out\ncd /workspace/app\nended() { echo \"$1\" > \"$OUT_DIR/ended\"; exit 0; }\n",
    );
    if req.files.iter().any(|(path, _)| path.trim_start_matches('/') == "package.json") {
        script.push_str(&format!("{} > \"$OUT_DIR/log\" 2>&1\nCODE=$?\n", install_command(&req.files)));
        if let Some(forced) = forced_install_command(&req.files) {
            script.push_str(&format!("if [ $CODE -ne 0 ] && grep -q EBADPLATFORM \"$OUT_DIR/log\"; then {forced} >> \"$OUT_DIR/log\" 2>&1; CODE=$?; fi\n"));
        }
        script.push_str("[ $CODE -eq 0 ] || ended \"npm install exited with code $CODE\"\n");
        let public: String = req.public_env.iter().map(|(name, value)| format!(" {name}={}", shell_quote(value))).collect();
        script.push_str(&format!(
            "env DEPLOY_TARGET={deploy_target} NODE_ENV=production CI=1{public} npm run build >> \"$OUT_DIR/log\" 2>&1\nCODE=$?\n[ $CODE -eq 0 ] || ended \"npm run build exited with code $CODE\"\n"
        ));
    }
    script.push_str(&format!(
        "ITEMS=''\n{choose}\n[ -n \"$ITEMS\" ] || ended \"build finished without creating {expected}\"\ntar -czf \"$OUT_DIR/app.tar.gz\" $ITEMS 2>> \"$OUT_DIR/log\" || ended \"the built app couldn't be packed\"\nended {DONE}\n"
    ));
    script
}

fn unavailable(what: &str) -> impl Fn(String) -> BuildError + '_ {
    move |why| BuildError::Unavailable(format!("Cloud Build {what}: {why}"))
}

impl CloudBuildRunner {
    pub fn new(pool: PgPool, settings_key: Option<[u8; 32]>, http: reqwest::Client) -> Self {
        Self { pool, settings_key, http }
    }

    async fn place(&self) -> Result<Place, BuildError> {
        let missing = || BuildError::Unavailable("Cloud Build needs Google Cloud Run's key and a bucket in Admin".to_string());
        let settings = crate::configuration::build_runner_settings_for(&self.pool, self.settings_key.as_ref()).await;
        let config = crate::configuration::cloud_run_for(&self.pool, self.settings_key.as_ref()).await.ok_or_else(missing)?;
        Ok(Place { config, bucket: settings.cloud_build_bucket.ok_or_else(missing)?, region: settings.cloud_build_region })
    }

    /// Whether a build could start: the key may see builds, the builds' identity is there, and the
    /// bucket takes a file and gives it up again.
    pub async fn check(&self) -> Result<(), String> {
        let place = self.place().await.map_err(|e| e.to_string())?;
        let client = CloudRunClient::new(&self.http, &place.config);
        client.verify_builds(place.region.as_deref()).await.map_err(|e| format!("Cloud Build: {e}"))?;
        if !client.has_identity(IDENTITY).await.map_err(|e| format!("Cloud Build's service account: {e}"))? {
            return Err(format!("The service account {IDENTITY} doesn't exist. Make it with Logs Writer and nothing else."));
        }
        let object = format!("builds/check-{}", Uuid::new_v4());
        let signed = |method: &str| place.config.signed_url(method, &place.bucket, &object, Utc::now(), TRANSFER_TIMEOUT).map_err(|e| e.to_string());
        for (method, address) in [(reqwest::Method::PUT, signed("PUT")?), (reqwest::Method::DELETE, signed("DELETE")?)] {
            let answer = self.http.request(method, address).timeout(CHECK_TIMEOUT).body("").send().await.map_err(|e| format!("The bucket {} didn't answer: {}", place.bucket, e.without_url()))?;
            if !answer.status().is_success() {
                return Err(format!("The bucket {} refused a test file. Check its name, and that the key has Storage Object Admin on it.", place.bucket));
            }
        }
        Ok(())
    }

    /// The built app as a tar.gz.
    async fn run(&self, req: &BuildRequest, target: Target) -> Result<Vec<u8>, BuildError> {
        let place = self.place().await?;
        let id = Uuid::new_v4();
        let (source, result) = (format!("builds/{id}/source.tar.gz"), format!("builds/{id}/result.tar.gz"));
        let outcome = self.through_bucket(&place, req, target, &source, &result).await;
        for object in [&source, &result] {
            self.discard(&place, object).await;
        }
        outcome
    }

    async fn through_bucket(&self, place: &Place, req: &BuildRequest, target: Target, source: &str, result: &str) -> Result<Vec<u8>, BuildError> {
        let lasts = req.timeout + ADDRESS_SPARE;
        let signed = |method: &str, object: &str| place.config.signed_url(method, &place.bucket, object, Utc::now(), lasts).map_err(|e| unavailable("address")(e.to_string()));
        let archive = build_archive(&req.files).map_err(|e| unavailable("source")(e.to_string()))?;
        let sent = self.http.put(signed("PUT", source)?).timeout(TRANSFER_TIMEOUT).body(archive).send().await.map_err(|e| unavailable("bucket")(e.without_url().to_string()))?;
        if !sent.status().is_success() {
            return Err(unavailable("bucket")(format!("it refused the source ({})", sent.status())));
        }

        let step = |script: String, env: Vec<(String, String)>| BuildStep { image: IMAGE.into(), script, env };
        let spec = BuildSpec {
            region: place.region.clone(),
            identity: place.config.identity_email(IDENTITY),
            timeout: req.timeout + AROUND,
            steps: vec![
                step(FETCH.into(), vec![("SOURCE_URL".into(), signed("GET", source)?)]),
                step(build_script(req, target), Vec::new()),
                step(SEND.into(), vec![("RESULT_URL".into(), signed("PUT", result)?)]),
            ],
        };
        let failed = |message: String, log_tail: Vec<String>| BuildError::CompileFailed { runner: RUNNER, message, log_tail };
        match CloudRunClient::new(&self.http, &place.config).run_build(&spec).await.map_err(|e| unavailable("build")(e.to_string()))? {
            BuildEnd::Done => {}
            BuildEnd::TookTooLong => return Err(failed(format!("the build took longer than {} minutes", req.timeout.as_secs().div_ceil(60)), Vec::new())),
            BuildEnd::Failed(why) | BuildEnd::NeverRan(why) => return Err(unavailable("build")(why)),
        }

        let answer = self.http.get(signed("GET", result)?).timeout(TRANSFER_TIMEOUT).send().await.map_err(|e| unavailable("bucket")(e.without_url().to_string()))?;
        if !answer.status().is_success() {
            return Err(unavailable("bucket")(format!("the result isn't there ({})", answer.status())));
        }
        if answer.content_length().is_some_and(|size| size > MOST_RESULT_BYTES) {
            return Err(failed("the built app is larger than 512 MB".into(), Vec::new()));
        }
        let packed = answer.bytes().await.map_err(|e| unavailable("bucket")(e.without_url().to_string()))?;
        let mut parts = unpack_tar_gz(&packed).map_err(unavailable("result"))?;
        let mut part = |name: &str| parts.iter().position(|(path, _)| path == name).map(|at| parts.swap_remove(at).1);
        let ended = part("ended").map(|said| String::from_utf8_lossy(&said).trim().to_string()).unwrap_or_else(|| "the build stopped before it finished".into());
        if ended != DONE {
            let log = part("log.tail").unwrap_or_default();
            return Err(failed(ended, tail_lines(&String::from_utf8_lossy(&log), LOG_LINES)));
        }
        part("app.tar.gz").ok_or_else(|| unavailable("result")("the app isn't in it".into()))
    }

    async fn discard(&self, place: &Place, object: &str) {
        let Ok(address) = place.config.signed_url("DELETE", &place.bucket, object, Utc::now(), TRANSFER_TIMEOUT) else { return };
        if let Err(e) = self.http.delete(address).timeout(TRANSFER_TIMEOUT).send().await {
            tracing::warn!(error = %e.without_url(), object, "a build's file is still in the bucket");
        }
    }
}

#[async_trait]
impl AppBuildRunner for CloudBuildRunner {
    fn kind(&self) -> BuildRunnerKind {
        BuildRunnerKind::CloudBuild
    }

    async fn build(&self, req: &BuildRequest) -> Result<BuildArtifact, BuildError> {
        let files = unpack_tar_gz(&self.run(req, Target::Worker).await?).map_err(unavailable("result"))?;
        let mut artifact = BuildArtifact::from_built_files(&req.stack, files).map_err(|message| BuildError::CompileFailed { runner: RUNNER, message, log_tail: Vec::new() })?;
        artifact.runner_used = Some(RUNNER.to_string());
        Ok(artifact)
    }

    async fn build_node(&self, req: &BuildRequest) -> Result<FlyBuildArtifact, BuildError> {
        let built = self.run(req, Target::Node).await?;
        let mut artifact = FlyBuildArtifact::from_tar_gz(&req.stack, built).map_err(|message| BuildError::CompileFailed { runner: RUNNER, message, log_tail: Vec::new() })?;
        artifact.runner_used = Some(RUNNER.to_string());
        Ok(artifact)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Debian and Alpine have different C libraries: a package with its own machine code that was
    /// installed on one doesn't load on the other.
    #[test]
    fn apps_run_on_the_system_they_were_built_on() {
        assert_eq!(nomi_cloudrun::DEFAULT_RUNTIME_IMAGE, format!("{IMAGE}-slim"));
    }
}

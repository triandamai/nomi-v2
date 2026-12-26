//! `AppBuildRunner` abstraction and concrete runners (`BoatBuildRunner`, `NirvanaBuildRunner`,
//! `ShipyardBuildRunner`, and `RoutingBuildRunner`) for compiling user-built Nomi projects into
//! Cloudflare Workers + Static Assets (`BuildArtifact`).

use std::collections::BTreeMap;
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine;
use flate2::read::GzDecoder;
use nomi_cloudflare::BuildArtifact;
use nomi_fly::FlyBuildArtifact;
use nomi_sandbox::boat::{BoatConfig, BoatProvider};
use nomi_sandbox::fly_sprites::{FlySpritesConfig, FlySpritesProvider};
use nomi_sandbox::nirvana::{NirvanaConfig, NirvanaProvider};
use nomi_sandbox::plan::build_archive;
use nomi_sandbox::{CreateSpec, SandboxId, SandboxProvider, Size, Ttl};
use nomi_settings::config::BuildRunnerKind;
use nomi_shipyard::ShipyardConfig;
use serde_json::{json, Value};
use sqlx::PgPool;
use tar::Archive;
use uuid::Uuid;

use crate::sandbox_devserver::needs_forced_install;
use crate::sandbox_sync::shell_quote;

const BUILD_WORK_DIR: &str = "/tmp/nomi-cf-build";
const BUILD_OUT_TAR: &str = "/tmp/nomi-cf-out.tar.gz";
const DEFAULT_RUNNER_AUTO_STOP_SECS: u64 = 3600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PackageManager {
    Npm,
    Pnpm,
    Yarn,
}

fn package_manager(files: &[(String, Vec<u8>)]) -> PackageManager {
    let has = |lock: &str| files.iter().any(|(path, _)| path.trim_start_matches('/') == lock);
    if has("pnpm-lock.yaml") {
        PackageManager::Pnpm
    } else if has("yarn.lock") {
        PackageManager::Yarn
    } else {
        PackageManager::Npm
    }
}

fn install_command(files: &[(String, Vec<u8>)]) -> &'static str {
    match package_manager(files) {
        PackageManager::Npm if files.iter().any(|(path, _)| path.trim_start_matches('/') == "package-lock.json") => "npm ci --no-audit --no-fund",
        PackageManager::Npm => "npm install --no-audit --no-fund",
        PackageManager::Pnpm => "corepack pnpm install --frozen-lockfile",
        PackageManager::Yarn => "corepack yarn install --immutable",
    }
}

fn forced_install_command(files: &[(String, Vec<u8>)]) -> Option<&'static str> {
    match package_manager(files) {
        PackageManager::Npm => Some("npm install --force --no-audit --no-fund"),
        PackageManager::Pnpm | PackageManager::Yarn => None,
    }
}

#[derive(Debug, Clone)]
pub struct BuildRequest {
    pub project_id: Uuid,
    pub stack: String,
    pub files: Vec<(String, Vec<u8>)>,
    pub public_env: Vec<(String, String)>,
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BuildError {
    #[error("{0}")]
    Unavailable(String),
    #[error("build failed on {runner}: {message}")]
    CompileFailed {
        runner: &'static str,
        message: String,
        log_tail: Vec<String>,
    },
}

#[async_trait]
pub trait AppBuildRunner: Send + Sync {
    fn kind(&self) -> BuildRunnerKind;
    async fn build(&self, req: &BuildRequest) -> Result<BuildArtifact, BuildError>;
    async fn build_node(&self, _req: &BuildRequest) -> Result<FlyBuildArtifact, BuildError> {
        Err(BuildError::Unavailable(format!(
            "{} build runner does not support Node bundle builds",
            self.kind().name()
        )))
    }
}

/// Prepares a project's source files for a Cloudflare Workers + Static Assets build without
/// mutating the user's stored files:
/// - Writes `.env.production` for `PUBLIC_*` / `VITE_*` variables so static public env imports
///   resolve during `vite build`.
/// - For SvelteKit 3 (`vite.config.ts`/`vite.config.js`) and SvelteKit 2 (`svelte.config.js`),
///   injects `@sveltejs/adapter-cloudflare` into `package.json` (when missing) and rewrites
///   `@sveltejs/adapter-node` / `@sveltejs/adapter-auto` to `@sveltejs/adapter-cloudflare`.
pub fn prepare_cloudflare_files(
    stack: &str,
    files: &[(String, Vec<u8>)],
    public_env: &[(String, String)],
) -> Vec<(String, Vec<u8>)> {
    let mut map: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(p, b)| (p.trim_start_matches('/').to_string(), b.clone()))
        .collect();

    if !public_env.is_empty() {
        let mut env_lines = String::new();
        if let Some(existing) = map.get(".env.production") {
            env_lines.push_str(&String::from_utf8_lossy(existing));
            if !env_lines.ends_with('\n') && !env_lines.is_empty() {
                env_lines.push('\n');
            }
        }
        for (k, v) in public_env {
            let escaped = v.replace('\\', "\\\\").replace('"', "\\\"");
            env_lines.push_str(&format!("{k}=\"{escaped}\"\n"));
        }
        map.insert(".env.production".to_string(), env_lines.into_bytes());
    }

    if stack == "sveltekit" {
        let mut added_dep = false;
        if let Some(pkg_bytes) = map.get("package.json").cloned() {
            if let Ok(mut pkg) = serde_json::from_slice::<Value>(&pkg_bytes) {
                let kit_ver = pkg
                    .pointer("/devDependencies/@sveltejs~1kit")
                    .or_else(|| pkg.pointer("/dependencies/@sveltejs~1kit"))
                    .and_then(Value::as_str)
                    .unwrap_or("^3.0.0");
                let is_kit_2 = kit_ver.trim_start_matches(['^', '~', '=', ' ']).starts_with("2.");
                let has_cf_adapter = pkg
                    .pointer("/devDependencies/@sveltejs~1adapter-cloudflare")
                    .is_some()
                    || pkg
                        .pointer("/dependencies/@sveltejs~1adapter-cloudflare")
                        .is_some();

                if !has_cf_adapter {
                    if !pkg.get("devDependencies").is_some_and(Value::is_object) {
                        pkg["devDependencies"] = json!({});
                    }
                    if let Some(dev_deps) = pkg["devDependencies"].as_object_mut() {
                        if is_kit_2 {
                            dev_deps.insert(
                                "@sveltejs/adapter-cloudflare".to_string(),
                                json!("^7.2.10"),
                            );
                        } else {
                            dev_deps.insert(
                                "@sveltejs/adapter-cloudflare".to_string(),
                                json!("^8.0.4"),
                            );
                            dev_deps
                                .entry("wrangler".to_string())
                                .or_insert_with(|| json!("^4.118.0"));
                        }
                        added_dep = true;
                    }
                    if let Ok(serialized) = serde_json::to_vec_pretty(&pkg) {
                        map.insert("package.json".to_string(), serialized);
                    }
                }
            }
        }
        if added_dep {
            // Drop stale lockfile when we added `@sveltejs/adapter-cloudflare` so `npm install`
            // resolves the newly injected package cleanly.
            map.remove("package-lock.json");
        }

        for config_name in [
            "vite.config.ts",
            "vite.config.js",
            "vite.config.mts",
            "svelte.config.js",
        ] {
            if let Some(bytes) = map.get(config_name).cloned() {
                let src = String::from_utf8_lossy(&bytes);
                if !src.contains("@sveltejs/adapter-cloudflare")
                    && (src.contains("@sveltejs/adapter-node")
                        || src.contains("@sveltejs/adapter-auto"))
                {
                    let rewritten = src
                        .replace("@sveltejs/adapter-node", "@sveltejs/adapter-cloudflare")
                        .replace("@sveltejs/adapter-auto", "@sveltejs/adapter-cloudflare");
                    map.insert(config_name.to_string(), rewritten.into_bytes());
                }
            }
        }
    }

    map.into_iter().collect()
}

/// Prepares a project's source files for a Node/static build targeting Fly.io Machines:
/// writes `.env.production` for `PUBLIC_*`/`VITE_*` values and ensures SvelteKit uses
/// `@sveltejs/adapter-node`.
pub fn prepare_node_files(
    stack: &str,
    files: &[(String, Vec<u8>)],
    public_env: &[(String, String)],
) -> Vec<(String, Vec<u8>)> {
    let mut map: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(p, b)| (p.trim_start_matches('/').to_string(), b.clone()))
        .collect();

    if !public_env.is_empty() {
        let mut env_lines = String::new();
        if let Some(existing) = map.get(".env.production") {
            env_lines.push_str(&String::from_utf8_lossy(existing));
            if !env_lines.ends_with('\n') && !env_lines.is_empty() {
                env_lines.push('\n');
            }
        }
        for (k, v) in public_env {
            let escaped = v.replace('\\', "\\\\").replace('"', "\\\"");
            env_lines.push_str(&format!("{k}=\"{escaped}\"\n"));
        }
        map.insert(".env.production".to_string(), env_lines.into_bytes());
    }

    if stack == "sveltekit" {
        let mut added_dep = false;
        if let Some(pkg_bytes) = map.get("package.json").cloned() {
            if let Ok(mut pkg) = serde_json::from_slice::<Value>(&pkg_bytes) {
                let kit_ver = pkg
                    .pointer("/devDependencies/@sveltejs~1kit")
                    .or_else(|| pkg.pointer("/dependencies/@sveltejs~1kit"))
                    .and_then(Value::as_str)
                    .unwrap_or("^3.0.0");
                let is_kit_2 = kit_ver.trim_start_matches(['^', '~', '=', ' ']).starts_with("2.");
                let has_node_adapter = pkg
                    .pointer("/devDependencies/@sveltejs~1adapter-node")
                    .is_some()
                    || pkg
                        .pointer("/dependencies/@sveltejs~1adapter-node")
                        .is_some();

                if !has_node_adapter {
                    if !pkg.get("devDependencies").is_some_and(Value::is_object) {
                        pkg["devDependencies"] = json!({});
                    }
                    if let Some(dev_deps) = pkg["devDependencies"].as_object_mut() {
                        let version = if is_kit_2 { "^5.2.0" } else { "^6.0.0" };
                        dev_deps.insert("@sveltejs/adapter-node".to_string(), json!(version));
                        added_dep = true;
                    }
                    if let Ok(serialized) = serde_json::to_vec_pretty(&pkg) {
                        map.insert("package.json".to_string(), serialized);
                    }
                }
            }
        }
        if added_dep {
            map.remove("package-lock.json");
        }

        for config_name in [
            "vite.config.ts",
            "vite.config.js",
            "vite.config.mts",
            "svelte.config.js",
        ] {
            if let Some(bytes) = map.get(config_name).cloned() {
                let src = String::from_utf8_lossy(&bytes);
                if !src.contains("@sveltejs/adapter-node")
                    && (src.contains("@sveltejs/adapter-cloudflare")
                        || src.contains("@sveltejs/adapter-auto"))
                {
                    let rewritten = src
                        .replace("@sveltejs/adapter-cloudflare", "@sveltejs/adapter-node")
                        .replace("@sveltejs/adapter-auto", "@sveltejs/adapter-node");
                    map.insert(config_name.to_string(), rewritten.into_bytes());
                }
            }
        }
    }

    map.into_iter().collect()
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateValidationError {
    #[error("production template is missing package.json")]
    MissingPackageManifest,
    #[error("production template has invalid package.json: {0}")]
    InvalidPackageManifest(String),
    #[error("production template is missing a build script")]
    MissingBuildScript,
    #[error("production template stack is unsupported: {0}")]
    UnsupportedStack(String),
    #[error("production template is missing index.html")]
    MissingIndex,
}

/// Validate the existing scaffold contract before a production build is handed to a runner.
/// Dependency versions remain those committed by the project; this only checks the build entry
/// point and the stack names already supported by the repository.
pub fn validate_production_template(
    stack: &str,
    files: &[(String, Vec<u8>)],
) -> Result<(), TemplateValidationError> {
    if stack == "static" {
        return files.iter().any(|(path, _)| path.trim_start_matches('/') == "index.html")
            .then_some(())
            .ok_or(TemplateValidationError::MissingIndex);
    }
    if !matches!(stack, "sveltekit" | "react" | "vue" | "astro") {
        return Err(TemplateValidationError::UnsupportedStack(stack.to_string()));
    }
    let package = files
        .iter()
        .find(|(path, _)| path.trim_start_matches('/') == "package.json")
        .ok_or(TemplateValidationError::MissingPackageManifest)?;
    let manifest: Value = serde_json::from_slice(&package.1)
        .map_err(|error| TemplateValidationError::InvalidPackageManifest(error.to_string()))?;
    let has_build = manifest
        .pointer("/scripts/build")
        .and_then(Value::as_str)
        .is_some_and(|script| !script.trim().is_empty());
    if !has_build {
        return Err(TemplateValidationError::MissingBuildScript);
    }
    Ok(())
}

pub fn is_zero_build_static(stack: &str, files: &[(String, Vec<u8>)]) -> bool {
    if stack != "static" {
        return false;
    }
    let Some((_, pkg_bytes)) = files
        .iter()
        .find(|(p, _)| p.trim_start_matches('/') == "package.json")
    else {
        return true;
    };
    let Ok(pkg) = serde_json::from_slice::<Value>(pkg_bytes) else {
        return true;
    };
    pkg.pointer("/scripts/build")
        .and_then(Value::as_str)
        .is_none_or(|s| s.trim().is_empty())
}

pub fn unpack_tar_gz(tar_gz_bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let decoder = GzDecoder::new(tar_gz_bytes);
    let mut archive = Archive::new(decoder);
    let mut files = Vec::new();
    let entries = archive
        .entries()
        .map_err(|e| format!("read tar entries: {e}"))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("invalid tar entry: {e}"))?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry
            .path()
            .map_err(|e| format!("tar entry path: {e}"))?
            .to_string_lossy()
            .trim_start_matches("./")
            .trim_start_matches('/')
            .to_string();
        if path.is_empty() {
            continue;
        }
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|e| format!("read tar file {path}: {e}"))?;
        files.push((path, bytes));
    }
    Ok(files)
}

fn tail_lines(output: &str, max: usize) -> Vec<String> {
    let lines: Vec<String> = output
        .lines()
        .map(|l| l.trim_end().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    let skip = lines.len().saturating_sub(max);
    lines.into_iter().skip(skip).collect()
}

async fn run_in_sandbox_provider(
    provider: &dyn SandboxProvider,
    runner_name: &'static str,
    size: Size,
    req: &BuildRequest,
) -> Result<BuildArtifact, BuildError> {
    let tar_gz = build_archive(&req.files)
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} source archive failed: {e}")))?;

    let mut labels = BTreeMap::new();
    labels.insert("nomi_role".to_string(), "cloudflare-build".to_string());
    labels.insert("nomi_project".to_string(), req.project_id.to_string());

    let handle = provider
        .create(CreateSpec {
            size,
            ttl: Ttl::Seconds(DEFAULT_RUNNER_AUTO_STOP_SECS),
            from_snapshot: None,
            idempotency_key: format!("cf-build-{}", Uuid::new_v4()),
            labels,
        })
        .await
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} create failed: {e}")))?;

    let sandbox_id = handle.id.clone();
    let result = execute_sandbox_steps(provider, &sandbox_id, runner_name, tar_gz, req).await;

    if let Err(e) = provider.delete(&sandbox_id).await {
        tracing::warn!(runner = runner_name, sandbox = %sandbox_id.0, error = %e, "failed to delete ephemeral build sandbox");
    }

    result
}

async fn execute_sandbox_steps(
    provider: &dyn SandboxProvider,
    sandbox_id: &SandboxId,
    runner_name: &'static str,
    tar_gz: Vec<u8>,
    req: &BuildRequest,
) -> Result<BuildArtifact, BuildError> {
    provider
        .exec(
            sandbox_id,
            &format!("rm -rf {BUILD_WORK_DIR} {BUILD_OUT_TAR} && mkdir -p {BUILD_WORK_DIR}"),
            Duration::from_secs(20),
        )
        .await
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} mkdir failed: {e}")))?;

    provider
        .upload_archive(sandbox_id, BUILD_WORK_DIR, tar_gz)
        .await
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} upload failed: {e}")))?;

    let has_package_json = req
        .files
        .iter()
        .any(|(p, _)| p.trim_start_matches('/') == "package.json");

    if has_package_json {
        let mut install = provider
            .exec(
                sandbox_id,
                &format!("cd {BUILD_WORK_DIR} && {}", install_command(&req.files)),
                req.timeout,
            )
            .await
            .map_err(|e| BuildError::Unavailable(format!("{runner_name} exec install failed: {e}")))?;

        let combined = format!("{}\n{}", install.stdout, install.stderr);
        if needs_forced_install(install.exit_code, &combined) {
            if let Some(command) = forced_install_command(&req.files) {
                install = provider
                    .exec(
                        sandbox_id,
                        &format!("cd {BUILD_WORK_DIR} && {command}"),
                        req.timeout,
                    )
                    .await
                    .map_err(|e| {
                        BuildError::Unavailable(format!("{runner_name} exec forced install failed: {e}"))
                    })?;
            }
        }

        if install.exit_code != Some(0) {
            let out = format!("{}\n{}", install.stdout, install.stderr);
            return Err(BuildError::CompileFailed {
                runner: runner_name,
                message: format!(
                    "npm install exited with code {}",
                    install.exit_code.unwrap_or(-1)
                ),
                log_tail: tail_lines(&out, 30),
            });
        }

        let mut env_pairs = vec![
            "DEPLOY_TARGET='cloudflare'".to_string(),
            "NODE_ENV='production'".to_string(),
            "CI='1'".to_string(),
        ];
        for (k, v) in &req.public_env {
            env_pairs.push(format!("{k}={}", shell_quote(v)));
        }
        let build_cmd = format!(
            "cd {BUILD_WORK_DIR} && env {} npm run build",
            env_pairs.join(" ")
        );
        let built = provider
            .exec(sandbox_id, &build_cmd, req.timeout)
            .await
            .map_err(|e| BuildError::Unavailable(format!("{runner_name} exec build failed: {e}")))?;

        if built.exit_code != Some(0) {
            let out = format!("{}\n{}", built.stdout, built.stderr);
            return Err(BuildError::CompileFailed {
                runner: runner_name,
                message: format!(
                    "npm run build exited with code {}",
                    built.exit_code.unwrap_or(-1)
                ),
                log_tail: tail_lines(&out, 30),
            });
        }
    }

    let pack_script = format!(
        "cd {BUILD_WORK_DIR} && \
         if [ -d .svelte-kit/cloudflare ]; then OUT=.svelte-kit/cloudflare; \
         elif [ -d dist ]; then OUT=dist; \
         elif [ -d build/client ]; then OUT=build/client; \
         elif [ -d build ]; then OUT=build; \
         else exit 42; fi && \
         tar -czf {BUILD_OUT_TAR} \"$OUT\" && base64 {BUILD_OUT_TAR} | tr -d '\\n\\r '"
    );
    let packed = provider
        .exec(sandbox_id, &pack_script, Duration::from_secs(90))
        .await
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} pack output failed: {e}")))?;

    if packed.exit_code == Some(42) {
        return Err(BuildError::CompileFailed {
            runner: runner_name,
            message: "build finished without creating .svelte-kit/cloudflare, dist, or build"
                .to_string(),
            log_tail: tail_lines(&packed.stderr, 20),
        });
    }
    if packed.exit_code != Some(0) {
        return Err(BuildError::Unavailable(format!(
            "{runner_name} archiving build output failed: {}",
            packed.stderr.trim()
        )));
    }

    let tar_bytes = base64::engine::general_purpose::STANDARD
        .decode(packed.stdout.trim().as_bytes())
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} invalid base64 archive: {e}")))?;
    let extracted = unpack_tar_gz(&tar_bytes)
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} invalid tar.gz output: {e}")))?;
    let mut artifact = BuildArtifact::from_built_files(&req.stack, extracted)
        .map_err(|e| BuildError::CompileFailed {
            runner: runner_name,
            message: e,
            log_tail: Vec::new(),
        })?;
    artifact.runner_used = Some(runner_name.to_string());
    Ok(artifact)
}

async fn run_node_in_sandbox_provider(
    provider: &dyn SandboxProvider,
    runner_name: &'static str,
    size: Size,
    req: &BuildRequest,
) -> Result<FlyBuildArtifact, BuildError> {
    let tar_gz = build_archive(&req.files)
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} source archive failed: {e}")))?;

    let mut labels = BTreeMap::new();
    labels.insert("nomi_role".to_string(), "fly-build".to_string());
    labels.insert("nomi_project".to_string(), req.project_id.to_string());

    let handle = provider
        .create(CreateSpec {
            size,
            ttl: Ttl::Seconds(DEFAULT_RUNNER_AUTO_STOP_SECS),
            from_snapshot: None,
            idempotency_key: format!("fly-build-{}", Uuid::new_v4()),
            labels,
        })
        .await
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} create failed: {e}")))?;

    let sandbox_id = handle.id.clone();
    let result = execute_node_sandbox_steps(provider, &sandbox_id, runner_name, tar_gz, req).await;

    if let Err(e) = provider.delete(&sandbox_id).await {
        tracing::warn!(runner = runner_name, sandbox = %sandbox_id.0, error = %e, "failed to delete ephemeral build sandbox");
    }

    result
}

async fn execute_node_sandbox_steps(
    provider: &dyn SandboxProvider,
    sandbox_id: &SandboxId,
    runner_name: &'static str,
    tar_gz: Vec<u8>,
    req: &BuildRequest,
) -> Result<FlyBuildArtifact, BuildError> {
    provider
        .exec(
            sandbox_id,
            &format!("rm -rf {BUILD_WORK_DIR} {BUILD_OUT_TAR} && mkdir -p {BUILD_WORK_DIR}"),
            Duration::from_secs(20),
        )
        .await
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} mkdir failed: {e}")))?;

    provider
        .upload_archive(sandbox_id, BUILD_WORK_DIR, tar_gz)
        .await
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} upload failed: {e}")))?;

    let has_package_json = req
        .files
        .iter()
        .any(|(p, _)| p.trim_start_matches('/') == "package.json");

    if has_package_json {
        let mut install = provider
            .exec(
                sandbox_id,
                &format!("cd {BUILD_WORK_DIR} && {}", install_command(&req.files)),
                req.timeout,
            )
            .await
            .map_err(|e| BuildError::Unavailable(format!("{runner_name} exec install failed: {e}")))?;

        let combined = format!("{}\n{}", install.stdout, install.stderr);
        if needs_forced_install(install.exit_code, &combined) {
            if let Some(command) = forced_install_command(&req.files) {
                install = provider
                    .exec(
                        sandbox_id,
                        &format!("cd {BUILD_WORK_DIR} && {command}"),
                        req.timeout,
                    )
                    .await
                    .map_err(|e| {
                        BuildError::Unavailable(format!("{runner_name} exec forced install failed: {e}"))
                    })?;
            }
        }

        if install.exit_code != Some(0) {
            let out = format!("{}\n{}", install.stdout, install.stderr);
            return Err(BuildError::CompileFailed {
                runner: runner_name,
                message: format!(
                    "npm install exited with code {}",
                    install.exit_code.unwrap_or(-1)
                ),
                log_tail: tail_lines(&out, 30),
            });
        }

        let mut env_pairs = vec![
            "DEPLOY_TARGET='node'".to_string(),
            "NODE_ENV='production'".to_string(),
            "CI='1'".to_string(),
        ];
        for (k, v) in &req.public_env {
            env_pairs.push(format!("{k}={}", shell_quote(v)));
        }
        let build_cmd = format!(
            "cd {BUILD_WORK_DIR} && env {} npm run build",
            env_pairs.join(" ")
        );
        let built = provider
            .exec(sandbox_id, &build_cmd, req.timeout)
            .await
            .map_err(|e| BuildError::Unavailable(format!("{runner_name} exec build failed: {e}")))?;

        if built.exit_code != Some(0) {
            let out = format!("{}\n{}", built.stdout, built.stderr);
            return Err(BuildError::CompileFailed {
                runner: runner_name,
                message: format!(
                    "npm run build exited with code {}",
                    built.exit_code.unwrap_or(-1)
                ),
                log_tail: tail_lines(&out, 30),
            });
        }
    }

    let pack_script = format!(
        "cd {BUILD_WORK_DIR} && \
         if [ -f build/index.js ]; then (npm prune --omit=dev >/dev/null 2>&1 || true); ITEMS='build package.json'; [ -d node_modules ] && ITEMS=\"$ITEMS node_modules\"; \
         elif [ -f dist/server/entry.mjs ]; then (npm prune --omit=dev >/dev/null 2>&1 || true); ITEMS='dist package.json'; [ -d node_modules ] && ITEMS=\"$ITEMS node_modules\"; \
         elif [ -d dist ]; then ITEMS=dist; \
         elif [ -d build ]; then ITEMS=build; \
         else exit 42; fi && \
         tar -czf {BUILD_OUT_TAR} $ITEMS && base64 {BUILD_OUT_TAR} | tr -d '\\n\\r '"
    );
    let packed = provider
        .exec(sandbox_id, &pack_script, Duration::from_secs(90))
        .await
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} pack output failed: {e}")))?;

    if packed.exit_code == Some(42) {
        return Err(BuildError::CompileFailed {
            runner: runner_name,
            message: "build finished without creating build/index.js, dist/server/entry.mjs, dist, or build".to_string(),
            log_tail: tail_lines(&packed.stderr, 20),
        });
    }
    if packed.exit_code != Some(0) {
        return Err(BuildError::Unavailable(format!(
            "{runner_name} archiving build output failed: {}",
            packed.stderr.trim()
        )));
    }

    let tar_bytes = base64::engine::general_purpose::STANDARD
        .decode(packed.stdout.trim().as_bytes())
        .map_err(|e| BuildError::Unavailable(format!("{runner_name} invalid base64 archive: {e}")))?;
    let mut artifact = FlyBuildArtifact::from_tar_gz(&req.stack, tar_bytes).map_err(|e| {
        BuildError::CompileFailed {
            runner: runner_name,
            message: e,
            log_tail: Vec::new(),
        }
    })?;
    artifact.runner_used = Some(runner_name.to_string());
    Ok(artifact)
}

/// Build runner #1: executes Cloudflare builds inside an ephemeral Boat sandbox (`BoatProvider`).
pub struct BoatBuildRunner {
    pool: Option<PgPool>,
    settings_key: Option<[u8; 32]>,
    http: reqwest::Client,
    override_provider: Option<(Arc<dyn SandboxProvider>, Size)>,
}

impl BoatBuildRunner {
    pub fn new(http: reqwest::Client) -> Self {
        Self {
            pool: None,
            settings_key: None,
            http,
            override_provider: None,
        }
    }

    pub fn with_db(pool: PgPool, settings_key: Option<[u8; 32]>, http: reqwest::Client) -> Self {
        Self {
            pool: Some(pool),
            settings_key,
            http,
            override_provider: None,
        }
    }

    pub fn with_provider(provider: Arc<dyn SandboxProvider>, size: Size) -> Self {
        Self {
            pool: None,
            settings_key: None,
            http: reqwest::Client::new(),
            override_provider: Some((provider, size)),
        }
    }
}

#[async_trait]
impl AppBuildRunner for BoatBuildRunner {
    fn kind(&self) -> BuildRunnerKind {
        BuildRunnerKind::Boat
    }

    async fn build(&self, req: &BuildRequest) -> Result<BuildArtifact, BuildError> {
        if let Some((provider, size)) = &self.override_provider {
            return run_in_sandbox_provider(provider.as_ref(), "boat", *size, req).await;
        }
        let Some((api_base, api_key, size)) = crate::configuration::boat_runner_credentials_for(
            self.pool.as_ref(),
            self.settings_key.as_ref(),
        )
        .await
        else {
            return Err(BuildError::Unavailable(
                "Boat build runner has no API key configured".to_string(),
            ));
        };
        let provider = BoatProvider::new(
            BoatConfig {
                base_url: api_base,
                api_key,
            },
            self.http.clone(),
        );
        run_in_sandbox_provider(&provider, "boat", size, req).await
    }

    async fn build_node(&self, req: &BuildRequest) -> Result<FlyBuildArtifact, BuildError> {
        if let Some((provider, size)) = &self.override_provider {
            return run_node_in_sandbox_provider(provider.as_ref(), "boat", *size, req).await;
        }
        let Some((api_base, api_key, size)) = crate::configuration::boat_runner_credentials_for(
            self.pool.as_ref(),
            self.settings_key.as_ref(),
        )
        .await
        else {
            return Err(BuildError::Unavailable(
                "Boat build runner has no API key configured".to_string(),
            ));
        };
        let provider = BoatProvider::new(
            BoatConfig {
                base_url: api_base,
                api_key,
            },
            self.http.clone(),
        );
        run_node_in_sandbox_provider(&provider, "boat", size, req).await
    }
}

/// Build runner #2: executes builds inside an ephemeral Nirvana sandbox (`NirvanaProvider`).
pub struct NirvanaBuildRunner {
    pool: Option<PgPool>,
    settings_key: Option<[u8; 32]>,
    http: reqwest::Client,
    override_provider: Option<Arc<dyn SandboxProvider>>,
}

impl NirvanaBuildRunner {
    pub fn new(http: reqwest::Client) -> Self {
        Self {
            pool: None,
            settings_key: None,
            http,
            override_provider: None,
        }
    }

    pub fn with_db(pool: PgPool, settings_key: Option<[u8; 32]>, http: reqwest::Client) -> Self {
        Self {
            pool: Some(pool),
            settings_key,
            http,
            override_provider: None,
        }
    }

    pub fn with_provider(provider: Arc<dyn SandboxProvider>) -> Self {
        Self {
            pool: None,
            settings_key: None,
            http: reqwest::Client::new(),
            override_provider: Some(provider),
        }
    }
}

#[async_trait]
impl AppBuildRunner for NirvanaBuildRunner {
    fn kind(&self) -> BuildRunnerKind {
        BuildRunnerKind::Nirvana
    }

    async fn build(&self, req: &BuildRequest) -> Result<BuildArtifact, BuildError> {
        if let Some(provider) = &self.override_provider {
            return run_in_sandbox_provider(provider.as_ref(), "nirvana", Size::Small, req).await;
        }
        let Some((api_base, api_key, vm_id, image)) =
            crate::configuration::nirvana_runner_credentials_for(
                self.pool.as_ref(),
                self.settings_key.as_ref(),
            )
            .await
        else {
            return Err(BuildError::Unavailable(
                "Nirvana build runner has no API key or VM ID configured".to_string(),
            ));
        };
        let provider = NirvanaProvider::new(
            NirvanaConfig {
                base_url: api_base,
                api_key,
                sandbox_vm_id: vm_id,
                image,
            },
            self.http.clone(),
        );
        run_in_sandbox_provider(&provider, "nirvana", Size::Small, req).await
    }

    async fn build_node(&self, req: &BuildRequest) -> Result<FlyBuildArtifact, BuildError> {
        if let Some(provider) = &self.override_provider {
            return run_node_in_sandbox_provider(provider.as_ref(), "nirvana", Size::Small, req)
                .await;
        }
        let Some((api_base, api_key, vm_id, image)) =
            crate::configuration::nirvana_runner_credentials_for(
                self.pool.as_ref(),
                self.settings_key.as_ref(),
            )
            .await
        else {
            return Err(BuildError::Unavailable(
                "Nirvana build runner has no API key or VM ID configured".to_string(),
            ));
        };
        let provider = NirvanaProvider::new(
            NirvanaConfig {
                base_url: api_base,
                api_key,
                sandbox_vm_id: vm_id,
                image,
            },
            self.http.clone(),
        );
        run_node_in_sandbox_provider(&provider, "nirvana", Size::Small, req).await
    }
}

/// Build runner #3: executes builds inside an ephemeral Fly.io Sprite (`FlySpritesProvider`).
pub struct FlyBuildRunner {
    pool: Option<PgPool>,
    settings_key: Option<[u8; 32]>,
    http: reqwest::Client,
    override_provider: Option<(Arc<dyn SandboxProvider>, Size)>,
}

impl FlyBuildRunner {
    pub fn new(http: reqwest::Client) -> Self {
        Self {
            pool: None,
            settings_key: None,
            http,
            override_provider: None,
        }
    }

    pub fn with_db(pool: PgPool, settings_key: Option<[u8; 32]>, http: reqwest::Client) -> Self {
        Self {
            pool: Some(pool),
            settings_key,
            http,
            override_provider: None,
        }
    }

    pub fn with_provider(provider: Arc<dyn SandboxProvider>, size: Size) -> Self {
        Self {
            pool: None,
            settings_key: None,
            http: reqwest::Client::new(),
            override_provider: Some((provider, size)),
        }
    }

    async fn resolve_provider(&self) -> Result<(FlySpritesProvider, Size), BuildError> {
        let Some((api_base, api_token, image, size)) =
            crate::configuration::fly_runner_credentials_for(
                self.pool.as_ref(),
                self.settings_key.as_ref(),
            )
            .await
        else {
            return Err(BuildError::Unavailable(
                "Fly.io Sprites build runner has no API token configured".to_string(),
            ));
        };
        Ok((
            FlySpritesProvider::new(
                FlySpritesConfig {
                    base_url: api_base,
                    api_token,
                    image,
                },
                self.http.clone(),
            ),
            size,
        ))
    }
}

#[async_trait]
impl AppBuildRunner for FlyBuildRunner {
    fn kind(&self) -> BuildRunnerKind {
        BuildRunnerKind::Fly
    }

    async fn build(&self, req: &BuildRequest) -> Result<BuildArtifact, BuildError> {
        if let Some((provider, size)) = &self.override_provider {
            return run_in_sandbox_provider(provider.as_ref(), "fly", *size, req).await;
        }
        let (provider, size) = self.resolve_provider().await?;
        run_in_sandbox_provider(&provider, "fly", size, req).await
    }

    async fn build_node(&self, req: &BuildRequest) -> Result<FlyBuildArtifact, BuildError> {
        if let Some((provider, size)) = &self.override_provider {
            return run_node_in_sandbox_provider(provider.as_ref(), "fly", *size, req).await;
        }
        let (provider, size) = self.resolve_provider().await?;
        run_node_in_sandbox_provider(&provider, "fly", size, req).await
    }
}

/// Build runner #4: executes builds inside Nomi's Shipyard sandbox build container
/// (`nomi-platform / nomi-build-runner`), so `npm run build` succeeds even when Boat, Nirvana,
/// and Fly.io Sprites are disabled or unavailable.
pub struct ShipyardBuildRunner {
    pool: PgPool,
    http: reqwest::Client,
    #[allow(dead_code)]
    shipyard: Option<ShipyardConfig>,
    settings_key: Option<[u8; 32]>,
    fixed_endpoint: Option<(String, String)>,
}

impl ShipyardBuildRunner {
    pub fn new(
        pool: PgPool,
        http: reqwest::Client,
        shipyard: Option<ShipyardConfig>,
        settings_key: Option<[u8; 32]>,
    ) -> Self {
        Self {
            pool,
            http,
            shipyard,
            settings_key,
            fixed_endpoint: None,
        }
    }

    pub fn with_fixed_endpoint(
        http: reqwest::Client,
        url: impl Into<String>,
        key: impl Into<String>,
    ) -> Self {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nomi:nomi@localhost:5432/nomi")
            .expect("lazy pool");
        Self {
            pool,
            http,
            shipyard: None,
            settings_key: None,
            fixed_endpoint: Some((url.into().trim_end_matches('/').to_string(), key.into())),
        }
    }

    async fn resolve_endpoint(&self) -> Result<(String, String), BuildError> {
        if let Some(ep) = &self.fixed_endpoint {
            return Ok(ep.clone());
        }
        let settings = crate::configuration::build_runner_settings_for(
            &self.pool,
            self.settings_key.as_ref(),
        )
        .await;
        if let (Some(url), Some(key)) = (settings.shipyard_builder_url, settings.shipyard_builder_key)
        {
            return Ok((url.trim_end_matches('/').to_string(), key));
        }
        Err(BuildError::Unavailable(
            "Shipyard build runner endpoint not configured; falling back to Shipyard integration publish".to_string(),
        ))
    }

    async fn invoke_build_tar(&self, req: &BuildRequest) -> Result<Vec<u8>, BuildError> {
        let (base_url, key) = self.resolve_endpoint().await?;
        let tar_gz = build_archive(&req.files).map_err(|e| {
            BuildError::Unavailable(format!("Shipyard source archive failed: {e}"))
        })?;
        let tar_b64 = base64::engine::general_purpose::STANDARD.encode(&tar_gz);
        let env_obj: serde_json::Map<String, Value> = req
            .public_env
            .iter()
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect();

        let resp = self
            .http
            .post(format!("{base_url}/build"))
            .bearer_auth(&key)
            .timeout(req.timeout + Duration::from_secs(30))
            .json(&json!({
                "stack": req.stack,
                "env": env_obj,
                "files_tar_b64": tar_b64,
                "timeout_ms": req.timeout.as_millis() as u64,
            }))
            .send()
            .await
            .map_err(|e| BuildError::Unavailable(format!("Shipyard build runner unreachable: {e}")))?;

        let status = resp.status().as_u16();
        let text = resp
            .text()
            .await
            .map_err(|e| BuildError::Unavailable(format!("Shipyard build response error: {e}")))?;

        if status == 401 || status == 403 || status >= 500 {
            return Err(BuildError::Unavailable(format!(
                "Shipyard build runner returned HTTP {status}: {}",
                text.chars().take(200).collect::<String>()
            )));
        }

        let parsed: Value = serde_json::from_str(&text).map_err(|e| {
            BuildError::Unavailable(format!("Shipyard build runner returned non-JSON: {e}"))
        })?;

        if status == 422 || parsed.get("ok").and_then(Value::as_bool) == Some(false) {
            let message = parsed
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("npm run build failed")
                .to_string();
            let log_tail = parsed
                .get("log_tail")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            return Err(BuildError::CompileFailed {
                runner: "shipyard",
                message,
                log_tail,
            });
        }

        let tar_b64 = parsed
            .get("artifact_tar_b64")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                BuildError::Unavailable(
                    "Shipyard build runner returned no artifact_tar_b64".to_string(),
                )
            })?;
        base64::engine::general_purpose::STANDARD
            .decode(tar_b64.as_bytes())
            .map_err(|e| BuildError::Unavailable(format!("decode artifact_tar_b64: {e}")))
    }
}

#[async_trait]
impl AppBuildRunner for ShipyardBuildRunner {
    fn kind(&self) -> BuildRunnerKind {
        BuildRunnerKind::Shipyard
    }

    async fn build(&self, req: &BuildRequest) -> Result<BuildArtifact, BuildError> {
        let out_tar = self.invoke_build_tar(req).await?;
        let extracted = unpack_tar_gz(&out_tar)
            .map_err(|e| BuildError::Unavailable(format!("unpack Shipyard tar.gz: {e}")))?;
        let mut artifact = BuildArtifact::from_built_files(&req.stack, extracted).map_err(|e| {
            BuildError::CompileFailed {
                runner: "shipyard",
                message: e,
                log_tail: Vec::new(),
            }
        })?;
        artifact.runner_used = Some("shipyard".to_string());
        Ok(artifact)
    }

    async fn build_node(&self, req: &BuildRequest) -> Result<FlyBuildArtifact, BuildError> {
        let out_tar = self.invoke_build_tar(req).await?;
        let mut artifact = FlyBuildArtifact::from_tar_gz(&req.stack, out_tar).map_err(|e| {
            BuildError::CompileFailed {
                runner: "shipyard",
                message: e,
                log_tail: Vec::new(),
            }
        })?;
        artifact.runner_used = Some("shipyard".to_string());
        Ok(artifact)
    }
}

/// Orchestrates build execution across the admin-configured priority order (`Boat`, `Nirvana`,
/// `Fly`, `Shipyard`), automatically falling back when a runner returns `BuildError::Unavailable`
/// and halting immediately on user code compile errors (`BuildError::CompileFailed`).
pub struct RoutingBuildRunner {
    pool: Option<PgPool>,
    settings_key: Option<[u8; 32]>,
    runners: Vec<Arc<dyn AppBuildRunner>>,
    explicit_order: Option<Vec<BuildRunnerKind>>,
}

impl RoutingBuildRunner {
    pub fn from_state(
        pool: PgPool,
        http: reqwest::Client,
        shipyard: Option<ShipyardConfig>,
        settings_key: Option<[u8; 32]>,
    ) -> Self {
        Self {
            pool: Some(pool.clone()),
            settings_key,
            runners: vec![
                Arc::new(BoatBuildRunner::with_db(pool.clone(), settings_key, http.clone())),
                Arc::new(NirvanaBuildRunner::with_db(pool.clone(), settings_key, http.clone())),
                Arc::new(FlyBuildRunner::with_db(pool.clone(), settings_key, http.clone())),
                Arc::new(ShipyardBuildRunner::new(pool, http, shipyard, settings_key)),
            ],
            explicit_order: None,
        }
    }

    pub fn with_runners(
        runners: Vec<Arc<dyn AppBuildRunner>>,
        order: Vec<BuildRunnerKind>,
    ) -> Self {
        Self {
            pool: None,
            settings_key: None,
            runners,
            explicit_order: Some(order),
        }
    }

    async fn resolve_order(&self) -> Result<Vec<BuildRunnerKind>, BuildError> {
        let order = match &self.explicit_order {
            Some(order) => order.clone(),
            None => match &self.pool {
                Some(pool) => {
                    crate::configuration::build_runner_settings_for(pool, self.settings_key.as_ref())
                        .await
                        .order
                }
                None => crate::configuration::build_runner_settings().await.order,
            },
        };
        if order.is_empty() {
            return Err(BuildError::Unavailable(
                "All build runners are disabled in Admin → Configuration → Build Runner".to_string(),
            ));
        }
        Ok(order)
    }

    pub async fn build_project(&self, req: &BuildRequest) -> Result<BuildArtifact, BuildError> {
        validate_production_template(&req.stack, &req.files).map_err(|error| BuildError::Unavailable(error.to_string()))?;
        if is_zero_build_static(&req.stack, &req.files) {
            let mut artifact = BuildArtifact::static_only(req.files.clone(), false)
                .map_err(|e| BuildError::CompileFailed {
                    runner: "static",
                    message: e,
                    log_tail: Vec::new(),
                })?;
            artifact.runner_used = Some("static".to_string());
            return Ok(artifact);
        }

        let prepared = BuildRequest {
            project_id: req.project_id,
            stack: req.stack.clone(),
            files: prepare_cloudflare_files(&req.stack, &req.files, &req.public_env),
            public_env: req.public_env.clone(),
            timeout: req.timeout,
        };

        let order = self.resolve_order().await?;
        let mut unavailable_reasons = Vec::new();
        for kind in order {
            let Some(runner) = self.runners.iter().find(|r| r.kind() == kind) else {
                continue;
            };
            match runner.build(&prepared).await {
                Ok(mut artifact) => {
                    if artifact.runner_used.is_none() {
                        artifact.runner_used = Some(kind.name().to_string());
                    }
                    return Ok(artifact);
                }
                Err(BuildError::Unavailable(reason)) => {
                    tracing::warn!(
                        runner = kind.name(),
                        project_id = %req.project_id,
                        %reason,
                        "build runner unavailable; falling back to next configured runner"
                    );
                    unavailable_reasons.push(format!("{}: {reason}", kind.name()));
                }
                Err(compile_err @ BuildError::CompileFailed { .. }) => {
                    return Err(compile_err);
                }
            }
        }

        Err(BuildError::Unavailable(format!(
            "No configured build runner succeeded ({})",
            unavailable_reasons.join("; ")
        )))
    }

    pub async fn build_node_project(
        &self,
        req: &BuildRequest,
    ) -> Result<FlyBuildArtifact, BuildError> {
        validate_production_template(&req.stack, &req.files).map_err(|error| BuildError::Unavailable(error.to_string()))?;
        if is_zero_build_static(&req.stack, &req.files) {
            let mut artifact = FlyBuildArtifact::static_only(req.files.clone()).map_err(|e| {
                BuildError::CompileFailed {
                    runner: "static",
                    message: e,
                    log_tail: Vec::new(),
                }
            })?;
            artifact.runner_used = Some("static".to_string());
            return Ok(artifact);
        }

        let prepared = BuildRequest {
            project_id: req.project_id,
            stack: req.stack.clone(),
            files: prepare_node_files(&req.stack, &req.files, &req.public_env),
            public_env: req.public_env.clone(),
            timeout: req.timeout,
        };

        let order = self.resolve_order().await?;
        let mut unavailable_reasons = Vec::new();
        for kind in order {
            let Some(runner) = self.runners.iter().find(|r| r.kind() == kind) else {
                continue;
            };
            match runner.build_node(&prepared).await {
                Ok(mut artifact) => {
                    if artifact.runner_used.is_none() {
                        artifact.runner_used = Some(kind.name().to_string());
                    }
                    return Ok(artifact);
                }
                Err(BuildError::Unavailable(reason)) => {
                    tracing::warn!(
                        runner = kind.name(),
                        project_id = %req.project_id,
                        %reason,
                        "node build runner unavailable; falling back to next configured runner"
                    );
                    unavailable_reasons.push(format!("{}: {reason}", kind.name()));
                }
                Err(compile_err @ BuildError::CompileFailed { .. }) => {
                    return Err(compile_err);
                }
            }
        }

        Err(BuildError::Unavailable(format!(
            "No configured build runner succeeded ({})",
            unavailable_reasons.join("; ")
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_sandbox::fake::FakeProvider;
    use nomi_sandbox::ExecOutput;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn production_template_validation_rejects_unsupported_and_incomplete_projects() {
        let package = br#"{"scripts":{"build":"vite build"}}"#.to_vec();
        assert!(validate_production_template("sveltekit", &[("package.json".into(), package)]).is_ok());
        assert_eq!(validate_production_template("next", &[]), Err(TemplateValidationError::UnsupportedStack("next".into())));
        assert_eq!(validate_production_template("react", &[("package.json".into(), b"{}".to_vec())]), Err(TemplateValidationError::MissingBuildScript));
        assert_eq!(validate_production_template("static", &[]), Err(TemplateValidationError::MissingIndex));
    }

    #[test]
    fn package_install_uses_the_committed_lockfile_manager_and_frozen_mode() {
        assert_eq!(install_command(&[("package.json".into(), b"{}".to_vec())]), "npm install --no-audit --no-fund");
        assert_eq!(install_command(&[("package-lock.json".into(), vec![])]), "npm ci --no-audit --no-fund");
        assert_eq!(install_command(&[("pnpm-lock.yaml".into(), vec![])]), "corepack pnpm install --frozen-lockfile");
        assert_eq!(install_command(&[("yarn.lock".into(), vec![])]), "corepack yarn install --immutable");
        assert_eq!(install_command(&[("/pnpm-lock.yaml".into(), vec![])]), "corepack pnpm install --frozen-lockfile");
        assert_eq!(forced_install_command(&[("package-lock.json".into(), vec![])]), Some("npm install --force --no-audit --no-fund"));
        assert_eq!(forced_install_command(&[("pnpm-lock.yaml".into(), vec![])]), None);
        assert_eq!(forced_install_command(&[("yarn.lock".into(), vec![])]), None);
    }

    #[test]
    fn prepares_sveltekit_3_and_2_files_for_cloudflare_without_touching_node_only_files() {
        let sk3_files = vec![
            (
                "package.json".to_string(),
                br#"{"name":"app","scripts":{"build":"vite build"},"devDependencies":{"@sveltejs/kit":"^3.0.1","@sveltejs/adapter-node":"^6.0.0"}}"#.to_vec(),
            ),
            (
                "package-lock.json".to_string(),
                b"{}".to_vec(),
            ),
            (
                "vite.config.ts".to_string(),
                b"import adapter from '@sveltejs/adapter-node';\nexport default { plugins: [sveltekit({ adapter: adapter() })] };".to_vec(),
            ),
        ];
        let prepared = prepare_cloudflare_files(
            "sveltekit",
            &sk3_files,
            &[("PUBLIC_NOMI_URL".into(), "https://kopi.relay.test".into())],
        );
        let map: BTreeMap<String, String> = prepared
            .into_iter()
            .map(|(k, v)| (k, String::from_utf8(v).unwrap()))
            .collect();

        assert!(map["package.json"].contains("\"@sveltejs/adapter-cloudflare\": \"^8.0.4\""));
        assert!(map["package.json"].contains("\"wrangler\": \"^4.118.0\""));
        assert!(!map.contains_key("package-lock.json"));
        assert!(map["vite.config.ts"].contains("@sveltejs/adapter-cloudflare"));
        assert!(map[".env.production"].contains("PUBLIC_NOMI_URL=\"https://kopi.relay.test\""));

        let sk2_files = vec![
            (
                "package.json".to_string(),
                br#"{"devDependencies":{"@sveltejs/kit":"^2.50.0","@sveltejs/adapter-auto":"^3.0.0"}}"#.to_vec(),
            ),
            (
                "svelte.config.js".to_string(),
                b"import adapter from '@sveltejs/adapter-auto';\nexport default { kit: { adapter: adapter() } };".to_vec(),
            ),
        ];
        let sk2_map: BTreeMap<String, String> = prepare_cloudflare_files("sveltekit", &sk2_files, &[])
            .into_iter()
            .map(|(k, v)| (k, String::from_utf8(v).unwrap()))
            .collect();
        assert!(sk2_map["package.json"].contains("\"@sveltejs/adapter-cloudflare\": \"^7.2.10\""));
        assert!(sk2_map["svelte.config.js"].contains("@sveltejs/adapter-cloudflare"));
    }

    #[tokio::test]
    async fn boat_and_nirvana_runners_execute_in_sandbox_retry_forced_install_and_cleanup() {
        let fake = Arc::new(FakeProvider::new());
        let out_tar = build_archive(&[
            (
                ".svelte-kit/cloudflare/_worker.js".to_string(),
                b"export default { fetch() { return new Response('ok'); } };".to_vec(),
            ),
            (
                ".svelte-kit/cloudflare/favicon.png".to_string(),
                vec![1, 2, 3, 4],
            ),
        ])
        .unwrap();
        let out_b64 = base64::engine::general_purpose::STANDARD.encode(&out_tar);

        // Configure FakeProvider rules: plain `npm install --no-audit` fails with EBADPLATFORM,
        // `npm install --force` succeeds, `npm run build` succeeds, `base64` returns out_b64.
        fake.on_exec(
            "npm install --no-audit --no-fund",
            ExecOutput {
                exit_code: Some(1),
                stdout: String::new(),
                stderr: "npm error code EBADPLATFORM".to_string(),
            },
        );
        fake.on_exec(
            "npm install --force",
            ExecOutput {
                exit_code: Some(0),
                stdout: "added 120 packages".to_string(),
                stderr: String::new(),
            },
        );
        fake.on_exec(
            "npm run build",
            ExecOutput {
                exit_code: Some(0),
                stdout: "built in 2.1s".to_string(),
                stderr: String::new(),
            },
        );
        fake.on_exec(
            "base64",
            ExecOutput {
                exit_code: Some(0),
                stdout: out_b64,
                stderr: String::new(),
            },
        );

        let runner = BoatBuildRunner::with_provider(fake.clone(), Size::Small);
        let req = BuildRequest {
            project_id: Uuid::new_v4(),
            stack: "sveltekit".to_string(),
            files: vec![("package.json".to_string(), b"{}".to_vec())],
            public_env: vec![("PUBLIC_NOMI_URL".into(), "https://api.test".into())],
            timeout: Duration::from_secs(60),
        };
        let artifact = runner.build(&req).await.unwrap();
        assert!(!fake.calls().iter().any(|c| c.contains("NODE_OPTIONS") || c.contains("canvas")), "a published app has no trace of the clicking script");
        assert_eq!(artifact.runner_used.as_deref(), Some("boat"));
        assert_eq!(artifact.main_module, "_worker.js");
        assert_eq!(artifact.assets.len(), 1);
        assert!(
            fake.calls().iter().any(|c| c.starts_with("delete")),
            "ephemeral sandbox is always deleted"
        );

        // Compile failure inside Nirvana runner propagates CompileFailed and still deletes sandbox.
        let fake_nirvana = Arc::new(FakeProvider::new());
        fake_nirvana.on_exec(
            "npm run build",
            ExecOutput {
                exit_code: Some(1),
                stdout: String::new(),
                stderr: "src/routes/+page.svelte:12:5 SyntaxError: Unexpected token".to_string(),
            },
        );
        let nirvana = NirvanaBuildRunner::with_provider(fake_nirvana.clone());
        let err = nirvana.build(&req).await.unwrap_err();
        match err {
            BuildError::CompileFailed { runner, log_tail, .. } => {
                assert_eq!(runner, "nirvana");
                assert!(log_tail.iter().any(|l| l.contains("SyntaxError")));
            }
            other => panic!("expected CompileFailed, got {other:?}"),
        }
        assert!(fake_nirvana.calls().iter().any(|c| c.starts_with("delete")));
    }

    #[tokio::test]
    async fn shipyard_build_runner_compiles_via_shipyard_container_and_surfaces_compile_errors() {
        let server = MockServer::start().await;
        let out_tar = build_archive(&[(
            "dist/index.html".to_string(),
            b"<!doctype html><h1>Built on Shipyard</h1>".to_vec(),
        )])
        .unwrap();
        let out_b64 = base64::engine::general_purpose::STANDARD.encode(&out_tar);

        Mock::given(method("POST"))
            .and(path("/build"))
            .and(header("authorization", "Bearer runner-secret-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "ok": true,
                "output_dir": "dist",
                "artifact_tar_b64": out_b64,
                "log_tail": []
            })))
            .up_to_n_times(1)
            .mount(&server)
            .await;

        let runner = ShipyardBuildRunner::with_fixed_endpoint(
            reqwest::Client::new(),
            server.uri(),
            "runner-secret-1",
        );
        let req = BuildRequest {
            project_id: Uuid::new_v4(),
            stack: "react".to_string(),
            files: vec![(
                "package.json".to_string(),
                br#"{"scripts":{"build":"vite build"}}"#.to_vec(),
            )],
            public_env: Vec::new(),
            timeout: Duration::from_secs(60),
        };
        let artifact = runner.build(&req).await.unwrap();
        assert_eq!(artifact.runner_used.as_deref(), Some("shipyard"));
        assert_eq!(artifact.assets[0].path, "/index.html");

        // Second call returns 422 compile error -> CompileFailed
        Mock::given(method("POST"))
            .and(path("/build"))
            .respond_with(ResponseTemplate::new(422).set_body_json(json!({
                "ok": false,
                "phase": "build",
                "message": "npm run build exited with code 1",
                "log_tail": ["TS2322: Type 'string' is not assignable to type 'number'"]
            })))
            .expect(1)
            .mount(&server)
            .await;

        let err = runner.build(&req).await.unwrap_err();
        assert!(matches!(
            err,
            BuildError::CompileFailed { runner: "shipyard", .. }
        ));
    }

    #[tokio::test]
    async fn shipyard_build_runner_without_explicit_url_returns_unavailable_without_provisioning() {
        let shipyard_server = MockServer::start().await;
        // Must NEVER attempt to provision nomi-build-runner during a publish fallback.
        Mock::given(method("PUT"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&shipyard_server)
            .await;

        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nomi:nomi@127.0.0.1:1/nomi")
            .expect("lazy pool");
        let runner = ShipyardBuildRunner::new(
            pool,
            reqwest::Client::new(),
            Some(ShipyardConfig {
                base_url: shipyard_server.uri(),
                key: "ship_int_test".to_string(),
                reveal_key: None,
                webhook_secret: None,
            }),
            Some([7u8; 32]),
        );
        let req = BuildRequest {
            project_id: Uuid::new_v4(),
            stack: "react".to_string(),
            files: vec![("package.json".to_string(), b"{}".to_vec())],
            public_env: Vec::new(),
            timeout: Duration::from_secs(30),
        };
        let err = runner.build(&req).await.unwrap_err();
        assert!(
            matches!(err, BuildError::Unavailable(_)),
            "expected Unavailable when no explicit shipyard_builder_url is set, got {err:?}"
        );
    }

    struct StubRunner {
        kind: BuildRunnerKind,
        calls: AtomicUsize,
        outcome: Result<BuildArtifact, BuildError>,
    }

    #[async_trait]
    impl AppBuildRunner for StubRunner {
        fn kind(&self) -> BuildRunnerKind {
            self.kind
        }
        async fn build(&self, _req: &BuildRequest) -> Result<BuildArtifact, BuildError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.outcome.clone()
        }
    }

    #[tokio::test]
    async fn routing_runner_falls_back_to_shipyard_on_unavailable_and_halts_on_compile_failed() {
        let boat = Arc::new(StubRunner {
            kind: BuildRunnerKind::Boat,
            calls: AtomicUsize::new(0),
            outcome: Err(BuildError::Unavailable("Boat quota reached".into())),
        });
        let nirvana = Arc::new(StubRunner {
            kind: BuildRunnerKind::Nirvana,
            calls: AtomicUsize::new(0),
            outcome: Err(BuildError::Unavailable("Nirvana disabled".into())),
        });
        let expected_artifact = BuildArtifact::static_only(
            vec![("index.html".into(), b"<h1>Shipyard Fallback</h1>".to_vec())],
            true,
        )
        .unwrap();
        let shipyard = Arc::new(StubRunner {
            kind: BuildRunnerKind::Shipyard,
            calls: AtomicUsize::new(0),
            outcome: Ok(expected_artifact),
        });

        let router = RoutingBuildRunner::with_runners(
            vec![boat.clone(), nirvana.clone(), shipyard.clone()],
            vec![
                BuildRunnerKind::Boat,
                BuildRunnerKind::Nirvana,
                BuildRunnerKind::Shipyard,
            ],
        );
        let req = BuildRequest {
            project_id: Uuid::new_v4(),
            stack: "sveltekit".to_string(),
            files: vec![(
                "package.json".to_string(),
                br#"{"scripts":{"build":"vite build"}}"#.to_vec(),
            )],
            public_env: Vec::new(),
            timeout: Duration::from_secs(60),
        };

        let built = router.build_project(&req).await.unwrap();
        assert_eq!(built.runner_used.as_deref(), Some("shipyard"));
        assert_eq!(boat.calls.load(Ordering::SeqCst), 1);
        assert_eq!(nirvana.calls.load(Ordering::SeqCst), 1);
        assert_eq!(shipyard.calls.load(Ordering::SeqCst), 1);

        // When primary fails with CompileFailed, fallback runners MUST NOT be invoked.
        let compile_fail_boat = Arc::new(StubRunner {
            kind: BuildRunnerKind::Boat,
            calls: AtomicUsize::new(0),
            outcome: Err(BuildError::CompileFailed {
                runner: "boat",
                message: "SyntaxError".into(),
                log_tail: vec!["line 4".into()],
            }),
        });
        let untouched_shipyard = Arc::new(StubRunner {
            kind: BuildRunnerKind::Shipyard,
            calls: AtomicUsize::new(0),
            outcome: Err(BuildError::Unavailable("not reached".into())),
        });
        let halt_router = RoutingBuildRunner::with_runners(
            vec![compile_fail_boat.clone(), untouched_shipyard.clone()],
            vec![BuildRunnerKind::Boat, BuildRunnerKind::Shipyard],
        );
        let err = halt_router.build_project(&req).await.unwrap_err();
        assert!(matches!(err, BuildError::CompileFailed { runner: "boat", .. }));
        assert_eq!(untouched_shipyard.calls.load(Ordering::SeqCst), 0);

        // Pure static project without package.json build script bypasses container runners completely.
        let static_req = BuildRequest {
            project_id: Uuid::new_v4(),
            stack: "static".to_string(),
            files: vec![("index.html".to_string(), b"<p>Instant</p>".to_vec())],
            public_env: Vec::new(),
            timeout: Duration::from_secs(10),
        };
        let static_art = halt_router.build_project(&static_req).await.unwrap();
        assert_eq!(static_art.runner_used.as_deref(), Some("static"));
    }

    #[test]
    fn prepares_sveltekit_files_for_node_adapter_and_writes_public_env() {
        let files = vec![
            (
                "package.json".to_string(),
                br#"{"name":"app","scripts":{"build":"vite build"},"devDependencies":{"@sveltejs/kit":"^3.0.1","@sveltejs/adapter-cloudflare":"^8.0.4"}}"#.to_vec(),
            ),
            ("package-lock.json".to_string(), b"{}".to_vec()),
            (
                "vite.config.ts".to_string(),
                b"import adapter from '@sveltejs/adapter-cloudflare';\nexport default { plugins: [sveltekit({ adapter: adapter() })] };".to_vec(),
            ),
        ];
        let prepared = prepare_node_files(
            "sveltekit",
            &files,
            &[("PUBLIC_NOMI_URL".into(), "https://kopi.relay.test".into())],
        );
        let map: BTreeMap<String, String> = prepared
            .into_iter()
            .map(|(k, v)| (k, String::from_utf8(v).unwrap()))
            .collect();
        assert!(map["package.json"].contains("\"@sveltejs/adapter-node\""));
        assert!(!map.contains_key("package-lock.json"));
        assert!(map["vite.config.ts"].contains("@sveltejs/adapter-node"));
        assert!(map[".env.production"].contains("PUBLIC_NOMI_URL=\"https://kopi.relay.test\""));
    }

    #[tokio::test]
    async fn fly_build_runner_executes_cloudflare_and_node_builds_and_cleans_up() {
        let fake = Arc::new(FakeProvider::new());
        let cf_tar = build_archive(&[
            (".svelte-kit/cloudflare/_worker.js".to_string(), b"export default {};".to_vec()),
            (".svelte-kit/cloudflare/app.css".to_string(), b"body{}".to_vec()),
        ])
        .unwrap();
        fake.on_exec(
            "base64",
            ExecOutput {
                exit_code: Some(0),
                stdout: base64::engine::general_purpose::STANDARD.encode(&cf_tar),
                stderr: String::new(),
            },
        );
        let runner = FlyBuildRunner::with_provider(fake.clone(), Size::Small);
        let req = BuildRequest {
            project_id: Uuid::new_v4(),
            stack: "sveltekit".to_string(),
            files: vec![("package.json".to_string(), b"{}".to_vec())],
            public_env: Vec::new(),
            timeout: Duration::from_secs(60),
        };
        let cf_art = runner.build(&req).await.unwrap();
        assert_eq!(cf_art.runner_used.as_deref(), Some("fly"));
        assert!(fake.calls().iter().any(|c| c.starts_with("delete")));

        let node_fake = Arc::new(FakeProvider::new());
        let node_tar = build_archive(&[
            ("build/index.js".to_string(), b"console.log('hi');".to_vec()),
            ("package.json".to_string(), b"{}".to_vec()),
        ])
        .unwrap();
        node_fake.on_exec(
            "base64",
            ExecOutput {
                exit_code: Some(0),
                stdout: base64::engine::general_purpose::STANDARD.encode(&node_tar),
                stderr: String::new(),
            },
        );
        let node_runner = FlyBuildRunner::with_provider(node_fake.clone(), Size::Small);
        let node_art = node_runner.build_node(&req).await.unwrap();
        assert_eq!(node_art.runner_used.as_deref(), Some("fly"));
        assert_eq!(node_art.kind, nomi_fly::FlyArtifactKind::NodeSsr);
        assert_eq!(node_art.entrypoint.as_deref(), Some("build/index.js"));
        assert!(node_fake.calls().iter().any(|c| c.starts_with("delete")));

        let static_router = RoutingBuildRunner::with_runners(vec![], vec![BuildRunnerKind::Fly]);
        let static_req = BuildRequest {
            project_id: Uuid::new_v4(),
            stack: "static".to_string(),
            files: vec![("index.html".to_string(), b"<h1>Fast</h1>".to_vec())],
            public_env: Vec::new(),
            timeout: Duration::from_secs(10),
        };
        let static_node = static_router.build_node_project(&static_req).await.unwrap();
        assert_eq!(static_node.runner_used.as_deref(), Some("static"));
        assert_eq!(static_node.kind, nomi_fly::FlyArtifactKind::Static);
    }
}

//! Provisions and manages the shared Shipyard sandbox build container (`nomi-platform /
//! nomi-build-runner`) used by `ShipyardBuildRunner` when executing `npm install &&
//! DEPLOY_TARGET=cloudflare npm run build` for user apps.

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Duration;

use nomi_settings::config;
use nomi_shipyard::manifest::{SHARED_DEV_ORG, SHARED_DEV_ORG_NAME};
use nomi_shipyard::{Shipyard, ShipyardConfig};
use rand::RngCore;
use serde::Serialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use tokio::sync::Mutex;
use uuid::Uuid;

pub const BUILDER_APP: &str = "nomi-build-runner";
pub const BUILDER_APP_NAME: &str = "Nomi Build Runner";
const BUILDER_ENV: &str = "production";
const BUILDER_PORT: u16 = 3000;
const SECRET_RUNNER_KEY: &str = "BUILD_RUNNER_KEY";
const POLL_EVERY: Duration = Duration::from_secs(2);
const PUBLISH_WAIT: Duration = Duration::from_secs(420);
const HEALTH_WAIT: Duration = Duration::from_secs(90);

const BUILDER_DOCKERFILE: &str = r#"FROM node:22-alpine
RUN apk add --no-cache tar gzip
WORKDIR /runner
COPY server.mjs ./server.mjs
ENV NODE_ENV=production
ENV PORT=3000
EXPOSE 3000
CMD ["node", "server.mjs"]
"#;

const BUILDER_SERVER_MJS: &str = r#"import { spawn } from 'node:child_process';
import { randomUUID, timingSafeEqual } from 'node:crypto';
import { access, mkdtemp, rm, writeFile, readFile } from 'node:fs/promises';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';

const PORT = Number(process.env.PORT || 3000);
const EXPECTED_KEY = process.env.BUILD_RUNNER_KEY || '';
const MAX_BODY_BYTES = 64 * 1024 * 1024;

function authorized(req) {
  if (!EXPECTED_KEY) return false;
  const header = String(req.headers.authorization || '');
  if (!header.startsWith('Bearer ')) return false;
  const provided = Buffer.from(header.slice(7));
  const expected = Buffer.from(EXPECTED_KEY);
  return provided.length === expected.length && timingSafeEqual(provided, expected);
}

function runCmd(cmd, args, cwd, extraEnv, timeoutMs) {
  return new Promise((resolve) => {
    const child = spawn(cmd, args, {
      cwd,
      env: { ...process.env, ...extraEnv },
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    let output = '';
    const append = (chunk) => {
      output += chunk.toString('utf8');
      if (output.length > 65536) output = output.slice(-65536);
    };
    child.stdout.on('data', append);
    child.stderr.on('data', append);
    const timer = setTimeout(() => {
      child.kill('SIGKILL');
    }, timeoutMs);
    child.on('close', (code) => {
      clearTimeout(timer);
      resolve({ code: code ?? 1, output });
    });
    child.on('error', (err) => {
      clearTimeout(timer);
      resolve({ code: 1, output: `${output}\n${err.message}` });
    });
  });
}

async function exists(p) {
  try {
    await access(p);
    return true;
  } catch {
    return false;
  }
}

function tailLines(text, max = 30) {
  return String(text || '')
    .split(/\r?\n/)
    .map((l) => l.trimEnd())
    .filter(Boolean)
    .slice(-max);
}

function sendJson(res, status, payload) {
  res.writeHead(status, { 'content-type': 'application/json; charset=utf-8' });
  res.end(JSON.stringify(payload));
}

const server = http.createServer(async (req, res) => {
  if (req.method === 'GET' && req.url === '/health') {
    return sendJson(res, 200, { status: 'ok' });
  }
  if (req.method !== 'POST' || req.url !== '/build') {
    return sendJson(res, 404, { ok: false, message: 'not found' });
  }
  if (!authorized(req)) {
    return sendJson(res, 401, { ok: false, message: 'unauthorized' });
  }

  const chunks = [];
  let size = 0;
  for await (const chunk of req) {
    size += chunk.length;
    if (size > MAX_BODY_BYTES) {
      return sendJson(res, 413, { ok: false, message: 'build archive too large' });
    }
    chunks.push(chunk);
  }

  let body;
  try {
    body = JSON.parse(Buffer.concat(chunks).toString('utf8'));
  } catch {
    return sendJson(res, 400, { ok: false, message: 'invalid json' });
  }

  const workRoot = await mkdtemp(path.join(os.tmpdir(), `nomi-build-${randomUUID().slice(0, 8)}-`));
  const projectDir = path.join(workRoot, 'project');
  const inTar = path.join(workRoot, 'source.tar.gz');
  const outTar = path.join(workRoot, 'artifact.tar.gz');
  const timeoutMs = Math.min(Math.max(Number(body.timeout_ms || 300000), 10000), 600000);

  try {
    await writeFile(inTar, Buffer.from(String(body.files_tar_b64 || ''), 'base64'));
    await runCmd('mkdir', ['-p', projectDir], workRoot, {}, 10000);
    const untar = await runCmd('tar', ['-xzf', inTar, '-C', projectDir], workRoot, {}, 30000);
    if (untar.code !== 0) {
      return sendJson(res, 400, { ok: false, phase: 'extract', message: 'failed to extract archive', log_tail: tailLines(untar.output) });
    }

    if (await exists(path.join(projectDir, 'package.json'))) {
      let install = await runCmd('npm', ['install', '--no-audit', '--no-fund'], projectDir, { NODE_ENV: 'development' }, timeoutMs);
      if (install.code !== 0 && install.output.includes('EBADPLATFORM')) {
        install = await runCmd('npm', ['install', '--force', '--no-audit', '--no-fund'], projectDir, { NODE_ENV: 'development' }, timeoutMs);
      }
      if (install.code !== 0) {
        return sendJson(res, 422, {
          ok: false,
          phase: 'install',
          message: `npm install exited with code ${install.code}`,
          log_tail: tailLines(install.output),
        });
      }

      const buildEnv = {
        ...(body.env && typeof body.env === 'object' ? body.env : {}),
        DEPLOY_TARGET: 'cloudflare',
        NODE_ENV: 'production',
        CI: '1',
      };
      const built = await runCmd('npm', ['run', 'build'], projectDir, buildEnv, timeoutMs);
      if (built.code !== 0) {
        return sendJson(res, 422, {
          ok: false,
          phase: 'build',
          message: `npm run build exited with code ${built.code}`,
          log_tail: tailLines(built.output),
        });
      }
    }

    const candidates = ['.svelte-kit/cloudflare', 'dist', 'build/client', 'build'];
    let chosen = null;
    for (const candidate of candidates) {
      if (await exists(path.join(projectDir, candidate))) {
        chosen = candidate;
        break;
      }
    }
    if (!chosen) {
      return sendJson(res, 422, {
        ok: false,
        phase: 'output',
        message: 'build finished without creating .svelte-kit/cloudflare, dist, or build',
        log_tail: [],
      });
    }

    const packed = await runCmd('tar', ['-czf', outTar, '-C', projectDir, chosen], workRoot, {}, 60000);
    if (packed.code !== 0) {
      return sendJson(res, 500, { ok: false, phase: 'pack', message: 'failed to archive build output', log_tail: tailLines(packed.output) });
    }
    const tarBytes = await readFile(outTar);
    return sendJson(res, 200, {
      ok: true,
      output_dir: chosen,
      artifact_tar_b64: tarBytes.toString('base64'),
      log_tail: [],
    });
  } finally {
    await rm(workRoot, { recursive: true, force: true }).catch(() => {});
  }
});

server.listen(PORT, '0.0.0.0');
"#;

#[derive(Debug, Clone, Serialize)]
pub struct ShipyardBuilderStatus {
    pub configured: bool,
    pub shipyard_available: bool,
    pub url: Option<String>,
}

fn provision_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn generate_key() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn builder_manifest() -> Value {
    json!({
        "services": [{
            "name": "builder",
            "kind": "web",
            "path": ".",
            "port": BUILDER_PORT,
            "replicas": 1,
            "env": {
                "NODE_ENV": "production",
                "PORT": BUILDER_PORT.to_string(),
                SECRET_RUNNER_KEY: { "secret": SECRET_RUNNER_KEY },
            }
        }],
        "domain": {
            "service": "builder",
            "subdomain": BUILDER_APP,
        },
        "labels": {
            "nomi.app/role": "shipyard-build-runner",
        }
    })
}

pub fn builder_source_zip() -> Result<Vec<u8>, String> {
    nomi_shipyard::bundle::zip(&[
        ("Dockerfile".to_string(), BUILDER_DOCKERFILE.as_bytes().to_vec()),
        ("server.mjs".to_string(), BUILDER_SERVER_MJS.as_bytes().to_vec()),
    ])
}

pub async fn status_view(
    pool: &PgPool,
    settings_key: &[u8; 32],
    shipyard_available: bool,
) -> Result<ShipyardBuilderStatus, String> {
    let section = config::load(pool, Some(settings_key), &config::BUILD_RUNNER)
        .await
        .map_err(|e| e.to_string())?
        .with_env(|k| std::env::var(k).ok());
    let url = section
        .get("shipyard_builder_url")
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty());
    let has_key = section
        .get("shipyard_builder_key")
        .is_some_and(|k| !k.trim().is_empty());
    Ok(ShipyardBuilderStatus {
        configured: url.is_some() && has_key,
        shipyard_available,
        url,
    })
}

async fn configured_from_db(
    pool: &PgPool,
    settings_key: &[u8; 32],
) -> Result<Option<(String, String)>, String> {
    let section = config::load(pool, Some(settings_key), &config::BUILD_RUNNER)
        .await
        .map_err(|e| e.to_string())?
        .with_env(|k| std::env::var(k).ok());
    let url = section
        .get("shipyard_builder_url")
        .map(|u| u.trim().trim_end_matches('/').to_string())
        .filter(|u| !u.is_empty());
    let key = section
        .get("shipyard_builder_key")
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty());
    Ok(url.zip(key))
}

/// Returns `(url, bearer_key)` for the Shipyard sandbox build runner, provisioning
/// `nomi-platform / nomi-build-runner` on Shipyard automatically if not yet provisioned.
pub async fn ensure_endpoint(
    pool: &PgPool,
    http: &reqwest::Client,
    shipyard: Option<&ShipyardConfig>,
    settings_key: &[u8; 32],
    actor: Option<Uuid>,
) -> Result<(String, String), String> {
    if let Some(existing) = configured_from_db(pool, settings_key).await? {
        return Ok(existing);
    }
    let _guard = provision_lock().lock().await;
    if let Some(existing) = configured_from_db(pool, settings_key).await? {
        return Ok(existing);
    }
    let shipyard = shipyard.ok_or_else(|| {
        "Shipyard isn't configured, and no shipyard_builder_url is set".to_string()
    })?;
    provision_now(pool, http, shipyard, settings_key, actor).await
}

/// Force-provisions (or updates) `nomi-platform / nomi-build-runner` on Shipyard and saves its URL
/// and secret key in `BUILD_RUNNER` configuration.
pub async fn provision_now(
    pool: &PgPool,
    http: &reqwest::Client,
    shipyard: &ShipyardConfig,
    settings_key: &[u8; 32],
    actor: Option<Uuid>,
) -> Result<(String, String), String> {
    let client = Shipyard::new(http, shipyard);
    client
        .put_org(SHARED_DEV_ORG, SHARED_DEV_ORG_NAME)
        .await
        .map_err(|e| format!("Shipyard put_org failed: {e}"))?;
    client
        .put_app(SHARED_DEV_ORG, BUILDER_APP, BUILDER_APP_NAME, false)
        .await
        .map_err(|e| format!("Shipyard put_app failed: {e}"))?;

    let runner_key = generate_key();
    client
        .set_secret(
            SHARED_DEV_ORG,
            BUILDER_APP,
            SECRET_RUNNER_KEY,
            Some(&runner_key),
            None,
        )
        .await
        .map_err(|e| format!("Shipyard set_secret failed: {e}"))?;

    let manifest = builder_manifest();
    let zip = builder_source_zip()?;
    let accepted = client
        .publish(SHARED_DEV_ORG, BUILDER_APP, BUILDER_ENV, &manifest, Some(zip))
        .await
        .map_err(|e| format!("Shipyard publish failed: {e}"))?;

    let url = wait_for_builder_publish(&client, &accepted.publish_id, accepted.url).await?;
    wait_for_health(http, &url).await?;

    let saved_by = match actor {
        Some(uid) => uid,
        None => sqlx::query_scalar::<_, Uuid>("SELECT id FROM users ORDER BY created_at ASC LIMIT 1")
            .fetch_optional(pool)
            .await
            .ok()
            .flatten()
            .unwrap_or_else(Uuid::nil),
    };

    if !saved_by.is_nil() {
        let mut changes = BTreeMap::new();
        changes.insert("shipyard_builder_url".to_string(), url.clone());
        changes.insert("shipyard_builder_key".to_string(), runner_key.clone());
        config::save(pool, settings_key, &config::BUILD_RUNNER, &changes, saved_by)
            .await
            .map_err(|e| format!("couldn't save Shipyard build runner settings: {e}"))?;
    }

    Ok((url.trim_end_matches('/').to_string(), runner_key))
}

async fn wait_for_builder_publish(
    client: &Shipyard<'_>,
    publish_id: &str,
    accepted_url: Option<String>,
) -> Result<String, String> {
    let deadline = tokio::time::Instant::now() + PUBLISH_WAIT;
    loop {
        match client
            .get_publish(SHARED_DEV_ORG, BUILDER_APP, BUILDER_ENV, publish_id)
            .await
        {
            Ok(publish) => match publish.get("status").and_then(Value::as_str).unwrap_or("running")
            {
                "succeeded" => {
                    let mut url = publish
                        .get("urls")
                        .and_then(Value::as_array)
                        .and_then(|u| u.first())
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .or_else(|| accepted_url.clone());
                    if url.is_none() {
                        url = crate::relay_backend::resolve_env_url(
                            client,
                            SHARED_DEV_ORG,
                            BUILDER_APP,
                            BUILDER_ENV,
                        )
                        .await;
                    }
                    return url.ok_or_else(|| {
                        "Shipyard gave the build runner container no public URL".to_string()
                    });
                }
                "failed" => {
                    let why = publish
                        .get("error")
                        .and_then(Value::as_str)
                        .unwrap_or("Shipyard didn't say why");
                    return Err(format!("Shipyard build runner deploy failed: {why}"));
                }
                _ => {}
            },
            Err(
                nomi_shipyard::ShipyardError::NotFound(_)
                | nomi_shipyard::ShipyardError::Unavailable(_),
            ) => {}
            Err(e) => return Err(format!("Shipyard get_publish failed: {e}")),
        }
        if tokio::time::Instant::now() >= deadline {
            return Err("Shipyard build runner container timed out while starting".to_string());
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
}

async fn wait_for_health(http: &reqwest::Client, url: &str) -> Result<(), String> {
    let health = format!("{}/health", url.trim_end_matches('/'));
    let deadline = tokio::time::Instant::now() + HEALTH_WAIT;
    loop {
        if http
            .get(&health)
            .timeout(Duration::from_secs(3))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
        {
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            return Err("Shipyard build runner container didn't pass health check".to_string());
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_manifest_and_zip_bundle_contain_dockerfile_and_server() {
        let manifest = builder_manifest();
        assert_eq!(manifest["services"][0]["name"], "builder");
        assert_eq!(manifest["services"][0]["port"], 3000);
        assert_eq!(manifest["domain"]["subdomain"], BUILDER_APP);

        let zip_bytes = builder_source_zip().unwrap();
        let files = nomi_shipyard::bundle::files_under(&zip_bytes, "").unwrap();
        let names: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        assert!(names.contains(&"Dockerfile"));
        assert!(names.contains(&"server.mjs"));
    }
}

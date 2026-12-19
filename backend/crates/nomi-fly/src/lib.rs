pub mod artifact;
pub mod boot;

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use base64::Engine;
use reqwest::header::{ACCEPT, AUTHORIZATION};
use reqwest::{Method, RequestBuilder, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub use artifact::{
    detect_entrypoint, sign_artifact_token, verify_artifact_token, FlyArtifactKind,
    FlyBuildArtifact,
};
pub use boot::BOOT_SCRIPT_MJS;

pub const DEFAULT_API_BASE: &str = "https://api.machines.dev";
pub const DEFAULT_REGION: &str = "sin";
pub const DEFAULT_RUNTIME_IMAGE: &str = "node:22-alpine";
pub const DEFAULT_MEMORY_MB: u64 = 256;
pub const DEFAULT_APP_PREFIX: &str = "nomi-app";
pub const INTERNAL_PORT: u16 = 3000;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(45);
const ERROR_PREVIEW_CHARS: usize = 240;

#[derive(Clone)]
pub struct FlyAppsConfig {
    pub api_token: String,
    pub org_slug: String,
    pub region: String,
    pub app_prefix: String,
    pub runtime_image: String,
    pub memory_mb: u64,
    pub api_base: String,
}

impl fmt::Debug for FlyAppsConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FlyAppsConfig")
            .field("api_token", &"[redacted]")
            .field("org_slug", &self.org_slug)
            .field("region", &self.region)
            .field("app_prefix", &self.app_prefix)
            .field("runtime_image", &self.runtime_image)
            .field("memory_mb", &self.memory_mb)
            .field("api_base", &self.api_base)
            .finish()
    }
}

impl FlyAppsConfig {
    pub fn new(api_token: String, org_slug: String) -> Self {
        Self {
            api_token: api_token.trim().to_string(),
            org_slug: org_slug.trim().to_string(),
            region: DEFAULT_REGION.to_string(),
            app_prefix: DEFAULT_APP_PREFIX.to_string(),
            runtime_image: DEFAULT_RUNTIME_IMAGE.to_string(),
            memory_mb: DEFAULT_MEMORY_MB,
            api_base: DEFAULT_API_BASE.to_string(),
        }
    }

    pub fn with_api_base(mut self, base: impl Into<String>) -> Self {
        self.api_base = base.into().trim_end_matches('/').to_string();
        self
    }

    pub fn with_region(mut self, region: impl Into<String>) -> Self {
        let trimmed = region.into().trim().to_string();
        if !trimmed.is_empty() {
            self.region = trimmed;
        }
        self
    }

    pub fn with_app_prefix(mut self, prefix: impl Into<String>) -> Self {
        let trimmed = prefix.into().trim().to_string();
        if !trimmed.is_empty() {
            self.app_prefix = trimmed;
        }
        self
    }

    pub fn with_runtime_image(mut self, image: impl Into<String>) -> Self {
        let trimmed = image.into().trim().to_string();
        if !trimmed.is_empty() {
            self.runtime_image = trimmed;
        }
        self
    }

    pub fn with_memory_mb(mut self, memory_mb: u64) -> Self {
        if memory_mb >= 256 {
            self.memory_mb = memory_mb;
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FlyError {
    #[error("Fly.io rejected credentials: {0}")]
    Unauthorized(String),
    #[error("Fly.io resource not found: {0}")]
    NotFound(String),
    #[error("Fly.io rejected request ({status}): {message}")]
    Rejected { status: u16, message: String },
    #[error("Fly.io unavailable: {0}")]
    Unavailable(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlyAppsList {
    #[serde(default)]
    pub total_apps: u64,
    #[serde(default)]
    pub apps: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlyMachine {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub instance_id: Option<String>,
    #[serde(default)]
    pub config: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlyCertificate {
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub issued: Option<bool>,
    #[serde(default)]
    pub dns_validation_hostname: Option<String>,
    #[serde(default)]
    pub dns_validation_target: Option<String>,
}

impl FlyCertificate {
    pub fn is_issued(&self) -> bool {
        self.issued == Some(true)
            || matches!(
                self.status.as_deref(),
                Some("issued") | Some("verified") | Some("active")
            )
    }
}

#[derive(Debug, Clone)]
pub struct FlyMachineSpec {
    pub image: String,
    pub memory_mb: u64,
    pub env: BTreeMap<String, String>,
    pub metadata: BTreeMap<String, String>,
}

pub fn build_machine_config(spec: &FlyMachineSpec) -> Value {
    let boot_b64 = base64::engine::general_purpose::STANDARD.encode(BOOT_SCRIPT_MJS.as_bytes());
    let memory_mb = spec.memory_mb.max(DEFAULT_MEMORY_MB);
    json!({
        "image": spec.image,
        "init": {
            "cmd": ["node", "/nomi-boot.mjs"],
        },
        "env": spec.env,
        "metadata": spec.metadata,
        "guest": {
            "cpu_kind": "shared",
            "cpus": 1,
            "memory_mb": memory_mb,
        },
        "files": [
            {
                "guest_path": "/nomi-boot.mjs",
                "raw_value": boot_b64,
            }
        ],
        "services": [
            {
                "protocol": "tcp",
                "internal_port": INTERNAL_PORT,
                "autostop": "stop",
                "autostart": true,
                "min_machines_running": 0,
                "ports": [
                    { "port": 80, "handlers": ["http"], "force_https": true },
                    { "port": 443, "handlers": ["http", "tls"] }
                ],
                "concurrency": {
                    "type": "requests",
                    "hard_limit": 250,
                    "soft_limit": 200
                },
                "checks": [
                    {
                        "type": "http",
                        "port": INTERNAL_PORT,
                        "method": "GET",
                        "path": "/",
                        "interval": "15s",
                        "timeout": "5s",
                        "grace_period": "20s"
                    }
                ]
            }
        ],
        "restart": {
            "policy": "on-failure",
            "max_retries": 5
        }
    })
}

pub struct FlyClient<'a> {
    http: &'a reqwest::Client,
    config: &'a FlyAppsConfig,
}

impl<'a> FlyClient<'a> {
    pub fn new(http: &'a reqwest::Client, config: &'a FlyAppsConfig) -> Self {
        Self { http, config }
    }

    fn auth_header(&self) -> String {
        if self.config.api_token.starts_with("FlyV1 ") {
            self.config.api_token.clone()
        } else {
            format!("Bearer {}", self.config.api_token)
        }
    }

    fn redact(&self, text: &str) -> String {
        let raw = self
            .config
            .api_token
            .strip_prefix("FlyV1 ")
            .unwrap_or(&self.config.api_token);
        let scrubbed = if self.config.api_token.is_empty() {
            text.to_string()
        } else {
            text.replace(&self.config.api_token, "[redacted]")
        };
        if raw.is_empty() {
            scrubbed
        } else {
            scrubbed.replace(raw, "[redacted]")
        }
    }

    fn req(&self, method: Method, path: &str) -> RequestBuilder {
        let base = self.config.api_base.trim_end_matches('/');
        self.http
            .request(method, format!("{base}{path}"))
            .header(AUTHORIZATION, self.auth_header())
            .header(ACCEPT, "application/json")
            .timeout(REQUEST_TIMEOUT)
    }

    fn map_error(&self, status: StatusCode, body: &str) -> FlyError {
        let parsed: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        let raw_msg = parsed["error"]
            .as_str()
            .or_else(|| parsed["message"].as_str())
            .unwrap_or(body);
        let message: String = self.redact(raw_msg).chars().take(ERROR_PREVIEW_CHARS).collect();
        match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => FlyError::Unauthorized(message),
            StatusCode::NOT_FOUND => FlyError::NotFound(message),
            s if s.is_server_error() => FlyError::Unavailable(message),
            _ => FlyError::Rejected {
                status: status.as_u16(),
                message,
            },
        }
    }

    async fn send_json(&self, rb: RequestBuilder) -> Result<Value, FlyError> {
        let resp = rb
            .send()
            .await
            .map_err(|e| FlyError::Unavailable(self.redact(&e.to_string())))?;
        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| FlyError::Unavailable(self.redact(&e.to_string())))?;
        if !status.is_success() {
            return Err(self.map_error(status, &text));
        }
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text)
            .map_err(|e| FlyError::Unavailable(format!("invalid Fly.io JSON: {e}")))
    }

    async fn send_empty(&self, rb: RequestBuilder, allow_not_found: bool) -> Result<(), FlyError> {
        let resp = rb
            .send()
            .await
            .map_err(|e| FlyError::Unavailable(self.redact(&e.to_string())))?;
        let status = resp.status();
        if status.is_success() || (allow_not_found && status == StatusCode::NOT_FOUND) {
            return Ok(());
        }
        let text = resp.text().await.unwrap_or_default();
        Err(self.map_error(status, &text))
    }

    pub async fn verify_access(&self) -> Result<FlyAppsList, FlyError> {
        let body = self
            .send_json(
                self.req(Method::GET, "/v1/apps")
                    .query(&[("org_slug", self.config.org_slug.as_str())]),
            )
            .await?;
        serde_json::from_value(body)
            .map_err(|e| FlyError::Unavailable(format!("invalid Fly apps list: {e}")))
    }

    pub async fn ensure_app(&self, app_name: &str) -> Result<(), FlyError> {
        let rb = self.req(Method::POST, "/v1/apps").json(&json!({
            "name": app_name,
            "org_slug": self.config.org_slug,
            "network": app_name,
        }));
        match self.send_json(rb).await {
            Ok(_) => Ok(()),
            Err(FlyError::Rejected { status: 409, .. }) => Ok(()),
            Err(FlyError::Rejected { message, .. })
                if message.to_lowercase().contains("already") =>
            {
                Ok(())
            }
            Err(err) => Err(err),
        }
    }

    pub async fn get_app(&self, app_name: &str) -> Result<Value, FlyError> {
        self.send_json(self.req(Method::GET, &format!("/v1/apps/{app_name}")))
            .await
    }

    pub async fn delete_app(&self, app_name: &str, force: bool) -> Result<(), FlyError> {
        let mut rb = self.req(Method::DELETE, &format!("/v1/apps/{app_name}"));
        if force {
            rb = rb.query(&[("force", "true")]);
        }
        self.send_empty(rb, true).await
    }

    pub async fn ensure_free_ips(&self, app_name: &str) -> Result<(), FlyError> {
        let existing = self
            .send_json(self.req(Method::GET, &format!("/v1/apps/{app_name}/ip_assignments")))
            .await?;
        let ips = existing["ips"]
            .as_array()
            .or_else(|| existing.as_array())
            .into_iter()
            .flatten();
        let mut has_v4 = false;
        let mut has_v6 = false;
        for ip in ips {
            let addr = ip["ip"].as_str().or_else(|| ip["address"].as_str()).unwrap_or("");
            if addr.contains(':') {
                has_v6 = true;
            } else if addr.contains('.') {
                has_v4 = true;
            }
        }
        if !has_v4 {
            let _ = self
                .send_json(
                    self.req(Method::POST, &format!("/v1/apps/{app_name}/ip_assignments"))
                        .json(&json!({ "type": "shared_v4" })),
                )
                .await?;
        }
        if !has_v6 {
            let _ = self
                .send_json(
                    self.req(Method::POST, &format!("/v1/apps/{app_name}/ip_assignments"))
                        .json(&json!({ "type": "v6" })),
                )
                .await?;
        }
        Ok(())
    }

    pub async fn set_secret(
        &self,
        app_name: &str,
        name: &str,
        value: &str,
    ) -> Result<Option<u64>, FlyError> {
        let resp = self
            .send_json(
                self.req(Method::POST, &format!("/v1/apps/{app_name}/secrets/{name}"))
                    .json(&json!({ "value": value })),
            )
            .await?;
        Ok(resp["version"].as_u64())
    }

    pub async fn delete_secret(&self, app_name: &str, name: &str) -> Result<(), FlyError> {
        self.send_empty(
            self.req(Method::DELETE, &format!("/v1/apps/{app_name}/secrets/{name}")),
            true,
        )
        .await
    }

    pub async fn list_machines(&self, app_name: &str) -> Result<Vec<FlyMachine>, FlyError> {
        let body = self
            .send_json(self.req(Method::GET, &format!("/v1/apps/{app_name}/machines")))
            .await?;
        serde_json::from_value(body)
            .map_err(|e| FlyError::Unavailable(format!("invalid Fly machines list: {e}")))
    }

    pub async fn get_machine(&self, app_name: &str, machine_id: &str) -> Result<FlyMachine, FlyError> {
        let body = self
            .send_json(self.req(Method::GET, &format!("/v1/apps/{app_name}/machines/{machine_id}")))
            .await?;
        serde_json::from_value(body)
            .map_err(|e| FlyError::Unavailable(format!("invalid Fly machine: {e}")))
    }

    pub async fn create_machine(
        &self,
        app_name: &str,
        region: &str,
        config: &Value,
        min_secrets_version: Option<u64>,
    ) -> Result<FlyMachine, FlyError> {
        let mut payload = json!({
            "region": region,
            "config": config,
        });
        if let Some(ver) = min_secrets_version {
            payload["min_secrets_version"] = json!(ver);
        }
        let body = self
            .send_json(
                self.req(Method::POST, &format!("/v1/apps/{app_name}/machines"))
                    .json(&payload),
            )
            .await?;
        serde_json::from_value(body)
            .map_err(|e| FlyError::Unavailable(format!("invalid Fly machine create response: {e}")))
    }

    pub async fn update_machine(
        &self,
        app_name: &str,
        machine_id: &str,
        region: &str,
        config: &Value,
        min_secrets_version: Option<u64>,
    ) -> Result<FlyMachine, FlyError> {
        let mut payload = json!({
            "region": region,
            "config": config,
        });
        if let Some(ver) = min_secrets_version {
            payload["min_secrets_version"] = json!(ver);
        }
        let body = self
            .send_json(
                self.req(Method::POST, &format!("/v1/apps/{app_name}/machines/{machine_id}"))
                    .json(&payload),
            )
            .await?;
        serde_json::from_value(body)
            .map_err(|e| FlyError::Unavailable(format!("invalid Fly machine update response: {e}")))
    }

    pub async fn start_machine(&self, app_name: &str, machine_id: &str) -> Result<(), FlyError> {
        self.send_empty(
            self.req(
                Method::POST,
                &format!("/v1/apps/{app_name}/machines/{machine_id}/start"),
            ),
            false,
        )
        .await
    }

    pub async fn stop_machine(&self, app_name: &str, machine_id: &str) -> Result<(), FlyError> {
        self.send_empty(
            self.req(
                Method::POST,
                &format!("/v1/apps/{app_name}/machines/{machine_id}/stop"),
            ),
            true,
        )
        .await
    }

    pub async fn delete_machine(
        &self,
        app_name: &str,
        machine_id: &str,
        force: bool,
    ) -> Result<(), FlyError> {
        let mut rb = self.req(
            Method::DELETE,
            &format!("/v1/apps/{app_name}/machines/{machine_id}"),
        );
        if force {
            rb = rb.query(&[("force", "true")]);
        }
        self.send_empty(rb, true).await
    }

    pub async fn wait_machine(
        &self,
        app_name: &str,
        machine_id: &str,
        state: &str,
        instance_id: Option<&str>,
        timeout_secs: u64,
    ) -> Result<(), FlyError> {
        let clamped = timeout_secs.clamp(1, 60);
        let mut query = vec![
            ("state", state.to_string()),
            ("timeout", clamped.to_string()),
        ];
        if let Some(inst) = instance_id.filter(|s| !s.is_empty()) {
            query.push(("instance_id", inst.to_string()));
        }
        let rb = self
            .req(
                Method::GET,
                &format!("/v1/apps/{app_name}/machines/{machine_id}/wait"),
            )
            .timeout(Duration::from_secs(clamped + 10))
            .query(&query);
        self.send_empty(rb, false).await
    }

    pub async fn machine_events(
        &self,
        app_name: &str,
        machine_id: &str,
    ) -> Result<Vec<Value>, FlyError> {
        let body = self
            .send_json(self.req(
                Method::GET,
                &format!("/v1/apps/{app_name}/machines/{machine_id}/events"),
            ))
            .await?;
        Ok(body.as_array().cloned().unwrap_or_default())
    }

    pub async fn ensure_acme_cert(
        &self,
        app_name: &str,
        hostname: &str,
    ) -> Result<FlyCertificate, FlyError> {
        let rb = self
            .req(Method::POST, &format!("/v1/apps/{app_name}/certificates/acme"))
            .json(&json!({ "hostname": hostname }));
        match self.send_json(rb).await {
            Ok(body) => serde_json::from_value(body)
                .map_err(|e| FlyError::Unavailable(format!("invalid Fly certificate: {e}"))),
            Err(FlyError::Rejected { status: 409, .. }) => self.get_cert(app_name, hostname).await,
            Err(err) => Err(err),
        }
    }

    pub async fn get_cert(
        &self,
        app_name: &str,
        hostname: &str,
    ) -> Result<FlyCertificate, FlyError> {
        let body = self
            .send_json(self.req(
                Method::GET,
                &format!("/v1/apps/{app_name}/certificates/{hostname}"),
            ))
            .await?;
        serde_json::from_value(body)
            .map_err(|e| FlyError::Unavailable(format!("invalid Fly certificate: {e}")))
    }

    pub async fn check_cert(
        &self,
        app_name: &str,
        hostname: &str,
    ) -> Result<FlyCertificate, FlyError> {
        let body = self
            .send_json(self.req(
                Method::POST,
                &format!("/v1/apps/{app_name}/certificates/{hostname}/check"),
            ))
            .await?;
        serde_json::from_value(body)
            .map_err(|e| FlyError::Unavailable(format!("invalid Fly certificate check: {e}")))
    }

    pub async fn delete_cert(&self, app_name: &str, hostname: &str) -> Result<(), FlyError> {
        self.send_empty(
            self.req(
                Method::DELETE,
                &format!("/v1/apps/{app_name}/certificates/{hostname}"),
            ),
            true,
        )
        .await
    }
}

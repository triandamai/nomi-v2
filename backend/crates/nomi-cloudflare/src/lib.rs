//! Cloudflare Workers for Platforms client for Nomi user-built app deployments.
//!
//! Handles Dispatch Namespace User Worker uploads (with Static Assets upload sessions and
//! encrypted `secret_text` bindings), KV routing table updates (`APP_ROUTES`), Cloudflare for SaaS
//! Custom Hostnames, and Workers GraphQL Analytics for the Monitor sheet.

pub mod artifact;

use std::collections::BTreeMap;

use base64::Engine;
use chrono::{Duration as ChronoDuration, Utc};
use reqwest::multipart::{Form, Part};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub use artifact::{AssetsRoutingMode, BuildArtifact, StaticAsset, WorkerModule};

pub const DEFAULT_API_BASE: &str = "https://api.cloudflare.com/client/v4";
pub const DEFAULT_COMPATIBILITY_DATE: &str = "2025-09-01";
pub const DEFAULT_DISPATCH_NAMESPACE: &str = "nomi-apps-prod";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudflareAppsConfig {
    pub api_base: String,
    pub account_id: String,
    pub api_token: String,
    pub dispatch_namespace: String,
    pub kv_namespace_id: Option<String>,
    pub zone_id: Option<String>,
}

impl CloudflareAppsConfig {
    pub fn new(
        account_id: impl Into<String>,
        api_token: impl Into<String>,
        dispatch_namespace: impl Into<String>,
    ) -> Self {
        Self {
            api_base: DEFAULT_API_BASE.to_string(),
            account_id: account_id.into(),
            api_token: api_token.into(),
            dispatch_namespace: dispatch_namespace.into(),
            kv_namespace_id: None,
            zone_id: None,
        }
    }

    pub fn with_api_base(mut self, api_base: impl Into<String>) -> Self {
        self.api_base = api_base.into().trim_end_matches('/').to_string();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CloudflareError {
    #[error("Cloudflare rejected request ({status}, code {code}): {message}")]
    Rejected {
        status: u16,
        code: i64,
        message: String,
    },
    #[error("Cloudflare resource not found: {0}")]
    NotFound(String),
    #[error("Cloudflare authentication failed: {0}")]
    Unauthorized(String),
    #[error("Cloudflare API unavailable: {0}")]
    Unavailable(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeployedWorker {
    pub script_name: String,
    pub id: Option<String>,
    pub etag: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomHostnameStatus {
    pub id: String,
    pub hostname: String,
    pub status: String,
    pub ssl_status: String,
    pub ownership_txt: Option<(String, String)>,
    pub ssl_txt: Option<(String, String)>,
}

impl CustomHostnameStatus {
    pub fn is_https_active(&self) -> bool {
        self.status == "active" && self.ssl_status == "active"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricsRange {
    Hour,
    Day,
    Week,
}

impl MetricsRange {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "1h" => Some(Self::Hour),
            "24h" => Some(Self::Day),
            "7d" => Some(Self::Week),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hour => "1h",
            Self::Day => "24h",
            Self::Week => "7d",
        }
    }

    pub fn step_str(self) -> &'static str {
        match self {
            Self::Hour => "1m",
            Self::Day => "5m",
            Self::Week => "1h",
        }
    }

    fn window(self) -> ChronoDuration {
        match self {
            Self::Hour => ChronoDuration::hours(1),
            Self::Day => ChronoDuration::hours(24),
            Self::Week => ChronoDuration::days(7),
        }
    }
}

pub struct CloudflareClient<'a> {
    http: &'a reqwest::Client,
    config: &'a CloudflareAppsConfig,
}

impl<'a> CloudflareClient<'a> {
    pub fn new(http: &'a reqwest::Client, config: &'a CloudflareAppsConfig) -> Self {
        Self { http, config }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.config.api_base.trim_end_matches('/'), path)
    }

    fn script_path(&self, script_name: &str) -> String {
        format!(
            "/accounts/{}/workers/dispatch/namespaces/{}/scripts/{}",
            seg(&self.config.account_id),
            seg(&self.config.dispatch_namespace),
            seg(script_name)
        )
    }

    /// Verifies that the API token, account ID, and Workers for Platforms dispatch namespace exist.
    pub async fn verify_namespace(&self) -> Result<Value, CloudflareError> {
        let path = format!(
            "/accounts/{}/workers/dispatch/namespaces/{}",
            seg(&self.config.account_id),
            seg(&self.config.dispatch_namespace)
        );
        self.send_json(reqwest::Method::GET, &path, None).await
    }

    /// Uploads static assets (if any) followed by the User Worker ES module + bindings into the
    /// configured Workers for Platforms dispatch namespace.
    ///
    /// Existing `secret_text` bindings already set on the script are preserved via
    /// `keep_bindings: ["secret_text"]`, while any explicit `secrets` supplied here (such as Relay's
    /// production `NOMI_URL` / `NOMI_ANON_KEY` / `NOMI_SERVICE_KEY`) are written directly.
    pub async fn deploy_worker(
        &self,
        script_name: &str,
        artifact: &BuildArtifact,
        secrets: &[(String, String)],
        tags: &[String],
    ) -> Result<DeployedWorker, CloudflareError> {
        let assets_jwt = if artifact.assets.is_empty() {
            None
        } else {
            self.upload_assets(script_name, &artifact.assets).await?
        };

        let mut bindings = Vec::new();
        if !artifact.assets.is_empty() {
            bindings.push(json!({
                "type": "assets",
                "name": "ASSETS",
            }));
        }
        bindings.push(json!({
            "type": "plain_text",
            "name": "NODE_ENV",
            "text": "production",
        }));

        let mut secret_map: BTreeMap<String, String> = BTreeMap::new();
        for (k, v) in secrets {
            secret_map.insert(k.clone(), v.clone());
        }
        if let Some(url) = secret_map.get("NOMI_URL").cloned() {
            secret_map.entry("PUBLIC_NOMI_URL".to_string()).or_insert(url);
        }
        if let Some(anon) = secret_map.get("NOMI_ANON_KEY").cloned() {
            secret_map.entry("PUBLIC_NOMI_KEY".to_string()).or_insert(anon);
        }
        for (name, text) in secret_map {
            bindings.push(json!({
                "type": "secret_text",
                "name": name,
                "text": text,
            }));
        }

        let mut metadata = json!({
            "main_module": artifact.main_module,
            "compatibility_date": DEFAULT_COMPATIBILITY_DATE,
            "compatibility_flags": ["nodejs_compat"],
            "placement": { "mode": "smart" },
            "keep_bindings": ["secret_text"],
            "bindings": bindings,
        });
        if !tags.is_empty() {
            metadata["tags"] = json!(tags);
        }
        if !artifact.assets.is_empty() {
            let mut assets_block = json!({
                "config": {
                    "html_handling": "auto-trailing-slash",
                    "not_found_handling": artifact.routing_mode.not_found_handling(),
                }
            });
            if let Some(jwt) = assets_jwt {
                assets_block["jwt"] = json!(jwt);
            }
            metadata["assets"] = assets_block;
        }

        let metadata_bytes = serde_json::to_vec(&metadata)
            .map_err(|e| CloudflareError::Unavailable(format!("encode worker metadata: {e}")))?;
        let metadata_part = Part::bytes(metadata_bytes)
            .file_name("metadata.json")
            .mime_str("application/json")
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;

        let main_part = Part::bytes(artifact.worker_script.clone())
            .file_name(artifact.main_module.clone())
            .mime_str("application/javascript+module")
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;

        let mut form = Form::new()
            .part("metadata", metadata_part)
            .part(artifact.main_module.clone(), main_part);

        for module in &artifact.additional_modules {
            let part = Part::bytes(module.bytes.clone())
                .file_name(module.name.clone())
                .mime_str(&module.content_type)
                .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
            form = form.part(module.name.clone(), part);
        }

        let resp = self
            .http
            .put(self.url(&self.script_path(script_name)))
            .bearer_auth(&self.config.api_token)
            .multipart(form)
            .send()
            .await
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;

        let status = resp.status().as_u16();
        let body = resp
            .text()
            .await
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
        let result = unwrap_envelope(status, &body)?;

        Ok(DeployedWorker {
            script_name: script_name.to_string(),
            id: result.get("id").and_then(Value::as_str).map(str::to_string),
            etag: result.get("etag").and_then(Value::as_str).map(str::to_string),
        })
    }

    async fn upload_assets(
        &self,
        script_name: &str,
        assets: &[StaticAsset],
    ) -> Result<Option<String>, CloudflareError> {
        let mut manifest = serde_json::Map::new();
        let mut by_hash: BTreeMap<&str, &StaticAsset> = BTreeMap::new();
        for asset in assets {
            manifest.insert(
                asset.path.clone(),
                json!({
                    "hash": asset.hash,
                    "size": asset.bytes.len(),
                }),
            );
            by_hash.insert(&asset.hash, asset);
        }

        let session_path = format!("{}/assets-upload-session", self.script_path(script_name));
        let session = self
            .send_json(
                reqwest::Method::POST,
                &session_path,
                Some(json!({ "manifest": manifest })),
            )
            .await?;

        let mut current_jwt = session
            .get("jwt")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string);

        let buckets: Vec<Vec<String>> = session
            .get("buckets")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_array)
                    .map(|b| {
                        b.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect::<Vec<String>>()
                    })
                    .filter(|b| !b.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        if buckets.is_empty() {
            return Ok(current_jwt);
        }

        let upload_jwt = current_jwt.clone().ok_or_else(|| {
            CloudflareError::Unavailable(
                "assets-upload-session returned buckets without an upload jwt".to_string(),
            )
        })?;

        let upload_url = self.url(&format!(
            "/accounts/{}/workers/assets/upload?base64=true",
            seg(&self.config.account_id)
        ));

        for bucket in buckets {
            let mut form = Form::new();
            for hash in bucket {
                let Some(asset) = by_hash.get(hash.as_str()) else {
                    continue;
                };
                let b64 = base64::engine::general_purpose::STANDARD.encode(&asset.bytes);
                let part = Part::bytes(b64.into_bytes())
                    .file_name(hash.clone())
                    .mime_str(&asset.content_type)
                    .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
                form = form.part(hash, part);
            }
            let resp = self
                .http
                .post(&upload_url)
                .bearer_auth(&upload_jwt)
                .multipart(form)
                .send()
                .await
                .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
            let status = resp.status().as_u16();
            let body = resp
                .text()
                .await
                .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
            let uploaded = unwrap_envelope(status, &body)?;
            if let Some(jwt) = uploaded
                .get("jwt")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                current_jwt = Some(jwt.to_string());
            }
        }

        Ok(current_jwt)
    }

    /// Deletes a User Worker from the dispatch namespace. Missing scripts return `Ok(())`.
    pub async fn delete_worker(&self, script_name: &str) -> Result<(), CloudflareError> {
        let path = format!("{}?force=true", self.script_path(script_name));
        match self.send_json(reqwest::Method::DELETE, &path, None).await {
            Ok(_) | Err(CloudflareError::NotFound(_)) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Sets or updates a single encrypted `secret_text` binding directly on a live User Worker.
    pub async fn put_secret(
        &self,
        script_name: &str,
        name: &str,
        value: &str,
    ) -> Result<(), CloudflareError> {
        let path = format!("{}/secrets", self.script_path(script_name));
        self.send_json(
            reqwest::Method::PUT,
            &path,
            Some(json!({
                "name": name,
                "text": value,
                "type": "secret_text",
            })),
        )
        .await
        .map(|_| ())
    }

    /// Deletes an encrypted secret binding from a live User Worker. Missing secrets return `Ok(())`.
    pub async fn delete_secret(
        &self,
        script_name: &str,
        name: &str,
    ) -> Result<(), CloudflareError> {
        let path = format!("{}/secrets/{}", self.script_path(script_name), seg(name));
        match self.send_json(reqwest::Method::DELETE, &path, None).await {
            Ok(_) | Err(CloudflareError::NotFound(_)) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Marks an app offline (`app:<slug> -> {"offline": true}`) or clears its offline flag in KV.
    pub async fn set_app_offline(&self, slug: &str, offline: bool) -> Result<(), CloudflareError> {
        let Some(kv_id) = self.config.kv_namespace_id.as_deref().filter(|s| !s.is_empty()) else {
            return Ok(());
        };
        let key = format!("app:{slug}");
        if offline {
            self.kv_put(kv_id, &key, &json!({ "offline": true })).await
        } else {
            self.kv_delete(kv_id, &key).await
        }
    }

    /// Routes `<slug>.<base domain>` to an app hosted outside Cloudflare, or says it's offline.
    /// `false` when there's no routing table to write to.
    pub async fn put_app_origin(&self, slug: &str, origin: &str, offline: bool) -> Result<bool, CloudflareError> {
        let Some(kv_id) = self.config.kv_namespace_id.as_deref().filter(|s| !s.is_empty()) else {
            return Ok(false);
        };
        let route = if offline { json!({ "origin": origin, "offline": true }) } else { json!({ "origin": origin }) };
        self.kv_put(kv_id, &format!("app:{slug}"), &route).await.map(|_| true)
    }

    /// What the router shows Nomi when it brings in a visitor of a shared development link.
    pub async fn put_preview_key(&self, environment: &str, key: &str) -> Result<bool, CloudflareError> {
        let Some(kv_id) = self.config.kv_namespace_id.as_deref().filter(|s| !s.is_empty()) else {
            return Ok(false);
        };
        self.kv_put(kv_id, &format!("previews{environment}"), &json!({ "key": key })).await.map(|_| true)
    }

    pub async fn delete_app_origin(&self, slug: &str) -> Result<(), CloudflareError> {
        self.set_app_offline(slug, false).await
    }

    /// Writes `domain:<hostname> -> {"slug": slug}` into KV `APP_ROUTES` so `cf-app-router`
    /// dispatches traffic for the custom domain to the app's User Worker.
    pub async fn put_domain_route(&self, hostname: &str, slug: &str) -> Result<(), CloudflareError> {
        let Some(kv_id) = self.config.kv_namespace_id.as_deref().filter(|s| !s.is_empty()) else {
            return Ok(());
        };
        let key = format!("domain:{}", hostname.trim().to_ascii_lowercase());
        self.kv_put(kv_id, &key, &json!({ "slug": slug })).await
    }

    /// Removes `domain:<hostname>` from KV `APP_ROUTES`.
    pub async fn delete_domain_route(&self, hostname: &str) -> Result<(), CloudflareError> {
        let Some(kv_id) = self.config.kv_namespace_id.as_deref().filter(|s| !s.is_empty()) else {
            return Ok(());
        };
        let key = format!("domain:{}", hostname.trim().to_ascii_lowercase());
        self.kv_delete(kv_id, &key).await
    }

    /// The routing table the router Worker reads, as its own settings name it. `None` when the
    /// router isn't deployed in this account.
    pub async fn router_routes(&self, router: &str) -> Result<Option<String>, CloudflareError> {
        let path = format!("/accounts/{}/workers/scripts/{}/settings", seg(&self.config.account_id), seg(router));
        let settings = match self.send_json(reqwest::Method::GET, &path, None).await {
            Ok(settings) => settings,
            Err(CloudflareError::NotFound(_)) => return Ok(None),
            Err(why) => return Err(why),
        };
        let bindings = settings["bindings"].as_array().cloned().unwrap_or_default();
        let routes = bindings.iter().find(|one| one["type"] == "kv_namespace" && one["name"] == "APP_ROUTES");
        Ok(routes.and_then(|one| one["namespace_id"].as_str()).map(str::to_string))
    }

    async fn kv_put(&self, kv_id: &str, key: &str, value: &Value) -> Result<(), CloudflareError> {
        let path = format!(
            "/accounts/{}/storage/kv/namespaces/{}/values/{}",
            seg(&self.config.account_id),
            seg(kv_id),
            seg(key)
        );
        let payload = serde_json::to_vec(value)
            .map_err(|e| CloudflareError::Unavailable(format!("encode kv value: {e}")))?;
        let resp = self
            .http
            .put(self.url(&path))
            .bearer_auth(&self.config.api_token)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(payload)
            .send()
            .await
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
        let status = resp.status().as_u16();
        let body = resp
            .text()
            .await
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
        unwrap_envelope(status, &body).map(|_| ())
    }

    async fn kv_delete(&self, kv_id: &str, key: &str) -> Result<(), CloudflareError> {
        let path = format!(
            "/accounts/{}/storage/kv/namespaces/{}/values/{}",
            seg(&self.config.account_id),
            seg(kv_id),
            seg(key)
        );
        match self.send_json(reqwest::Method::DELETE, &path, None).await {
            Ok(_) | Err(CloudflareError::NotFound(_)) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Registers or refreshes a Cloudflare for SaaS Custom Hostname when `zone_id` is configured.
    pub async fn ensure_custom_hostname(
        &self,
        hostname: &str,
    ) -> Result<Option<CustomHostnameStatus>, CloudflareError> {
        let Some(zone_id) = self.config.zone_id.as_deref().filter(|s| !s.is_empty()) else {
            return Ok(None);
        };
        let host = hostname.trim().to_ascii_lowercase();
        let list_path = format!(
            "/zones/{}/custom_hostnames?hostname={}",
            seg(zone_id),
            seg(&host)
        );
        let listed = self.send_json(reqwest::Method::GET, &list_path, None).await?;
        if let Some(existing) = listed.as_array().and_then(|arr| arr.first()) {
            return Ok(Some(parse_custom_hostname(existing, &host)));
        }

        let create_path = format!("/zones/{}/custom_hostnames", seg(zone_id));
        let created = self
            .send_json(
                reqwest::Method::POST,
                &create_path,
                Some(json!({
                    "hostname": host,
                    "ssl": {
                        "method": "txt",
                        "type": "dv",
                    }
                })),
            )
            .await?;
        Ok(Some(parse_custom_hostname(&created, &host)))
    }

    /// Deletes a Cloudflare for SaaS Custom Hostname if present on `zone_id`.
    pub async fn delete_custom_hostname(&self, hostname: &str) -> Result<(), CloudflareError> {
        let Some(zone_id) = self.config.zone_id.as_deref().filter(|s| !s.is_empty()) else {
            return Ok(());
        };
        let host = hostname.trim().to_ascii_lowercase();
        let list_path = format!(
            "/zones/{}/custom_hostnames?hostname={}",
            seg(zone_id),
            seg(&host)
        );
        let listed = self.send_json(reqwest::Method::GET, &list_path, None).await?;
        if let Some(id) = listed
            .as_array()
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("id"))
            .and_then(Value::as_str)
        {
            let del_path = format!("/zones/{}/custom_hostnames/{}", seg(zone_id), seg(id));
            match self.send_json(reqwest::Method::DELETE, &del_path, None).await {
                Ok(_) | Err(CloudflareError::NotFound(_)) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// Queries Cloudflare GraphQL Workers Analytics (`workersInvocationsAdaptive`) and returns the
    /// `{ range, step, buckets, totals, previous_totals }` envelope consumed by Nomi's Monitor sheet.
    pub async fn metrics(
        &self,
        script_name: &str,
        range: MetricsRange,
    ) -> Result<Value, CloudflareError> {
        let now = Utc::now();
        let start = now - range.window();
        let prev_start = start - range.window();

        let query = r#"
query WorkerMetrics($accountTag: string!, $scriptName: string!, $prevSince: Time!, $since: Time!, $until: Time!) {
  viewer {
    accounts(filter: { accountTag: $accountTag }) {
      current: workersInvocationsAdaptive(
        limit: 1000
        filter: { scriptName: $scriptName, datetime_geq: $since, datetime_lt: $until }
      ) {
        dimensions { datetimeFiveMinutes }
        sum { requests errors subrequests }
        quantiles { cpuTimeP50 cpuTimeP99 }
      }
      previous: workersInvocationsAdaptive(
        limit: 1000
        filter: { scriptName: $scriptName, datetime_geq: $prevSince, datetime_lt: $since }
      ) {
        sum { requests errors }
      }
    }
  }
}
"#;
        let payload = json!({
            "query": query,
            "variables": {
                "accountTag": self.config.account_id,
                "scriptName": script_name,
                "prevSince": prev_start.to_rfc3339(),
                "since": start.to_rfc3339(),
                "until": now.to_rfc3339(),
            }
        });

        let resp = self
            .http
            .post(self.url("/graphql"))
            .bearer_auth(&self.config.api_token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
        let status = resp.status().as_u16();
        let body = resp
            .text()
            .await
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
        if status == 401 || status == 403 {
            return Err(CloudflareError::Unauthorized(body));
        }
        if status >= 500 {
            return Err(CloudflareError::Unavailable(body));
        }
        let parsed: Value = serde_json::from_str(&body)
            .map_err(|e| CloudflareError::Unavailable(format!("invalid GraphQL JSON: {e}")))?;
        if let Some(err_msg) = parsed
            .get("errors")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(|e| e.get("message"))
            .and_then(Value::as_str)
        {
            return Err(CloudflareError::Rejected {
                status,
                code: 0,
                message: err_msg.to_string(),
            });
        }

        let account = parsed
            .pointer("/data/viewer/accounts/0")
            .cloned()
            .unwrap_or_else(|| json!({}));
        let current = account
            .get("current")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let previous = account
            .get("previous")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let mut total_requests: u64 = 0;
        let mut total_errors: u64 = 0;
        let mut max_p95_ms: Option<f64> = None;
        let mut buckets = Vec::with_capacity(current.len());

        for row in &current {
            let at = row
                .pointer("/dimensions/datetimeFiveMinutes")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let reqs = row
                .pointer("/sum/requests")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let errs = row
                .pointer("/sum/errors")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            // Cloudflare cpuTime quantiles are reported in microseconds; convert to ms.
            let p95_ms = row
                .pointer("/quantiles/cpuTimeP99")
                .and_then(Value::as_f64)
                .map(|us| (us / 1000.0 * 100.0).round() / 100.0);
            total_requests += reqs;
            total_errors += errs;
            if let Some(ms) = p95_ms {
                max_p95_ms = Some(max_p95_ms.map_or(ms, |prev| prev.max(ms)));
            }
            buckets.push(json!({
                "at": at,
                "requests": reqs,
                "errors": errs,
                "p95_ms": p95_ms,
            }));
        }

        let mut prev_requests: u64 = 0;
        let mut prev_errors: u64 = 0;
        for row in &previous {
            prev_requests += row
                .pointer("/sum/requests")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            prev_errors += row
                .pointer("/sum/errors")
                .and_then(Value::as_u64)
                .unwrap_or(0);
        }

        Ok(json!({
            "range": range.as_str(),
            "step": range.step_str(),
            "provider": "cloudflare",
            "buckets": buckets,
            "totals": {
                "requests": total_requests,
                "errors": total_errors,
                "p95_ms": max_p95_ms,
            },
            "previous_totals": {
                "requests": prev_requests,
                "errors": prev_errors,
            }
        }))
    }

    async fn send_json(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value, CloudflareError> {
        let mut req = self
            .http
            .request(method, self.url(path))
            .bearer_auth(&self.config.api_token);
        if let Some(payload) = body {
            req = req.json(&payload);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
        let status = resp.status().as_u16();
        let text = resp
            .text()
            .await
            .map_err(|e| CloudflareError::Unavailable(e.to_string()))?;
        unwrap_envelope(status, &text)
    }
}

fn parse_custom_hostname(val: &Value, fallback_host: &str) -> CustomHostnameStatus {
    let id = val
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let hostname = val
        .get("hostname")
        .and_then(Value::as_str)
        .unwrap_or(fallback_host)
        .to_string();
    let status = val
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("pending")
        .to_string();
    let ssl_status = val
        .pointer("/ssl/status")
        .and_then(Value::as_str)
        .unwrap_or("initializing")
        .to_string();
    let ownership_txt = match (
        val.pointer("/ownership_verification/name")
            .and_then(Value::as_str),
        val.pointer("/ownership_verification/value")
            .and_then(Value::as_str),
    ) {
        (Some(n), Some(v)) if !n.is_empty() && !v.is_empty() => {
            Some((n.to_string(), v.to_string()))
        }
        _ => None,
    };
    let ssl_txt = val
        .pointer("/ssl/validation_records/0")
        .and_then(|rec| {
            match (
                rec.get("txt_name").and_then(Value::as_str),
                rec.get("txt_value").and_then(Value::as_str),
            ) {
                (Some(n), Some(v)) if !n.is_empty() && !v.is_empty() => {
                    Some((n.to_string(), v.to_string()))
                }
                _ => None,
            }
        });
    CustomHostnameStatus {
        id,
        hostname,
        status,
        ssl_status,
        ownership_txt,
        ssl_txt,
    }
}

fn seg(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn unwrap_envelope(status: u16, raw: &str) -> Result<Value, CloudflareError> {
    if status >= 500 {
        return Err(CloudflareError::Unavailable(format!(
            "HTTP {status}: {}",
            raw.chars().take(200).collect::<String>()
        )));
    }
    let parsed: Value = match serde_json::from_str(raw) {
        Ok(val) => val,
        Err(_) if (200..300).contains(&status) => return Ok(Value::Null),
        Err(_) => {
            return Err(CloudflareError::Unavailable(format!(
                "HTTP {status}: non-JSON response"
            )))
        }
    };

    let first_err = parsed
        .get("errors")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first());
    let code = first_err
        .and_then(|e| e.get("code"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let msg = first_err
        .and_then(|e| e.get("message"))
        .and_then(Value::as_str)
        .unwrap_or_else(|| {
            parsed
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("request failed")
        })
        .to_string();

    if status == 401 || status == 403 {
        return Err(CloudflareError::Unauthorized(msg));
    }
    if status == 404 || matches!(code, 10007 | 10013 | 10054) {
        return Err(CloudflareError::NotFound(msg));
    }
    let success = parsed
        .get("success")
        .and_then(Value::as_bool)
        .unwrap_or((200..300).contains(&status));
    if !success || !(200..300).contains(&status) {
        return Err(CloudflareError::Rejected {
            status,
            code,
            message: msg,
        });
    }
    Ok(parsed.get("result").cloned().unwrap_or(Value::Null))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn test_config(base_url: &str) -> CloudflareAppsConfig {
        let mut cfg = CloudflareAppsConfig::new("acc-123", "cf-token-xyz", "nomi-apps-prod")
            .with_api_base(base_url);
        cfg.kv_namespace_id = Some("kv-999".to_string());
        cfg.zone_id = Some("zone-777".to_string());
        cfg
    }

    #[test]
    fn parses_sveltekit_astro_and_spa_artifacts_and_roundtrips_gzip_bundle() {
        // 1. SvelteKit `.svelte-kit/cloudflare` layout
        let sk_files = vec![
            (
                ".svelte-kit/cloudflare/_worker.js".to_string(),
                b"export default { fetch() { return new Response('sk'); } };".to_vec(),
            ),
            (
                ".svelte-kit/cloudflare/_app/immutable/entry.js".to_string(),
                b"console.log('entry');".to_vec(),
            ),
            (
                ".svelte-kit/cloudflare/_headers".to_string(),
                b"/*\n  X-Frame-Options: DENY".to_vec(),
            ),
        ];
        let mut sk = BuildArtifact::from_built_files("sveltekit", sk_files).unwrap();
        sk.runner_used = Some("shipyard".to_string());
        assert_eq!(sk.main_module, "_worker.js");
        assert_eq!(sk.routing_mode, AssetsRoutingMode::WorkerWithAssets);
        assert_eq!(sk.assets.len(), 1);
        assert_eq!(sk.assets[0].path, "/_app/immutable/entry.js");
        assert_eq!(sk.assets[0].hash.len(), 32);

        let packed = sk.pack().unwrap();
        let unpacked = BuildArtifact::unpack(&packed).unwrap();
        assert_eq!(unpacked, sk);

        // 2. Astro `dist/_worker.js/index.js` multi-module layout
        let astro_files = vec![
            (
                "dist/_worker.js/index.js".to_string(),
                b"import './chunk.mjs'; export default { fetch() {} };".to_vec(),
            ),
            (
                "dist/_worker.js/chunk.mjs".to_string(),
                b"export const x = 1;".to_vec(),
            ),
            (
                "dist/_worker.js/render.wasm".to_string(),
                vec![0x00, 0x61, 0x73, 0x6d],
            ),
            (
                "dist/favicon.svg".to_string(),
                b"<svg></svg>".to_vec(),
            ),
        ];
        let astro = BuildArtifact::from_built_files("astro", astro_files).unwrap();
        assert_eq!(astro.main_module, "index.js");
        assert_eq!(astro.additional_modules.len(), 2);
        assert_eq!(astro.assets.len(), 1);
        assert_eq!(astro.assets[0].path, "/favicon.svg");

        // 3. Vite React SPA layout
        let spa_files = vec![
            ("dist/index.html".to_string(), b"<h1>Hello</h1>".to_vec()),
            ("dist/assets/app.css".to_string(), b"body{}".to_vec()),
        ];
        let spa = BuildArtifact::from_built_files("react", spa_files).unwrap();
        assert_eq!(spa.routing_mode, AssetsRoutingMode::SinglePageApp);
        assert_eq!(spa.routing_mode.not_found_handling(), "single-page-application");
        assert_eq!(spa.assets.len(), 2);

        // 4. Pure static site layout
        let static_site = BuildArtifact::from_built_files(
            "static",
            vec![("index.html".to_string(), b"<p>Static</p>".to_vec())],
        )
        .unwrap();
        assert_eq!(static_site.routing_mode, AssetsRoutingMode::StaticFiles);
        assert_eq!(static_site.routing_mode.not_found_handling(), "none");

        assert!(BuildArtifact::from_built_files("static", vec![]).is_err());
    }

    #[test]
    fn envelope_maps_cloudflare_error_codes_cleanly() {
        let not_found = unwrap_envelope(
            404,
            r#"{"success":false,"errors":[{"code":10007,"message":"script not found"}]}"#,
        )
        .unwrap_err();
        assert_eq!(not_found, CloudflareError::NotFound("script not found".into()));

        let unauth = unwrap_envelope(
            403,
            r#"{"success":false,"errors":[{"code":9109,"message":"Invalid access token"}]}"#,
        )
        .unwrap_err();
        assert_eq!(unauth, CloudflareError::Unauthorized("Invalid access token".into()));

        let rejected = unwrap_envelope(
            400,
            r#"{"success":false,"errors":[{"code":10021,"message":"SyntaxError in worker"}]}"#,
        )
        .unwrap_err();
        assert_eq!(
            rejected,
            CloudflareError::Rejected {
                status: 400,
                code: 10021,
                message: "SyntaxError in worker".into()
            }
        );

        assert!(matches!(
            unwrap_envelope(502, "Bad Gateway"),
            Err(CloudflareError::Unavailable(_))
        ));
    }

    #[tokio::test]
    async fn deploys_worker_with_assets_session_secrets_and_modules() {
        let server = MockServer::start().await;
        let cfg = test_config(&server.uri());
        let http = reqwest::Client::new();
        let client = CloudflareClient::new(&http, &cfg);

        let artifact = BuildArtifact::from_built_files(
            "sveltekit",
            vec![
                (
                    ".svelte-kit/cloudflare/_worker.js".to_string(),
                    b"export default { fetch(req, env) { return env.ASSETS.fetch(req); } };"
                        .to_vec(),
                ),
                (
                    ".svelte-kit/cloudflare/index.html".to_string(),
                    b"<!doctype html><title>Kopi</title>".to_vec(),
                ),
            ],
        )
        .unwrap();
        let asset_hash = artifact.assets[0].hash.clone();

        Mock::given(method("POST"))
            .and(path(
                "/accounts/acc-123/workers/dispatch/namespaces/nomi-apps-prod/scripts/kopi-1a2b3c/assets-upload-session",
            ))
            .and(header("authorization", "Bearer cf-token-xyz"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "success": true,
                "result": {
                    "jwt": "upload-session-jwt",
                    "buckets": [[asset_hash]],
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("POST"))
            .and(path("/accounts/acc-123/workers/assets/upload"))
            .and(query_param("base64", "true"))
            .and(header("authorization", "Bearer upload-session-jwt"))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({
                "success": true,
                "result": { "jwt": "final-assets-jwt" }
            })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("PUT"))
            .and(path(
                "/accounts/acc-123/workers/dispatch/namespaces/nomi-apps-prod/scripts/kopi-1a2b3c",
            ))
            .and(header("authorization", "Bearer cf-token-xyz"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "success": true,
                "result": {
                    "id": "kopi-1a2b3c",
                    "etag": "etag-42"
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let deployed = client
            .deploy_worker(
                "kopi-1a2b3c",
                &artifact,
                &[
                    ("NOMI_URL".into(), "https://kopi-backend.relay.test".into()),
                    ("NOMI_ANON_KEY".into(), "anon-123".into()),
                ],
                &["nomi".into(), "sveltekit".into()],
            )
            .await
            .unwrap();

        assert_eq!(deployed.script_name, "kopi-1a2b3c");
        assert_eq!(deployed.etag.as_deref(), Some("etag-42"));

        let requests = server.received_requests().await.unwrap();
        let put_body = String::from_utf8_lossy(&requests[2].body);
        assert!(put_body.contains("final-assets-jwt"));
        assert!(put_body.contains("PUBLIC_NOMI_URL"));
        assert!(put_body.contains("PUBLIC_NOMI_KEY"));
        assert!(put_body.contains("keep_bindings"));
        assert!(put_body.contains("\"placement\":{\"mode\":\"smart\"}"));
    }

    #[tokio::test]
    async fn manages_worker_secrets_kv_routes_offline_and_deletion() {
        let server = MockServer::start().await;
        let cfg = test_config(&server.uri());
        let http = reqwest::Client::new();
        let client = CloudflareClient::new(&http, &cfg);

        Mock::given(method("GET"))
            .and(path(
                "/accounts/acc-123/workers/dispatch/namespaces/nomi-apps-prod",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "success": true,
                "result": { "namespace_name": "nomi-apps-prod" }
            })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("PUT"))
            .and(path(
                "/accounts/acc-123/workers/dispatch/namespaces/nomi-apps-prod/scripts/kopi-1a2b3c/secrets",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "success": true,
                "result": { "name": "STRIPE_KEY", "type": "secret_text" }
            })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("DELETE"))
            .and(path(
                "/accounts/acc-123/workers/dispatch/namespaces/nomi-apps-prod/scripts/kopi-1a2b3c/secrets/STRIPE_KEY",
            ))
            .respond_with(ResponseTemplate::new(404).set_body_json(json!({
                "success": false,
                "errors": [{ "code": 10054, "message": "secret not found" }]
            })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("PUT"))
            .and(path(
                "/accounts/acc-123/storage/kv/namespaces/kv-999/values/app%3Akopi-1a2b3c",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("DELETE"))
            .and(path(
                "/accounts/acc-123/storage/kv/namespaces/kv-999/values/app%3Akopi-1a2b3c",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("PUT"))
            .and(path(
                "/accounts/acc-123/storage/kv/namespaces/kv-999/values/domain%3Ashop.example.com",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("DELETE"))
            .and(path(
                "/accounts/acc-123/storage/kv/namespaces/kv-999/values/domain%3Ashop.example.com",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("DELETE"))
            .and(path(
                "/accounts/acc-123/workers/dispatch/namespaces/nomi-apps-prod/scripts/kopi-1a2b3c",
            ))
            .and(query_param("force", "true"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true })))
            .expect(1)
            .mount(&server)
            .await;

        client.verify_namespace().await.unwrap();
        client
            .put_secret("kopi-1a2b3c", "STRIPE_KEY", "sk_live_123")
            .await
            .unwrap();
        client
            .delete_secret("kopi-1a2b3c", "STRIPE_KEY")
            .await
            .unwrap();
        client.set_app_offline("kopi-1a2b3c", true).await.unwrap();
        client.set_app_offline("kopi-1a2b3c", false).await.unwrap();
        client
            .put_domain_route("Shop.Example.com", "kopi-1a2b3c")
            .await
            .unwrap();
        client
            .delete_domain_route("shop.example.com")
            .await
            .unwrap();
        client.delete_worker("kopi-1a2b3c").await.unwrap();
    }

    #[tokio::test]
    async fn registers_checks_and_removes_saas_custom_hostnames_and_queries_metrics() {
        let server = MockServer::start().await;
        let cfg = test_config(&server.uri());
        let http = reqwest::Client::new();
        let client = CloudflareClient::new(&http, &cfg);

        Mock::given(method("GET"))
            .and(path("/zones/zone-777/custom_hostnames"))
            .and(query_param("hostname", "shop.example.com"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "success": true,
                "result": []
            })))
            .up_to_n_times(1)
            .mount(&server)
            .await;

        Mock::given(method("POST"))
            .and(path("/zones/zone-777/custom_hostnames"))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({
                "success": true,
                "result": {
                    "id": "ch-1",
                    "hostname": "shop.example.com",
                    "status": "pending",
                    "ssl": {
                        "status": "pending_validation",
                        "validation_records": [{
                            "txt_name": "_acme-challenge.shop.example.com",
                            "txt_value": "acme-token-123"
                        }]
                    },
                    "ownership_verification": {
                        "name": "_cf-custom-hostname.shop.example.com",
                        "value": "own-token-456"
                    }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let created = client
            .ensure_custom_hostname("shop.example.com")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(created.id, "ch-1");
        assert!(!created.is_https_active());
        assert_eq!(
            created.ownership_txt,
            Some((
                "_cf-custom-hostname.shop.example.com".into(),
                "own-token-456".into()
            ))
        );
        assert_eq!(
            created.ssl_txt,
            Some((
                "_acme-challenge.shop.example.com".into(),
                "acme-token-123".into()
            ))
        );

        Mock::given(method("GET"))
            .and(path("/zones/zone-777/custom_hostnames"))
            .and(query_param("hostname", "shop.example.com"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "success": true,
                "result": [{
                    "id": "ch-1",
                    "hostname": "shop.example.com",
                    "status": "active",
                    "ssl": { "status": "active" }
                }]
            })))
            .expect(2)
            .mount(&server)
            .await;

        Mock::given(method("DELETE"))
            .and(path("/zones/zone-777/custom_hostnames/ch-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "success": true,
                "result": { "id": "ch-1" }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let active = client
            .ensure_custom_hostname("shop.example.com")
            .await
            .unwrap()
            .unwrap();
        assert!(active.is_https_active());
        client
            .delete_custom_hostname("shop.example.com")
            .await
            .unwrap();

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "viewer": {
                        "accounts": [{
                            "current": [{
                                "dimensions": { "datetimeFiveMinutes": "2026-12-16T00:05:00Z" },
                                "sum": { "requests": 120, "errors": 2, "subrequests": 10 },
                                "quantiles": { "cpuTimeP50": 1500.0, "cpuTimeP99": 4200.0 }
                            }],
                            "previous": [{
                                "sum": { "requests": 80, "errors": 1 }
                            }]
                        }]
                    }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let metrics = client
            .metrics("kopi-1a2b3c", MetricsRange::parse("24h").unwrap())
            .await
            .unwrap();
        assert_eq!(metrics["range"], "24h");
        assert_eq!(metrics["step"], "5m");
        assert_eq!(metrics["totals"]["requests"], 120);
        assert_eq!(metrics["totals"]["errors"], 2);
        assert_eq!(metrics["totals"]["p95_ms"], 4.2);
        assert_eq!(metrics["previous_totals"]["requests"], 80);
        assert_eq!(MetricsRange::parse("1h"), Some(MetricsRange::Hour));
        assert_eq!(MetricsRange::parse("7d"), Some(MetricsRange::Week));
        assert_eq!(MetricsRange::parse("30d"), None);
    }

    #[tokio::test]
    async fn an_app_hosted_elsewhere_is_routed_to_its_origin() {
        let server = MockServer::start().await;
        let mut cfg = CloudflareAppsConfig::new("acc-123", "cf-token", "ns").with_api_base(server.uri());
        let key = "/accounts/acc-123/storage/kv/namespaces/kv-999/values/app%3Akopi";
        for offline in [json!({ "origin": "https://kopi.a.run.app" }), json!({ "origin": "https://kopi.a.run.app", "offline": true })] {
            Mock::given(method("PUT")).and(path(key)).and(wiremock::matchers::body_json(offline)).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true }))).expect(1).mount(&server).await;
        }
        Mock::given(method("DELETE")).and(path(key)).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true }))).expect(1).mount(&server).await;
        let http = reqwest::Client::new();
        assert!(!CloudflareClient::new(&http, &cfg).put_app_origin("kopi", "https://kopi.a.run.app", false).await.unwrap(), "no routing table, nothing routed");
        cfg.kv_namespace_id = Some("kv-999".into());
        let client = CloudflareClient::new(&http, &cfg);
        assert!(client.put_app_origin("kopi", "https://kopi.a.run.app", false).await.unwrap());
        assert!(client.put_app_origin("kopi", "https://kopi.a.run.app", true).await.unwrap());
        client.delete_app_origin("kopi").await.unwrap();
    }
}

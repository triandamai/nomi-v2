use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine;
use chrono::{DateTime, SecondsFormat, TimeZone, Utc};
use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, RETRY_AFTER};
use reqwest::{Method, RequestBuilder, Response, StatusCode};
use serde_json::{json, Value};

use crate::boat::{check_preview_url, plain_segment, shell_quote, transport_error};
use crate::redact::redact;
use crate::{
    CheckpointInfo, CreateSpec, ExecOutput, NetworkPolicy, PreviewUrl, ProcessHandle, ProcessStatus,
    ResumeSpec, SandboxError, SandboxId, SandboxInfo, SandboxProvider, SandboxState, Size, Ttl,
};

pub const DEFAULT_API_BASE: &str = "https://api.sprites.dev";
pub const API_VERSION: &str = "2026-12-01";
pub const VERSION_HEADER: &str = "Sprites-Api-Version";
pub const DEFAULT_RATE_LIMIT_RETRY: Duration = Duration::from_secs(60);
pub const OUT_OF_CAPACITY_RETRY: Duration = Duration::from_secs(120);
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// A cold sprite boots before `/start` answers, and may repair its disk first.
pub const START_TIMEOUT: Duration = Duration::from_secs(120);
pub const EXEC_NETWORK_SLACK: Duration = Duration::from_secs(15);
pub const UPLOAD_TIMEOUT: Duration = Duration::from_secs(300);
pub const EXTRACT_TIMEOUT: Duration = Duration::from_secs(120);
pub const MIN_IDLE_MS: u64 = 60_000;
pub const MAX_IDLE_MS: u64 = 3_600_000;
pub const MIN_EXEC_MS: u64 = 1_000;
pub const MAX_EXEC_MS: u64 = 600_000;
/// Who commands run as. Fly writes uploaded files as root, and the image's own user can't change them.
const EXEC_USER: &str = "root";
pub const MAX_LABELS: usize = 64;
pub const MAX_NAME_LEN: usize = 64;
pub const MAX_FS_CHUNK_BYTES: usize = 15 * 1024 * 1024;
pub const LIST_PAGE_SIZE: u32 = 100;
pub const CHECKPOINT_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_CHECKPOINT_ID_LEN: usize = 128;
const MAX_CHECKPOINT_COMMENT_BYTES: usize = 512;
const ERROR_BODY_PREVIEW_CHARS: usize = 200;

#[derive(Clone)]
pub struct FlySpritesConfig {
    pub base_url: String,
    pub api_token: String,
    pub image: Option<String>,
}

impl fmt::Debug for FlySpritesConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FlySpritesConfig")
            .field("base_url", &self.base_url)
            .field("api_token", &"[redacted]")
            .field("image", &self.image)
            .finish()
    }
}

pub struct FlySpritesProvider {
    config: FlySpritesConfig,
    client: reqwest::Client,
}

impl fmt::Debug for FlySpritesProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FlySpritesProvider")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

fn is_loopback(url: &reqwest::Url) -> bool {
    url.host_str() == Some("127.0.0.1")
}

impl FlySpritesProvider {
    pub fn new(config: FlySpritesConfig, client: reqwest::Client) -> Self {
        let trimmed_base = config.base_url.trim().trim_end_matches('/');
        let base_url = trimmed_base
            .strip_suffix("/v1")
            .unwrap_or(trimmed_base)
            .trim_end_matches('/')
            .to_string();
        let trimmed_token = config.api_token.trim();
        let api_token = trimmed_token
            .strip_prefix("Bearer ")
            .map(str::trim)
            .unwrap_or(trimmed_token)
            .to_string();
        Self {
            config: FlySpritesConfig {
                base_url,
                api_token,
                image: config.image.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
            },
            client,
        }
    }

    fn auth_header(&self) -> String {
        if self.config.api_token.starts_with("FlyV1 ") {
            self.config.api_token.clone()
        } else {
            format!("Bearer {}", self.config.api_token)
        }
    }

    /// Authorization for a private Sprite service URL, which accepts the raw Sprites token as a
    /// bearer token rather than the Fly API's `FlyV1` scheme.
    pub fn preview_auth_header(&self) -> Result<reqwest::header::HeaderValue, SandboxError> {
        let token = self.config.api_token.strip_prefix("FlyV1 ").unwrap_or(&self.config.api_token);
        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| SandboxError::Refused("Sprites preview authorization is invalid".to_string()))
    }

    /// Verify the Sprite's saved private preview URL before any server-side use. A provider whose
    /// own API is on this machine (a local fake) may also serve previews from this machine.
    pub fn validate_preview_url(&self, preview_url: &str) -> Result<(), SandboxError> {
        let base = reqwest::Url::parse(preview_url)
            .map_err(|_| SandboxError::Refused("Sprites preview address is invalid".to_string()))?;
        if is_loopback(&base) && reqwest::Url::parse(&self.config.base_url).is_ok_and(|api| is_loopback(&api)) {
            return Ok(());
        }
        let host = base.host_str().unwrap_or_default();
        if base.scheme() != "https"
            || !host.ends_with(".sprites.app")
            || base.port().is_some()
            || !base.username().is_empty()
            || base.password().is_some()
        {
            return Err(SandboxError::Refused(
                "Sprites preview address is outside the provider domain".to_string(),
            ));
        }
        Ok(())
    }

    /// Build a request to the Sprite's private preview service. The saved URL is provider output,
    /// but validating its host here prevents a damaged database row from turning this proxy into
    /// an arbitrary authenticated fetch.
    pub fn preview_request(
        &self,
        preview_url: &str,
        method: Method,
        path_and_query: &str,
        headers: reqwest::header::HeaderMap,
        body: reqwest::Body,
    ) -> Result<RequestBuilder, SandboxError> {
        self.validate_preview_url(preview_url)?;
        let base = reqwest::Url::parse(preview_url)
            .map_err(|_| SandboxError::Refused("Sprites preview address is invalid".to_string()))?;
        if !path_and_query.starts_with('/') || path_and_query.starts_with("//") {
            return Err(SandboxError::Refused("Sprites preview path is invalid".to_string()));
        }
        let target = base
            .join(path_and_query)
            .map_err(|_| SandboxError::Refused("Sprites preview path is invalid".to_string()))?;
        if target.origin() != base.origin() {
            return Err(SandboxError::Refused("Sprites preview target is invalid".to_string()));
        }
        Ok(self
            .client
            .request(method, target)
            .headers(headers)
            .header(AUTHORIZATION, self.preview_auth_header()?)
            .body(body))
    }

    fn req(&self, method: Method, path: &str) -> RequestBuilder {
        self.client
            .request(method, format!("{}{path}", self.config.base_url))
            .header(AUTHORIZATION, self.auth_header())
            .header(VERSION_HEADER, API_VERSION)
            .header(ACCEPT, "application/json")
            .timeout(REQUEST_TIMEOUT)
    }

    fn scrub(&self, err: SandboxError) -> SandboxError {
        let raw_token = self
            .config
            .api_token
            .strip_prefix("FlyV1 ")
            .unwrap_or(&self.config.api_token);
        let clean = |m: String| redact(&redact(&m, &self.config.api_token), raw_token);
        match err {
            SandboxError::Refused(m) => SandboxError::Refused(clean(m)),
            SandboxError::Unavailable(m) => SandboxError::Unavailable(clean(m)),
            SandboxError::Other(m) => SandboxError::Other(clean(m)),
            other => other,
        }
    }

    async fn send_json(&self, rb: RequestBuilder) -> Result<Value, SandboxError> {
        let resp = rb.send().await.map_err(|e| self.scrub(transport_error(e)))?;
        let status = resp.status();
        let retry_after = parse_retry_after(&resp);
        let text = resp.text().await.map_err(|e| self.scrub(transport_error(e)))?;
        if !status.is_success() {
            return Err(self.scrub(map_http_error(status, retry_after, &text)));
        }
        let frames = parse_sprites_frames(&text);
        if let Some(err_frame) = frames.iter().find(|f| f["type"].as_str() == Some("error")) {
            return Err(self.scrub(map_error_frame(err_frame, retry_after)));
        }
        if let Some(last) = frames.into_iter().rev().find(|f| {
            f.get("name").is_some()
                || f.get("id").is_some()
                || f.get("data").is_some()
                || f.get("sprites").is_some()
                || f.get("url").is_some()
                || f.get("keep_awake_until_ms").is_some()
                || f.get("keep_awake_until").is_some()
                || f.get("status").is_some()
                || f.get("ok").is_some()
        }) {
            return Ok(last);
        }
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text)
            .map_err(|e| self.scrub(SandboxError::Other(format!("unreadable Sprites response: {e}"))))
    }

    async fn send_raw_write(&self, id: &SandboxId, path: &str, bytes: Vec<u8>) -> Result<(), SandboxError> {
        let rb = self
            .req(Method::PUT, &sprite_path(id, "/fs/write")?)
            .query(&[
                ("path", path),
                ("mkdirParents", "true"),
                ("mode", "0644"),
            ])
            .header(CONTENT_TYPE, "application/octet-stream")
            .timeout(UPLOAD_TIMEOUT)
            .body(bytes);
        self.send_json(rb).await.map(|_| ())
    }

    fn create_body(&self, name: &str, spec: &CreateSpec, start: bool) -> Value {
        let (max_cpus, max_ram_gb) = size_resources(spec.size);
        let mut config = json!({
            "auto_idle": false,
            "ephemeral_disk": false,
            "idle_timeout_ms": ttl_ms(spec.ttl).clamp(MIN_IDLE_MS, MAX_IDLE_MS),
            "max_cpus": max_cpus,
            "max_ram_gb": max_ram_gb,
        });
        if let Some(image) = &self.config.image {
            config["image_url"] = Value::String(image.clone());
        }
        json!({
            "name": name,
            "labels": encode_labels(&spec.labels),
            "start": start,
            "url_settings": { "auth": "sprite", "private_access": "org_users" },
            "config": config,
        })
    }

    async fn create_sprite(
        &self,
        spec: &CreateSpec,
        start: bool,
    ) -> Result<(SandboxInfo, bool), SandboxError> {
        let name = sprite_name_from_key(&spec.idempotency_key);
        let rb = self
            .req(Method::POST, "/v1/sprites")
            .json(&self.create_body(&name, spec, start));
        let resp = rb
            .send()
            .await
            .map_err(|e| self.scrub(transport_error(e)))?;
        let status = resp.status();
        let retry_after = parse_retry_after(&resp);
        let text = resp
            .text()
            .await
            .map_err(|e| self.scrub(transport_error(e)))?;
        if status == StatusCode::CONFLICT {
            return self.get(&SandboxId(name)).await.map(|info| (info, false));
        }
        if !status.is_success() {
            return Err(self.scrub(map_http_error(status, retry_after, &text)));
        }
        let frames = parse_sprites_frames(&text);
        if let Some(err_frame) = frames
            .iter()
            .find(|frame| frame["type"].as_str() == Some("error"))
        {
            return Err(self.scrub(map_error_frame(err_frame, retry_after)));
        }
        let sprite = frames
            .into_iter()
            .rev()
            .find(|frame| frame.get("name").is_some() || frame.get("id").is_some())
            .ok_or_else(|| {
                SandboxError::Other("Sprites create returned no sprite payload".to_string())
            })?;
        parse_sprite(&sprite).map(|info| (info, true))
    }

    async fn send_progress(
        &self,
        rb: RequestBuilder,
        operation: &str,
    ) -> Result<Vec<Value>, SandboxError> {
        let resp = rb
            .timeout(CHECKPOINT_TIMEOUT)
            .send()
            .await
            .map_err(|error| self.scrub(transport_error(error)))?;
        let status = resp.status();
        let retry_after = parse_retry_after(&resp);
        let text = resp
            .text()
            .await
            .map_err(|error| self.scrub(transport_error(error)))?;
        if !status.is_success() {
            return Err(self.scrub(map_http_error(status, retry_after, &text)));
        }
        let frames = parse_sprites_frames(&text);
        if let Some(error_frame) = frames
            .iter()
            .find(|frame| frame["type"].as_str() == Some("error"))
        {
            return Err(self.scrub(map_error_frame(error_frame, retry_after)));
        }
        if !frames
            .iter()
            .any(|frame| frame["type"].as_str() == Some("complete"))
        {
            return Err(SandboxError::Other(format!(
                "Sprites {operation} returned without a completion frame"
            )));
        }
        Ok(frames)
    }

    async fn get_checkpoint(
        &self,
        id: &SandboxId,
        checkpoint_id: &str,
    ) -> Result<CheckpointInfo, SandboxError> {
        let path = checkpoint_path(id, checkpoint_id, "")?;
        let body = self.send_json(self.req(Method::GET, &path)).await?;
        let returned_id = body["id"].as_str().ok_or_else(|| {
            SandboxError::Other("Sprites checkpoint response had no id".to_string())
        })?;
        if returned_id != checkpoint_id {
            return Err(SandboxError::Other(
                "Sprites returned a different checkpoint id".to_string(),
            ));
        }
        Ok(CheckpointInfo {
            id: returned_id.to_string(),
            comment: body["comment"].as_str().map(str::to_string),
        })
    }
}

pub fn sprite_name_from_key(key: &str) -> String {
    let lower = key.to_ascii_lowercase();
    let mut sanitized = String::with_capacity(lower.len());
    let mut prev_dash = false;
    for ch in lower.chars() {
        let mapped = if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '-' {
            ch
        } else {
            '-'
        };
        if mapped == '-' && prev_dash {
            continue;
        }
        prev_dash = mapped == '-';
        sanitized.push(mapped);
    }
    let trimmed = sanitized.trim_matches(|c| c == '-' || c == '.' || c == '_');
    if trimmed.is_empty() {
        let hash = fnv1a_64(key.as_bytes());
        return format!("nomi-{hash:016x}");
    }
    let mut candidate = if trimmed.starts_with("nomi-") {
        trimmed.to_string()
    } else {
        format!("nomi-{trimmed}")
    };
    while candidate.contains("--") {
        candidate = candidate.replace("--", "-");
    }
    if candidate.len() > MAX_NAME_LEN {
        candidate.truncate(MAX_NAME_LEN);
    }
    let final_name = candidate
        .trim_end_matches(|c| c == '-' || c == '.' || c == '_')
        .to_string();
    if final_name.is_empty() {
        let hash = fnv1a_64(key.as_bytes());
        format!("nomi-{hash:016x}")
    } else {
        final_name
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn size_resources(size: Size) -> (u32, u32) {
    match size {
        Size::Small => (2, 2),
        Size::Default => (4, 4),
        Size::Large => (8, 8),
    }
}

fn ttl_ms(ttl: Ttl) -> u64 {
    match ttl {
        Ttl::Never | Ttl::ProviderDefault => MAX_IDLE_MS,
        Ttl::Seconds(secs) => secs.saturating_mul(1000),
    }
}

fn sanitize_label_part(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || lower.is_ascii_digit() {
            out.push(lower);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn encode_labels(labels: &BTreeMap<String, String>) -> Vec<String> {
    labels
        .iter()
        .take(MAX_LABELS)
        .filter_map(|(k, v)| {
            let key = sanitize_label_part(k);
            let val = sanitize_label_part(v);
            if key.is_empty() || val.is_empty() {
                None
            } else {
                Some(format!("{key}:{val}"))
            }
        })
        .collect()
}

fn decode_labels(value: &Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    match value {
        Value::Array(items) => {
            for item in items {
                if let Some(entry) = item.as_str() {
                    if let Some((k, v)) = entry.split_once(':').or_else(|| entry.split_once('=')) {
                        out.insert(k.to_string(), v.to_string());
                    }
                }
            }
        }
        Value::Object(map) => {
            for (k, v) in map {
                if let Some(val) = v.as_str() {
                    out.insert(k.clone(), val.to_string());
                }
            }
        }
        _ => {}
    }
    out
}

fn map_state(status: &str) -> SandboxState {
    match status {
        "running" => SandboxState::Running,
        "warm" | "warm_stopped" | "cold" | "stopped" | "suspended" | "paused" => SandboxState::Stopped,
        "creating" | "starting" | "booting" | "repairing" | "resuming" | "waiting_for_image" => SandboxState::Starting,
        "stopping" | "suspending" | "deleting" => SandboxState::Stopping,
        "deleted" => SandboxState::Gone,
        "error" | "failed" => SandboxState::Error,
        _ => SandboxState::Error,
    }
}

fn parse_sprite(v: &Value) -> Result<SandboxInfo, SandboxError> {
    let name = v["name"]
        .as_str()
        .or_else(|| v["id"].as_str())
        .ok_or_else(|| SandboxError::Other("Sprites response had no sprite name".to_string()))?;
    Ok(SandboxInfo {
        id: SandboxId(name.to_string()),
        state: map_state(v["status"].as_str().unwrap_or("")),
        labels: decode_labels(&v["labels"]),
    })
}

fn sprite_path(id: &SandboxId, rest: &str) -> Result<String, SandboxError> {
    if !plain_segment(&id.0) {
        return Err(SandboxError::Refused("not a valid sprite name".to_string()));
    }
    Ok(format!("/v1/sprites/{}{rest}", id.0))
}

fn checkpoint_path(
    id: &SandboxId,
    checkpoint_id: &str,
    rest: &str,
) -> Result<String, SandboxError> {
    validate_checkpoint_id(checkpoint_id)?;
    sprite_path(id, &format!("/checkpoints/{checkpoint_id}{rest}"))
}

fn validate_checkpoint_id(checkpoint_id: &str) -> Result<(), SandboxError> {
    let bytes = checkpoint_id.as_bytes();
    if bytes.is_empty()
        || bytes.len() > MAX_CHECKPOINT_ID_LEN
        || !bytes[0].is_ascii_alphanumeric()
        || !bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b':' | b'-'))
    {
        return Err(SandboxError::Refused(
            "not a valid Sprites checkpoint id".to_string(),
        ));
    }
    Ok(())
}

fn validate_network_policy(policy: &NetworkPolicy) -> Result<(), SandboxError> {
    if policy.rules.is_empty() {
        return Err(SandboxError::Refused(
            "network policy must contain at least one egress rule".to_string(),
        ));
    }
    for rule in &policy.rules {
        let action = rule.get("action").and_then(Value::as_str);
        let has_selector = ["domain", "address", "include"].iter().any(|key| {
            rule.get(*key)
                .and_then(Value::as_str)
                .is_some_and(|value| !value.is_empty())
        });
        let allows_all = matches!(action, None | Some("allow"))
            && (rule["domain"].as_str() == Some("*")
                || matches!(rule["address"].as_str(), Some("0.0.0.0/0" | "::/0")));
        if !rule.is_object()
            || !matches!(action, None | Some("allow"))
            || !has_selector
            || allows_all
        {
            return Err(SandboxError::Refused(
                "network policy rules support only allow destinations and must be restricted"
                    .to_string(),
            ));
        }
    }
    Ok(())
}

fn normalize_network_policy(policy: &NetworkPolicy) -> NetworkPolicy {
    NetworkPolicy {
        rules: policy
            .rules
            .iter()
            .map(|rule| {
                let mut normalized = rule.clone();
                if let Some(fields) = normalized.as_object_mut() {
                    fields.remove("action");
                    // Domain rules cover HTTP/HTTPS without protocol or port; address rules keep both.
                    if !fields.contains_key("address") {
                        fields.remove("protocol");
                        fields.remove("port");
                    }
                }
                normalized
            })
            .collect(),
    }
}

fn encode_network_policy(policy: &NetworkPolicy) -> NetworkPolicy {
    let normalized = normalize_network_policy(policy);
    NetworkPolicy {
        rules: normalized
            .rules
            .into_iter()
            .map(|mut rule| {
                if let Some(fields) = rule.as_object_mut() {
                    if fields.contains_key("domain") && !fields.contains_key("action") {
                        fields.insert("action".to_string(), Value::String("allow".to_string()));
                    }
                }
                rule
            })
            .collect(),
    }
}

fn proc_id(handle: &ProcessHandle) -> Result<&str, SandboxError> {
    if plain_segment(&handle.process_id) {
        Ok(&handle.process_id)
    } else {
        Err(SandboxError::Refused("not a valid process id".to_string()))
    }
}

fn parse_retry_after(resp: &Response) -> Option<Duration> {
    resp.headers()
        .get(RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map(Duration::from_secs)
}

fn parse_sprites_frames(text: &str) -> Vec<Value> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if let Ok(single) = serde_json::from_str::<Value>(trimmed) {
        return vec![single];
    }
    trimmed
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                None
            } else {
                serde_json::from_str::<Value>(line).ok()
            }
        })
        .collect()
}

fn is_snake_code(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn extract_errors_field(v: &Value) -> Option<String> {
    if let Some(items) = v["errors"].as_array() {
        let joined: Vec<&str> = items.iter().filter_map(|e| e.as_str()).collect();
        if !joined.is_empty() {
            return Some(joined.join("\n"));
        }
    }
    if let Some(map) = v["errors"].as_object() {
        let joined: Vec<String> = map
            .iter()
            .filter_map(|(field, msgs)| {
                let list: Vec<&str> = msgs.as_array()?.iter().filter_map(|m| m.as_str()).collect();
                (!list.is_empty()).then(|| format!("{field}: {}", list.join(", ")))
            })
            .collect();
        if !joined.is_empty() {
            return Some(joined.join("\n"));
        }
    }
    None
}

fn extract_error_code_and_message(v: &Value, raw: &str) -> (String, String) {
    let err_obj = v.get("error").filter(|e| e.is_object()).unwrap_or(v);
    let mut code = err_obj["code"].as_str().unwrap_or("").to_string();
    let error_str = v["error"].as_str();
    let rule_key_detail = match (v["rule"].as_u64(), v["key"].as_str()) {
        (Some(rule), Some(key)) => Some(format!("rule {rule} has unknown key {key}")),
        (Some(rule), None) => Some(format!("rule {rule}")),
        _ => None,
    };
    let explicit_message = err_obj["message"]
        .as_str()
        .or_else(|| v["message"].as_str())
        .or_else(|| err_obj["detail"].as_str())
        .or_else(|| v["detail"].as_str())
        .map(str::to_string)
        .or(rule_key_detail)
        .or_else(|| extract_errors_field(v));

    if code.is_empty() {
        if let Some(err) = error_str {
            if is_snake_code(err) && explicit_message.is_some() {
                code = err.to_string();
            }
        }
    }

    let message = explicit_message
        .or_else(|| error_str.map(str::to_string))
        .or_else(|| v["title"].as_str().map(str::to_string))
        .unwrap_or_else(|| raw.chars().take(ERROR_BODY_PREVIEW_CHARS).collect());
    (code, message)
}

fn map_error_frame(v: &Value, retry_after: Option<Duration>) -> SandboxError {
    let (code, message) = extract_error_code_and_message(v, "");
    let detail = if code.is_empty() {
        message
    } else {
        format!("{code}: {message}")
    };
    match code.as_str() {
        "sprite_not_found" | "not_found" => SandboxError::NotFound,
        "billing_required" | "payment_required" => SandboxError::BillingRequired,
        "org_limit_exceeded" | "concurrent_sprite_limit_exceeded" | "out_of_capacity" => {
            SandboxError::OutOfCapacity {
                retry_after: retry_after.unwrap_or(OUT_OF_CAPACITY_RETRY),
            }
        }
        "rate_limited" | "sprite_creation_rate_limited" => SandboxError::RateLimited {
            retry_after: retry_after.unwrap_or(DEFAULT_RATE_LIMIT_RETRY),
        },
        "unauthorized" | "forbidden" => SandboxError::Refused(detail),
        _ => SandboxError::Unavailable(detail),
    }
}

fn map_http_error(status: StatusCode, retry_after: Option<Duration>, raw: &str) -> SandboxError {
    let parsed: Value = serde_json::from_str(raw).unwrap_or(Value::Null);
    let (code, message) = extract_error_code_and_message(&parsed, raw);
    let detail = if code.is_empty() {
        format!("{} {message}", status.as_u16())
    } else {
        format!("{} {code}: {message}", status.as_u16())
    };
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => SandboxError::Refused(detail),
        StatusCode::PAYMENT_REQUIRED => SandboxError::BillingRequired,
        StatusCode::NOT_FOUND => SandboxError::NotFound,
        StatusCode::TOO_MANY_REQUESTS => {
            if matches!(
                code.as_str(),
                "org_limit_exceeded" | "concurrent_sprite_limit_exceeded" | "out_of_capacity"
            ) {
                SandboxError::OutOfCapacity {
                    retry_after: retry_after.unwrap_or(OUT_OF_CAPACITY_RETRY),
                }
            } else {
                SandboxError::RateLimited {
                    retry_after: retry_after.unwrap_or(DEFAULT_RATE_LIMIT_RETRY),
                }
            }
        }
        StatusCode::SERVICE_UNAVAILABLE | StatusCode::INSUFFICIENT_STORAGE => {
            SandboxError::Unavailable(detail)
        }
        s if s.is_server_error() => SandboxError::Unavailable(detail),
        s if s.is_client_error() => SandboxError::Refused(detail),
        _ => SandboxError::Other(detail),
    }
}

fn parse_exec_output(frames: &[Value]) -> Result<ExecOutput, Option<SandboxError>> {
    let mut stdout = String::new();
    let mut stderr = String::new();
    let mut exit_code: Option<i32> = None;
    let mut timed_out = false;
    let mut error_frame: Option<&Value> = None;

    for frame in frames {
        let kind = frame["type"].as_str().unwrap_or("");
        match kind {
            "stdout" => {
                if let Some(chunk) = frame["data"].as_str().or_else(|| frame["stdout"].as_str()) {
                    stdout.push_str(chunk);
                }
            }
            "stderr" => {
                if let Some(chunk) = frame["data"].as_str().or_else(|| frame["stderr"].as_str()) {
                    stderr.push_str(chunk);
                }
            }
            "exec" => {
                if let Some(s) = frame["stdout"].as_str() {
                    stdout.push_str(s);
                }
                if let Some(s) = frame["stderr"].as_str() {
                    stderr.push_str(s);
                }
                exit_code = frame["exit_status"]
                    .as_i64()
                    .or_else(|| frame["exit_code"].as_i64())
                    .map(|c| c as i32)
                    .or(exit_code);
            }
            "error" => {
                let (code, _) = extract_error_code_and_message(frame, "");
                if code == "exec_timeout" {
                    timed_out = true;
                } else {
                    error_frame = Some(frame);
                }
            }
            _ => {
                if frame.get("exit_status").is_some() || frame.get("exit_code").is_some() {
                    if let Some(s) = frame["stdout"].as_str() {
                        stdout.push_str(s);
                    }
                    if let Some(s) = frame["stderr"].as_str() {
                        stderr.push_str(s);
                    }
                    exit_code = frame["exit_status"]
                        .as_i64()
                        .or_else(|| frame["exit_code"].as_i64())
                        .map(|c| c as i32);
                }
            }
        }
    }

    if let Some(frame) = error_frame {
        return Err(Some(map_error_frame(frame, None)));
    }
    if timed_out {
        return Ok(ExecOutput {
            exit_code: None,
            stdout,
            stderr,
        });
    }
    Ok(ExecOutput {
        exit_code: exit_code.or(Some(0)),
        stdout,
        stderr,
    })
}

fn format_keep_awake_until(resp: &Value) -> Option<String> {
    if let Some(ms) = resp["keep_awake_until_ms"].as_i64() {
        return Utc
            .timestamp_millis_opt(ms)
            .single()
            .map(|dt| dt.to_rfc3339_opts(SecondsFormat::Secs, true));
    }
    resp["keep_awake_until"]
        .as_str()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc).to_rfc3339_opts(SecondsFormat::Secs, true))
}

#[async_trait]
impl SandboxProvider for FlySpritesProvider {
    async fn create(&self, spec: CreateSpec) -> Result<SandboxInfo, SandboxError> {
        self.create_sprite(&spec, true).await.map(|(info, _)| info)
    }

    async fn create_with_network_policy(
        &self,
        spec: CreateSpec,
        policy: NetworkPolicy,
    ) -> Result<SandboxInfo, SandboxError> {
        validate_network_policy(&policy)?;
        let policy = normalize_network_policy(&policy);
        let (mut info, created) = self.create_sprite(&spec, false).await?;
        let current_policy = if created {
            None
        } else {
            Some(match self.get_network_policy(&info.id).await {
                Ok(policy) => policy,
                Err(SandboxError::NotFound) => NetworkPolicy { rules: Vec::new() },
                Err(error) => return Err(error),
            })
        };
        let policy_changed = current_policy.as_ref() != Some(&policy);

        if info.state == SandboxState::Running && (created || policy_changed) {
            self.stop(&info.id, false).await?;
            info.state = SandboxState::Stopped;
        }
        if policy_changed {
            self.set_network_policy(&info.id, policy).await?;
        }
        if info.state != SandboxState::Running {
            info = self.resume(&info.id, ResumeSpec { ttl: spec.ttl }).await?;
        }
        Ok(info)
    }

    async fn get(&self, id: &SandboxId) -> Result<SandboxInfo, SandboxError> {
        let body = self.send_json(self.req(Method::GET, &sprite_path(id, "")?)).await?;
        parse_sprite(&body)
    }

    async fn resume(&self, id: &SandboxId, _spec: ResumeSpec) -> Result<SandboxInfo, SandboxError> {
        let body = self
            .send_json(self.req(Method::POST, &sprite_path(id, "/start")?).timeout(START_TIMEOUT).json(&json!({})))
            .await?;
        if body.get("name").is_some() || body.get("id").is_some() {
            parse_sprite(&body)
        } else {
            Ok(SandboxInfo {
                id: id.clone(),
                state: SandboxState::Running,
                labels: BTreeMap::new(),
            })
        }
    }

    async fn extend_auto_stop(&self, id: &SandboxId, ttl: Ttl) -> Result<Option<String>, SandboxError> {
        let duration_ms = ttl_ms(ttl).clamp(MIN_EXEC_MS, MAX_IDLE_MS);
        let body = self
            .send_json(
                self.req(Method::POST, &sprite_path(id, "/keep-awake")?)
                    .json(&json!({ "duration_ms": duration_ms })),
            )
            .await?;
        Ok(format_keep_awake_until(&body))
    }

    async fn stop(&self, id: &SandboxId, force: bool) -> Result<(), SandboxError> {
        self.send_json(
            self.req(Method::POST, &sprite_path(id, "/stop")?)
                .json(&json!({ "cold": false, "force": force })),
        )
        .await
        .map(|_| ())
    }

    async fn delete(&self, id: &SandboxId) -> Result<(), SandboxError> {
        let rb = self.req(Method::DELETE, &sprite_path(id, "")?);
        let resp = rb.send().await.map_err(|e| self.scrub(transport_error(e)))?;
        if resp.status() == StatusCode::NOT_FOUND || resp.status().is_success() {
            return Ok(());
        }
        let status = resp.status();
        let retry_after = parse_retry_after(&resp);
        let text = resp.text().await.map_err(|e| self.scrub(transport_error(e)))?;
        Err(self.scrub(map_http_error(status, retry_after, &text)))
    }

    async fn list(&self) -> Result<Vec<SandboxInfo>, SandboxError> {
        let mut out = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let mut rb = self
                .req(Method::GET, "/v1/sprites")
                .query(&[("max_results", LIST_PAGE_SIZE.to_string())]);
            if let Some(tok) = &token {
                rb = rb.query(&[("continuation_token", tok)]);
            }
            let body = self.send_json(rb).await?;
            let items = body["data"]
                .as_array()
                .or_else(|| body["sprites"].as_array())
                .into_iter()
                .flatten();
            for item in items {
                out.push(parse_sprite(item)?);
            }
            let has_more = body["has_more"].as_bool().unwrap_or(false);
            match (has_more, body["next_continuation_token"].as_str()) {
                (true, Some(next)) if !next.is_empty() && token.as_deref() != Some(next) => {
                    token = Some(next.to_string());
                }
                _ => return Ok(out),
            }
        }
    }

    async fn exec(
        &self,
        id: &SandboxId,
        command: &str,
        timeout: Duration,
    ) -> Result<ExecOutput, SandboxError> {
        let timeout_ms = (timeout.as_millis() as u64).clamp(MIN_EXEC_MS, MAX_EXEC_MS);
        let rb = self
            .req(Method::POST, &sprite_path(id, "/exec")?)
            .timeout(Duration::from_millis(timeout_ms) + EXEC_NETWORK_SLACK)
            .json(&json!({
                "command": command,
                "user": EXEC_USER,
                "timeout_ms": timeout_ms,
                "stream": false,
            }));
        let resp = rb.send().await.map_err(|e| self.scrub(transport_error(e)))?;
        let status = resp.status();
        let retry_after = parse_retry_after(&resp);
        let text = resp.text().await.map_err(|e| self.scrub(transport_error(e)))?;
        if !status.is_success() {
            return Err(self.scrub(map_http_error(status, retry_after, &text)));
        }
        let frames = parse_sprites_frames(&text);
        match parse_exec_output(&frames) {
            Ok(out) => Ok(out),
            Err(Some(err)) => Err(self.scrub(err)),
            Err(None) => Err(SandboxError::Other("Sprites exec failed".to_string())),
        }
    }

    async fn exec_detached(
        &self,
        id: &SandboxId,
        command: &str,
    ) -> Result<ProcessHandle, SandboxError> {
        let handle = format!("nomi-{}", fnv1a_64(format!("{command}:{}", Utc::now().timestamp_nanos_opt().unwrap_or(0)).as_bytes()));
        let dir = format!("/tmp/nomi-proc/{handle}");
        let cmd_b64 = base64::engine::general_purpose::STANDARD.encode(command.as_bytes());
        let script = format!(
            "mkdir -p {dir} && printf '%s' {cmd_b64} | base64 -d > {dir}/run.sh && \
             chmod +x {dir}/run.sh || exit 1; \
             setsid nohup sh -c 'sh {dir}/run.sh > {dir}/stdout 2> {dir}/stderr; echo $? > {dir}/exit' </dev/null >/dev/null 2>&1 & \
             echo $! > {dir}/pid && echo {handle}",
            dir = shell_quote(&dir),
            cmd_b64 = shell_quote(&cmd_b64),
            handle = shell_quote(&handle),
        );
        let out = self.exec(id, &script, Duration::from_secs(30)).await?;
        if out.exit_code != Some(0) {
            return Err(self.scrub(SandboxError::Other(format!(
                "failed to launch detached command: {}",
                out.stderr.trim()
            ))));
        }
        Ok(ProcessHandle { process_id: handle })
    }

    async fn process_status(
        &self,
        id: &SandboxId,
        handle: &ProcessHandle,
        stdout_from: u64,
        stderr_from: u64,
    ) -> Result<ProcessStatus, SandboxError> {
        let pid_name = proc_id(handle)?;
        let dir = format!("/tmp/nomi-proc/{pid_name}");
        let out_start = stdout_from.saturating_add(1);
        let err_start = stderr_from.saturating_add(1);
        let script = format!(
            "DIR={dir}; [ -d \"$DIR\" ] || {{ echo NOMI_PROC_MISSING; exit 0; }}; \
             RUNNING=0; \
             if [ -f \"$DIR/pid\" ]; then PID=$(cat \"$DIR/pid\"); if [ -n \"$PID\" ] && kill -0 \"$PID\" 2>/dev/null; then RUNNING=1; fi; fi; \
             EXIT=''; [ -f \"$DIR/exit\" ] && EXIT=$(cat \"$DIR/exit\"); \
             OUT_LEN=$( [ -f \"$DIR/stdout\" ] && wc -c < \"$DIR/stdout\" | tr -d ' ' || echo 0 ); \
             ERR_LEN=$( [ -f \"$DIR/stderr\" ] && wc -c < \"$DIR/stderr\" | tr -d ' ' || echo 0 ); \
             OUT_B64=$( [ -f \"$DIR/stdout\" ] && tail -c +{out_start} \"$DIR/stdout\" | base64 | tr -d '\\n\\r ' || echo '' ); \
             ERR_B64=$( [ -f \"$DIR/stderr\" ] && tail -c +{err_start} \"$DIR/stderr\" | base64 | tr -d '\\n\\r ' || echo '' ); \
             printf 'RUNNING=%s\\nEXIT=%s\\nOUT_LEN=%s\\nERR_LEN=%s\\nOUT_B64=%s\\nERR_B64=%s\\n' \"$RUNNING\" \"$EXIT\" \"$OUT_LEN\" \"$ERR_LEN\" \"$OUT_B64\" \"$ERR_B64\"",
            dir = shell_quote(&dir),
        );
        let out = self.exec(id, &script, Duration::from_secs(30)).await?;
        if out.stdout.contains("NOMI_PROC_MISSING") {
            return Err(SandboxError::NotFound);
        }
        let mut running = false;
        let mut exit_code: Option<i32> = None;
        let mut out_len: u64 = stdout_from;
        let mut err_len: u64 = stderr_from;
        let mut out_b64 = String::new();
        let mut err_b64 = String::new();
        for line in out.stdout.lines() {
            if let Some(v) = line.strip_prefix("RUNNING=") {
                running = v.trim() == "1";
            } else if let Some(v) = line.strip_prefix("EXIT=") {
                exit_code = v.trim().parse::<i32>().ok();
            } else if let Some(v) = line.strip_prefix("OUT_LEN=") {
                out_len = v.trim().parse::<u64>().unwrap_or(out_len);
            } else if let Some(v) = line.strip_prefix("ERR_LEN=") {
                err_len = v.trim().parse::<u64>().unwrap_or(err_len);
            } else if let Some(v) = line.strip_prefix("OUT_B64=") {
                out_b64 = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("ERR_B64=") {
                err_b64 = v.trim().to_string();
            }
        }
        let decode = |s: &str| {
            base64::engine::general_purpose::STANDARD
                .decode(s.as_bytes())
                .map(|b| String::from_utf8_lossy(&b).to_string())
                .unwrap_or_default()
        };
        Ok(ProcessStatus {
            running,
            exit_code,
            stdout: decode(&out_b64),
            stderr: decode(&err_b64),
            stdout_next: out_len,
            stderr_next: err_len,
        })
    }

    async fn kill_process(&self, id: &SandboxId, handle: &ProcessHandle) -> Result<(), SandboxError> {
        let pid_name = proc_id(handle)?;
        let dir = format!("/tmp/nomi-proc/{pid_name}");
        let script = format!(
            "DIR={dir}; if [ -f \"$DIR/pid\" ]; then PID=$(cat \"$DIR/pid\"); \
             kill -TERM \"-$PID\" 2>/dev/null || true; sleep 0.2; kill -KILL \"-$PID\" 2>/dev/null || true; fi",
            dir = shell_quote(&dir),
        );
        self.exec(id, &script, Duration::from_secs(15)).await.map(|_| ())
    }

    async fn write_file(&self, id: &SandboxId, path: &str, bytes: &[u8]) -> Result<(), SandboxError> {
        self.send_raw_write(id, path, bytes.to_vec()).await
    }

    async fn delete_file(&self, id: &SandboxId, path: &str) -> Result<(), SandboxError> {
        let command = format!("rm -rf {}", shell_quote(path));
        let out = self.exec(id, &command, Duration::from_secs(30)).await?;
        match out.exit_code {
            Some(0) => Ok(()),
            _ => Err(self.scrub(SandboxError::Other(format!(
                "deleting file failed: {}",
                out.stderr.trim()
            )))),
        }
    }

    async fn upload_archive(
        &self,
        id: &SandboxId,
        dest_dir: &str,
        tar_gz: Vec<u8>,
    ) -> Result<(), SandboxError> {
        let nonce = Utc::now().timestamp_nanos_opt().unwrap_or(0);
        let staging = format!("/tmp/nomi-upload-{nonce}.tar.gz");
        if tar_gz.len() <= MAX_FS_CHUNK_BYTES {
            self.send_raw_write(id, &staging, tar_gz).await?;
        } else {
            let mut parts = Vec::new();
            for (idx, chunk) in tar_gz.chunks(MAX_FS_CHUNK_BYTES).enumerate() {
                let part_path = format!("{staging}.part.{idx:04}");
                self.send_raw_write(id, &part_path, chunk.to_vec()).await?;
                parts.push(shell_quote(&part_path));
            }
            let join_cmd = format!(
                "cat {} > {staging} && rm -f {}",
                parts.join(" "),
                parts.join(" "),
                staging = shell_quote(&staging),
            );
            let joined = self.exec(id, &join_cmd, EXTRACT_TIMEOUT).await?;
            if joined.exit_code != Some(0) {
                return Err(self.scrub(SandboxError::Other(format!(
                    "joining uploaded archive failed: {}",
                    joined.stderr.trim()
                ))));
            }
        }
        let dest = shell_quote(dest_dir);
        let tmp = shell_quote(&staging);
        let extract = format!(
            "mkdir -p {dest} && tar --no-same-owner --no-same-permissions -xzf {tmp} -C {dest}; rc=$?; rm -f {tmp}; exit $rc"
        );
        let out = self.exec(id, &extract, EXTRACT_TIMEOUT).await?;
        match out.exit_code {
            Some(0) => Ok(()),
            _ => Err(self.scrub(SandboxError::Other(format!(
                "unpacking the archive failed: {}",
                out.stderr.trim()
            )))),
        }
    }

    async fn usage(&self, id: &SandboxId) -> Result<Option<Duration>, SandboxError> {
        let rb = self.req(Method::GET, &sprite_path(id, "/usage")?);
        let resp = match rb.send().await {
            Ok(r) => r,
            Err(_) => return Ok(None),
        };
        if resp.status() == StatusCode::NOT_FOUND || !resp.status().is_success() {
            return Ok(None);
        }
        let Ok(body) = resp.json::<Value>().await else {
            return Ok(None);
        };
        let secs = body["seconds"]
            .as_f64()
            .or_else(|| body["cpu_seconds"].as_f64())
            .filter(|v| v.is_finite() && *v >= 0.0);
        Ok(secs.map(Duration::from_secs_f64))
    }

    async fn expose_port(&self, id: &SandboxId, port: u16) -> Result<PreviewUrl, SandboxError> {
        self.send_json(
            self.req(Method::PUT, &sprite_path(id, "/services/http")?)
                .json(&json!({ "endpoint": { "port": port, "protocol": "http" } })),
        )
        .await?;
        let updated = self
            .send_json(
                self.req(Method::PUT, &sprite_path(id, "")?)
                    .json(&json!({
                        "url_settings": { "auth": "sprite", "private_access": "org_users" }
                    })),
            )
            .await?;
        let url = match updated["url"].as_str() {
            Some(u) if !u.is_empty() => u.to_string(),
            _ => {
                let info = self.send_json(self.req(Method::GET, &sprite_path(id, "")?)).await?;
                info["url"]
                    .as_str()
                    .ok_or_else(|| SandboxError::Other("Sprites response had no url".to_string()))?
                    .to_string()
            }
        };
        check_preview_url(&url)?;
        Ok(PreviewUrl { url })
    }

    async fn create_checkpoint(
        &self,
        id: &SandboxId,
        checkpoint_id: &str,
        comment: Option<&str>,
    ) -> Result<CheckpointInfo, SandboxError> {
        validate_checkpoint_id(checkpoint_id)?;
        if comment.is_some_and(|comment| comment.len() > MAX_CHECKPOINT_COMMENT_BYTES) {
            return Err(SandboxError::Refused(
                "Sprites checkpoint comment exceeds 512 UTF-8 bytes".to_string(),
            ));
        }
        let path = sprite_path(id, "/checkpoint")?;
        let mut body = json!({ "id": checkpoint_id });
        if let Some(comment) = comment {
            body["comment"] = Value::String(comment.to_string());
        }
        let response = self
            .req(Method::POST, &path)
            .json(&body)
            .timeout(CHECKPOINT_TIMEOUT)
            .send()
            .await
            .map_err(|error| self.scrub(transport_error(error)))?;
        let status = response.status();
        let retry_after = parse_retry_after(&response);
        let text = response
            .text()
            .await
            .map_err(|error| self.scrub(transport_error(error)))?;
        if !status.is_success() {
            let parsed = serde_json::from_str::<Value>(&text).unwrap_or(Value::Null);
            let (code, _) = extract_error_code_and_message(&parsed, &text);
            if status == StatusCode::CONFLICT && code == "checkpoint_already_exists" {
                return self.get_checkpoint(id, checkpoint_id).await;
            }
            return Err(self.scrub(map_http_error(status, retry_after, &text)));
        }
        let frames = parse_sprites_frames(&text);
        if let Some(error_frame) = frames
            .iter()
            .find(|frame| frame["type"].as_str() == Some("error"))
        {
            let (code, _) = extract_error_code_and_message(error_frame, "");
            if code == "checkpoint_already_exists" {
                return self.get_checkpoint(id, checkpoint_id).await;
            }
            return Err(self.scrub(map_error_frame(error_frame, retry_after)));
        }
        if !frames
            .iter()
            .any(|frame| frame["type"].as_str() == Some("complete"))
        {
            return Err(SandboxError::Other(
                "Sprites checkpoint returned without a completion frame".to_string(),
            ));
        }
        Ok(CheckpointInfo {
            id: checkpoint_id.to_string(),
            comment: comment.map(str::to_string),
        })
    }

    async fn restore_checkpoint(
        &self,
        id: &SandboxId,
        checkpoint_id: &str,
    ) -> Result<(), SandboxError> {
        let path = checkpoint_path(id, checkpoint_id, "/restore")?;
        self.send_progress(self.req(Method::POST, &path), "checkpoint restore")
            .await
            .map(|_| ())
    }

    async fn get_network_policy(&self, id: &SandboxId) -> Result<NetworkPolicy, SandboxError> {
        let path = sprite_path(id, "/policy/network")?;
        let body = self.send_json(self.req(Method::GET, &path)).await?;
        let rules = body["rules"].as_array().cloned().ok_or_else(|| {
            SandboxError::Other("Sprites network policy response had no rules".to_string())
        })?;
        Ok(normalize_network_policy(&NetworkPolicy { rules }))
    }

    async fn set_network_policy(
        &self,
        id: &SandboxId,
        policy: NetworkPolicy,
    ) -> Result<(), SandboxError> {
        validate_network_policy(&policy)?;
        let policy = encode_network_policy(&policy);
        let path = sprite_path(id, "/policy/network")?;
        self.send_json(
            self.req(Method::POST, &path)
                .json(&json!({ "rules": policy.rules })),
        )
        .await
        .map(|_| ())
    }
}

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::{DateTime, SecondsFormat, Utc};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, USER_AGENT};
use reqwest::multipart::{Form, Part};
use reqwest::{Method, RequestBuilder, Response, StatusCode};
use serde_json::{json, Value};

use crate::boat::{check_preview_url, plain_segment, shell_quote, transport_error};
use crate::redact::redact;
use crate::{
    CreateSpec, ExecOutput, PreviewUrl, ProcessHandle, ProcessStatus, ResumeSpec, SandboxError,
    SandboxId, SandboxInfo, SandboxProvider, SandboxState, Size, Ttl,
};

pub const DEFAULT_API_BASE: &str = "https://api.nirvanalabs.io/v1";
pub const DEFAULT_IMAGE: &str = "node:22-bookworm";
pub const EXECD_PORT: u16 = 44772;
pub const CLIENT_USER_AGENT: &str = "nomi-sandbox/0.1";
pub const VM_EXTENSION: &str = "nirvana.sandbox_vm_id";
pub const IDEMPOTENCY_LABEL: &str = "nomi-idempotency-key";
pub const KEEP_ALIVE_ENTRYPOINT: &[&str] = &["tail", "-f", "/dev/null"];
pub const MIN_TIMEOUT_SECS: u64 = 60;
pub const PROVIDER_DEFAULT_TIMEOUT_SECS: u64 = 60 * 60;
pub const MAX_SANDBOX_LIFETIME: Duration = Duration::from_secs(23 * 60 * 60);
pub const PREVIEW_ENDPOINT_LIFETIME: Duration = Duration::from_secs(24 * 60 * 60 - 5 * 60);
pub const EXECD_ENDPOINT_LIFETIME: Duration = Duration::from_secs(60 * 60);
pub const EXECD_ENDPOINT_REFRESH_MARGIN: Duration = Duration::from_secs(5 * 60);
pub const MAX_EXEC_TIMEOUT: Duration = Duration::from_secs(600);
pub const MIN_EXEC_TIMEOUT: Duration = Duration::from_secs(1);
pub const EXEC_NETWORK_SLACK: Duration = Duration::from_secs(15);
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
pub const UPLOAD_TIMEOUT: Duration = Duration::from_secs(300);
pub const EXTRACT_TIMEOUT: Duration = Duration::from_secs(120);
pub const DELETE_FILE_TIMEOUT: Duration = Duration::from_secs(30);
pub const DEFAULT_RATE_LIMIT_RETRY: Duration = Duration::from_secs(60);
pub const MAX_WRITE_BYTES: usize = 5 * 1024 * 1024;
pub const LIST_PAGE_SIZE: u32 = 100;
pub const ARCHIVE_STAGING_PATH: &str = "/tmp/nomi-upload.tar.gz";
pub const FILE_MODE: u32 = 644;
pub const DIRECTORY_MODE: u32 = 755;
const TAIL_CURSOR_HEADER: &str = "EXECD-COMMANDS-TAIL-CURSOR";
const ERROR_BODY_PREVIEW_CHARS: usize = 200;
const SSE_DATA_PREFIX: &str = "data:";
const HTTPS_PREFIX: &str = "https://";
const SCHEME_SEPARATOR: &str = "://";

#[derive(Clone)]
pub struct NirvanaConfig {
    pub base_url: String,
    pub api_key: String,
    pub sandbox_vm_id: String,
    pub image: String,
}

impl fmt::Debug for NirvanaConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NirvanaConfig")
            .field("base_url", &self.base_url)
            .field("api_key", &"[redacted]")
            .field("sandbox_vm_id", &self.sandbox_vm_id)
            .field("image", &self.image)
            .finish()
    }
}

#[derive(Clone)]
struct Endpoint {
    base: String,
    headers: HeaderMap,
    fresh_until: Instant,
}

pub struct NirvanaProvider {
    config: NirvanaConfig,
    client: reqwest::Client,
    execd: Mutex<HashMap<SandboxId, Endpoint>>,
}

impl fmt::Debug for NirvanaProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NirvanaProvider").field("config", &self.config).finish_non_exhaustive()
    }
}

impl NirvanaProvider {
    pub fn new(config: NirvanaConfig, client: reqwest::Client) -> Self {
        Self {
            config: NirvanaConfig {
                base_url: config.base_url.trim_end_matches('/').to_string(),
                ..config
            },
            client,
            execd: Mutex::new(HashMap::new()),
        }
    }

    fn req(&self, method: Method, path: &str) -> RequestBuilder {
        self.client
            .request(method, format!("{}{path}", self.config.base_url))
            .bearer_auth(&self.config.api_key)
            .header(USER_AGENT, CLIENT_USER_AGENT)
            .timeout(REQUEST_TIMEOUT)
    }

    fn scrub(&self, err: SandboxError) -> SandboxError {
        let clean = |m: String| redact(&m, &self.config.api_key);
        match err {
            SandboxError::Refused(m) => SandboxError::Refused(clean(m)),
            SandboxError::Unavailable(m) => SandboxError::Unavailable(clean(m)),
            SandboxError::Other(m) => SandboxError::Other(clean(m)),
            other => other,
        }
    }

    async fn send(&self, rb: RequestBuilder) -> Result<Value, SandboxError> {
        let resp = self.respond(rb).await?;
        let bytes = resp.bytes().await.map_err(|e| self.scrub(transport_error(e)))?;
        if bytes.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_slice(&bytes)
            .map_err(|e| SandboxError::Other(format!("unreadable response: {e}")))
    }

    async fn respond(&self, rb: RequestBuilder) -> Result<Response, SandboxError> {
        let resp = rb.send().await.map_err(|e| self.scrub(transport_error(e)))?;
        if resp.status().is_success() {
            return Ok(resp);
        }
        Err(self.scrub(error_from_response(resp).await))
    }

    async fn endpoint(&self, id: &SandboxId, port: u16, lifetime: Duration) -> Result<Endpoint, SandboxError> {
        let expires = (Utc::now() + lifetime).timestamp();
        let rb = self
            .req(Method::GET, &sandbox_path(id, &format!("/endpoints/{port}"))?)
            .query(&[("expires", expires)]);
        let body = self.send(rb).await?;
        let raw = body["endpoint"]
            .as_str()
            .ok_or_else(|| SandboxError::Other("endpoint response had no endpoint".to_string()))?;
        let mut headers = HeaderMap::new();
        for (name, value) in body["headers"].as_object().into_iter().flatten() {
            let name = HeaderName::from_bytes(name.as_bytes())
                .map_err(|_| SandboxError::Other("endpoint response had a bad header name".to_string()))?;
            let value = value
                .as_str()
                .and_then(|v| HeaderValue::from_str(v).ok())
                .ok_or_else(|| SandboxError::Other("endpoint response had a bad header value".to_string()))?;
            headers.insert(name, value);
        }
        Ok(Endpoint {
            base: https_base(raw),
            headers,
            fresh_until: Instant::now() + lifetime.saturating_sub(EXECD_ENDPOINT_REFRESH_MARGIN),
        })
    }

    async fn execd(&self, id: &SandboxId) -> Result<Endpoint, SandboxError> {
        if let Some(found) = self.cached_execd(id) {
            return Ok(found);
        }
        let fresh = self.endpoint(id, EXECD_PORT, EXECD_ENDPOINT_LIFETIME).await?;
        self.execd_cache().insert(id.clone(), fresh.clone());
        Ok(fresh)
    }

    fn cached_execd(&self, id: &SandboxId) -> Option<Endpoint> {
        self.execd_cache().get(id).filter(|e| e.fresh_until > Instant::now()).cloned()
    }

    fn execd_cache(&self) -> std::sync::MutexGuard<'_, HashMap<SandboxId, Endpoint>> {
        self.execd.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn forget_execd(&self, id: &SandboxId) {
        self.execd_cache().remove(id);
    }

    async fn execd_req(&self, id: &SandboxId, method: Method, path: &str) -> Result<RequestBuilder, SandboxError> {
        let endpoint = self.execd(id).await?;
        Ok(self
            .client
            .request(method, format!("{}{path}", endpoint.base))
            .headers(endpoint.headers)
            .header(USER_AGENT, CLIENT_USER_AGENT)
            .timeout(REQUEST_TIMEOUT))
    }

    async fn run_command(&self, id: &SandboxId, body: Value, wait: Duration) -> Result<CommandEvents, SandboxError> {
        let rb = self.execd_req(id, Method::POST, "/command").await?.timeout(wait).json(&body);
        let resp = self.respond(rb).await?;
        let text = resp.text().await.map_err(|e| self.scrub(transport_error(e)))?;
        Ok(CommandEvents::parse(&text))
    }

    async fn find_by_idempotency_key(&self, key: &str) -> Result<Option<SandboxInfo>, SandboxError> {
        Ok(self
            .list()
            .await?
            .into_iter()
            .find(|s| s.labels.get(IDEMPOTENCY_LABEL).map(String::as_str) == Some(key)))
    }

    async fn ensure_parent(&self, id: &SandboxId, path: &str) -> Result<(), SandboxError> {
        let Some(parent) = parent_dir(path) else { return Ok(()) };
        let rb = self
            .execd_req(id, Method::POST, "/directories")
            .await?
            .json(&json!({ parent: { "mode": DIRECTORY_MODE } }));
        self.send(rb).await.map(|_| ())
    }

    async fn upload(&self, id: &SandboxId, path: &str, bytes: Vec<u8>, timeout: Duration) -> Result<(), SandboxError> {
        self.ensure_parent(id, path).await?;
        let metadata = Part::text(json!({ "path": path, "mode": FILE_MODE }).to_string())
            .file_name("metadata")
            .mime_str("application/json")
            .map_err(|e| SandboxError::Other(e.to_string()))?;
        let file = Part::bytes(bytes)
            .file_name(file_name(path))
            .mime_str("application/octet-stream")
            .map_err(|e| SandboxError::Other(e.to_string()))?;
        let form = Form::new().part("metadata", metadata).part("file", file);
        let rb = self.execd_req(id, Method::POST, "/files/upload").await?.timeout(timeout).multipart(form);
        self.respond(rb).await.map(|_| ())
    }

    fn create_body(&self, spec: &CreateSpec) -> Value {
        let mut metadata = spec.labels.clone();
        metadata.insert(IDEMPOTENCY_LABEL.to_string(), spec.idempotency_key.clone());
        let mut body = json!({
            "image": { "uri": self.config.image },
            "entrypoint": KEEP_ALIVE_ENTRYPOINT,
            "resourceLimits": resource_limits(spec.size),
            "metadata": metadata,
            "extensions": { VM_EXTENSION: self.config.sandbox_vm_id },
        });
        body["timeout"] = json!(timeout_secs(spec.ttl));
        body
    }
}

fn resource_limits(size: Size) -> Value {
    let (cpu, memory) = match size {
        Size::Small => ("500m", "1Gi"),
        Size::Default => ("1", "2Gi"),
        Size::Large => ("2", "4Gi"),
    };
    json!({ "cpu": cpu, "memory": memory })
}

fn timeout_secs(ttl: Ttl) -> u64 {
    let secs = match ttl {
        Ttl::Never => MAX_SANDBOX_LIFETIME.as_secs(),
        Ttl::ProviderDefault => PROVIDER_DEFAULT_TIMEOUT_SECS,
        Ttl::Seconds(secs) => secs,
    };
    secs.clamp(MIN_TIMEOUT_SECS, MAX_SANDBOX_LIFETIME.as_secs())
}

fn https_base(raw: &str) -> String {
    let trimmed = raw.trim_end_matches('/');
    if trimmed.contains(SCHEME_SEPARATOR) {
        trimmed.to_string()
    } else {
        format!("{HTTPS_PREFIX}{trimmed}")
    }
}

fn parent_dir(path: &str) -> Option<&str> {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(0) | None => None,
        Some(at) => Some(&trimmed[..at]),
    }
}

fn file_name(path: &str) -> String {
    path.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or("file").to_string()
}

fn sandbox_path(id: &SandboxId, rest: &str) -> Result<String, SandboxError> {
    if !plain_segment(&id.0) {
        return Err(SandboxError::Refused("not a valid sandbox id".to_string()));
    }
    Ok(format!("/sandboxes/{}{rest}", id.0))
}

fn command_id(handle: &ProcessHandle) -> Result<&str, SandboxError> {
    if plain_segment(&handle.process_id) {
        Ok(&handle.process_id)
    } else {
        Err(SandboxError::Refused("not a valid process id".to_string()))
    }
}

fn exec_timeout(timeout: Duration) -> Duration {
    timeout.clamp(MIN_EXEC_TIMEOUT, MAX_EXEC_TIMEOUT)
}

fn map_state(state: &str) -> SandboxState {
    match state {
        "Pending" => SandboxState::Starting,
        "Running" => SandboxState::Running,
        "Pausing" | "Stopping" => SandboxState::Stopping,
        "Paused" => SandboxState::Stopped,
        "Terminated" => SandboxState::Gone,
        _ => SandboxState::Error,
    }
}

fn parse_sandbox(v: &Value) -> Result<SandboxInfo, SandboxError> {
    let id = v["id"]
        .as_str()
        .ok_or_else(|| SandboxError::Other("response had no sandbox id".to_string()))?;
    Ok(SandboxInfo {
        id: SandboxId(id.to_string()),
        state: map_state(v["status"]["state"].as_str().unwrap_or("")),
        labels: v["metadata"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(k, val)| val.as_str().map(|val| (k.clone(), val.to_string())))
            .collect::<BTreeMap<_, _>>(),
    })
}

fn on_vm(v: &Value, vm_id: &str) -> bool {
    v["extensions"][VM_EXTENSION].as_str() == Some(vm_id)
}

fn rfc3339(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Secs, true)
}

async fn error_from_response(resp: Response) -> SandboxError {
    let status = resp.status();
    let retry_after = resp
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map(Duration::from_secs);
    let text = resp.text().await.unwrap_or_default();
    let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    map_error(status, &body, retry_after, &text)
}

fn map_error(status: StatusCode, body: &Value, retry_after: Option<Duration>, raw: &str) -> SandboxError {
    let code = body["code"].as_str().or_else(|| body["type"].as_str()).unwrap_or("");
    let message = body["message"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| raw.chars().take(ERROR_BODY_PREVIEW_CHARS).collect());
    let detail = if code.is_empty() {
        format!("{} {message}", status.as_u16())
    } else {
        format!("{} {code}: {message}", status.as_u16())
    };
    match status {
        StatusCode::TOO_MANY_REQUESTS => SandboxError::RateLimited {
            retry_after: retry_after.unwrap_or(DEFAULT_RATE_LIMIT_RETRY),
        },
        StatusCode::PAYMENT_REQUIRED => SandboxError::BillingRequired,
        StatusCode::NOT_FOUND => SandboxError::NotFound,
        StatusCode::CONFLICT => SandboxError::Unavailable(detail),
        s if s.is_server_error() => SandboxError::Unavailable(detail),
        s if s.is_client_error() => SandboxError::Refused(detail),
        _ => SandboxError::Other(detail),
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct CommandEvents {
    id: Option<String>,
    stdout: String,
    stderr: String,
    completed: bool,
    error_exit: Option<i32>,
    errored: bool,
}

impl CommandEvents {
    fn parse(stream: &str) -> Self {
        let mut out = Self::default();
        for line in stream.lines() {
            let payload = line.strip_prefix(SSE_DATA_PREFIX).map(str::trim_start).unwrap_or(line);
            let Ok(event) = serde_json::from_str::<Value>(payload) else { continue };
            let text = event["text"].as_str().unwrap_or_default();
            match event["type"].as_str().unwrap_or_default() {
                "init" => out.id = Some(text.to_string()).filter(|t| !t.is_empty()),
                "stdout" => out.stdout.push_str(text),
                "stderr" => out.stderr.push_str(text),
                "execution_complete" => out.completed = true,
                "error" => {
                    out.errored = true;
                    out.error_exit = error_exit_code(&event["error"]);
                }
                _ => {}
            }
        }
        out
    }

    fn exit_code(&self) -> Option<i32> {
        if self.errored {
            return self.error_exit;
        }
        self.completed.then_some(0)
    }
}

fn error_exit_code(error: &Value) -> Option<i32> {
    crate::boat::exit_code(&error["exit_code"]).or_else(|| {
        error["evalue"].as_str().and_then(|v| v.trim().parse().ok())
    })
}

#[async_trait]
impl SandboxProvider for NirvanaProvider {
    async fn create(&self, spec: CreateSpec) -> Result<SandboxInfo, SandboxError> {
        if let Some(existing) = self.find_by_idempotency_key(&spec.idempotency_key).await? {
            return Ok(existing);
        }
        let rb = self.req(Method::POST, "/sandboxes").json(&self.create_body(&spec));
        parse_sandbox(&self.send(rb).await?)
    }

    async fn get(&self, id: &SandboxId) -> Result<SandboxInfo, SandboxError> {
        parse_sandbox(&self.send(self.req(Method::GET, &sandbox_path(id, "")?)).await?)
    }

    async fn resume(&self, _id: &SandboxId, _spec: ResumeSpec) -> Result<SandboxInfo, SandboxError> {
        Err(SandboxError::SnapshotExpired)
    }

    async fn extend_auto_stop(&self, id: &SandboxId, ttl: Ttl) -> Result<Option<String>, SandboxError> {
        let sandbox = self.send(self.req(Method::GET, &sandbox_path(id, "")?)).await?;
        let wanted = Utc::now() + Duration::from_secs(timeout_secs(ttl));
        let deadline = sandbox["createdAt"]
            .as_str()
            .and_then(|c| DateTime::parse_from_rfc3339(c).ok())
            .map(|c| c.with_timezone(&Utc) + MAX_SANDBOX_LIFETIME)
            .map_or(wanted, |cap| cap.min(wanted));
        let rb = self
            .req(Method::POST, &sandbox_path(id, "/renew-expiration")?)
            .json(&json!({ "expiresAt": rfc3339(deadline) }));
        let body = self.send(rb).await?;
        Ok(body["expiresAt"].as_str().map(str::to_string))
    }

    async fn stop(&self, id: &SandboxId, _force: bool) -> Result<(), SandboxError> {
        match self.delete(id).await {
            Err(SandboxError::NotFound) => Ok(()),
            other => other,
        }
    }

    async fn delete(&self, id: &SandboxId) -> Result<(), SandboxError> {
        self.forget_execd(id);
        self.send(self.req(Method::DELETE, &sandbox_path(id, "")?)).await.map(|_| ())
    }

    async fn list(&self) -> Result<Vec<SandboxInfo>, SandboxError> {
        let mut out = Vec::new();
        for page in 1.. {
            let rb = self
                .req(Method::GET, "/sandboxes")
                .query(&[("page", page), ("pageSize", LIST_PAGE_SIZE)]);
            let body = self.send(rb).await?;
            let items = body["items"].as_array().cloned().unwrap_or_default();
            for item in items.iter().filter(|s| on_vm(s, &self.config.sandbox_vm_id)) {
                out.push(parse_sandbox(item)?);
            }
            if items.len() < LIST_PAGE_SIZE as usize {
                break;
            }
        }
        Ok(out)
    }

    async fn exec(&self, id: &SandboxId, command: &str, timeout: Duration) -> Result<ExecOutput, SandboxError> {
        let timeout = exec_timeout(timeout);
        let body = json!({ "command": command, "timeout": timeout.as_millis() as u64 });
        let events = self.run_command(id, body, timeout + EXEC_NETWORK_SLACK).await?;
        Ok(ExecOutput {
            exit_code: events.exit_code(),
            stdout: events.stdout,
            stderr: events.stderr,
        })
    }

    async fn exec_detached(&self, id: &SandboxId, command: &str) -> Result<ProcessHandle, SandboxError> {
        let body = json!({ "command": command, "background": true });
        let events = self.run_command(id, body, REQUEST_TIMEOUT).await?;
        let process_id = events
            .id
            .ok_or_else(|| SandboxError::Other("the command stream had no init id".to_string()))?;
        Ok(ProcessHandle { process_id })
    }

    async fn process_status(
        &self,
        id: &SandboxId,
        handle: &ProcessHandle,
        stdout_from: u64,
        stderr_from: u64,
    ) -> Result<ProcessStatus, SandboxError> {
        let command = command_id(handle)?;
        let status = self
            .send(self.execd_req(id, Method::GET, &format!("/command/status/{command}")).await?)
            .await?;
        let rb = self
            .execd_req(id, Method::GET, &format!("/command/{command}/logs"))
            .await?
            .query(&[("cursor", stdout_from)]);
        let logs = self.respond(rb).await?;
        let next = logs
            .headers()
            .get(TAIL_CURSOR_HEADER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());
        let stdout = logs.text().await.map_err(|e| self.scrub(transport_error(e)))?;
        Ok(ProcessStatus {
            running: status["running"].as_bool().unwrap_or(false),
            exit_code: crate::boat::exit_code(&status["exit_code"]),
            stdout_next: next.unwrap_or(stdout_from + stdout.len() as u64),
            stdout,
            stderr: String::new(),
            stderr_next: stderr_from,
        })
    }

    async fn kill_process(&self, id: &SandboxId, handle: &ProcessHandle) -> Result<(), SandboxError> {
        let rb = self
            .execd_req(id, Method::DELETE, "/command")
            .await?
            .query(&[("id", command_id(handle)?)]);
        self.send(rb).await.map(|_| ())
    }

    async fn write_file(&self, id: &SandboxId, path: &str, bytes: &[u8]) -> Result<(), SandboxError> {
        if bytes.len() > MAX_WRITE_BYTES {
            return Err(SandboxError::Refused(format!(
                "file is {} bytes; the write limit is {MAX_WRITE_BYTES}",
                bytes.len()
            )));
        }
        self.upload(id, path, bytes.to_vec(), REQUEST_TIMEOUT).await
    }

    async fn delete_file(&self, id: &SandboxId, path: &str) -> Result<(), SandboxError> {
        let out = self.exec(id, &format!("rm -rf -- {}", shell_quote(path)), DELETE_FILE_TIMEOUT).await?;
        match out.exit_code {
            Some(0) => Ok(()),
            _ => Err(self.scrub(SandboxError::Other(format!("deleting the file failed: {}", out.stderr.trim())))),
        }
    }

    async fn upload_archive(&self, id: &SandboxId, dest_dir: &str, tar_gz: Vec<u8>) -> Result<(), SandboxError> {
        self.upload(id, ARCHIVE_STAGING_PATH, tar_gz, UPLOAD_TIMEOUT).await?;
        let dest = shell_quote(dest_dir);
        let tmp = shell_quote(ARCHIVE_STAGING_PATH);
        let command = format!(
            "mkdir -p {dest} && tar --no-same-owner --no-same-permissions -xzf {tmp} -C {dest}; rc=$?; rm -f {tmp}; exit $rc"
        );
        let out = self.exec(id, &command, EXTRACT_TIMEOUT).await?;
        match out.exit_code {
            Some(0) => Ok(()),
            _ => Err(self.scrub(SandboxError::Other(format!("unpacking the archive failed: {}", out.stderr.trim())))),
        }
    }

    async fn expose_port(&self, id: &SandboxId, port: u16) -> Result<PreviewUrl, SandboxError> {
        let endpoint = self.endpoint(id, port, PREVIEW_ENDPOINT_LIFETIME).await?;
        if !endpoint.headers.is_empty() {
            return Err(SandboxError::Refused(
                "the sandbox's preview needs request headers a browser can't send; run sandboxes on a Nirvana Sandbox VM".to_string(),
            ));
        }
        let url = format!("{}/", endpoint.base);
        check_preview_url(&url)?;
        Ok(PreviewUrl { url })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_foreground_stream() {
        let stream = "data: {\"type\":\"init\",\"text\":\"cmd_1\"}\n\ndata: {\"type\":\"stdout\",\"text\":\"hi\\n\"}\n\ndata: {\"type\":\"stderr\",\"text\":\"warn\"}\n\ndata: {\"type\":\"execution_complete\"}\n\n";
        let events = CommandEvents::parse(stream);
        assert_eq!(events.id.as_deref(), Some("cmd_1"));
        assert_eq!(events.stdout, "hi\n");
        assert_eq!(events.stderr, "warn");
        assert_eq!(events.exit_code(), Some(0));
    }

    #[test]
    fn a_failed_command_takes_its_exit_code_from_the_error() {
        let stream = "data: {\"type\":\"error\",\"error\":{\"ename\":\"CommandExecError\",\"evalue\":\"2\"}}\n";
        assert_eq!(CommandEvents::parse(stream).exit_code(), Some(2));
    }

    #[test]
    fn bare_json_frames_are_read_too() {
        let stream = "{\"type\":\"stdout\",\"text\":\"a\"}\n{\"type\":\"execution_complete\"}\n";
        let events = CommandEvents::parse(stream);
        assert_eq!(events.stdout, "a");
        assert_eq!(events.exit_code(), Some(0));
    }

    #[test]
    fn a_stream_cut_short_has_no_exit_code() {
        assert_eq!(CommandEvents::parse("data: {\"type\":\"stdout\",\"text\":\"a\"}\n").exit_code(), None);
    }

    #[test]
    fn timeouts_stay_inside_the_sandbox_lifetime() {
        assert_eq!(timeout_secs(Ttl::Seconds(5)), MIN_TIMEOUT_SECS);
        assert_eq!(timeout_secs(Ttl::Never), MAX_SANDBOX_LIFETIME.as_secs());
        assert_eq!(timeout_secs(Ttl::Seconds(u64::MAX)), MAX_SANDBOX_LIFETIME.as_secs());
    }

    #[test]
    fn parent_dirs() {
        assert_eq!(parent_dir("/workspace/src/a.ts"), Some("/workspace/src"));
        assert_eq!(parent_dir("/a.ts"), None);
        assert_eq!(parent_dir("a.ts"), None);
    }

    #[test]
    fn endpoint_bases_get_https() {
        assert_eq!(https_base("api.nirvanalabs.io/v1/sandbox_vm_endpoints/s/1/2/sig"), "https://api.nirvanalabs.io/v1/sandbox_vm_endpoints/s/1/2/sig");
        assert_eq!(https_base("https://gw.example.net/"), "https://gw.example.net");
    }
}

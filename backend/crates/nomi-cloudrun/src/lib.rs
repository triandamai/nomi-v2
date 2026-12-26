//! Google Cloud Run, for the apps people publish: one service per app and environment, revisions
//! named by an image digest, traffic moved between them by name, and each app's secrets in Secret
//! Manager where only that app's own identity can read them.

use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use reqwest::{Method, RequestBuilder, StatusCode};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::OnceCell;

const RUN_API: &str = "https://run.googleapis.com";
const SECRETS_API: &str = "https://secretmanager.googleapis.com";
const IAM_API: &str = "https://iam.googleapis.com";
const LOGGING_API: &str = "https://logging.googleapis.com";
/// Google's own limit for one page.
const MOST_LOG_LINES: u32 = 1000;
const TOKEN_URI: &str = "https://oauth2.googleapis.com/token";
const SCOPE: &str = "https://www.googleapis.com/auth/cloud-platform";
const TOKEN_LIFE_SECS: u64 = 3600;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(45);
const POLL_EVERY: Duration = Duration::from_secs(3);
const GIVE_UP_AFTER: Duration = Duration::from_secs(10 * 60);
const ERROR_PREVIEW_CHARS: usize = 240;
/// Google takes a moment to know a new identity everywhere.
const POLICY_ATTEMPTS: u32 = 8;
const SECRET_READER: &str = "roles/secretmanager.secretAccessor";
const CHECK_TAG: &str = "check";
const MARK: &str = "nomi-mark";
const OPEN: &str = "INGRESS_TRAFFIC_ALL";
const CLOSED: &str = "INGRESS_TRAFFIC_NONE";

pub const DEFAULT_REGION: &str = "asia-southeast2";
pub const DEFAULT_RUNTIME_IMAGE: &str = "node:22-alpine";
pub const DEFAULT_CPU: u64 = 1;
pub const DEFAULT_MEMORY_MB: u64 = 512;
pub const DEFAULT_MAX_INSTANCES: u64 = 3;
/// Cloud Run wants fewer than 50 characters.
pub const MAX_SERVICE_NAME: usize = 49;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CloudRunError {
    #[error("the service account key isn't valid: {0}")]
    Key(&'static str),
    #[error("Google Cloud refused Nomi's service account: {0}")]
    Unauthorized(String),
    #[error("Google Cloud didn't find it: {0}")]
    NotFound(String),
    #[error("it already exists")]
    Exists,
    #[error("Google Cloud refused the request: {0}")]
    Rejected(String),
    #[error("Google Cloud is unavailable: {0}")]
    Unavailable(String),
    #[error("Google Cloud took too long")]
    TimedOut,
}

/// The JSON key of the service account Nomi deploys as.
#[derive(Clone, Deserialize)]
pub struct ServiceAccountKey {
    #[serde(rename = "type")]
    kind: String,
    pub project_id: String,
    pub client_email: String,
    private_key: String,
    #[serde(default)]
    private_key_id: Option<String>,
    #[serde(default)]
    token_uri: Option<String>,
}

impl fmt::Debug for ServiceAccountKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ServiceAccountKey").field("project_id", &self.project_id).finish_non_exhaustive()
    }
}

impl ServiceAccountKey {
    pub fn parse(json: &str) -> Result<Self, CloudRunError> {
        let key: Self = serde_json::from_str(json.trim()).map_err(|_| CloudRunError::Key("paste the whole JSON file Google gave for the service account"))?;
        if key.kind != "service_account" {
            return Err(CloudRunError::Key("it has to be a service account's key"));
        }
        jsonwebtoken::EncodingKey::from_rsa_pem(key.private_key.as_bytes()).map_err(|_| CloudRunError::Key("its private key can't be read"))?;
        Ok(key)
    }
}

#[derive(Clone, Debug)]
pub struct CloudRunConfig {
    key: ServiceAccountKey,
    pub project: String,
    pub region: String,
    /// The Artifact Registry repository that reads the registry Nomi pushes to:
    /// `<region>-docker.pkg.dev/<project>/<repository>`.
    pub image_repository: String,
    /// What the app's image is built on.
    pub runtime_image: String,
    pub cpu: u64,
    pub memory_mb: u64,
    pub max_instances: u64,
    run_api: String,
    secrets_api: String,
    iam_api: String,
    logging_api: String,
    poll_every: Duration,
    give_up_after: Duration,
}

impl CloudRunConfig {
    pub fn new(key: ServiceAccountKey, region: &str, image_repository: &str) -> Self {
        Self {
            project: key.project_id.clone(),
            key,
            region: region.trim().to_string(),
            image_repository: image_repository.trim().trim_end_matches('/').to_string(),
            runtime_image: DEFAULT_RUNTIME_IMAGE.into(),
            cpu: DEFAULT_CPU,
            memory_mb: DEFAULT_MEMORY_MB,
            max_instances: DEFAULT_MAX_INSTANCES,
            run_api: RUN_API.into(),
            secrets_api: SECRETS_API.into(),
            iam_api: IAM_API.into(),
            logging_api: LOGGING_API.into(),
            poll_every: POLL_EVERY,
            give_up_after: GIVE_UP_AFTER,
        }
    }

    pub fn with_api_base(mut self, base: impl Into<String>) -> Self {
        let base = base.into().trim_end_matches('/').to_string();
        self.run_api = base.clone();
        self.secrets_api = base.clone();
        self.iam_api = base.clone();
        self.logging_api = base;
        self
    }

    pub fn with_poll(mut self, every: Duration, give_up_after: Duration) -> Self {
        self.poll_every = every;
        self.give_up_after = give_up_after;
        self
    }

    /// The email an app's identity has.
    pub fn identity_email(&self, account_id: &str) -> String {
        format!("{account_id}@{}.iam.gserviceaccount.com", self.project)
    }
}

/// `pushed` (`host/repository@sha256:…`) as Cloud Run reads it, through `repository`. `None` when
/// it isn't named by its digest.
pub fn image_path(repository: &str, pushed: &str) -> Option<String> {
    let (_, path) = pushed.split_once('/')?;
    has_digest(path).then(|| format!("{}/{path}", repository.trim_end_matches('/')))
}

fn has_digest(image: &str) -> bool {
    image.rsplit_once("@sha256:").is_some_and(|(_, hex)| hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

#[derive(Debug, Clone)]
pub struct ServiceSpec {
    pub service: String,
    pub revision: String,
    pub image: String,
    pub identity: String,
    pub env: BTreeMap<String, String>,
    /// Variable → the secret and version it reads.
    pub secrets: BTreeMap<String, (String, String)>,
    pub labels: BTreeMap<String, String>,
    /// The revision that keeps the traffic while this one starts; `None` on the first deploy.
    pub serving: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Traffic {
    revision: String,
    percent: u32,
    tag: Option<&'static str>,
}

impl Traffic {
    pub fn serve(revision: &str) -> Self {
        Self { revision: revision.into(), percent: 100, tag: None }
    }

    /// No visitors: an address of its own, to try it at first.
    pub fn check(revision: &str) -> Self {
        Self { revision: revision.into(), percent: 0, tag: Some(CHECK_TAG) }
    }

    fn body(&self) -> Value {
        let mut body = json!({ "type": "TRAFFIC_TARGET_ALLOCATION_TYPE_REVISION", "revision": self.revision, "percent": self.percent });
        if let Some(tag) = self.tag {
            body["tag"] = json!(tag);
        }
        body
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct TrafficTarget {
    revision: String,
    percent: u32,
    tag: String,
    uri: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Condition {
    state: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Service {
    pub uri: String,
    ingress: String,
    latest_ready_revision: String,
    traffic: Vec<TrafficTarget>,
    traffic_statuses: Vec<TrafficTarget>,
    terminal_condition: Condition,
}

impl Service {
    pub fn ready_revision(&self) -> Option<&str> {
        self.latest_ready_revision.rsplit('/').next().filter(|name| !name.is_empty())
    }

    /// The revision visitors get now.
    pub fn serving_revision(&self) -> Option<&str> {
        self.traffic.iter().find(|t| t.percent == 100 && !t.revision.is_empty()).map(|t| t.revision.as_str()).or_else(|| self.ready_revision())
    }

    /// Where the revision being tried answers.
    pub fn check_uri(&self) -> Option<&str> {
        self.traffic_statuses.iter().find(|t| t.tag == CHECK_TAG && !t.uri.is_empty()).map(|t| t.uri.as_str())
    }

    pub fn status(&self) -> &'static str {
        if self.ingress == CLOSED {
            return "stopped";
        }
        match self.terminal_condition.state.as_str() {
            "CONDITION_PENDING" | "CONDITION_RECONCILING" => "starting",
            "CONDITION_FAILED" if self.ready_revision().is_none() => "failed",
            _ => "running",
        }
    }
}

#[derive(Deserialize)]
struct Token {
    access_token: String,
}

/// One log entry as a line, or `None` for Google's own bookkeeping.
fn log_line(entry: &Value) -> Option<String> {
    if let Some(text) = entry["textPayload"].as_str() {
        return Some(text.trim_end().to_string());
    }
    if let Some(printed) = entry.get("jsonPayload") {
        return Some(printed["message"].as_str().map_or_else(|| printed.to_string(), |said| said.trim_end().to_string()));
    }
    let request = entry.get("httpRequest")?;
    let part = |field: &str| request[field].as_str().unwrap_or_default().to_string();
    Some(format!("{} {} {}", part("requestMethod"), part("requestUrl"), request["status"]))
}

/// Signs in once, on the first request; made for one piece of work, not kept.
pub struct CloudRunClient<'a> {
    http: &'a reqwest::Client,
    config: &'a CloudRunConfig,
    token: OnceCell<String>,
}

impl<'a> CloudRunClient<'a> {
    pub fn new(http: &'a reqwest::Client, config: &'a CloudRunConfig) -> Self {
        Self { http, config, token: OnceCell::new() }
    }

    async fn token(&self) -> Result<&str, CloudRunError> {
        let token = self.token.get_or_try_init(|| async {
            let key = &self.config.key;
            let audience = key.token_uri.as_deref().unwrap_or(TOKEN_URI);
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
            let claims = json!({ "iss": key.client_email, "scope": SCOPE, "aud": audience, "iat": now, "exp": now + TOKEN_LIFE_SECS });
            let mut header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
            header.kid = key.private_key_id.clone();
            let signer = jsonwebtoken::EncodingKey::from_rsa_pem(key.private_key.as_bytes()).map_err(|_| CloudRunError::Key("its private key can't be read"))?;
            let assertion = jsonwebtoken::encode(&header, &claims, &signer).map_err(|_| CloudRunError::Key("it couldn't sign"))?;
            let answer = self
                .http
                .post(audience)
                .timeout(REQUEST_TIMEOUT)
                .form(&[("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"), ("assertion", assertion.as_str())])
                .send()
                .await
                .map_err(unreachable)?;
            match answer.status() {
                s if s.is_success() => Ok(answer.json::<Token>().await.map_err(unreachable)?.access_token),
                s if s.is_server_error() => Err(CloudRunError::Unavailable("sign-in failed".into())),
                _ => Err(CloudRunError::Unauthorized("sign-in was refused; check the key is still active".into())),
            }
        });
        token.await.map(String::as_str)
    }

    async fn send(&self, request: RequestBuilder) -> Result<Value, CloudRunError> {
        let token = self.token().await?;
        let answer = request.bearer_auth(token).timeout(REQUEST_TIMEOUT).send().await.map_err(unreachable)?;
        let status = answer.status();
        let text = answer.text().await.map_err(unreachable)?;
        let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if status.is_success() {
            return Ok(body);
        }
        let said = body["error"]["message"].as_str().unwrap_or("no reason given").replace(token, "[redacted]");
        let why: String = said.chars().take(ERROR_PREVIEW_CHARS).collect();
        Err(match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => CloudRunError::Unauthorized(why),
            StatusCode::NOT_FOUND => CloudRunError::NotFound(why),
            StatusCode::CONFLICT => CloudRunError::Exists,
            s if s.is_server_error() || s == StatusCode::TOO_MANY_REQUESTS => CloudRunError::Unavailable(why),
            _ => CloudRunError::Rejected(why),
        })
    }

    fn services(&self) -> String {
        format!("{}/v2/projects/{}/locations/{}/services", self.config.run_api, self.config.project, self.config.region)
    }

    fn secret(&self, id: &str) -> String {
        format!("{}/v1/projects/{}/secrets/{id}", self.config.secrets_api, self.config.project)
    }

    fn identities(&self) -> String {
        format!("{}/v1/projects/{}/serviceAccounts", self.config.iam_api, self.config.project)
    }

    /// Whether the key can reach Cloud Run in the configured project and region.
    pub async fn verify_access(&self) -> Result<(), CloudRunError> {
        self.send(self.http.get(self.services()).query(&[("pageSize", "1")])).await.map(|_| ())
    }

    async fn finished(&self, mut operation: Value) -> Result<Value, CloudRunError> {
        let waiting = async {
            loop {
                if operation["done"] == json!(true) {
                    return match operation["error"]["message"].as_str() {
                        Some(why) => Err(CloudRunError::Rejected(why.chars().take(ERROR_PREVIEW_CHARS).collect())),
                        None => Ok(operation["response"].take()),
                    };
                }
                let name = operation["name"].as_str().unwrap_or_default().to_string();
                tokio::time::sleep(self.config.poll_every).await;
                // One failed look says nothing about the work itself.
                match self.send(self.http.get(format!("{}/v2/{name}", self.config.run_api))).await {
                    Ok(next) => operation = next,
                    Err(CloudRunError::Unavailable(why)) => tracing::warn!(%why, "couldn't look at a Cloud Run operation"),
                    Err(refused) => return Err(refused),
                }
            }
        };
        tokio::time::timeout(self.config.give_up_after, waiting).await.unwrap_or(Err(CloudRunError::TimedOut))
    }

    async fn patch(&self, service: &str, query: &[(&str, &str)], body: &Value) -> Result<Service, CloudRunError> {
        let request = self.http.request(Method::PATCH, format!("{}/{service}", self.services())).query(query).json(body);
        let done = self.finished(self.send(request).await?).await?;
        serde_json::from_value(done).map_err(|_| CloudRunError::Unavailable("it answered in a shape Nomi doesn't know".into()))
    }

    /// Creates the service or adds a revision to it, and waits until that is ready. Repeating it
    /// with the same revision changes nothing.
    pub async fn deploy(&self, spec: &ServiceSpec) -> Result<Service, CloudRunError> {
        if !has_digest(&spec.image) {
            return Err(CloudRunError::Rejected("an image has to be named by its digest".into()));
        }
        let plain = spec.env.iter().map(|(name, value)| json!({ "name": name, "value": value }));
        let secret = spec.secrets.iter().map(|(name, (secret, version))| json!({ "name": name, "valueSource": { "secretKeyRef": { "secret": secret, "version": version } } }));
        let traffic = match &spec.serving {
            Some(revision) => Traffic::serve(revision).body(),
            None => json!({ "type": "TRAFFIC_TARGET_ALLOCATION_TYPE_LATEST", "percent": 100 }),
        };
        let body = json!({
            "labels": spec.labels,
            "ingress": OPEN,
            "invokerIamDisabled": true,
            "traffic": [traffic],
            "template": {
                "revision": spec.revision,
                "labels": spec.labels,
                "serviceAccount": spec.identity,
                "scaling": { "minInstanceCount": 0, "maxInstanceCount": self.config.max_instances },
                "containers": [{
                    "image": spec.image,
                    "env": plain.chain(secret).collect::<Vec<_>>(),
                    "resources": { "limits": { "cpu": self.config.cpu.to_string(), "memory": format!("{}Mi", self.config.memory_mb) }, "cpuIdle": true },
                }],
            },
        });
        self.patch(&spec.service, &[("allowMissing", "true")], &body).await
    }

    /// Splits visitors over revisions that already exist, and opens the service if it was closed.
    pub async fn set_traffic(&self, service: &str, traffic: &[Traffic]) -> Result<Service, CloudRunError> {
        let body = json!({ "ingress": OPEN, "traffic": traffic.iter().map(Traffic::body).collect::<Vec<_>>() });
        self.patch(service, &[("updateMask", "traffic,ingress")], &body).await
    }

    /// Takes the service off the internet; its revisions stay.
    pub async fn close(&self, service: &str) -> Result<(), CloudRunError> {
        self.patch(service, &[("updateMask", "ingress")], &json!({ "ingress": CLOSED })).await.map(|_| ())
    }

    pub async fn service(&self, service: &str) -> Result<Option<Service>, CloudRunError> {
        match missing(self.send(self.http.get(format!("{}/{service}", self.services())))).await? {
            Some(found) => serde_json::from_value(found).map(Some).map_err(|_| CloudRunError::Unavailable("it answered in a shape Nomi doesn't know".into())),
            None => Ok(None),
        }
    }

    /// The newest `tail` lines the service printed or answered, oldest first. `since` is an
    /// RFC 3339 time the caller has checked.
    pub async fn logs(&self, service: &str, tail: u32, since: Option<&str>) -> Result<Vec<String>, CloudRunError> {
        let mut filter = format!(
            "resource.type=\"cloud_run_revision\" AND resource.labels.service_name=\"{service}\" AND resource.labels.location=\"{}\"",
            self.config.region
        );
        if let Some(since) = since {
            filter.push_str(&format!(" AND timestamp>=\"{since}\""));
        }
        let wanted = json!({
            "resourceNames": [format!("projects/{}", self.config.project)],
            "filter": filter,
            "orderBy": "timestamp desc",
            "pageSize": tail.clamp(1, MOST_LOG_LINES),
        });
        let found = self.send(self.http.post(format!("{}/v2/entries:list", self.config.logging_api)).json(&wanted)).await?;
        let mut lines: Vec<String> = found["entries"].as_array().into_iter().flatten().filter_map(log_line).collect();
        lines.reverse();
        Ok(lines)
    }

    pub async fn delete_service(&self, service: &str) -> Result<(), CloudRunError> {
        if let Some(operation) = missing(self.send(self.http.delete(format!("{}/{service}", self.services())))).await? {
            self.finished(operation).await?;
        }
        Ok(())
    }

    /// The email of the identity `account_id` (6 to 30 characters), made when it isn't there.
    pub async fn ensure_identity(&self, account_id: &str, name: &str) -> Result<String, CloudRunError> {
        let body = json!({ "accountId": account_id, "serviceAccount": { "displayName": name.chars().take(100).collect::<String>() } });
        match self.send(self.http.post(self.identities()).json(&body)).await {
            Ok(_) | Err(CloudRunError::Exists) => Ok(self.config.identity_email(account_id)),
            Err(why) => Err(why),
        }
    }

    pub async fn delete_identity(&self, account_id: &str) -> Result<(), CloudRunError> {
        let email = self.config.identity_email(account_id);
        missing(self.send(self.http.delete(format!("{}/{email}", self.identities())))).await.map(|_| ())
    }

    /// Keeps `value` as the secret's newest version, readable by `reader` alone, and returns the
    /// version's number. `mark` stands for the value without telling it: the one already kept
    /// under the same mark is used again.
    pub async fn put_secret(&self, id: &str, value: &str, reader: &str, mark: &str) -> Result<String, CloudRunError> {
        let kept = missing(self.send(self.http.get(self.secret(id)))).await?;
        if kept.is_some_and(|secret| secret["annotations"][MARK] == mark) {
            if let Some(version) = self.secret_version(id).await? {
                return Ok(version);
            }
        }
        let create = self.http.post(format!("{}/v1/projects/{}/secrets", self.config.secrets_api, self.config.project)).query(&[("secretId", id)]);
        match self.send(create.json(&json!({ "replication": { "automatic": {} } }))).await {
            Ok(_) | Err(CloudRunError::Exists) => {}
            Err(why) => return Err(why),
        }
        let policy = json!({ "policy": { "bindings": [{ "role": SECRET_READER, "members": [format!("serviceAccount:{reader}")] }] } });
        let mut attempt = 1;
        loop {
            match self.send(self.http.post(format!("{}:setIamPolicy", self.secret(id))).json(&policy)).await {
                Ok(_) => break,
                Err(CloudRunError::Rejected(_)) if attempt < POLICY_ATTEMPTS => {
                    tokio::time::sleep(self.config.poll_every).await;
                    attempt += 1;
                }
                Err(why) => return Err(why),
            }
        }
        let data = base64::engine::general_purpose::STANDARD.encode(value);
        let added = self.send(self.http.post(format!("{}:addVersion", self.secret(id))).json(&json!({ "payload": { "data": data } }))).await?;
        let version = version_of(&added).ok_or_else(|| CloudRunError::Unavailable("it didn't say which version it kept".into()))?;
        let marked = self.http.request(Method::PATCH, self.secret(id)).query(&[("updateMask", "annotations")]);
        self.send(marked.json(&json!({ "annotations": { MARK: mark } }))).await?;
        Ok(version)
    }

    /// The newest version's number; `None` when nothing was ever kept there.
    pub async fn secret_version(&self, id: &str) -> Result<Option<String>, CloudRunError> {
        Ok(missing(self.send(self.http.get(format!("{}/versions/latest", self.secret(id))))).await?.as_ref().and_then(version_of))
    }

    pub async fn delete_secret(&self, id: &str) -> Result<(), CloudRunError> {
        missing(self.send(self.http.delete(self.secret(id)))).await.map(|_| ())
    }
}

fn unreachable(error: reqwest::Error) -> CloudRunError {
    CloudRunError::Unavailable(error.without_url().to_string())
}

fn version_of(version: &Value) -> Option<String> {
    version["name"].as_str()?.rsplit('/').next().filter(|v| v.parse::<u64>().is_ok()).map(str::to_string)
}

async fn missing(answer: impl Future<Output = Result<Value, CloudRunError>>) -> Result<Option<Value>, CloudRunError> {
    match answer.await {
        Ok(found) => Ok(Some(found)),
        Err(CloudRunError::NotFound(_)) => Ok(None),
        Err(why) => Err(why),
    }
}

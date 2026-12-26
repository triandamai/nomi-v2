use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{Duration, Instant};

use nomi_settings::config::{self, OPEN_CONNECTOR};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

const PAGE_SIZE: usize = 200;
const MAX_PAGES: usize = 40;
const CATALOG_FRESH_FOR: Duration = Duration::from_secs(60 * 60);
const SET_UP_FRESH_FOR: Duration = Duration::from_secs(60);
const LINK_LASTS_MS: u64 = 15 * 60 * 1000;
const MAX_ICON_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectorError {
    NotSetUp,
    NotFound,
    AppNotReady,
    Refused(String),
    Unreachable(String),
}

impl std::fmt::Display for ConnectorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotSetUp => write!(f, "connecting apps isn't set up on this server"),
            Self::NotFound => write!(f, "not found"),
            Self::AppNotReady => write!(f, "this app isn't set up on this server yet"),
            Self::Refused(why) => write!(f, "{why}"),
            Self::Unreachable(why) => write!(f, "the connector can't be reached: {why}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SignIn {
    Account,
    Key,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct App {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub categories: Vec<String>,
    pub actions: u32,
    pub website: Option<String>,
    pub sign_in: SignIn,
    #[serde(skip)]
    methods: Vec<AuthMethod>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Category {
    pub slug: String,
    pub name: String,
    pub apps: usize,
}

#[derive(Debug, Default)]
pub struct Catalog {
    pub apps: Vec<App>,
    pub categories: Vec<Category>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Action {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub reads_only: bool,
    #[serde(skip)]
    pub app: String,
    #[serde(skip)]
    pub input: Value,
}

#[derive(Debug, Deserialize)]
pub struct Link {
    pub url: String,
    #[serde(rename = "connectionId")]
    pub connection_id: String,
}

#[derive(Debug, Deserialize)]
pub struct RemoteConnection {
    pub id: String,
    #[serde(rename = "toolkitSlug")]
    pub app: String,
    pub status: String,
    #[serde(default)]
    pub disabled: bool,
}

#[derive(Deserialize)]
struct Page<T> {
    items: Vec<T>,
    #[serde(rename = "nextCursor")]
    next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthMethod {
    id: String,
    kind: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    connection_mode: Option<String>,
    #[serde(default)]
    auth_config_fields: Vec<Value>,
    #[serde(default)]
    managed_available: bool,
}

impl AuthMethod {
    fn needs_no_setup(&self) -> bool {
        self.status == "available" && self.connection_mode.as_deref() == Some("credential_submit") && self.auth_config_fields.is_empty()
    }
}

#[derive(Deserialize)]
struct WireCategory {
    slug: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Toolkit {
    slug: String,
    name: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    app_url: Option<String>,
    #[serde(default)]
    tools_count: u32,
    #[serde(default)]
    categories: Vec<WireCategory>,
    #[serde(default)]
    auth_methods: Vec<AuthMethod>,
    #[serde(default)]
    no_auth: bool,
    #[serde(default)]
    deprecated: bool,
    #[serde(default = "yes")]
    enabled: bool,
}

fn yes() -> bool {
    true
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Annotations {
    #[serde(default)]
    read_only_hint: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireTool {
    slug: String,
    name: String,
    #[serde(default)]
    description: Option<String>,
    toolkit: String,
    #[serde(default)]
    annotations: Annotations,
    #[serde(default)]
    input_parameters: Value,
    #[serde(default)]
    deprecated: bool,
}

impl From<WireTool> for Action {
    fn from(tool: WireTool) -> Self {
        Self {
            slug: tool.slug,
            name: tool.name,
            description: tool.description.unwrap_or_default(),
            reads_only: tool.annotations.read_only_hint,
            app: tool.toolkit,
            input: tool.input_parameters,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthConfig {
    id: String,
    toolkit_slug: String,
    #[serde(default)]
    disabled: bool,
}

struct Kept<T> {
    at: Instant,
    value: Arc<T>,
}

type Shelf<T> = OnceLock<RwLock<HashMap<String, Kept<T>>>>;

static CATALOGS: Shelf<Catalog> = OnceLock::new();
static SET_UP: Shelf<HashMap<String, String>> = OnceLock::new();

fn kept<T>(shelf: &'static Shelf<T>, base: &str) -> Option<(Arc<T>, Duration)> {
    let shelf = shelf.get_or_init(Default::default).read().unwrap_or_else(|e| e.into_inner());
    shelf.get(base).map(|k| (k.value.clone(), k.at.elapsed()))
}

fn keep<T>(shelf: &'static Shelf<T>, base: &str, value: T) -> Arc<T> {
    let value = Arc::new(value);
    let mut shelf = shelf.get_or_init(Default::default).write().unwrap_or_else(|e| e.into_inner());
    shelf.insert(base.to_string(), Kept { at: Instant::now(), value: value.clone() });
    value
}

fn http() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(30))
            .user_agent("Nomi/1.0")
            .build()
            .expect("failed to build the app connector's HTTP client")
    })
}

pub fn is_app_slug(slug: &str) -> bool {
    !slug.is_empty() && slug.len() <= 100 && slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
}

pub fn is_action_slug(slug: &str) -> bool {
    !slug.is_empty() && slug.len() <= 200 && slug.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn is_connection_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 200 && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

#[derive(Debug, Clone)]
pub struct Connector {
    base: String,
    key: Option<String>,
}

impl Connector {
    pub fn new(base: &str, key: Option<String>) -> Option<Self> {
        let base = base.trim().trim_end_matches('/');
        let base = base.strip_suffix("/api/v1").unwrap_or(base);
        (!base.is_empty()).then(|| Self { base: base.to_string(), key: key.filter(|k| !k.trim().is_empty()) })
    }

    pub async fn current() -> Option<Self> {
        let section = config::current(&OPEN_CONNECTOR).await;
        Self::new(&section.get("url")?, section.get("api_key"))
    }

    pub fn can_connect(&self) -> bool {
        self.key.is_some()
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let request = http().request(method, format!("{}/api/v1/{path}", self.base));
        match &self.key {
            Some(key) => request.header("x-api-key", key),
            None => request,
        }
    }

    async fn answer<T: DeserializeOwned>(request: reqwest::RequestBuilder) -> Result<T, ConnectorError> {
        let response = request.send().await.map_err(|e| ConnectorError::Unreachable(e.without_url().to_string()))?;
        let status = response.status();
        if status.is_success() {
            return response.json().await.map_err(|e| ConnectorError::Unreachable(e.without_url().to_string()));
        }
        if status == reqwest::StatusCode::NOT_FOUND {
            return Err(ConnectorError::NotFound);
        }
        if status.is_server_error() {
            return Err(ConnectorError::Unreachable(status.to_string()));
        }
        let said: Value = response.json().await.unwrap_or_default();
        let message = said["message"].as_str().unwrap_or("the connector refused the request");
        Err(ConnectorError::Refused(message.chars().take(300).collect()))
    }

    async fn every_page<T: DeserializeOwned>(&self, path: &str) -> Result<Vec<T>, ConnectorError> {
        let mut all = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let mut request = self.request(reqwest::Method::GET, path).query(&[("limit", PAGE_SIZE)]);
            if let Some(cursor) = &cursor {
                request = request.query(&[("cursor", cursor)]);
            }
            let page: Page<T> = Self::answer(request).await?;
            all.extend(page.items);
            cursor = page.next_cursor;
            if cursor.is_none() {
                break;
            }
        }
        Ok(all)
    }

    pub async fn catalog(&self) -> Result<Arc<Catalog>, ConnectorError> {
        match kept(&CATALOGS, &self.base) {
            Some((catalog, age)) if age < CATALOG_FRESH_FOR => Ok(catalog),
            Some((catalog, _)) => {
                keep_again(&CATALOGS, &self.base);
                let connector = self.clone();
                tokio::spawn(async move {
                    if let Err(e) = connector.load_catalog().await {
                        tracing::warn!(error = %e, "apps: couldn't refresh the catalog; keeping the one we have");
                    }
                });
                Ok(catalog)
            }
            None => self.load_catalog().await,
        }
    }

    async fn load_catalog(&self) -> Result<Arc<Catalog>, ConnectorError> {
        let toolkits: Vec<Toolkit> = self.every_page("toolkits").await?;
        Ok(keep(&CATALOGS, &self.base, catalog_from(toolkits)))
    }

    async fn auth_configs(&self) -> Result<Arc<HashMap<String, String>>, ConnectorError> {
        if self.key.is_none() {
            return Ok(Arc::default());
        }
        if let Some((configs, age)) = kept(&SET_UP, &self.base) {
            if age < SET_UP_FRESH_FOR {
                return Ok(configs);
            }
        }
        let mut configs = HashMap::new();
        for offset in (0..MAX_PAGES).map(|page| page * PAGE_SIZE) {
            let page: Page<AuthConfig> =
                Self::answer(self.request(reqwest::Method::GET, "auth-configs").query(&[("limit", PAGE_SIZE), ("offset", offset)])).await?;
            let last = page.items.len() < PAGE_SIZE;
            for config in page.items.into_iter().filter(|c| !c.disabled) {
                configs.entry(config.toolkit_slug).or_insert(config.id);
            }
            if last {
                break;
            }
        }
        Ok(keep(&SET_UP, &self.base, configs))
    }

    pub async fn connectable(&self) -> Result<HashSet<String>, ConnectorError> {
        if self.key.is_none() {
            return Ok(HashSet::new());
        }
        let (catalog, configs) = (self.catalog().await?, self.auth_configs().await?);
        let ready = |app: &&App| configs.contains_key(&app.slug) || app.methods.iter().any(|m| m.managed_available || m.needs_no_setup());
        Ok(catalog.apps.iter().filter(ready).map(|app| app.slug.clone()).collect())
    }

    pub async fn app(&self, slug: &str) -> Result<App, ConnectorError> {
        self.catalog().await?.apps.iter().find(|app| app.slug == slug).cloned().ok_or(ConnectorError::NotFound)
    }

    pub async fn actions(&self, app: &str) -> Result<Vec<Action>, ConnectorError> {
        let tools: Page<WireTool> =
            Self::answer(self.request(reqwest::Method::GET, "tools").query(&[("toolkit", app)]).query(&[("limit", PAGE_SIZE)])).await?;
        Ok(tools.items.into_iter().filter(|t| !t.deprecated).map(Action::from).collect())
    }

    pub async fn search_actions(&self, query: &str, app: &str, limit: usize) -> Result<Vec<Action>, ConnectorError> {
        let request = self.request(reqwest::Method::GET, "tools/search").query(&[("query", query), ("toolkit", app)]).query(&[("limit", limit)]);
        let tools: Page<WireTool> = Self::answer(request).await?;
        Ok(tools.items.into_iter().filter(|t| !t.deprecated && t.toolkit == app).map(Action::from).collect())
    }

    pub async fn action(&self, slug: &str) -> Result<Action, ConnectorError> {
        if !is_action_slug(slug) {
            return Err(ConnectorError::NotFound);
        }
        let tool: WireTool = Self::answer(self.request(reqwest::Method::GET, &format!("tools/{slug}"))).await?;
        Ok(tool.into())
    }

    pub async fn link(&self, app: &App, user_id: Uuid) -> Result<Link, ConnectorError> {
        if self.key.is_none() {
            return Err(ConnectorError::NotSetUp);
        }
        let mut body = json!({ "userId": user_id, "ttlMs": LINK_LASTS_MS });
        let configs = self.auth_configs().await?;
        if let Some(config) = configs.get(&app.slug) {
            body["authConfigId"] = json!(config);
        } else if !app.methods.iter().any(|m| m.managed_available) {
            let method = app.methods.iter().find(|m| m.needs_no_setup()).ok_or(ConnectorError::AppNotReady)?;
            body["authConfigId"] = json!(self.set_up(app, method).await?);
        }
        Self::answer(self.request(reqwest::Method::POST, &format!("toolkits/{}/connect-links", app.slug)).json(&body)).await
    }

    async fn set_up(&self, app: &App, method: &AuthMethod) -> Result<String, ConnectorError> {
        let body = json!({ "slug": app.slug, "authMethodId": method.id, "name": app.name });
        let made: Value = Self::answer(self.request(reqwest::Method::POST, "auth-configs").json(&body)).await?;
        forget(&SET_UP, &self.base);
        made["authConfigId"].as_str().map(str::to_string).ok_or(ConnectorError::AppNotReady)
    }

    pub async fn connections(&self, user_id: Uuid) -> Result<Vec<RemoteConnection>, ConnectorError> {
        self.every_page(&format!("connections?userId={user_id}")).await
    }

    pub async fn disconnect(&self, connection_id: &str) -> Result<(), ConnectorError> {
        if !is_connection_id(connection_id) {
            return Err(ConnectorError::NotFound);
        }
        match Self::answer::<Value>(self.request(reqwest::Method::DELETE, &format!("connections/{connection_id}"))).await {
            Ok(_) | Err(ConnectorError::NotFound) => Ok(()),
            Err(e) => Err(e),
        }
    }

    pub async fn run(&self, action: &Action, connection_id: &str, arguments: &Value) -> Result<Value, ConnectorError> {
        let body = json!({ "connectedAccountId": connection_id, "arguments": arguments });
        let answer: Value = Self::answer(self.request(reqwest::Method::POST, &format!("tools/{}/execute", action.slug)).json(&body)).await?;
        if answer["successful"].as_bool() == Some(false) {
            return Err(ConnectorError::Refused(format!("the app answered with an error: {}", answer["data"])));
        }
        Ok(answer["data"].clone())
    }

    pub async fn icon(&self, app: &str) -> Result<(String, Vec<u8>), ConnectorError> {
        let response = http()
            .get(format!("{}/api/logo/{app}", self.base))
            .send()
            .await
            .map_err(|e| ConnectorError::Unreachable(e.without_url().to_string()))?;
        if !response.status().is_success() {
            return Err(ConnectorError::NotFound);
        }
        let kind = response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
        if !kind.starts_with("image/") || response.content_length().is_some_and(|size| size > MAX_ICON_BYTES as u64) {
            return Err(ConnectorError::NotFound);
        }
        let bytes = response.bytes().await.map_err(|e| ConnectorError::Unreachable(e.without_url().to_string()))?;
        if bytes.len() > MAX_ICON_BYTES {
            return Err(ConnectorError::NotFound);
        }
        Ok((kind, bytes.to_vec()))
    }
}

fn keep_again<T>(shelf: &'static Shelf<T>, base: &str) {
    if let Some(kept) = shelf.get_or_init(Default::default).write().unwrap_or_else(|e| e.into_inner()).get_mut(base) {
        kept.at = Instant::now();
    }
}

fn forget<T>(shelf: &'static Shelf<T>, base: &str) {
    shelf.get_or_init(Default::default).write().unwrap_or_else(|e| e.into_inner()).remove(base);
}

pub fn name_now(app: &str) -> Option<String> {
    let shelf = CATALOGS.get()?.read().unwrap_or_else(|e| e.into_inner());
    shelf.values().find_map(|kept| kept.value.apps.iter().find(|one| one.slug == app).map(|one| one.name.clone()))
}

fn catalog_from(toolkits: Vec<Toolkit>) -> Catalog {
    let mut names: BTreeMap<String, (String, usize)> = BTreeMap::new();
    let mut apps: Vec<App> = Vec::with_capacity(toolkits.len());
    for toolkit in toolkits.into_iter().filter(|t| t.enabled && !t.deprecated && is_app_slug(&t.slug)) {
        for category in &toolkit.categories {
            names.entry(category.slug.clone()).or_insert_with(|| (category.name.clone(), 0)).1 += 1;
        }
        apps.push(App {
            sign_in: match () {
                _ if toolkit.no_auth => SignIn::None,
                _ if toolkit.auth_methods.iter().any(|m| m.kind == "oauth2") => SignIn::Account,
                _ => SignIn::Key,
            },
            slug: toolkit.slug,
            name: toolkit.name,
            description: toolkit.description.unwrap_or_default(),
            categories: toolkit.categories.into_iter().map(|c| c.slug).collect(),
            actions: toolkit.tools_count,
            website: toolkit.app_url,
            methods: toolkit.auth_methods,
        });
    }
    apps.sort_by_key(|app| app.name.to_lowercase());
    let categories = names.into_iter().map(|(slug, (name, apps))| Category { slug, name, apps }).collect();
    Catalog { apps, categories }
}

#[cfg(test)]
mod tests {
    use axum::Json;

    use super::*;

    fn toolkit(slug: &str, name: &str, category: &str, methods: Value) -> Toolkit {
        serde_json::from_value(json!({
            "slug": slug, "name": name, "description": "Does things", "toolsCount": 3,
            "categories": [{ "slug": category, "name": category.to_uppercase() }], "authMethods": methods
        }))
        .unwrap()
    }

    #[test]
    fn the_catalog_is_sorted_by_name_and_counts_each_category() {
        let catalog = catalog_from(vec![
            toolkit("slack", "Slack", "chat", json!([{ "id": "slack.oauth2", "kind": "oauth2", "status": "available" }])),
            toolkit("airtable", "airtable", "data", json!([{ "id": "airtable.key", "kind": "api_key", "status": "available" }])),
            toolkit("discord", "Discord", "chat", json!([])),
            toolkit("../admin", "Bad", "chat", json!([])),
        ]);
        assert_eq!(catalog.apps.iter().map(|a| a.slug.as_str()).collect::<Vec<_>>(), ["airtable", "discord", "slack"]);
        assert_eq!(catalog.categories.iter().map(|c| (c.slug.as_str(), c.apps)).collect::<Vec<_>>(), [("chat", 2), ("data", 1)]);
        assert_eq!(catalog.apps[2].sign_in, SignIn::Account);
        assert_eq!(catalog.apps[0].sign_in, SignIn::Key);
    }

    #[test]
    fn addresses_are_kept_without_their_api_path() {
        assert_eq!(Connector::new(" https://apps.example.com/api/v1/ ", None).unwrap().base, "https://apps.example.com");
        assert!(Connector::new("  ", Some("key".into())).is_none());
        assert!(!Connector::new("https://apps.example.com", Some(" ".into())).unwrap().can_connect());
    }

    #[test]
    fn only_plain_names_reach_an_address() {
        assert!(is_app_slug("google-calendar") && !is_app_slug("../x") && !is_app_slug(""));
        assert!(is_action_slug("GMAIL_USERS_MESSAGES_SEND") && !is_action_slug("gmail/send"));
        assert!(is_connection_id("conn_123") && !is_connection_id("conn/123"));
    }

    type Asked = Arc<std::sync::Mutex<Vec<String>>>;

    async fn fake() -> (Connector, Asked) {
        use axum::extract::Request;
        use axum::http::{header, StatusCode};
        use axum::response::{IntoResponse, Response};

        async fn answer(request: Request) -> Response {
            let (path, query) = (request.uri().path().to_string(), request.uri().query().unwrap_or_default().to_string());
            let keyed = request.headers().contains_key("x-api-key");
            let body = axum::body::to_bytes(request.into_body(), usize::MAX).await.unwrap();
            let sent: Value = serde_json::from_slice(&body).unwrap_or_default();
            let tool = |slug: &str, app: &str, deprecated: bool| json!({ "slug": slug, "name": slug, "toolkit": app, "deprecated": deprecated, "annotations": { "readOnlyHint": true } });
            match path.as_str() {
                "/api/v1/toolkits" if query.contains("cursor=second") => Json(json!({ "items": [
                    { "slug": "notion", "name": "Notion", "authMethods": [{ "id": "notion.key", "kind": "api_key", "status": "available", "connectionMode": "credential_submit" }] },
                    { "slug": "zoom", "name": "Zoom", "authMethods": [{ "id": "zoom.oauth2", "kind": "oauth2", "status": "available" }] },
                ] }))
                .into_response(),
                "/api/v1/toolkits" => Json(json!({ "nextCursor": "second", "items": [
                    { "slug": "gmail", "name": "Gmail", "authMethods": [{ "id": "gmail.oauth2", "kind": "oauth2" }] },
                    { "slug": "slack", "name": "Slack", "authMethods": [{ "id": "slack.oauth2", "kind": "oauth2", "managedAvailable": true }] },
                ] }))
                .into_response(),
                "/api/v1/auth-configs" if sent["slug"] == "notion" => Json(json!({ "authConfigId": "made_for_notion" })).into_response(),
                "/api/v1/auth-configs" => Json(json!({ "items": [
                    { "id": "off", "toolkitSlug": "zoom", "disabled": true },
                    { "id": "gmail_config", "toolkitSlug": "gmail" },
                ] }))
                .into_response(),
                link if link.ends_with("/connect-links") => {
                    Json(json!({ "url": format!("https://apps.test/{}", sent["authConfigId"].as_str().unwrap_or("managed")), "connectionId": "conn_1" })).into_response()
                }
                "/api/v1/tools" => Json(json!({ "items": [tool("GMAIL_LIST", "gmail", false), tool("GMAIL_OLD", "gmail", true)] })).into_response(),
                "/api/v1/tools/search" => {
                    Json(json!({ "items": [tool("GMAIL_LIST", "gmail", false), tool("SLACK_LIST", "slack", false), tool("GMAIL_OLD", "gmail", true)] })).into_response()
                }
                "/api/v1/tools/GMAIL_LIST" => Json(tool("GMAIL_LIST", "gmail", false)).into_response(),
                "/api/v1/tools/GMAIL_LIST/execute" if sent["arguments"]["fail"] == true => Json(json!({ "successful": false, "data": "no such label" })).into_response(),
                "/api/v1/tools/GMAIL_LIST/execute" => Json(json!({ "successful": true, "data": { "from": sent["connectedAccountId"], "keyed": keyed } })).into_response(),
                "/api/v1/connections" => Json(json!({ "items": [{ "id": "conn_1", "toolkitSlug": "gmail", "status": "active" }] })).into_response(),
                "/api/v1/connections/conn_1" => Json(json!({})).into_response(),
                "/api/v1/connections/busy" => (StatusCode::CONFLICT, Json(json!({ "message": "This connection is in use." }))).into_response(),
                "/api/v1/connections/broken" => StatusCode::BAD_GATEWAY.into_response(),
                "/api/logo/gmail" => ([(header::CONTENT_TYPE, "image/svg+xml")], "<svg/>").into_response(),
                "/api/logo/page" => ([(header::CONTENT_TYPE, "text/html")], "<script/>").into_response(),
                "/api/logo/huge" => ([(header::CONTENT_TYPE, "image/png")], vec![0u8; MAX_ICON_BYTES + 1]).into_response(),
                _ => StatusCode::NOT_FOUND.into_response(),
            }
        }

        let asked = Asked::default();
        let log = asked.clone();
        let app = axum::Router::new().fallback(move |request: Request| {
            log.lock().unwrap().push(format!("{} {}", request.method(), request.uri().path()));
            answer(request)
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (Connector::new(&base, Some("key".into())).unwrap(), asked)
    }

    fn times(asked: &Asked, what: &str) -> usize {
        asked.lock().unwrap().iter().filter(|one| *one == what).count()
    }

    #[tokio::test]
    async fn the_catalog_reads_every_page_once() {
        let (connector, asked) = fake().await;
        let names: Vec<String> = connector.catalog().await.unwrap().apps.iter().map(|app| app.name.clone()).collect();
        assert_eq!(names, ["Gmail", "Notion", "Slack", "Zoom"]);
        connector.catalog().await.unwrap();
        assert_eq!(times(&asked, "GET /api/v1/toolkits"), 2);
        assert_eq!(name_now("notion").as_deref(), Some("Notion"));
        assert_eq!(connector.app("trello").await.unwrap_err(), ConnectorError::NotFound);
    }

    #[tokio::test]
    async fn only_apps_a_person_can_really_connect_are_ready() {
        let (connector, _) = fake().await;
        let mut ready: Vec<String> = connector.connectable().await.unwrap().into_iter().collect();
        ready.sort();
        assert_eq!(ready, ["gmail", "notion", "slack"]);
        let looking = Connector::new(&connector.base, None).unwrap();
        assert!(looking.connectable().await.unwrap().is_empty());
        assert!(looking.auth_configs().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_link_uses_the_set_up_we_have_or_makes_one() {
        let (connector, asked) = fake().await;
        let user = Uuid::new_v4();
        for (slug, address) in [("gmail", "https://apps.test/gmail_config"), ("slack", "https://apps.test/managed"), ("notion", "https://apps.test/made_for_notion")] {
            let app = connector.app(slug).await.unwrap();
            let link = connector.link(&app, user).await.unwrap();
            assert_eq!((link.url.as_str(), link.connection_id.as_str()), (address, "conn_1"));
        }
        assert_eq!(times(&asked, "POST /api/v1/auth-configs"), 1);
        let zoom = connector.app("zoom").await.unwrap();
        assert_eq!(connector.link(&zoom, user).await.unwrap_err(), ConnectorError::AppNotReady);
        let looking = Connector::new(&connector.base, None).unwrap();
        assert_eq!(looking.link(&zoom, user).await.unwrap_err(), ConnectorError::NotSetUp);
    }

    #[tokio::test]
    async fn actions_leave_out_retired_ones_and_other_apps() {
        let (connector, asked) = fake().await;
        let slugs = |actions: Vec<Action>| actions.into_iter().map(|a| a.slug).collect::<Vec<_>>();
        assert_eq!(slugs(connector.actions("gmail").await.unwrap()), ["GMAIL_LIST"]);
        assert_eq!(slugs(connector.search_actions("list email", "gmail", 8).await.unwrap()), ["GMAIL_LIST"]);
        assert!(connector.action("GMAIL_LIST").await.unwrap().reads_only);
        let before = asked.lock().unwrap().len();
        assert_eq!(connector.action("../connections").await.unwrap_err(), ConnectorError::NotFound);
        assert_eq!(asked.lock().unwrap().len(), before);
    }

    #[tokio::test]
    async fn running_an_action_gives_its_answer_or_says_what_the_app_said() {
        let (connector, _) = fake().await;
        let action = connector.action("GMAIL_LIST").await.unwrap();
        assert_eq!(connector.run(&action, "conn_1", &json!({})).await.unwrap(), json!({ "from": "conn_1", "keyed": true }));
        let refused = connector.run(&action, "conn_1", &json!({ "fail": true })).await.unwrap_err();
        assert!(matches!(&refused, ConnectorError::Refused(why) if why.contains("no such label")));
    }

    #[tokio::test]
    async fn disconnecting_is_done_when_the_connection_is_already_gone() {
        let (connector, asked) = fake().await;
        assert_eq!(connector.connections(Uuid::new_v4()).await.unwrap()[0].app, "gmail");
        assert_eq!(connector.disconnect("conn_1").await, Ok(()));
        assert_eq!(connector.disconnect("long_gone").await, Ok(()));
        assert_eq!(connector.disconnect("busy").await, Err(ConnectorError::Refused("This connection is in use.".into())));
        assert!(matches!(connector.disconnect("broken").await, Err(ConnectorError::Unreachable(_))));
        let before = asked.lock().unwrap().len();
        assert_eq!(connector.disconnect("../toolkits").await, Err(ConnectorError::NotFound));
        assert_eq!(asked.lock().unwrap().len(), before);
    }

    #[tokio::test]
    async fn an_icon_is_a_small_picture_or_nothing() {
        let (connector, _) = fake().await;
        assert_eq!(connector.icon("gmail").await.unwrap(), ("image/svg+xml".to_string(), b"<svg/>".to_vec()));
        for other in ["page", "huge", "missing"] {
            assert_eq!(connector.icon(other).await.unwrap_err(), ConnectorError::NotFound, "{other}");
        }
    }

    #[tokio::test]
    async fn a_connector_that_is_down_is_said_plainly() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        let down = Connector::new(&base, Some("key".into())).unwrap();
        for said in [down.catalog().await.unwrap_err(), down.icon("gmail").await.unwrap_err()] {
            assert!(said.to_string().starts_with("the connector can't be reached") && !said.to_string().contains(&base), "{said}");
        }
        assert_eq!(ConnectorError::NotSetUp.to_string(), "connecting apps isn't set up on this server");
        assert_eq!(ConnectorError::AppNotReady.to_string(), "this app isn't set up on this server yet");
        assert_eq!(ConnectorError::Refused("no".into()).to_string(), "no");
    }
}

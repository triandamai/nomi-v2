use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::{Form, FromRequest, Request, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use futures_util::{stream, StreamExt, TryStreamExt};
use http_body_util::Limited;
use nomi_i18n::Locale;
use nomi_sandbox::{FlySpritesConfig, FlySpritesProvider};
use nomi_settings::config;
use reqwest::Url;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::app::AppState;
use crate::configuration::{sandbox_config, SandboxBackend};
use crate::public_url;
use crate::routes::domain::env_suffix;
use crate::routes::preview_shares::report;
use crate::routes::project_sandbox::availability;
use crate::routes::shares::{reporter, REPORT_REASONS};
use crate::sandbox_store::{self as store, Desired, State as SandboxState};

const TOKEN_LENGTH: usize = 32;
const ROUTER: &str = "x-nomi-router";
/// The address the visitor opened, as the router saw it. A proxy in front of Nomi may put its own name
/// in `x-forwarded-host`.
const OPENED: &str = "x-nomi-opened";
const REPORT_PATH: &str = "/_nomi/report";
const NOMI_SITE: &str = "https://nomi.build";
const TRY_AGAIN_SECONDS: &str = "3";
const LOOK_AGAIN_SECONDS: &str = "30";
const BIGGEST_UPLOAD: usize = 10 * 1024 * 1024;
const CONNECT_WITHIN: Duration = Duration::from_secs(10);
const ANSWER_WITHIN: Duration = Duration::from_secs(60);
const NOMI_COOKIES: [&str; 2] = ["access_token", "refresh_token"];
const NOMI_COOKIE_PREFIX: &str = "nm_";
const PASSED_ON_BY_US: [&str; 14] = [
    "host",
    "connection",
    "keep-alive",
    "proxy-authorization",
    "proxy-connection",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
    "accept-encoding",
    "cookie",
    "origin",
    "referer",
    "forwarded",
];
const SAID_BY_US: [&str; 11] =
    ["connection", "keep-alive", "proxy-authenticate", "te", "trailer", "transfer-encoding", "upgrade", "set-cookie", "location", "referrer-policy", "x-frame-options"];

const CODE: [&str; 5] = ["ts", "js", "mjs", "cjs", "py"];
const NOT_FOR_VISITORS: [&str; 11] = ["sql", "prisma", "db", "sqlite", "md", "toml", "yml", "yaml", "lock", "log", "dockerfile"];

static LOGO_LIGHT: LazyLock<String> = LazyLock::new(|| picture(include_bytes!("share_door/nomi-logo-light.webp")));
static LOGO_DARK: LazyLock<String> = LazyLock::new(|| picture(include_bytes!("share_door/nomi-logo-dark.webp")));

fn picture(webp: &[u8]) -> String {
    format!("data:image/webp;base64,{}", base64::engine::general_purpose::STANDARD.encode(webp))
}

static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(CONNECT_WITHIN)
        .read_timeout(ANSWER_WITHIN)
        .build()
        .expect("a plain HTTP client")
});

pub fn token_for(key: &[u8; 32], share_id: Uuid) -> String {
    let mut token = hex::encode(Sha256::new().chain_update(key).chain_update(b"preview-share").chain_update(share_id.as_bytes()).finalize());
    token.truncate(TOKEN_LENGTH);
    token
}

pub fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

/// Where shared links live: `dev-<token>` next to the published apps, or `<token>` under a domain
/// of their own.
#[derive(Debug, Clone, PartialEq)]
pub struct ShareHome {
    before: &'static str,
    after: &'static str,
    pub domain: String,
}

impl ShareHome {
    fn with_the_apps(domain: String) -> Self {
        Self { before: BESIDE_APPS, after: env_suffix().unwrap_or_default(), domain }
    }

    fn of_its_own(domain: String) -> Self {
        Self { before: "", after: "", domain }
    }

    pub fn url(&self, token: &str) -> String {
        format!("https://{}{token}{}.{}/", self.before, self.after, self.domain)
    }

    fn token_in(&self, host: &str) -> Option<String> {
        let label = host.strip_suffix(&self.domain)?;
        if self.before.is_empty() {
            return (label.is_empty() || label.ends_with('.')).then(|| label.trim_end_matches('.').to_string());
        }
        label.strip_suffix('.')?.strip_prefix(self.before)?.strip_suffix(self.after).filter(|token| is_token(token)).map(str::to_string)
    }
}

const BESIDE_APPS: &str = "dev-";

fn is_token(text: &str) -> bool {
    text.len() == TOKEN_LENGTH && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether an app named `label` would sit where a shared link does.
pub fn is_share_label(label: &str) -> bool {
    label.strip_prefix(BESIDE_APPS).is_some_and(|rest| is_token(rest.strip_suffix("-staging").unwrap_or(rest)))
}

/// Every address shared links answer at; new ones are made at the first.
async fn share_homes(pool: &sqlx::PgPool) -> Vec<ShareHome> {
    let apps = config::current_in(pool, &config::DOMAINS).await.get("apps_base_domain").map(ShareHome::with_the_apps);
    let own = config::current_in(pool, &config::HOSTING).await.get("share_domain").map(ShareHome::of_its_own);
    let nomi = public_url::app_url().and_then(|url| Url::parse(&url).ok()?.host_str().map(str::to_string));
    [apps, own].into_iter().flatten().filter(|home| apart_from(&home.domain, nomi.as_deref())).collect()
}

pub async fn share_home(pool: &sqlx::PgPool) -> Option<ShareHome> {
    share_homes(pool).await.into_iter().next()
}

/// What Nomi's router at Cloudflare shows to say which address a visitor opened.
pub fn router_key(key: &[u8; 32]) -> String {
    hex::encode(Sha256::new().chain_update(key).chain_update(b"preview-router").finalize())
}

fn apart_from(domain: &str, nomi: Option<&str>) -> bool {
    let site = |host: &str| host.rsplit('.').take(2).map(str::to_lowercase).collect::<Vec<_>>();
    !domain.is_empty() && nomi.is_none_or(|nomi| site(nomi) != site(domain))
}

/// Puts the address the visitor opened in `Host` when Nomi's router brought the request.
fn as_opened(request: &mut Request, key: &[u8; 32]) {
    let headers = request.headers_mut();
    let opened = headers.remove(OPENED);
    let Some(shown) = headers.remove(ROUTER) else { return };
    if Sha256::digest(shown.as_bytes()) != Sha256::digest(router_key(key)) {
        return tracing::warn!("a shared link came in with a key that isn't this Nomi's; press Test connection in Admin → App hosting to give the router the right one");
    }
    if let Some(opened) = opened.or_else(|| headers.get("x-forwarded-host").cloned()) {
        headers.insert(header::HOST, opened);
    }
}

fn host_of(request: &Request) -> Option<String> {
    let host = request.headers().get(header::HOST).and_then(|value| value.to_str().ok()).or_else(|| request.uri().host())?;
    Some(host.split(':').next()?.trim_end_matches('.').to_lowercase())
}

pub async fn at_the_door(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    as_opened(&mut request, &state.settings_key);
    let matched = match host_of(&request) {
        Some(host) => share_homes(&state.pool).await.into_iter().find_map(|home| home.token_in(&host).map(|token| (home, token))),
        None => None,
    };
    match matched {
        Some((home, token)) => Visit::new(&request).open(&state, &home.domain, &token, request).await,
        None => next.run(request).await,
    }
}

#[derive(sqlx::FromRow)]
struct Shared {
    id: Uuid,
    project_id: Uuid,
    provider: Option<String>,
    preview_url: Option<String>,
}

async fn shared(pool: &sqlx::PgPool, token: &str) -> Result<Option<Shared>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.id, s.project_id, b.provider, CASE WHEN b.state = 'running' THEN b.preview_url END AS preview_url \
         FROM preview_shares s JOIN projects p ON p.id = s.project_id LEFT JOIN project_sandboxes b ON b.project_id = p.id \
         WHERE s.token_hash = $1 AND s.revoked_at IS NULL AND s.expires_at > now() \
           AND NOT EXISTS (SELECT 1 FROM users u WHERE u.id = p.user_id AND u.deleted_at IS NOT NULL)",
    )
    .bind(token_hash(token))
    .fetch_optional(pool)
    .await
}

struct Visit {
    locale: Locale,
    opens_a_page: bool,
}

#[derive(Deserialize)]
struct Report {
    reason: String,
}

impl Visit {
    fn new(request: &Request) -> Self {
        let said = |name: &str| request.headers().get(name).and_then(|value| value.to_str().ok());
        let opens_a_page = request.method() == Method::GET && said("sec-fetch-dest").map_or_else(|| said("accept").is_some_and(|kinds| kinds.contains("text/html")), |dest| dest == "document");
        let locale = if said("accept-language").is_some_and(|spoken| spoken.to_lowercase().starts_with("en")) { Locale::En } else { Locale::Id };
        Visit { locale, opens_a_page }
    }

    async fn open(&self, state: &AppState, domain: &str, token: &str, request: Request) -> Response {
        let shared = match shared(&state.pool, token).await {
            Ok(Some(shared)) => shared,
            Ok(None) => return self.says(StatusCode::GONE, "gone"),
            Err(error) => {
                tracing::error!(%error, "couldn't look up a shared app");
                return self.says(StatusCode::SERVICE_UNAVAILABLE, "resting");
            }
        };
        if request.uri().path() == REPORT_PATH {
            return self.report(state, &shared, request).await;
        }
        if kept_inside(request.uri().path()) {
            return StatusCode::NOT_FOUND.into_response();
        }
        if request.headers().contains_key(header::UPGRADE) {
            return StatusCode::UPGRADE_REQUIRED.into_response();
        }
        if !PACE.wait_for(shared.id).await {
            return (StatusCode::TOO_MANY_REQUESTS, [(header::RETRY_AFTER, "10")]).into_response();
        }
        let Some(preview_url) = &shared.preview_url else {
            return self.not_running(state, shared.project_id).await;
        };
        if self.opens_a_page {
            if let Ok(mut conn) = state.pool.acquire().await {
                let _ = store::touch_active(&mut conn, shared.project_id).await;
            }
            let suffix = format!(".{}", domain.trim_start_matches('.'));
            crate::relay_backend::sync_dev_preview_origins_for_project(
                &state.pool,
                &state.http_client,
                Some(&state.settings_key),
                None,
                shared.project_id,
                Some(&suffix),
            )
            .await;
        }
        self.pass_on(state, shared.project_id, preview_url, shared.provider.as_deref(), request).await
    }

    async fn not_running(&self, state: &AppState, project_id: Uuid) -> Response {
        if !self.opens_a_page {
            return (StatusCode::SERVICE_UNAVAILABLE, [(header::RETRY_AFTER, TRY_AGAIN_SECONDS)]).into_response();
        }
        match why_not_running(state, project_id).await {
            Ok(NotRunning::Starting) => self.opening(),
            Ok(NotRunning::Inactive) => self.inactive(),
            Ok(NotRunning::Unavailable) => self.says(StatusCode::SERVICE_UNAVAILABLE, "resting"),
            Err(error) => {
                tracing::error!(%error, %project_id, "couldn't look up a shared app's sandbox");
                self.says(StatusCode::SERVICE_UNAVAILABLE, "resting")
            }
        }
    }

    async fn pass_on(&self, state: &AppState, project_id: Uuid, preview_url: &str, provider: Option<&str>, request: Request) -> Response {
        let Some(outgoing) = outgoing(preview_url, provider, request).await else {
            return self.says(StatusCode::SERVICE_UNAVAILABLE, "resting");
        };
        let answer = match outgoing.send().await {
            Ok(answer) => answer,
            Err(error) => {
                tracing::debug!(error = %error.without_url(), "a shared app didn't answer");
                if let Ok(mut conn) = state.pool.acquire().await {
                    let _ = store::check_soon(&mut conn, project_id).await;
                }
                return self.not_there_yet();
            }
        };
        if matches!(answer.status(), StatusCode::BAD_GATEWAY | StatusCode::SERVICE_UNAVAILABLE | StatusCode::GATEWAY_TIMEOUT) && self.opens_a_page {
            if let Ok(mut conn) = state.pool.acquire().await {
                let _ = store::check_soon(&mut conn, project_id).await;
            }
            return self.opening();
        }
        self.hand_over(preview_url, answer)
    }

    fn not_there_yet(&self) -> Response {
        if self.opens_a_page {
            self.opening()
        } else {
            StatusCode::BAD_GATEWAY.into_response()
        }
    }

    fn hand_over(&self, preview_url: &str, answer: reqwest::Response) -> Response {
        let is_page = self.opens_a_page && answer.headers().get(header::CONTENT_TYPE).is_some_and(|kind| kind.as_bytes().starts_with(b"text/html"));
        let mut headers = HeaderMap::new();
        for (name, value) in answer.headers() {
            if !SAID_BY_US.contains(&name.as_str()) && !(is_page && name == header::CONTENT_LENGTH) {
                headers.append(name.clone(), value.clone());
            }
        }
        for cookie in answer.headers().get_all(header::SET_COOKIE).iter().filter_map(|value| value.to_str().ok()) {
            if let Ok(cookie) = HeaderValue::from_str(&for_this_address_only(cookie)) {
                headers.append(header::SET_COOKIE, cookie);
            }
        }
        if let Some(there) = answer.headers().get(header::LOCATION).and_then(|value| value.to_str().ok()) {
            if let Ok(there) = HeaderValue::from_str(&within_the_app(preview_url, there)) {
                headers.insert(header::LOCATION, there);
            }
        }
        if is_page {
            headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
        }
        let status = answer.status();
        let bytes = answer.bytes_stream().map_err(std::io::Error::other);
        let body = if is_page { Body::from_stream(bytes.chain(stream::once(std::future::ready(Ok(self.badge().into()))))) } else { Body::from_stream(bytes) };
        guarded((status, headers, body).into_response())
    }

    async fn report(&self, state: &AppState, shared: &Shared, request: Request) -> Response {
        if request.method() != Method::POST {
            return self.page(StatusCode::OK, "report", &self.report_form());
        }
        let who = reporter(request.headers(), None);
        let Ok(Form(Report { reason })) = Form::<Report>::from_request(request, &()).await else {
            return self.page(StatusCode::BAD_REQUEST, "report", &self.report_form());
        };
        if !REPORT_REASONS.contains(&reason.as_str()) {
            return self.page(StatusCode::BAD_REQUEST, "report", &self.report_form());
        }
        match report(&state.pool, shared.id, &reason, &who).await {
            Ok(()) => self.says(StatusCode::OK, "report_thanks"),
            Err(error) => {
                tracing::error!(%error, "couldn't save a report");
                self.page(StatusCode::INTERNAL_SERVER_ERROR, "report", &self.report_form())
            }
        }
    }

    fn t(&self, key: &str) -> String {
        self.locale.t(&format!("shared_app.{key}"))
    }

    fn opening(&self) -> Response {
        let mut page = self.page(StatusCode::SERVICE_UNAVAILABLE, "opening", "<span class=\"wait\" aria-hidden=\"true\"></span>");
        page.headers_mut().insert(header::REFRESH, HeaderValue::from_static(TRY_AGAIN_SECONDS));
        page
    }

    fn inactive(&self) -> Response {
        let mut page = self.says(StatusCode::SERVICE_UNAVAILABLE, "inactive");
        page.headers_mut().insert(header::REFRESH, HeaderValue::from_static(LOOK_AGAIN_SECONDS));
        page
    }

    fn says(&self, status: StatusCode, what: &str) -> Response {
        self.page(status, what, "")
    }

    fn page(&self, status: StatusCode, what: &str, more: &str) -> Response {
        let (title, text) = (self.t(&format!("{what}_title")), self.t(&format!("{what}_text")));
        let html = include_str!("share_door/page.html").replace("{lang}", self.locale.code()).replace("{title}", &title).replace("{text}", &text).replace("{more}", more).replace("{logo_light}", &LOGO_LIGHT).replace("{logo_dark}", &LOGO_DARK);
        guarded((status, [(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], html).into_response())
    }

    fn report_form(&self) -> String {
        let reasons: String = REPORT_REASONS
            .iter()
            .map(|reason| format!("<label><input type=\"radio\" name=\"reason\" value=\"{reason}\" required>{}</label>", self.t(&format!("reason_{reason}"))))
            .collect();
        format!("<form method=\"post\" action=\"{REPORT_PATH}\">{reasons}<button>{}</button><a href=\"/\">{}</a></form>", self.t("report_send"), self.t("back"))
    }

    fn badge(&self) -> String {
        include_str!("share_door/badge.html").replace("{site}", NOMI_SITE).replace("{made_in}", &self.t("made_in")).replace("{report_path}", REPORT_PATH).replace("{report}", &self.t("report"))
    }
}

enum NotRunning {
    Starting,
    Inactive,
    Unavailable,
}

async fn why_not_running(state: &AppState, project_id: Uuid) -> Result<NotRunning, sqlx::Error> {
    let config = sandbox_config().await;
    let mut conn = state.pool.acquire().await?;
    let Some(found) = availability(&mut conn, project_id, None, config.as_ref()).await? else { return Ok(NotRunning::Unavailable) };
    let Some(status) = found.status.filter(|status| status.desired == Desired::Running) else { return Ok(NotRunning::Inactive) };
    if !found.available {
        return Ok(NotRunning::Unavailable);
    }
    if status.state == SandboxState::Running {
        store::retry_preview(&mut conn, project_id).await?;
    }
    Ok(NotRunning::Starting)
}

async fn outgoing(preview_url: &str, provider: Option<&str>, request: Request) -> Option<reqwest::RequestBuilder> {
    let base = Url::parse(preview_url).ok()?;
    let at = request.uri().path_and_query().map_or("/", |at| at.as_str()).to_string();
    let headers = for_the_app(request.headers(), &base);
    let method = request.method().clone();
    let body = reqwest::Body::wrap_stream(Body::new(Limited::new(request.into_body(), BIGGEST_UPLOAD)).into_data_stream().map_err(std::io::Error::other));
    if provider == Some("fly") {
        let config = sandbox_config().await.filter(|config| matches!(config.backend, SandboxBackend::Fly { .. }))?;
        let mut headers = headers;
        headers.remove(header::AUTHORIZATION);
        let sprites = FlySpritesProvider::new(FlySpritesConfig { base_url: config.api_base, api_token: config.api_key, image: None }, HTTP.clone());
        return sprites.preview_request(preview_url, method, &at, headers, body).ok();
    }
    let target = base.join(&at).ok().filter(|target| target.origin() == base.origin())?;
    Some(HTTP.request(method, target).headers(headers).body(body))
}

fn for_the_app(sent: &HeaderMap, base: &Url) -> HeaderMap {
    let mut headers = HeaderMap::new();
    for (name, value) in sent {
        if !PASSED_ON_BY_US.contains(&name.as_str()) && !name.as_str().starts_with("x-forwarded-") && name != "x-real-ip" {
            headers.append(name.clone(), value.clone());
        }
    }
    let cookies = sent.get_all(header::COOKIE).iter().filter_map(|value| value.to_str().ok()).flat_map(|line| line.split(';')).map(str::trim);
    let cookies: Vec<&str> = cookies.filter(|cookie| !cookie.is_empty() && !is_nomis(cookie)).collect();
    if let Some(cookies) = HeaderValue::from_str(&cookies.join("; ")).ok().filter(|_| !cookies.is_empty()) {
        headers.insert(header::COOKIE, cookies);
    }
    let here = sent.get(header::HOST).and_then(|host| host.to_str().ok()).unwrap_or_default();
    for name in [header::ORIGIN, header::REFERER] {
        let Some(said) = sent.get(&name).and_then(|value| value.to_str().ok()) else { continue };
        let ours = Url::parse(said).ok().filter(|url| url.host_str().is_some_and(|host| here.split(':').next() == Some(host)));
        let told = match ours {
            Some(_) if name == header::ORIGIN => base.origin().ascii_serialization(),
            Some(url) => base.join(url.path()).map(String::from).unwrap_or_default(),
            None => said.to_string(),
        };
        if let Ok(told) = HeaderValue::from_str(&told) {
            headers.insert(name, told);
        }
    }
    headers
}

fn is_nomis(cookie: &str) -> bool {
    let name = cookie.split('=').next().unwrap_or_default();
    NOMI_COOKIES.contains(&name) || name.starts_with(NOMI_COOKIE_PREFIX)
}

fn for_this_address_only(cookie: &str) -> String {
    cookie.split(';').map(str::trim).filter(|part| !part.to_lowercase().starts_with("domain=")).collect::<Vec<_>>().join("; ")
}

fn within_the_app(preview_url: &str, there: &str) -> String {
    let (Ok(base), Ok(target)) = (Url::parse(preview_url), Url::parse(there)) else { return there.to_string() };
    if base.origin() == target.origin() {
        target.as_str()[base.origin().ascii_serialization().len()..].to_string()
    } else {
        there.to_string()
    }
}

fn guarded(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    response
}

fn kept_inside(path: &str) -> bool {
    let path = percent_decoded(path).to_lowercase();
    if path.starts_with("/__open-in-editor") || path.contains("\\") {
        return true;
    }
    if path.contains("/node_modules/") && !path.contains("/.env") {
        return path.split('/').any(|part| part == "..");
    }
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let name = parts.last().copied().unwrap_or_default();
    let hidden = parts.iter().any(|part| part.starts_with('.') && !matches!(*part, ".svelte-kit" | ".well-known" | ".vite" | ".astro"));
    let kind = name.rsplit_once('.').map_or(name, |(_, kind)| kind);
    let in_a_server_folder = parts.iter().rev().skip(1).any(|part| *part == "server") && CODE.contains(&kind);
    let runs_on_the_server = in_a_server_folder || parts.windows(2).any(|pair| pair[0].ends_with("lib") && pair[1] == "server") || name.contains(".server.") || name.starts_with("+server.");
    let about_the_project = NOT_FOR_VISITORS.contains(&kind) || name.contains(".config.") || matches!(name, "package.json" | "package-lock.json" | "tsconfig.json");
    hidden || runs_on_the_server || about_the_project
}

pub(crate) fn percent_decoded(path: &str) -> String {
    let mut out = Vec::with_capacity(path.len());
    let mut left = path.as_bytes();
    while let [byte, rest @ ..] = left {
        let decoded = rest.get(..2).filter(|_| *byte == b'%').and_then(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok());
        out.push(decoded.unwrap_or(*byte));
        left = if decoded.is_some() { &rest[2..] } else { rest };
    }
    String::from_utf8_lossy(&out).into_owned()
}

static PACE: LazyLock<Pace> = LazyLock::new(Pace::default);

const A_SECOND: u32 = 60;
const AT_ONCE: u32 = 240;
const LONGEST_WAIT: Duration = Duration::from_secs(10);
const LINKS_REMEMBERED: usize = 10_000;

#[derive(Default)]
struct Pace {
    due: Mutex<HashMap<Uuid, Instant>>,
}

impl Pace {
    async fn wait_for(&self, share: Uuid) -> bool {
        match self.turn(share, Instant::now()) {
            Some(wait) if wait.is_zero() => true,
            Some(wait) => {
                tokio::time::sleep(wait).await;
                true
            }
            None => false,
        }
    }

    fn turn(&self, share: Uuid, now: Instant) -> Option<Duration> {
        let mut due = self.due.lock().unwrap_or_else(|e| e.into_inner());
        if due.len() > LINKS_REMEMBERED {
            due.retain(|_, at| *at > now);
        }
        let at = due.get(&share).copied().unwrap_or(now).max(now);
        let wait = (at - now).saturating_sub(Duration::from_secs(1) * AT_ONCE / A_SECOND);
        if wait > LONGEST_WAIT {
            return None;
        }
        due.insert(share, at + Duration::from_secs(1) / A_SECOND);
        Some(wait)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_paced_then_refused_and_never_holds_up_another() {
        let (pace, now, busy) = (Pace::default(), Instant::now(), Uuid::new_v4());
        let waits: Vec<_> = (0..900).map(|_| pace.turn(busy, now)).collect();
        assert_eq!(waits[239], Some(Duration::ZERO));
        assert!(waits[300].is_some_and(|wait| wait > Duration::ZERO && wait <= Duration::from_secs(2)), "{:?}", waits[300]);
        assert_eq!(waits[899], None);
        assert_eq!(pace.turn(Uuid::new_v4(), now), Some(Duration::ZERO));
        assert_eq!(pace.turn(busy, now + Duration::from_secs(30)), Some(Duration::ZERO));
    }

    #[test]
    fn the_domain_stands_apart_from_nomis_own() {
        assert!(apart_from("cobain.app", Some("app.nomi.build")));
        assert!(!apart_from("coba.nomi.build", Some("app.nomi.build")));
        assert!(!apart_from("nomi.build", Some("app.nomi.build")));
        assert!(!apart_from("", Some("app.nomi.build")));
        assert!(apart_from("share.localhost", Some("localhost")));
    }

    #[test]
    fn a_token_is_read_from_the_address_only() {
        let at = |host: &str| ShareHome::of_its_own("cobain.app".into()).token_in(&host_of(&Request::builder().header("host", host).body(Body::empty()).unwrap())?);
        assert_eq!(at("ab12.cobain.app").as_deref(), Some("ab12"));
        assert_eq!(at("AB12.Cobain.App:443").as_deref(), Some("ab12"));
        assert_eq!(at("cobain.app").as_deref(), Some(""));
        assert_eq!(at("jahatcobain.app"), None);
        assert_eq!(at("app.nomi.build"), None);
    }
}

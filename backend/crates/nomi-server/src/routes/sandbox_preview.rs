//! The live preview of a project whose workspace has a private provider address (Fly Sprites):
//! every request, asset and WebSocket goes through here, so the provider's organization-wide
//! credential stays on the server. The browser holds a grant that opens one project's preview for
//! one person and nothing else; access to the project is checked again on every request.

use std::sync::LazyLock;
use std::time::Duration;

use axum::body::Body;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, Request, Response, StatusCode};
use axum::response::IntoResponse;
use futures_util::{SinkExt, StreamExt, TryStreamExt};
use hmac::{Hmac, Mac};
use nomi_sandbox::{FlySpritesConfig, FlySpritesProvider};
use sha2::Sha256;
use tokio_tungstenite::tungstenite;
use tokio_tungstenite::tungstenite::protocol::Role;
use tokio_tungstenite::WebSocketStream;
use uuid::Uuid;

use super::project_sandbox::{describe, wake, RUNTIME_SANDBOX};
use crate::app::AppState;
use crate::configuration::{sandbox_config, SandboxBackend, SandboxConfig};
use crate::sandbox_store::{self as store, State as SandboxState};

pub const GRANT_HEADER: &str = "x-nomi-preview-grant";
/// Why Nomi, rather than the app, answered: `waking` (ask again shortly), `failed`, `expired` (the
/// grant), `closed` (no access to the project) or `unanswered` (the app didn't).
pub const STATE_HEADER: &str = "x-nomi-preview-state";
const RETRY_SECS: &str = "3";
/// Grants change once per window and live for one to two of them, so asking for the status again
/// gives the page the same address and never reloads its frame.
const GRANT_WINDOW_SECS: i64 = 6 * 60 * 60;
/// How long the workspace has to start answering; the answer itself may stream for longer.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| client(false));
/// A WebSocket handshake only exists on HTTP/1.1.
static HTTP1: LazyLock<reqwest::Client> = LazyLock::new(|| client(true));

fn client(http1: bool) -> reqwest::Client {
    let builder = reqwest::Client::builder().no_proxy().connect_timeout(CONNECT_TIMEOUT).redirect(reqwest::redirect::Policy::none());
    if http1 { builder.http1_only() } else { builder }.build().expect("preview client")
}

fn signature(key: &[u8; 32], project: Uuid, user: Uuid, until: i64) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(format!("sandbox-preview:{project}:{user}:{until}").as_bytes());
    mac
}

/// A grant to open `project`'s preview as `user`.
pub fn mint_grant(key: &[u8; 32], project: Uuid, user: Uuid, now: i64) -> String {
    let until = (now.div_euclid(GRANT_WINDOW_SECS) + 2) * GRANT_WINDOW_SECS;
    format!("{}.{until}.{}", user.simple(), hex::encode(signature(key, project, user, until).finalize().into_bytes()))
}

/// Who a grant for `project` was given to and when it runs out; `None` for anything else.
pub fn open_grant(key: &[u8; 32], project: Uuid, grant: &str, now: i64) -> Option<(Uuid, i64)> {
    let mut parts = grant.split('.');
    let (user, until, mac) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, hex::decode(parts.next()?).ok()?);
    if parts.next().is_some() || now >= until {
        return None;
    }
    signature(key, project, user, until).verify_slice(&mac).ok()?;
    Some((user, until))
}

/// Whether this configuration's previews are private and so go through the proxy.
pub fn is_private(config: Option<&SandboxConfig>) -> bool {
    config.is_some_and(|c| matches!(c.backend, SandboxBackend::Fly { .. }))
}

fn refuse(status: StatusCode, state: &'static str, why: &'static str) -> Response<Body> {
    marked((status, why).into_response(), state)
}

fn marked(mut response: Response<Body>, state: &'static str) -> Response<Body> {
    response.headers_mut().insert(STATE_HEADER, HeaderValue::from_static(state));
    response
}

fn waking() -> Response<Body> {
    let mut response = refuse(StatusCode::SERVICE_UNAVAILABLE, "waking", "the workspace is waking up");
    response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static(RETRY_SECS));
    response
}

fn unavailable() -> Response<Body> {
    refuse(StatusCode::SERVICE_UNAVAILABLE, "failed", "the preview isn't available right now")
}

fn failed(error: impl std::fmt::Display) -> Response<Body> {
    tracing::error!(%error, "workspace preview");
    refuse(StatusCode::INTERNAL_SERVER_ERROR, "failed", "something went wrong")
}

fn bad_gateway(project: Uuid, error: impl std::fmt::Display) -> Response<Body> {
    let error = nomi_sandbox::redact::redact_urls(&error.to_string());
    tracing::warn!(%project, %error, "workspace preview unreachable");
    refuse(StatusCode::BAD_GATEWAY, "unanswered", "the app didn't answer")
}

/// Fly's own answer when the workspace is up (a request wakes it) but its dev server isn't.
fn nothing_listens(said: &[u8]) -> bool {
    let said = String::from_utf8_lossy(said);
    ["service_unreachable", "service_not_running", "service_start_timeout"].iter().any(|code| said.contains(code))
}

/// The app may be gone while its workspace is up: the worker looks at it now, not at its next round.
async fn look_at_it(state: &AppState, project: Uuid) {
    let asked = async { store::check_soon(&mut *state.pool.acquire().await?, project).await };
    if let Err(error) = asked.await {
        tracing::warn!(%project, %error, "asking for a look at an app that doesn't answer failed");
    }
}

/// What a request or response carries for one connection only, or for Nomi rather than the app.
fn stays_here(name: &HeaderName) -> bool {
    let name = name.as_str();
    matches!(
        name,
        "host" | "connection" | "upgrade" | "keep-alive" | "te" | "trailer" | "transfer-encoding" | "content-length" | "expect"
            | "authorization" | "origin" | "referer" | "accept-encoding" | "forwarded" | "x-real-ip" | "true-client-ip" | "cdn-loop"
            | "x-client-version" | "x-device-id" | "x-tab-id" | "location" | "set-cookie" | "alt-svc" | "strict-transport-security"
    ) || ["proxy-", "x-nomi-", "x-forwarded-", "cf-", "sec-websocket-"].iter().any(|prefix| name.starts_with(prefix))
}

fn request_headers(from: &HeaderMap, preview_origin: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    for (name, value) in from.iter().filter(|(name, _)| !stays_here(name)) {
        headers.append(name, value.clone());
    }
    // The app sees its own address, so its same-origin checks hold.
    if from.contains_key(header::ORIGIN) {
        if let Ok(origin) = HeaderValue::from_str(preview_origin) {
            headers.insert(header::ORIGIN, origin);
        }
    }
    headers
}

fn response_headers(from: &HeaderMap, preview: &reqwest::Url) -> HeaderMap {
    let mut headers = HeaderMap::new();
    for (name, value) in from.iter().filter(|(name, _)| !stays_here(name)) {
        headers.append(name, value.clone());
    }
    for cookie in from.get_all(header::SET_COOKIE).iter().filter_map(|c| c.to_str().ok()) {
        let kept: Vec<&str> = cookie.split(';').map(str::trim).filter(|part| !part.to_ascii_lowercase().starts_with("domain=")).collect();
        if let Ok(cookie) = HeaderValue::from_str(&kept.join("; ")) {
            headers.append(header::SET_COOKIE, cookie);
        }
    }
    if let Some(location) = from.get(header::LOCATION).and_then(|l| l.to_str().ok()) {
        let own = reqwest::Url::parse(location).ok().filter(|to| to.origin() == preview.origin()).map(|to| {
            let query = to.query().map(|q| format!("?{q}")).unwrap_or_default();
            let fragment = to.fragment().map(|f| format!("#{f}")).unwrap_or_default();
            format!("{}{query}{fragment}", to.path())
        });
        if let Ok(location) = HeaderValue::from_str(own.as_deref().unwrap_or(location)) {
            headers.insert(header::LOCATION, location);
        }
    }
    headers
}

/// `ANY /api/projects/:id/sandbox/preview/*path`
pub async fn proxy(State(state): State<AppState>, Path(params): Path<Vec<(String, String)>>, ws: Option<WebSocketUpgrade>, request: Request<Body>) -> Response<Body> {
    let Some(project) = params.iter().find(|(name, _)| name == "id").and_then(|(_, id)| id.parse::<Uuid>().ok()) else {
        return refuse(StatusCode::NOT_FOUND, "closed", "project not found");
    };
    let now = chrono::Utc::now().timestamp();
    let opened = request.headers().get(GRANT_HEADER).and_then(|g| g.to_str().ok()).and_then(|g| open_grant(&state.settings_key, project, g, now));
    let Some((user, until)) = opened else {
        return refuse(StatusCode::UNAUTHORIZED, "expired", "open the preview from the project");
    };
    let current = match describe(&state, project, user).await {
        Ok(current) => current,
        Err(refused) => return marked(refused.into_response(), "closed"),
    };
    let Some(config) = sandbox_config().await.filter(|c| is_private(Some(c))) else {
        return unavailable();
    };
    let document = request.method() == Method::GET && request.headers().get(header::ACCEPT).and_then(|a| a.to_str().ok()).is_some_and(|a| a.contains("text/html"));
    let Some(preview_url) = current.preview_url.clone() else {
        if current.runtime != RUNTIME_SANDBOX || !current.available || !current.preview_ready || current.state == SandboxState::Running.as_str() && current.error.is_some() {
            return unavailable();
        }
        if let Err(error) = wake(&state, project).await {
            return failed(error);
        }
        return waking();
    };
    let explicit_suffix = std::env::var("PREVIEW_HOST_SUFFIX").ok();
    let app_url = crate::public_url::app_url();
    let observed_suffix = request
        .headers()
        .get(header::ORIGIN)
        .or_else(|| request.headers().get(header::REFERER))
        .and_then(|v| v.to_str().ok())
        .and_then(|val| {
            crate::relay_backend::validated_observed_preview_suffix(
                project,
                val,
                explicit_suffix.as_deref(),
                app_url.as_deref(),
            )
        });
    if document {
        // A preview open in its own tab is use, like the workspace page's heartbeat.
        match state.pool.acquire().await {
            Ok(mut conn) => {
                let _ = store::touch_active(&mut conn, project).await;
            }
            Err(error) => return failed(error),
        }
    }
    if document || observed_suffix.as_deref().is_some_and(|s| !crate::relay_backend::is_project_origin_synced(project, s)) {
        crate::relay_backend::sync_dev_preview_origins_for_project(
            &state.pool,
            &state.http_client,
            Some(&state.settings_key),
            None,
            project,
            observed_suffix.as_deref(),
        )
        .await;
    }
    // The path as it was sent: the extractor would have decoded it.
    let raw = request.uri().path().split_once("/sandbox/preview").map_or("", |(_, rest)| rest);
    let query = request.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
    let target = format!("/{}{query}", raw.trim_start_matches('/'));

    let provider = |client: &reqwest::Client| {
        FlySpritesProvider::new(FlySpritesConfig { base_url: config.api_base.clone(), api_token: config.api_key.clone(), image: None }, client.clone())
    };
    let preview = match reqwest::Url::parse(&preview_url) {
        Ok(url) => url,
        Err(error) => return bad_gateway(project, error),
    };
    let headers = request_headers(request.headers(), &preview.origin().ascii_serialization());
    if let Some(ws) = ws {
        return open_socket(project, until - now, ws, request.headers(), provider(&HTTP1), &preview_url, &target, headers).await;
    }

    let method = request.method().clone();
    let body = if matches!(method, Method::GET | Method::HEAD) {
        reqwest::Body::default()
    } else {
        reqwest::Body::wrap_stream(request.into_body().into_data_stream().map_err(std::io::Error::other))
    };
    let upstream = match provider(&HTTP).preview_request(&preview_url, method, &target, headers, body) {
        Ok(ready) => ready,
        Err(error) => return bad_gateway(project, error),
    };
    let upstream = match tokio::time::timeout(ANSWER_TIMEOUT, upstream.send()).await {
        Ok(Ok(answer)) => answer,
        Ok(Err(error)) => {
            look_at_it(&state, project).await;
            return bad_gateway(project, error);
        }
        Err(_) => {
            look_at_it(&state, project).await;
            return refuse(StatusCode::GATEWAY_TIMEOUT, "unanswered", "the app took too long to answer");
        }
    };
    let (status, answered) = (upstream.status(), upstream.headers().clone());
    let body = if matches!(status, StatusCode::BAD_GATEWAY | StatusCode::SERVICE_UNAVAILABLE) {
        let said = match tokio::time::timeout(ANSWER_TIMEOUT, upstream.bytes()).await {
            Ok(Ok(said)) => said,
            Ok(Err(error)) => return bad_gateway(project, error),
            Err(_) => return refuse(StatusCode::GATEWAY_TIMEOUT, "unanswered", "the app took too long to answer"),
        };
        if nothing_listens(&said) {
            look_at_it(&state, project).await;
            return bad_gateway(project, "nothing listens in the workspace");
        }
        Body::from(said)
    } else {
        Body::from_stream(upstream.bytes_stream().map_err(std::io::Error::other))
    };
    let mut response = Response::new(Body::empty());
    *response.status_mut() = status;
    *response.headers_mut() = response_headers(&answered, &preview);
    *response.body_mut() = body;
    response
}

/// Opens the workspace's side first, so the browser's upgrade is only accepted once there is
/// something to talk to. The socket ends when the grant does.
#[allow(clippy::too_many_arguments)]
async fn open_socket(project: Uuid, lasts: i64, ws: WebSocketUpgrade, asked: &HeaderMap, provider: FlySpritesProvider, preview_url: &str, target: &str, mut headers: HeaderMap) -> Response<Body> {
    headers.insert(header::CONNECTION, HeaderValue::from_static("Upgrade"));
    headers.insert(header::UPGRADE, HeaderValue::from_static("websocket"));
    headers.insert(header::SEC_WEBSOCKET_VERSION, HeaderValue::from_static("13"));
    for name in [header::SEC_WEBSOCKET_KEY, header::SEC_WEBSOCKET_PROTOCOL] {
        if let Some(value) = asked.get(&name) {
            headers.insert(name, value.clone());
        }
    }
    let ready = match provider.preview_request(preview_url, Method::GET, target, headers, reqwest::Body::default()) {
        Ok(ready) => ready,
        Err(error) => return bad_gateway(project, error),
    };
    let answer = match tokio::time::timeout(ANSWER_TIMEOUT, ready.send()).await {
        Ok(Ok(answer)) if answer.status() == StatusCode::SWITCHING_PROTOCOLS => answer,
        Ok(Ok(answer)) => return bad_gateway(project, format!("socket refused with {}", answer.status())),
        Ok(Err(error)) => return bad_gateway(project, error),
        Err(_) => return refuse(StatusCode::GATEWAY_TIMEOUT, "unanswered", "the app took too long to answer"),
    };
    let protocol = answer.headers().get(header::SEC_WEBSOCKET_PROTOCOL).and_then(|p| p.to_str().ok()).map(str::to_string);
    let upstream = match answer.upgrade().await {
        Ok(upgraded) => WebSocketStream::from_raw_socket(upgraded, Role::Client, None).await,
        Err(error) => return bad_gateway(project, error),
    };
    let ws = match protocol {
        Some(protocol) => ws.protocols([protocol]),
        None => ws,
    };
    ws.on_upgrade(move |browser| async move {
        let _ = tokio::time::timeout(Duration::from_secs(lasts.max(0) as u64), relay(browser, upstream)).await;
    })
}

async fn relay(browser: WebSocket, app: WebSocketStream<reqwest::Upgraded>) {
    let (mut to_browser, mut from_browser) = browser.split();
    let (mut to_app, mut from_app) = app.split();
    loop {
        tokio::select! {
            sent = from_browser.next() => {
                let Some(Ok(message)) = sent else { break };
                let ends = matches!(message, Message::Close(_));
                if to_app.send(for_app(message)).await.is_err() || ends { break }
            }
            sent = from_app.next() => {
                let Some(Ok(message)) = sent else { break };
                let Some(message) = for_browser(message) else { continue };
                let ends = matches!(message, Message::Close(_));
                if to_browser.send(message).await.is_err() || ends { break }
            }
        }
    }
    let _ = to_app.close().await;
    let _ = to_browser.close().await;
}

fn for_app(message: Message) -> tungstenite::Message {
    match message {
        Message::Text(text) => tungstenite::Message::Text(text),
        Message::Binary(bytes) => tungstenite::Message::Binary(bytes),
        Message::Ping(bytes) => tungstenite::Message::Ping(bytes),
        Message::Pong(bytes) => tungstenite::Message::Pong(bytes),
        Message::Close(frame) => tungstenite::Message::Close(frame.map(|f| tungstenite::protocol::CloseFrame { code: f.code.into(), reason: f.reason })),
    }
}

fn for_browser(message: tungstenite::Message) -> Option<Message> {
    Some(match message {
        tungstenite::Message::Text(text) => Message::Text(text),
        tungstenite::Message::Binary(bytes) => Message::Binary(bytes),
        tungstenite::Message::Ping(bytes) => Message::Ping(bytes),
        tungstenite::Message::Pong(bytes) => Message::Pong(bytes),
        tungstenite::Message::Close(frame) => Message::Close(frame.map(|f| CloseFrame { code: f.code.into(), reason: f.reason })),
        tungstenite::Message::Frame(_) => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [u8; 32] = [7; 32];

    #[test]
    fn a_grant_is_stable_within_its_window_and_runs_out() {
        let (project, user) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let grant = mint_grant(&KEY, project, user, 100);
        assert_eq!(grant, mint_grant(&KEY, project, user, GRANT_WINDOW_SECS - 1));
        assert_ne!(grant, mint_grant(&KEY, project, user, GRANT_WINDOW_SECS));
        assert_eq!(open_grant(&KEY, project, &grant, 100), Some((user, 2 * GRANT_WINDOW_SECS)));
        assert_eq!(open_grant(&KEY, project, &grant, 2 * GRANT_WINDOW_SECS), None);
    }

    #[test]
    fn a_grant_opens_nothing_else() {
        let (project, user) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let grant = mint_grant(&KEY, project, user, 100);
        assert_eq!(open_grant(&KEY, Uuid::from_u128(3), &grant, 100), None);
        assert_eq!(open_grant(&[8; 32], project, &grant, 100), None);
        assert_eq!(open_grant(&KEY, project, &grant.replacen('2', "3", 1), 100), None);
        assert_eq!(open_grant(&KEY, project, &format!("{grant}.x"), 100), None);
        assert_eq!(open_grant(&KEY, project, "", 100), None);
    }
}

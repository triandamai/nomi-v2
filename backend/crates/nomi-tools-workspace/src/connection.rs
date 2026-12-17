//! A user's own Google connection: the OAuth flow that creates it, and the encrypted tokens it
//! keeps. Everything is keyed by the Nomi user, so one person's account is never reachable from
//! another's request.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

/// The Google services a user can allow, in the order the app shows them.
pub const SERVICES: [&str; 5] = ["gmail", "sheets", "docs", "drive", "calendar"];

/// Asked for on every connection: who the account is.
const IDENTITY_SCOPES: [&str; 2] = ["openid", "email"];

/// The OAuth scope that lets the agent use a service.
pub fn service_scope(service: &str) -> Option<&'static str> {
    match service {
        // Read, search, draft and send. Sending still waits for the user's OK in chat.
        "gmail" => Some("https://www.googleapis.com/auth/gmail.modify"),
        "sheets" => Some("https://www.googleapis.com/auth/spreadsheets"),
        "docs" => Some("https://www.googleapis.com/auth/documents"),
        // Finding files only.
        "drive" => Some("https://www.googleapis.com/auth/drive.readonly"),
        "calendar" => Some("https://www.googleapis.com/auth/calendar.events"),
        _ => None,
    }
}

/// What the crew can do with a service: `read`, `write`, and `ask` when some of it waits for the
/// person's OK in chat (sending email, inviting people to an event).
pub fn service_access(service: &str) -> &'static [&'static str] {
    match service {
        "gmail" | "calendar" => &["read", "write", "ask"],
        "sheets" | "docs" => &["read", "write"],
        "drive" => &["read"],
        _ => &[],
    }
}

/// The crew members that use a Google connection.
pub const USED_BY: [&str; 1] = ["workspace"];

/// Where Google lives. Every URL is swappable so tests can point at a fake server.
#[derive(Debug, Clone)]
pub struct GoogleConfig {
    pub client_id: String,
    pub client_secret: String,
    /// Optional native OAuth client IDs accepted as audiences when verifying Google ID tokens.
    pub ios_client_id: Option<String>,
    pub android_client_id: Option<String>,
    pub desktop_client_id: Option<String>,
    /// The app's callback page, registered with the OAuth client
    /// (e.g. https://nomi.example.com/connections/google/callback).
    pub redirect_uri: String,
    /// The app's Google sign-in callback page (GOOGLE_SIGNIN_REDIRECT_URI, else
    /// /auth/google/callback on the same site as `redirect_uri`).
    pub signin_redirect_uri: String,
    pub auth_url: String,
    pub token_url: String,
    pub revoke_url: String,
    pub userinfo_url: String,
    pub jwks_url: String,
    pub gmail_base: String,
    pub sheets_base: String,
    pub docs_base: String,
    /// Drive and Calendar share www.googleapis.com.
    pub drive_base: String,
    pub calendar_base: String,
}

impl GoogleConfig {
    /// Google's real endpoints for an OAuth client.
    pub fn new(client_id: String, client_secret: String, redirect_uri: String) -> Self {
        let signin_redirect_uri = reqwest::Url::parse(&redirect_uri)
            .ok()
            .and_then(|u| u.join("/auth/google/callback").ok())
            .map(|u| u.to_string())
            .unwrap_or_default();
        Self {
            client_id,
            client_secret,
            ios_client_id: None,
            android_client_id: None,
            desktop_client_id: None,
            redirect_uri,
            signin_redirect_uri,
            auth_url: "https://accounts.google.com/o/oauth2/v2/auth".to_string(),
            token_url: "https://oauth2.googleapis.com/token".to_string(),
            revoke_url: "https://oauth2.googleapis.com/revoke".to_string(),
            userinfo_url: "https://openidconnect.googleapis.com/v1/userinfo".to_string(),
            jwks_url: "https://www.googleapis.com/oauth2/v3/certs".to_string(),
            gmail_base: "https://gmail.googleapis.com".to_string(),
            sheets_base: "https://sheets.googleapis.com".to_string(),
            docs_base: "https://docs.googleapis.com".to_string(),
            drive_base: "https://www.googleapis.com".to_string(),
            calendar_base: "https://www.googleapis.com".to_string(),
        }
    }

    /// Every endpoint on one server (tests).
    pub fn all_at(base: &str) -> Self {
        let mut config = Self::new("client-id".to_string(), "client-secret".to_string(), "http://app.test/connections/google/callback".to_string());
        config.auth_url = format!("{base}/o/oauth2/v2/auth");
        config.token_url = format!("{base}/token");
        config.revoke_url = format!("{base}/revoke");
        config.userinfo_url = format!("{base}/v1/userinfo");
        config.jwks_url = format!("{base}/oauth2/v3/certs");
        for url in [&mut config.gmail_base, &mut config.sheets_base, &mut config.docs_base, &mut config.drive_base, &mut config.calendar_base] {
            *url = base.to_string();
        }
        config
    }

    /// The server's OAuth client, from GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET and
    /// GOOGLE_REDIRECT_URI. `None` until whoever runs Nomi sets all three.
    pub fn from_env() -> Option<Self> {
        Self::from_lookup(|field| {
            let name = match field {
                "client_id" => "GOOGLE_CLIENT_ID",
                "client_secret" => "GOOGLE_CLIENT_SECRET",
                "redirect_uri" => "GOOGLE_REDIRECT_URI",
                "ios_client_id" => "GOOGLE_IOS_CLIENT_ID",
                "android_client_id" => "GOOGLE_ANDROID_CLIENT_ID",
                "desktop_client_id" => "GOOGLE_DESKTOP_CLIENT_ID",
                _ => "GOOGLE_SIGNIN_REDIRECT_URI",
            };
            std::env::var(name).ok()
        })
    }

    /// The OAuth client as Admin → Configuration has it now (the environment fills what isn't
    /// saved there). `None` until a client id, secret and redirect URI are all set.
    pub async fn current() -> Option<Self> {
        let google = nomi_settings::config::current(&nomi_settings::config::GOOGLE).await;
        Self::from_lookup(|field| google.get(field))
    }

    /// From Admin → Configuration's Google fields (`client_id`, `client_secret`, `redirect_uri`,
    /// `signin_redirect_uri`, plus optional native client IDs), as `get` answers them.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let get = |field: &str| get(field).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let mut config = Self::new(get("client_id")?, get("client_secret")?, get("redirect_uri")?);
        if let Some(signin) = get("signin_redirect_uri") {
            config.signin_redirect_uri = signin;
        }
        config.ios_client_id = get("ios_client_id");
        config.android_client_id = get("android_client_id");
        config.desktop_client_id = get("desktop_client_id");
        let env_get = |name: &str| std::env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        // Development only: every Google endpoint on one fake server.
        if let Some(base) = env_get("GOOGLE_FAKE_BASE_URL") {
            let fake = Self::all_at(&base);
            config = Self {
                client_id: config.client_id,
                client_secret: config.client_secret,
                ios_client_id: config.ios_client_id,
                android_client_id: config.android_client_id,
                desktop_client_id: config.desktop_client_id,
                redirect_uri: config.redirect_uri,
                signin_redirect_uri: config.signin_redirect_uri,
                ..fake
            };
        }
        Some(config)
    }

    /// All configured OAuth client IDs accepted as audiences for Google ID tokens.
    pub fn allowed_client_ids(&self) -> Vec<String> {
        let mut ids = vec![self.client_id.clone()];
        for extra in [&self.ios_client_id, &self.android_client_id, &self.desktop_client_id] {
            if let Some(id) = extra {
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
        }
        ids
    }
}

/// Which of the app's Google callback pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Callback {
    /// /auth/google/callback: signing in, or adding Google to an account.
    SignIn,
    /// /connections/google/callback: connecting Workspace.
    Workspace,
}

/// A flow was started with an origin that isn't a web address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidOrigin(pub String);

impl std::fmt::Display for InvalidOrigin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} isn't a web address Google can come back to.", self.0)
    }
}

impl std::error::Error for InvalidOrigin {}

/// The scheme, host and port of a web address (`https://nomi.example.com`), or `None` when it
/// isn't one.
fn web_origin(url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(url.trim()).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return None;
    }
    Some(parsed.origin().ascii_serialization())
}

impl GoogleConfig {
    /// Where Google sends the person back for `callback`: the configured page, or, for a flow
    /// started on the web app at `origin`, the same page on that site, so each app (the app, the
    /// new app) gets its own people back. Which sites may receive it is the OAuth client's list
    /// of authorized redirect URIs: Google refuses any other, so this only checks it's a web address.
    pub fn callback_for(&self, callback: Callback, origin: Option<&str>) -> Result<String, InvalidOrigin> {
        let configured = match callback {
            Callback::SignIn => &self.signin_redirect_uri,
            Callback::Workspace => &self.redirect_uri,
        };
        let Some(origin) = origin.map(str::trim).filter(|o| !o.is_empty()) else {
            return Ok(configured.clone());
        };
        let wanted = web_origin(origin).ok_or_else(|| InvalidOrigin(origin.to_string()))?;
        if web_origin(configured).as_deref() == Some(wanted.as_str()) {
            return Ok(configured.clone());
        }
        let page = reqwest::Url::parse(configured).map_err(|_| InvalidOrigin(wanted.clone()))?;
        let query = page.query().map(|q| format!("?{q}")).unwrap_or_default();
        Ok(format!("{wanted}{}{query}", page.path()))
    }
}

/// Only known services, each once, in the app's order.
pub fn normalize_services(requested: &[String]) -> Vec<String> {
    SERVICES.iter().filter(|s| requested.iter().any(|r| r == *s)).map(|s| s.to_string()).collect()
}

/// Starts connecting: remembers who asked (and which chat to carry on in), and returns the
/// Google page to send them to.
pub async fn start_authorization(
    conn: &mut PgConnection,
    config: &GoogleConfig,
    user_id: Uuid,
    services: &[String],
    resume_session_id: Option<Uuid>,
    login_hint: Option<&str>,
) -> Result<String, String> {
    let services = normalize_services(services);
    if services.is_empty() {
        return Err("pick at least one service".to_string());
    }
    let state = {
        use rand::RngCore;
        let mut bytes = [0u8; 24];
        rand::thread_rng().fill_bytes(&mut bytes);
        hex::encode(bytes)
    };
    sqlx::query("DELETE FROM workspace_oauth_states WHERE created_at < now() - interval '10 minutes'")
        .execute(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
    // Kept with the state: the code is traded with the address Google was sent to.
    sqlx::query("INSERT INTO workspace_oauth_states (state, user_id, services, resume_session_id, redirect_uri) VALUES ($1, $2, $3, $4, $5)")
        .bind(&state)
        .bind(user_id)
        .bind(&services)
        .bind(resume_session_id)
        .bind(&config.redirect_uri)
        .execute(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;

    let scopes: Vec<&str> = IDENTITY_SCOPES.iter().copied().chain(services.iter().filter_map(|s| service_scope(s))).collect();
    let mut url = reqwest::Url::parse(&config.auth_url).map_err(|e| e.to_string())?;
    url.query_pairs_mut()
        .append_pair("client_id", &config.client_id)
        .append_pair("redirect_uri", &config.redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", &scopes.join(" "))
        // A refresh token, so the agent keeps working after the first hour.
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent")
        .append_pair("include_granted_scopes", "true")
        .append_pair("state", &state);
    // Pre-selects the Google account the user signs in to Nomi with.
    if let Some(hint) = login_hint {
        url.query_pairs_mut().append_pair("login_hint", hint);
    }
    Ok(url.to_string())
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: i64,
    refresh_token: Option<String>,
    #[serde(default)]
    scope: String,
}

#[derive(Debug, Deserialize)]
struct UserInfo {
    email: String,
}

/// The outcome of a finished authorization.
#[derive(Debug, Clone, PartialEq)]
pub struct Connected {
    pub email: String,
    pub services: Vec<String>,
    pub resume_session_id: Option<Uuid>,
}

/// Finishes connecting: checks the `state` belongs to this user, trades the code for tokens and
/// stores them encrypted. Services the user unticked on Google's screen are left out.
pub async fn complete_authorization(
    conn: &mut PgConnection,
    http: &reqwest::Client,
    config: &GoogleConfig,
    key: &[u8; 32],
    user_id: Uuid,
    code: &str,
    state: &str,
) -> Result<Connected, String> {
    let pending: Option<(Vec<String>, Option<Uuid>, Option<String>)> = sqlx::query_as(
        "DELETE FROM workspace_oauth_states WHERE state = $1 AND user_id = $2 AND created_at > now() - interval '10 minutes' \
         RETURNING services, resume_session_id, redirect_uri",
    )
    .bind(state)
    .bind(user_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    let Some((_, resume_session_id, sent_to)) = pending else {
        return Err("This sign-in link has expired. Start connecting again.".to_string());
    };
    let redirect_uri = sent_to.unwrap_or_else(|| config.redirect_uri.clone());

    let response = http
        .post(&config.token_url)
        .form(&[
            ("code", code),
            ("client_id", &config.client_id),
            ("client_secret", &config.client_secret),
            ("redirect_uri", &redirect_uri),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        let body = response.text().await.unwrap_or_default();
        tracing::warn!(%body, "workspace: token exchange failed");
        return Err("Google didn't accept the sign-in. Start connecting again.".to_string());
    }
    let tokens: TokenResponse = response.json().await.map_err(|e| e.to_string())?;

    let info: UserInfo = http
        .get(&config.userinfo_url)
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    // What Google actually granted (the user can untick services on its screen).
    let granted: Vec<String> = SERVICES
        .iter()
        .filter(|s| service_scope(s).is_some_and(|scope| tokens.scope.split_whitespace().any(|g| g == scope)))
        .map(|s| s.to_string())
        .collect();

    let expires_at = Utc::now() + Duration::seconds(tokens.expires_in);
    let access = nomi_settings::crypto::encrypt(key, &tokens.access_token);
    let refresh = tokens.refresh_token.as_deref().map(|t| nomi_settings::crypto::encrypt(key, t));
    sqlx::query(
        "INSERT INTO workspace_connections (user_id, google_email, services, access_token_encrypted, refresh_token_encrypted, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         ON CONFLICT (user_id) DO UPDATE SET google_email = EXCLUDED.google_email, services = EXCLUDED.services, \
           access_token_encrypted = EXCLUDED.access_token_encrypted, \
           refresh_token_encrypted = COALESCE(EXCLUDED.refresh_token_encrypted, workspace_connections.refresh_token_encrypted), \
           expires_at = EXCLUDED.expires_at, expired_at = NULL, updated_at = now()",
    )
    .bind(user_id)
    .bind(&info.email)
    .bind(&granted)
    .bind(access)
    .bind(refresh)
    .bind(expires_at)
    .execute(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;

    Ok(Connected { email: info.email, services: granted, resume_session_id })
}

/// One allowed service and what the crew can do with it.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ServiceAccess {
    pub service: String,
    pub access: Vec<&'static str>,
}

/// What the Connections page shows.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConnectionStatus {
    pub email: String,
    pub services: Vec<String>,
    pub connected_at: DateTime<Utc>,
    /// `ok`, or `expired` when Google refused it on use (connect again to fix).
    pub status: &'static str,
    pub expired_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub used_by: Vec<&'static str>,
    pub service_access: Vec<ServiceAccess>,
}

/// `ok`, or `expired` once a sign-in has lapsed.
pub fn health(expired_at: Option<DateTime<Utc>>) -> &'static str {
    if expired_at.is_some() {
        "expired"
    } else {
        "ok"
    }
}

pub async fn status(conn: &mut PgConnection, user_id: Uuid) -> Result<Option<ConnectionStatus>, sqlx::Error> {
    type Row = (String, Vec<String>, DateTime<Utc>, Option<DateTime<Utc>>, Option<DateTime<Utc>>);
    let row: Option<Row> =
        sqlx::query_as("SELECT google_email, services, created_at, expired_at, last_used_at FROM workspace_connections WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row.map(|(email, services, connected_at, expired_at, last_used_at)| ConnectionStatus {
        service_access: services.iter().map(|s| ServiceAccess { service: s.clone(), access: service_access(s).to_vec() }).collect(),
        email,
        services,
        connected_at,
        status: health(expired_at),
        expired_at,
        last_used_at,
        used_by: USED_BY.to_vec(),
    }))
}

/// Google refused the connection (revoked, or the sign-in lapsed): it's kept, marked expired, so
/// the person sees Reconnect. Connecting again clears it.
pub async fn mark_expired(conn: &mut PgConnection, user_id: Uuid) {
    let marked = sqlx::query("UPDATE workspace_connections SET expired_at = COALESCE(expired_at, now()) WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *conn)
        .await;
    if let Err(e) = marked {
        tracing::warn!(error = %e, %user_id, "workspace: couldn't mark the connection expired");
    }
}

/// Disconnects: asks Google to revoke the token (best effort) and forgets it.
pub async fn disconnect(conn: &mut PgConnection, http: &reqwest::Client, config: Option<&GoogleConfig>, key: &[u8; 32], user_id: Uuid) -> Result<bool, sqlx::Error> {
    let row: Option<(Vec<u8>, Option<Vec<u8>>)> = sqlx::query_as(
        "DELETE FROM workspace_connections WHERE user_id = $1 RETURNING access_token_encrypted, refresh_token_encrypted",
    )
    .bind(user_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((access, refresh)) = row else { return Ok(false) };
    if let Some(config) = config {
        let token = refresh.as_deref().or(Some(access.as_slice())).and_then(|t| nomi_settings::crypto::decrypt(key, t).ok());
        if let Some(token) = token {
            let _ = http.post(&config.revoke_url).form(&[("token", token.as_str())]).send().await;
        }
    }
    Ok(true)
}

/// Why the agent can't use a user's Google right now.
#[derive(Debug, Clone, PartialEq)]
pub enum AccessError {
    /// Never connected, or Google revoked it: the user has to connect (again).
    NotConnected,
    /// Connected, but this service wasn't allowed.
    ServiceNotAllowed(String),
    Other(String),
}

/// services, access token, refresh token, expiry (both tokens encrypted).
type TokenRow = (Vec<String>, Vec<u8>, Option<Vec<u8>>, DateTime<Utc>);

/// A live access token for this user and service, refreshed when it's about to expire.
pub async fn access_token(
    conn: &mut PgConnection,
    http: &reqwest::Client,
    config: &GoogleConfig,
    key: &[u8; 32],
    user_id: Uuid,
    service: &str,
) -> Result<String, AccessError> {
    let row: Option<TokenRow> = sqlx::query_as(
        "SELECT services, access_token_encrypted, refresh_token_encrypted, expires_at FROM workspace_connections \
         WHERE user_id = $1 AND expired_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| AccessError::Other(e.to_string()))?;
    let Some((services, access, refresh, expires_at)) = row else { return Err(AccessError::NotConnected) };
    if !services.iter().any(|s| s == service) {
        return Err(AccessError::ServiceNotAllowed(service.to_string()));
    }
    if expires_at > Utc::now() + Duration::seconds(60) {
        let token = nomi_settings::crypto::decrypt(key, &access).map_err(|_| AccessError::NotConnected)?;
        mark_used(conn, user_id).await;
        return Ok(token);
    }

    let Some(refresh) = refresh.and_then(|r| nomi_settings::crypto::decrypt(key, &r).ok()) else {
        return Err(AccessError::NotConnected);
    };
    let response = http
        .post(&config.token_url)
        .form(&[
            ("client_id", config.client_id.as_str()),
            ("client_secret", config.client_secret.as_str()),
            ("refresh_token", refresh.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|e| AccessError::Other(e.to_string()))?;
    if response.status().as_u16() == 400 || response.status().as_u16() == 401 {
        // invalid_grant: the user revoked access in their Google account, or it lapsed.
        mark_expired(conn, user_id).await;
        return Err(AccessError::NotConnected);
    }
    let tokens: TokenResponse = response
        .error_for_status()
        .map_err(|e| AccessError::Other(e.to_string()))?
        .json()
        .await
        .map_err(|e| AccessError::Other(e.to_string()))?;
    sqlx::query(
        "UPDATE workspace_connections SET access_token_encrypted = $2, expires_at = $3, updated_at = now(), last_used_at = now() WHERE user_id = $1",
    )
        .bind(user_id)
        .bind(nomi_settings::crypto::encrypt(key, &tokens.access_token))
        .bind(Utc::now() + Duration::seconds(tokens.expires_in))
        .execute(&mut *conn)
        .await
        .map_err(|e| AccessError::Other(e.to_string()))?;
    Ok(tokens.access_token)
}

async fn mark_used(conn: &mut PgConnection, user_id: Uuid) {
    let _ = sqlx::query("UPDATE workspace_connections SET last_used_at = now() WHERE user_id = $1").bind(user_id).execute(&mut *conn).await;
}

/// One change the agent made in the user's account.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Activity {
    pub service: String,
    pub summary: String,
    pub link: Option<String>,
    pub created_at: DateTime<Utc>,
}

pub async fn record_activity(conn: &mut PgConnection, user_id: Uuid, service: &str, summary: &str, link: Option<&str>) {
    let _ = sqlx::query("INSERT INTO workspace_activity (user_id, service, summary, link) VALUES ($1, $2, $3, $4)")
        .bind(user_id)
        .bind(service)
        .bind(summary)
        .bind(link)
        .execute(&mut *conn)
        .await;
}

pub async fn recent_activity(conn: &mut PgConnection, user_id: Uuid, limit: i64) -> Result<Vec<Activity>, sqlx::Error> {
    let rows: Vec<(String, String, Option<String>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT service, summary, link, created_at FROM workspace_activity WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2",
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(|(service, summary, link, created_at)| Activity { service, summary, link, created_at }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_and_repeated_services_are_dropped_and_order_is_the_apps() {
        let picked = normalize_services(&["drive".into(), "gmail".into(), "gmail".into(), "photos".into()]);
        assert_eq!(picked, vec!["gmail".to_string(), "drive".to_string()]);
    }
}

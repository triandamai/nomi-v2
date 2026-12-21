//! OAuth 2.1 connection routes for remote MCP servers (`getdesign`, Figma, and generic servers).

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use nomi_auth::extractor::AuthClaims;
use nomi_mcp::oauth::{self, OAuthDiscovery, OAuthError};
use rand::distributions::{Alphanumeric, DistString};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use crate::mcp_ops::{ensure_public, ensure_public_owned};
use crate::routes::connections_catalog::{
    check_mcp_url, McpServer, MAX_MCP_NAME_CHARS, MAX_MCP_SERVERS, MCP_SERVER_SELECT_COLUMNS,
};

const STATE_LENGTH: usize = 32;
const CALLBACK_PATH: &str = "/connections/mcp/callback";
const CLIENT_NAME: &str = "Nomi";

type ApiError = (StatusCode, Json<serde_json::Value>);

fn api_error(status: StatusCode, code: &str) -> ApiError {
    (status, Json(serde_json::json!({ "error": code })))
}

fn server_error<E: std::fmt::Display>(e: E) -> ApiError {
    tracing::error!(error = %e, "mcp oauth request failed");
    api_error(StatusCode::INTERNAL_SERVER_ERROR, "server_error")
}

#[derive(Deserialize)]
pub struct StartMcpOAuthRequest {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub origin: Option<String>,
}

#[derive(Serialize)]
pub struct StartMcpOAuthResponse {
    pub url: String,
}

#[derive(Deserialize)]
pub struct CallbackMcpOAuthRequest {
    pub code: String,
    pub state: String,
}

#[derive(sqlx::FromRow)]
struct ExistingOAuthServer {
    id: Uuid,
    oauth_client_id: Option<String>,
    oauth_client_secret_encrypted: Option<Vec<u8>>,
}

#[derive(sqlx::FromRow)]
struct ConsumedOAuthState {
    server_name: String,
    server_url: String,
    code_verifier_encrypted: Vec<u8>,
    token_endpoint: String,
    client_id: String,
    client_secret_encrypted: Option<Vec<u8>>,
    redirect_uri: String,
    scope: Option<String>,
}

fn resolve_redirect_uri(origin: Option<&str>) -> Result<String, &'static str> {
    if let Some(origin) = origin.map(str::trim).filter(|o| !o.is_empty()) {
        let parsed = reqwest::Url::parse(origin).map_err(|_| "invalid_origin")?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none_or(str::is_empty) {
            return Err("invalid_origin");
        }
        return Ok(format!("{}{CALLBACK_PATH}", parsed.origin().ascii_serialization()));
    }
    if let Ok(explicit) = std::env::var("MCP_OAUTH_REDIRECT_URI") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    for var in ["APP_ORIGIN", "PUBLIC_WEB_URL"] {
        if let Ok(base) = std::env::var(var) {
            let trimmed = base.trim();
            if !trimmed.is_empty() {
                let parsed = reqwest::Url::parse(trimmed).map_err(|_| "invalid_origin")?;
                return Ok(format!("{}{CALLBACK_PATH}", parsed.origin().ascii_serialization()));
            }
        }
    }
    Err("missing_origin")
}

async fn probe_www_authenticate(http: &reqwest::Client, url: &str) -> Option<String> {
    ensure_public(url).await.ok()?;
    let response = http.get(url).send().await.ok()?;
    response
        .headers()
        .get(reqwest::header::WWW_AUTHENTICATE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
}

async fn discover_with_probe(http: &reqwest::Client, url: &str) -> Result<OAuthDiscovery, OAuthError> {
    match oauth::discover_oauth(http, url, None, &ensure_public_owned).await {
        Ok(found) => Ok(found),
        Err(first_err) => {
            let Some(header_val) = probe_www_authenticate(http, url).await else {
                return Err(first_err);
            };
            if oauth::parse_resource_metadata_header(&header_val).is_none() {
                return Err(first_err);
            }
            oauth::discover_oauth(http, url, Some(&header_val), &ensure_public_owned).await
        }
    }
}

fn map_oauth_error(err: OAuthError, context: &str) -> ApiError {
    tracing::warn!(error = %err, "{context}");
    match err {
        OAuthError::BlockedUrl(_) => api_error(StatusCode::BAD_REQUEST, "private_url"),
        OAuthError::InvalidUrl(_) => api_error(StatusCode::BAD_REQUEST, "invalid_url"),
        OAuthError::Status(400 | 401 | 403, _) => api_error(StatusCode::BAD_GATEWAY, "oauth_rejected"),
        _ => api_error(StatusCode::BAD_GATEWAY, "oauth_unavailable"),
    }
}

fn preferred_scope(discovery: &OAuthDiscovery) -> Option<String> {
    let scopes = discovery
        .resource_metadata
        .as_ref()
        .and_then(|rm| rm.scopes_supported.as_deref())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            discovery
                .authorization_server
                .scopes_supported
                .as_deref()
                .filter(|s| !s.is_empty())
        })?;
    Some(scopes.join(" "))
}

/// `POST /api/connections/mcp/oauth/start` with `{ name, url, origin? }` → `{ url }`.
pub async fn start_mcp_oauth(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<StartMcpOAuthRequest>,
) -> Result<Json<StartMcpOAuthResponse>, ApiError> {
    let name = req.name.trim();
    if name.is_empty() || name.chars().count() > MAX_MCP_NAME_CHARS {
        return Err(api_error(StatusCode::BAD_REQUEST, "missing_name"));
    }
    let url = check_mcp_url(&req.url).map_err(|code| api_error(StatusCode::BAD_REQUEST, code))?;
    let redirect_uri = resolve_redirect_uri(req.origin.as_deref())
        .map_err(|code| api_error(StatusCode::BAD_REQUEST, code))?;
    ensure_public(&url)
        .await
        .map_err(|_| api_error(StatusCode::BAD_REQUEST, "private_url"))?;

    let existing: Option<ExistingOAuthServer> = sqlx::query_as(
        "SELECT id, oauth_client_id, oauth_client_secret_encrypted \
         FROM mcp_servers WHERE user_id = $1 AND url = $2",
    )
    .bind(claims.sub)
    .bind(&url)
    .fetch_optional(&state.pool)
    .await
    .map_err(server_error)?;

    if existing.is_none() {
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM mcp_servers WHERE user_id = $1")
            .bind(claims.sub)
            .fetch_one(&state.pool)
            .await
            .map_err(server_error)?;
        if count >= MAX_MCP_SERVERS {
            return Err(api_error(StatusCode::CONFLICT, "too_many"));
        }
    }

    let http = nomi_mcp::http_client();
    let discovery = discover_with_probe(&http, &url)
        .await
        .map_err(|e| map_oauth_error(e, "mcp oauth discovery failed"))?;

    let (client_id, client_secret_encrypted) =
        if let Some(reg_url) = discovery.authorization_server.registration_endpoint.as_deref() {
            let registered = oauth::register_client(&http, reg_url, CLIENT_NAME, &redirect_uri, &ensure_public_owned)
                .await
                .map_err(|e| map_oauth_error(e, "mcp oauth dynamic client registration failed"))?;
            let secret_enc = registered
                .client_secret
                .as_deref()
                .map(|s| nomi_settings::crypto::encrypt(&state.settings_key, s));
            (registered.client_id, secret_enc)
        } else if let Some(existing_id) = existing.as_ref().and_then(|row| row.oauth_client_id.clone()) {
            (
                existing_id,
                existing.as_ref().and_then(|row| row.oauth_client_secret_encrypted.clone()),
            )
        } else {
            return Err(api_error(StatusCode::UNPROCESSABLE_ENTITY, "dcr_not_supported"));
        };

    let (code_verifier, code_challenge) = oauth::generate_pkce_pair();
    let oauth_state = Alphanumeric.sample_string(&mut rand::thread_rng(), STATE_LENGTH);
    let verifier_encrypted = nomi_settings::crypto::encrypt(&state.settings_key, &code_verifier);
    let scope = preferred_scope(&discovery);

    sqlx::query("DELETE FROM mcp_oauth_states WHERE created_at < now() - interval '10 minutes'")
        .execute(&state.pool)
        .await
        .map_err(server_error)?;

    sqlx::query(
        "INSERT INTO mcp_oauth_states \
         (state, user_id, server_id, server_name, server_url, code_verifier_encrypted, \
          token_endpoint, client_id, client_secret_encrypted, redirect_uri, scope) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(&oauth_state)
    .bind(claims.sub)
    .bind(existing.as_ref().map(|row| row.id))
    .bind(name)
    .bind(&url)
    .bind(verifier_encrypted)
    .bind(&discovery.authorization_server.token_endpoint)
    .bind(&client_id)
    .bind(client_secret_encrypted)
    .bind(&redirect_uri)
    .bind(scope.as_deref())
    .execute(&state.pool)
    .await
    .map_err(server_error)?;

    let resource = discovery
        .resource_metadata
        .as_ref()
        .and_then(|rm| rm.resource.as_deref());
    let authorize_url = oauth::build_authorize_url(
        &discovery.authorization_server.authorization_endpoint,
        &client_id,
        &redirect_uri,
        &oauth_state,
        &code_challenge,
        scope.as_deref(),
        resource,
    )
    .map_err(|e| map_oauth_error(e, "mcp oauth authorize url failed"))?;

    Ok(Json(StartMcpOAuthResponse { url: authorize_url }))
}

/// `POST /api/connections/mcp/oauth/callback` with `{ code, state }` → saved `McpServer` (no secrets).
pub async fn callback_mcp_oauth(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<CallbackMcpOAuthRequest>,
) -> Result<Json<McpServer>, ApiError> {
    let code = req.code.trim();
    let oauth_state = req.state.trim();
    if code.is_empty() || oauth_state.is_empty() {
        return Err(api_error(StatusCode::BAD_REQUEST, "invalid_callback"));
    }

    let consumed: Option<ConsumedOAuthState> = sqlx::query_as(
        "DELETE FROM mcp_oauth_states \
         WHERE state = $1 AND user_id = $2 AND created_at > now() - interval '10 minutes' \
         RETURNING server_name, server_url, code_verifier_encrypted, token_endpoint, \
                   client_id, client_secret_encrypted, redirect_uri, scope",
    )
    .bind(oauth_state)
    .bind(claims.sub)
    .fetch_optional(&state.pool)
    .await
    .map_err(server_error)?;

    let row = consumed.ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "state_expired"))?;
    let code_verifier = nomi_settings::crypto::decrypt(&state.settings_key, &row.code_verifier_encrypted)
        .map_err(server_error)?;
    let client_secret = row
        .client_secret_encrypted
        .as_deref()
        .map(|enc| nomi_settings::crypto::decrypt(&state.settings_key, enc))
        .transpose()
        .map_err(server_error)?;

    let http = nomi_mcp::http_client();
    let tokens = oauth::exchange_authorization_code(
        &http,
        &row.token_endpoint,
        &row.client_id,
        client_secret.as_deref(),
        code,
        &row.redirect_uri,
        &code_verifier,
        None,
        &ensure_public_owned,
    )
    .await
    .map_err(|e| map_oauth_error(e, "mcp oauth code exchange failed"))?;

    let existing_id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM mcp_servers WHERE user_id = $1 AND url = $2")
            .bind(claims.sub)
            .bind(&row.server_url)
            .fetch_optional(&state.pool)
            .await
            .map_err(server_error)?;
    if existing_id.is_none() {
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM mcp_servers WHERE user_id = $1")
            .bind(claims.sub)
            .fetch_one(&state.pool)
            .await
            .map_err(server_error)?;
        if count >= MAX_MCP_SERVERS {
            return Err(api_error(StatusCode::CONFLICT, "too_many"));
        }
    }

    let access_encrypted = nomi_settings::crypto::encrypt(&state.settings_key, &tokens.access_token);
    let refresh_encrypted = tokens
        .refresh_token
        .as_deref()
        .map(|rt| nomi_settings::crypto::encrypt(&state.settings_key, rt));
    let expires_at = tokens
        .expires_in
        .map(|secs| Utc::now() + chrono::Duration::seconds(secs));
    let scope = tokens.scope.or(row.scope);

    let upsert_sql = format!(
        "INSERT INTO mcp_servers ( \
             user_id, name, url, auth_kind, \
             oauth_client_id, oauth_client_secret_encrypted, oauth_token_endpoint, oauth_scope, \
             access_token_encrypted, refresh_token_encrypted, token_expires_at, expired_at \
         ) VALUES ($1, $2, $3, 'oauth', $4, $5, $6, $7, $8, $9, $10, NULL) \
         ON CONFLICT (user_id, url) DO UPDATE SET \
             name = EXCLUDED.name, \
             auth_kind = 'oauth', \
             oauth_client_id = EXCLUDED.oauth_client_id, \
             oauth_client_secret_encrypted = EXCLUDED.oauth_client_secret_encrypted, \
             oauth_token_endpoint = EXCLUDED.oauth_token_endpoint, \
             oauth_scope = EXCLUDED.oauth_scope, \
             access_token_encrypted = EXCLUDED.access_token_encrypted, \
             refresh_token_encrypted = COALESCE(EXCLUDED.refresh_token_encrypted, mcp_servers.refresh_token_encrypted), \
             token_expires_at = EXCLUDED.token_expires_at, \
             expired_at = NULL \
         RETURNING {MCP_SERVER_SELECT_COLUMNS}"
    );
    let server: McpServer = sqlx::query_as(&upsert_sql)
        .bind(claims.sub)
        .bind(&row.server_name)
        .bind(&row.server_url)
        .bind(&row.client_id)
        .bind(row.client_secret_encrypted)
        .bind(&row.token_endpoint)
        .bind(scope.as_deref())
        .bind(access_encrypted)
        .bind(refresh_encrypted)
        .bind(expires_at)
        .fetch_one(&state.pool)
        .await
        .map_err(server_error)?;

    Ok(Json(server))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_redirect_uri_from_origin_and_rejects_invalid_origin() {
        assert_eq!(
            resolve_redirect_uri(Some("https://app.nomi.test/settings/connections")),
            Ok("https://app.nomi.test/connections/mcp/callback".to_string())
        );
        assert_eq!(
            resolve_redirect_uri(Some("http://localhost:5173")),
            Ok("http://localhost:5173/connections/mcp/callback".to_string())
        );
        assert_eq!(resolve_redirect_uri(Some("ftp://bad.test")), Err("invalid_origin"));
        assert_eq!(resolve_redirect_uri(Some("not-a-url")), Err("invalid_origin"));
    }

    #[test]
    fn prefers_resource_metadata_scopes_over_auth_server_scopes() {
        let mut discovery = OAuthDiscovery {
            authorization_server: oauth::AuthorizationServerMetadata {
                issuer: "https://auth.example.com".to_string(),
                authorization_endpoint: "https://auth.example.com/authorize".to_string(),
                token_endpoint: "https://auth.example.com/token".to_string(),
                registration_endpoint: None,
                scopes_supported: Some(vec!["fallback".to_string()]),
                code_challenge_methods_supported: None,
            },
            resource_metadata: Some(oauth::ProtectedResourceMetadata {
                resource: Some("https://mcp.example.com/mcp".to_string()),
                authorization_servers: vec!["https://auth.example.com".to_string()],
                scopes_supported: Some(vec!["design:read".to_string(), "files:read".to_string()]),
            }),
        };
        assert_eq!(preferred_scope(&discovery).as_deref(), Some("design:read files:read"));
        discovery.resource_metadata.as_mut().unwrap().scopes_supported = None;
        assert_eq!(preferred_scope(&discovery).as_deref(), Some("fallback"));
    }
}

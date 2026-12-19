//! OAuth 2.1 helpers for remote MCP servers: PKCE (RFC 7636), Protected Resource Metadata
//! (RFC 9728), Authorization Server Metadata (RFC 8414), Dynamic Client Registration (RFC 7591),
//! authorization code exchange, and refresh token rotation.

use std::future::Future;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::rngs::OsRng;
use rand::RngCore;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const MAX_OAUTH_RESPONSE_BYTES: usize = 1024 * 1024;
const FORM_CONTENT_TYPE: &str = "application/x-www-form-urlencoded";
const PKCE_VERIFIER_BYTES: usize = 32;

/// Errors raised during MCP OAuth 2.1 discovery, registration, or token exchange.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OAuthError {
    InvalidUrl(String),
    BlockedUrl(String),
    Http(String),
    Status(u16, String),
    Protocol(String),
}

impl std::fmt::Display for OAuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OAuthError::InvalidUrl(why) => write!(f, "invalid OAuth URL: {why}"),
            OAuthError::BlockedUrl(why) => write!(f, "blocked OAuth URL: {why}"),
            OAuthError::Http(why) => write!(f, "OAuth request failed: {why}"),
            OAuthError::Status(status, body) => {
                if body.is_empty() {
                    write!(f, "OAuth server returned HTTP {status}")
                } else {
                    write!(f, "OAuth server returned HTTP {status}: {body}")
                }
            }
            OAuthError::Protocol(why) => write!(f, "invalid OAuth response: {why}"),
        }
    }
}

impl std::error::Error for OAuthError {}

/// RFC 9728 Protected Resource Metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtectedResourceMetadata {
    pub resource: Option<String>,
    pub authorization_servers: Vec<String>,
    pub scopes_supported: Option<Vec<String>>,
}

/// RFC 8414 Authorization Server Metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizationServerMetadata {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub registration_endpoint: Option<String>,
    pub scopes_supported: Option<Vec<String>>,
    pub code_challenge_methods_supported: Option<Vec<String>>,
}

/// Combined discovery result for an MCP server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuthDiscovery {
    pub authorization_server: AuthorizationServerMetadata,
    pub resource_metadata: Option<ProtectedResourceMetadata>,
}

/// RFC 7591 Dynamic Client Registration result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredClient {
    pub client_id: String,
    pub client_secret: Option<String>,
}

/// OAuth 2.1 token endpoint response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuthTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: Option<i64>,
    pub scope: Option<String>,
    pub token_type: Option<String>,
}

/// Generates an RFC 7636 PKCE `(code_verifier, code_challenge)` pair using S256.
pub fn generate_pkce_pair() -> (String, String) {
    let mut random = [0u8; PKCE_VERIFIER_BYTES];
    OsRng.fill_bytes(&mut random);
    let verifier = URL_SAFE_NO_PAD.encode(random);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    (verifier, challenge)
}

/// Extracts `resource_metadata` from a `WWW-Authenticate: Bearer ...` header value.
pub fn parse_resource_metadata_header(www_authenticate: &str) -> Option<String> {
    let trimmed = www_authenticate.trim();
    let (scheme, params) = trimmed.split_once(char::is_whitespace)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let mut rest = params.trim();
    while !rest.is_empty() {
        let (key, after_eq) = rest.split_once('=')?;
        let key = key.trim();
        let after_eq = after_eq.trim_start();
        let (value, tail) = if let Some(quoted) = after_eq.strip_prefix('"') {
            let end = quoted.find('"')?;
            let val = &quoted[..end];
            let next = quoted[end + 1..].trim_start();
            let next = next.strip_prefix(',').unwrap_or(next).trim_start();
            (val, next)
        } else {
            match after_eq.find(',') {
                Some(idx) => (&after_eq[..idx], after_eq[idx + 1..].trim_start()),
                None => (after_eq, ""),
            }
        };
        if key.eq_ignore_ascii_case("resource_metadata") {
            let val = value.trim();
            return (!val.is_empty()).then(|| val.to_string());
        }
        rest = tail;
    }
    None
}

/// Builds an OAuth 2.1 authorization URL with PKCE S256 parameters.
pub fn build_authorize_url(
    authorization_endpoint: &str,
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    code_challenge: &str,
    scope: Option<&str>,
    resource: Option<&str>,
) -> Result<String, OAuthError> {
    let mut url = parse_http_url(authorization_endpoint)?;
    {
        let mut qp = url.query_pairs_mut();
        qp.append_pair("response_type", "code")
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("state", state)
            .append_pair("code_challenge", code_challenge)
            .append_pair("code_challenge_method", "S256");
        if let Some(scope) = scope.map(str::trim).filter(|s| !s.is_empty()) {
            qp.append_pair("scope", scope);
        }
        if let Some(resource) = resource.map(str::trim).filter(|s| !s.is_empty()) {
            qp.append_pair("resource", resource);
        }
    }
    Ok(url.to_string())
}

/// Discovers RFC 9728 Protected Resource Metadata via `WWW-Authenticate` or well-known endpoints.
pub async fn discover_protected_resource<G, Fut>(
    http: &reqwest::Client,
    server_url: &str,
    www_authenticate: Option<&str>,
    url_guard: &G,
) -> Result<Option<ProtectedResourceMetadata>, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    if let Some(header_val) = www_authenticate {
        if let Some(metadata_url) = parse_resource_metadata_header(header_val) {
            let value = fetch_json_guarded(http, &metadata_url, url_guard).await?;
            return Ok(Some(parse_protected_resource(&value)?));
        }
    }
    for candidate in well_known_candidates(server_url, "oauth-protected-resource")? {
        if let Some(value) = fetch_json_optional(http, &candidate, url_guard).await? {
            return Ok(Some(parse_protected_resource(&value)?));
        }
    }
    Ok(None)
}

/// Discovers RFC 8414 Authorization Server Metadata and validates every discovered endpoint URL.
pub async fn discover_authorization_server<G, Fut>(
    http: &reqwest::Client,
    issuer_or_server_url: &str,
    url_guard: &G,
) -> Result<AuthorizationServerMetadata, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let candidates = well_known_candidates(issuer_or_server_url, "oauth-authorization-server")?;
    for candidate in candidates {
        if let Some(value) = fetch_json_optional(http, &candidate, url_guard).await? {
            let metadata = parse_authorization_server(&value, issuer_or_server_url)?;
            guard_url(&metadata.authorization_endpoint, url_guard).await?;
            guard_url(&metadata.token_endpoint, url_guard).await?;
            if let Some(reg) = &metadata.registration_endpoint {
                guard_url(reg, url_guard).await?;
            }
            return Ok(metadata);
        }
    }
    Err(OAuthError::Protocol("authorization server metadata not found".to_string()))
}

/// Performs full MCP OAuth 2.1 metadata discovery (RFC 9728 then RFC 8414).
pub async fn discover_oauth<G, Fut>(
    http: &reqwest::Client,
    server_url: &str,
    www_authenticate: Option<&str>,
    url_guard: &G,
) -> Result<OAuthDiscovery, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    guard_url(server_url, url_guard).await?;
    let resource_metadata = discover_protected_resource(http, server_url, www_authenticate, url_guard).await?;
    let issuer = resource_metadata
        .as_ref()
        .and_then(|rm| rm.authorization_servers.first())
        .map(String::as_str)
        .unwrap_or(server_url);
    let authorization_server = discover_authorization_server(http, issuer, url_guard).await?;
    Ok(OAuthDiscovery { authorization_server, resource_metadata })
}

/// Registers a public OAuth client via RFC 7591 Dynamic Client Registration.
pub async fn register_client<G, Fut>(
    http: &reqwest::Client,
    registration_endpoint: &str,
    client_name: &str,
    redirect_uri: &str,
    url_guard: &G,
) -> Result<RegisteredClient, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let endpoint = guard_url(registration_endpoint, url_guard).await?;
    let body = json!({
        "client_name": client_name,
        "redirect_uris": [redirect_uri],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    });
    let response = http
        .post(endpoint)
        .header(reqwest::header::ACCEPT, "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| OAuthError::Http(e.to_string()))?;
    let value = read_json_response(response).await?;
    let client_id = value
        .get("client_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| OAuthError::Protocol("missing client_id in registration response".to_string()))?
        .to_string();
    let client_secret = value
        .get("client_secret")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Ok(RegisteredClient { client_id, client_secret })
}

/// Exchanges an authorization code and PKCE verifier for OAuth tokens.
#[allow(clippy::too_many_arguments)]
pub async fn exchange_authorization_code<G, Fut>(
    http: &reqwest::Client,
    token_endpoint: &str,
    client_id: &str,
    client_secret: Option<&str>,
    code: &str,
    redirect_uri: &str,
    code_verifier: &str,
    resource: Option<&str>,
    url_guard: &G,
) -> Result<OAuthTokens, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let mut pairs = vec![
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", redirect_uri),
        ("client_id", client_id),
        ("code_verifier", code_verifier),
    ];
    if let Some(secret) = client_secret.map(str::trim).filter(|s| !s.is_empty()) {
        pairs.push(("client_secret", secret));
    }
    if let Some(resource) = resource.map(str::trim).filter(|s| !s.is_empty()) {
        pairs.push(("resource", resource));
    }
    post_token_form(http, token_endpoint, &pairs, url_guard).await
}

/// Refreshes an expired or expiring access token using a refresh token.
pub async fn refresh_access_token<G, Fut>(
    http: &reqwest::Client,
    token_endpoint: &str,
    client_id: &str,
    client_secret: Option<&str>,
    refresh_token: &str,
    scope: Option<&str>,
    url_guard: &G,
) -> Result<OAuthTokens, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let mut pairs = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", client_id),
    ];
    if let Some(secret) = client_secret.map(str::trim).filter(|s| !s.is_empty()) {
        pairs.push(("client_secret", secret));
    }
    if let Some(scope) = scope.map(str::trim).filter(|s| !s.is_empty()) {
        pairs.push(("scope", scope));
    }
    post_token_form(http, token_endpoint, &pairs, url_guard).await
}

async fn post_token_form<G, Fut>(
    http: &reqwest::Client,
    token_endpoint: &str,
    pairs: &[(&str, &str)],
    url_guard: &G,
) -> Result<OAuthTokens, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let endpoint = guard_url(token_endpoint, url_guard).await?;
    let body = encode_form_pairs(pairs);
    let response = http
        .post(endpoint)
        .header(reqwest::header::CONTENT_TYPE, FORM_CONTENT_TYPE)
        .header(reqwest::header::ACCEPT, "application/json")
        .body(body)
        .send()
        .await
        .map_err(|e| OAuthError::Http(e.to_string()))?;
    let value = read_json_response(response).await?;
    parse_tokens(&value)
}

fn encode_form_pairs(pairs: &[(&str, &str)]) -> String {
    let mut dummy = reqwest::Url::parse("http://localhost/").expect("static URL parses");
    {
        let mut qp = dummy.query_pairs_mut();
        for (key, value) in pairs {
            qp.append_pair(key, value);
        }
    }
    dummy.query().unwrap_or_default().to_string()
}

fn parse_http_url(raw: &str) -> Result<reqwest::Url, OAuthError> {
    let parsed = reqwest::Url::parse(raw.trim()).map_err(|_| OAuthError::InvalidUrl(raw.to_string()))?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none_or(str::is_empty) {
        return Err(OAuthError::InvalidUrl(raw.to_string()));
    }
    Ok(parsed)
}

async fn guard_url<G, Fut>(raw: &str, url_guard: &G) -> Result<reqwest::Url, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let parsed = parse_http_url(raw)?;
    url_guard(parsed.to_string()).await.map_err(OAuthError::BlockedUrl)?;
    Ok(parsed)
}

fn well_known_candidates(raw: &str, name: &str) -> Result<Vec<String>, OAuthError> {
    let parsed = parse_http_url(raw)?;
    let origin = parsed.origin().ascii_serialization();
    let path = parsed.path().trim_end_matches('/');
    let root = format!("{origin}/.well-known/{name}");
    if !path.is_empty() && path != "/" {
        Ok(vec![format!("{origin}/.well-known/{name}{path}"), root])
    } else {
        Ok(vec![root])
    }
}

async fn fetch_json_guarded<G, Fut>(
    http: &reqwest::Client,
    url: &str,
    url_guard: &G,
) -> Result<Value, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let target = guard_url(url, url_guard).await?;
    let response = http
        .get(target)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(|e| OAuthError::Http(e.to_string()))?;
    read_json_response(response).await
}

async fn fetch_json_optional<G, Fut>(
    http: &reqwest::Client,
    url: &str,
    url_guard: &G,
) -> Result<Option<Value>, OAuthError>
where
    G: Fn(String) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let target = guard_url(url, url_guard).await?;
    let response = http
        .get(target)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(|e| OAuthError::Http(e.to_string()))?;
    if response.status().as_u16() == 404 {
        return Ok(None);
    }
    read_json_response(response).await.map(Some)
}

async fn read_json_response(mut response: reqwest::Response) -> Result<Value, OAuthError> {
    let status = response.status().as_u16();
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| OAuthError::Http(e.to_string()))? {
        if bytes.len() + chunk.len() > MAX_OAUTH_RESPONSE_BYTES {
            return Err(OAuthError::Protocol("response exceeded size limit".to_string()));
        }
        bytes.extend_from_slice(&chunk);
    }
    let text = String::from_utf8_lossy(&bytes);
    if status >= 400 {
        let preview: String = text.trim().chars().take(240).collect();
        return Err(OAuthError::Status(status, preview));
    }
    serde_json::from_str(text.trim()).map_err(|_| OAuthError::Protocol("expected JSON response".to_string()))
}

fn string_vec_field(value: &Value, key: &str) -> Option<Vec<String>> {
    value.get(key).and_then(Value::as_array).map(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    })
}

fn parse_protected_resource(value: &Value) -> Result<ProtectedResourceMetadata, OAuthError> {
    let resource = value
        .get("resource")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let authorization_servers = string_vec_field(value, "authorization_servers").unwrap_or_default();
    let scopes_supported = string_vec_field(value, "scopes_supported");
    Ok(ProtectedResourceMetadata { resource, authorization_servers, scopes_supported })
}

fn required_string(value: &Value, key: &str) -> Result<String, OAuthError> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| OAuthError::Protocol(format!("missing {key} in metadata")))
}

fn parse_authorization_server(value: &Value, fallback_issuer: &str) -> Result<AuthorizationServerMetadata, OAuthError> {
    let issuer = value
        .get("issuer")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_issuer)
        .to_string();
    let authorization_endpoint = required_string(value, "authorization_endpoint")?;
    let token_endpoint = required_string(value, "token_endpoint")?;
    let registration_endpoint = value
        .get("registration_endpoint")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let scopes_supported = string_vec_field(value, "scopes_supported");
    let code_challenge_methods_supported = string_vec_field(value, "code_challenge_methods_supported");
    Ok(AuthorizationServerMetadata {
        issuer,
        authorization_endpoint,
        token_endpoint,
        registration_endpoint,
        scopes_supported,
        code_challenge_methods_supported,
    })
}

fn parse_tokens(value: &Value) -> Result<OAuthTokens, OAuthError> {
    let access_token = required_string(value, "access_token")?;
    let refresh_token = value
        .get("refresh_token")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let expires_in = value.get("expires_in").and_then(Value::as_i64);
    let scope = value
        .get("scope")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let token_type = value
        .get("token_type")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Ok(OAuthTokens { access_token, refresh_token, expires_in, scope, token_type })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use wiremock::matchers::{body_string_contains, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    async fn allow_all(_url: String) -> Result<(), String> {
        Ok(())
    }

    #[test]
    fn pkce_pair_uses_s256_url_safe_no_pad() {
        let (verifier, challenge) = generate_pkce_pair();
        assert!(verifier.len() >= 43 && verifier.len() <= 128);
        assert!(!verifier.contains('='));
        assert!(!challenge.contains('='));
        let expected = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        assert_eq!(challenge, expected);
    }

    #[test]
    fn parses_resource_metadata_from_www_authenticate_header() {
        let quoted = r#"Bearer realm="mcp", resource_metadata="https://mcp.example.com/.well-known/oauth-protected-resource""#;
        assert_eq!(
            parse_resource_metadata_header(quoted).as_deref(),
            Some("https://mcp.example.com/.well-known/oauth-protected-resource")
        );
        let unquoted = "bearer resource_metadata=https://auth.example.com/prm, error=\"invalid_token\"";
        assert_eq!(
            parse_resource_metadata_header(unquoted).as_deref(),
            Some("https://auth.example.com/prm")
        );
        assert_eq!(parse_resource_metadata_header("Bearer realm=\"mcp\""), None);
        assert_eq!(parse_resource_metadata_header("Basic realm=\"mcp\""), None);
    }

    #[test]
    fn builds_authorize_url_with_pkce_and_optional_params() {
        let url = build_authorize_url(
            "https://auth.example.com/authorize?foo=bar",
            "client-123",
            "https://app.nomi.test/connections/mcp/callback",
            "state-xyz",
            "chal-abc",
            Some("read write"),
            Some("https://mcp.example.com/api"),
        )
        .unwrap();
        let parsed = reqwest::Url::parse(&url).unwrap();
        let params: std::collections::HashMap<_, _> = parsed.query_pairs().into_owned().collect();
        assert_eq!(params.get("foo").map(String::as_str), Some("bar"));
        assert_eq!(params.get("response_type").map(String::as_str), Some("code"));
        assert_eq!(params.get("client_id").map(String::as_str), Some("client-123"));
        assert_eq!(
            params.get("redirect_uri").map(String::as_str),
            Some("https://app.nomi.test/connections/mcp/callback")
        );
        assert_eq!(params.get("state").map(String::as_str), Some("state-xyz"));
        assert_eq!(params.get("code_challenge").map(String::as_str), Some("chal-abc"));
        assert_eq!(params.get("code_challenge_method").map(String::as_str), Some("S256"));
        assert_eq!(params.get("scope").map(String::as_str), Some("read write"));
        assert_eq!(params.get("resource").map(String::as_str), Some("https://mcp.example.com/api"));
    }

    #[tokio::test]
    async fn discovers_rfc9728_then_rfc8414_and_guards_every_url() {
        let server = MockServer::start().await;
        let auth_server = MockServer::start().await;
        let prm_url = format!("{}/.well-known/oauth-protected-resource", server.uri());
        Mock::given(method("GET"))
            .and(path("/.well-known/oauth-protected-resource"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "resource": format!("{}/mcp", server.uri()),
                "authorization_servers": [auth_server.uri()],
                "scopes_supported": ["files:read"]
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/.well-known/oauth-authorization-server"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "issuer": auth_server.uri(),
                "authorization_endpoint": format!("{}/oauth/authorize", auth_server.uri()),
                "token_endpoint": format!("{}/oauth/token", auth_server.uri()),
                "registration_endpoint": format!("{}/oauth/register", auth_server.uri()),
                "code_challenge_methods_supported": ["S256"]
            })))
            .mount(&auth_server)
            .await;

        let checked = Arc::new(Mutex::new(Vec::<String>::new()));
        let checked_cb = checked.clone();
        let guard = move |u: String| {
            let checked_cb = checked_cb.clone();
            async move {
                checked_cb.lock().unwrap().push(u);
                Ok(())
            }
        };

        let header_val = format!(r#"Bearer resource_metadata="{prm_url}""#);
        let http = crate::http_client();
        let discovered = discover_oauth(&http, &format!("{}/mcp", server.uri()), Some(&header_val), &guard)
            .await
            .unwrap();
        assert_eq!(discovered.authorization_server.issuer, auth_server.uri());
        assert_eq!(
            discovered.authorization_server.registration_endpoint.as_deref(),
            Some(format!("{}/oauth/register", auth_server.uri()).as_str())
        );
        assert_eq!(
            discovered.resource_metadata.unwrap().resource.as_deref(),
            Some(format!("{}/mcp", server.uri()).as_str())
        );
        let urls = checked.lock().unwrap();
        assert!(urls.iter().any(|u| u == &prm_url));
        assert!(urls.iter().any(|u| u == &format!("{}/.well-known/oauth-authorization-server", auth_server.uri())));
        assert!(urls.iter().any(|u| u == &format!("{}/oauth/authorize", auth_server.uri())));
        assert!(urls.iter().any(|u| u == &format!("{}/oauth/token", auth_server.uri())));
    }

    #[tokio::test]
    async fn discovery_falls_back_to_rfc8414_when_no_prm_and_blocks_ssrf_targets() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/.well-known/oauth-protected-resource"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/.well-known/oauth-authorization-server"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "issuer": server.uri(),
                "authorization_endpoint": "http://169.254.169.254/authorize",
                "token_endpoint": format!("{}/token", server.uri())
            })))
            .mount(&server)
            .await;

        let guard = |u: String| async move {
            if u.contains("169.254.169.254") {
                Err("private metadata host".to_string())
            } else {
                Ok(())
            }
        };
        let http = crate::http_client();
        let err = discover_oauth(&http, &server.uri(), None, &guard).await.unwrap_err();
        assert!(matches!(err, OAuthError::BlockedUrl(_)), "expected BlockedUrl, got {err:?}");
    }

    #[tokio::test]
    async fn registers_client_exchanges_code_and_refreshes_token() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/register"))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({
                "client_id": "dyn-client-1",
                "client_secret": "dyn-secret-1"
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(header("content-type", "application/x-www-form-urlencoded"))
            .and(body_string_contains("grant_type=authorization_code"))
            .and(body_string_contains("code_verifier=ver-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "access_token": "tok-access-1",
                "refresh_token": "tok-refresh-1",
                "expires_in": 3600,
                "token_type": "Bearer",
                "scope": "design:read"
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains("grant_type=refresh_token"))
            .and(body_string_contains("refresh_token=tok-refresh-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "access_token": "tok-access-2",
                "refresh_token": "tok-refresh-2",
                "expires_in": 7200,
                "token_type": "Bearer"
            })))
            .mount(&server)
            .await;

        let http = crate::http_client();
        let reg = register_client(
            &http,
            &format!("{}/register", server.uri()),
            "Nomi",
            "https://app.nomi.test/connections/mcp/callback",
            &allow_all,
        )
        .await
        .unwrap();
        assert_eq!(reg.client_id, "dyn-client-1");
        assert_eq!(reg.client_secret.as_deref(), Some("dyn-secret-1"));

        let exchanged = exchange_authorization_code(
            &http,
            &format!("{}/token", server.uri()),
            &reg.client_id,
            reg.client_secret.as_deref(),
            "code-1",
            "https://app.nomi.test/connections/mcp/callback",
            "ver-1",
            None,
            &allow_all,
        )
        .await
        .unwrap();
        assert_eq!(exchanged.access_token, "tok-access-1");
        assert_eq!(exchanged.refresh_token.as_deref(), Some("tok-refresh-1"));
        assert_eq!(exchanged.expires_in, Some(3600));

        let refreshed = refresh_access_token(
            &http,
            &format!("{}/token", server.uri()),
            &reg.client_id,
            reg.client_secret.as_deref(),
            "tok-refresh-1",
            Some("design:read"),
            &allow_all,
        )
        .await
        .unwrap();
        assert_eq!(refreshed.access_token, "tok-access-2");
        assert_eq!(refreshed.refresh_token.as_deref(), Some("tok-refresh-2"));
        assert_eq!(refreshed.expires_in, Some(7200));
    }
}

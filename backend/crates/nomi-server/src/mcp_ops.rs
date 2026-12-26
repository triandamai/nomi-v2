//! The person's own MCP servers for the crew (`nomi_agent_core::mcp_ops::McpOps`): the rows of
//! `mcp_servers`, reached with `nomi_mcp`. Only public addresses are called, each within a time
//! limit, and one server failing never hides the others.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use nomi_agent_core::mcp_ops::{is_reference_site, McpListing, McpOps, McpToolInfo, SharedMcpOps, SORA_REFS};
use nomi_mcp::oauth::OAuthError;
use nomi_mcp::{McpClient, McpError};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

/// How long listing one server's tools may take, in seconds: a slow server is skipped rather
/// than holding the agent up.
const LIST_TIMEOUT_SECS: u64 = 12;
/// Refresh OAuth access tokens when expiry is within this many seconds.
const TOKEN_REFRESH_WINDOW_SECS: i64 = 60;
/// The port an address without one is on, by scheme.
const HTTPS_PORT: u16 = 443;
const HTTP_PORT: u16 = 80;

/// Public, zero-auth remote Streamable-HTTP MCP servers attached to Sora by default so she can
/// pull live visual references and moodboards without per-user setup (opt out via
/// `NOMI_DISABLE_BUILTIN_MCP=1`). User-added servers in `mcp_servers` take precedence over these.
///
/// Note: `getdesign` (`https://getdesign.md/api/mcp`) currently requires browser OAuth 2.1, so it
/// is exposed as a recommended preset rather than a zero-auth default (its 129 core systems are
/// already compiled into Sora's Local Taste Library).
pub const BUILTIN_DESIGN_MCP_SERVERS: &[(&str, &str)] = &[
    ("internet-aesthetics", "https://internetaesthetics.com/mcp"),
];

const REFERENCES_ANSWER_WITHIN: Duration = Duration::from_secs(10);
const TOO_SLOW: &str = "it took too long to answer";

#[derive(Clone)]
pub struct ReferenceSite {
    pub url: String,
    pub key: String,
    pub answers_within: Duration,
}

impl ReferenceSite {
    pub fn from_settings(address: Option<String>, key: Option<String>) -> Option<Self> {
        let given = |setting: Option<String>| setting.map(|value| value.trim().to_string()).filter(|value| !value.is_empty());
        let (address, key) = (given(address)?, given(key)?);
        Some(Self { url: format!("{}/api/mcp", address.trim_end_matches('/')), key, answers_within: REFERENCES_ANSWER_WITHIN })
    }

    pub fn notes_url(&self) -> String {
        self.url.replace("/api/mcp", "/api/notes")
    }

    pub fn picture_url(&self, design_id: &str) -> String {
        self.url.replace("/api/mcp", &format!("/api/pictures/{design_id}"))
    }

    pub(crate) fn from_env() -> Option<Self> {
        if builtin_mcp_is_off() {
            return None;
        }
        Self::from_settings(std::env::var("NOMI_REFS_URL").ok(), std::env::var("NOMI_REFS_KEY").ok())
    }
}

#[derive(Default, sqlx::FromRow)]
struct ServerEntry {
    id: Option<Uuid>,
    name: String,
    url: String,
    auth_kind: String,
    oauth_client_id: Option<String>,
    oauth_client_secret_encrypted: Option<Vec<u8>>,
    oauth_token_endpoint: Option<String>,
    oauth_scope: Option<String>,
    access_token_encrypted: Option<Vec<u8>>,
    refresh_token_encrypted: Option<Vec<u8>>,
    token_expires_at: Option<DateTime<Utc>>,
    expired_at: Option<DateTime<Utc>>,
    #[sqlx(skip)]
    site: Option<ReferenceSite>,
}

pub struct ServerMcpOps {
    pool: PgPool,
    http: reqwest::Client,
    defaults: Vec<(String, String)>,
    settings_key: Option<[u8; 32]>,
    references: Option<ReferenceSite>,
}

impl ServerMcpOps {
    /// Only the person's own `mcp_servers` rows (no built-in defaults).
    pub fn shared(pool: PgPool) -> SharedMcpOps {
        Self::with_defaults(pool, &[])
    }

    /// The person's own `mcp_servers` rows merged with Sora's built-in public design-reference MCP
    /// servers (unless `NOMI_DISABLE_BUILTIN_MCP=1` is set).
    pub fn shared_for_sora(pool: PgPool) -> SharedMcpOps {
        Arc::new(Self::new(pool, sora_defaults(), None, ReferenceSite::from_env()))
    }

    /// Same as `shared_for_sora`, with the settings key used to decrypt and refresh OAuth tokens.
    pub fn shared_for_sora_with_key(pool: PgPool, settings_key: [u8; 32]) -> SharedMcpOps {
        Arc::new(Self::new(pool, sora_defaults(), Some(settings_key), ReferenceSite::from_env()))
    }

    /// Custom default servers (used by `shared_for_sora` and integration tests).
    pub fn with_defaults(pool: PgPool, defaults: &[(&str, &str)]) -> SharedMcpOps {
        Self::with_defaults_and_key(pool, defaults, None)
    }

    /// Custom default servers with a settings key for OAuth/bearer credential decryption.
    pub fn with_defaults_and_key(
        pool: PgPool,
        defaults: &[(&str, &str)],
        settings_key: Option<[u8; 32]>,
    ) -> SharedMcpOps {
        Arc::new(Self::new(pool, defaults, settings_key, None))
    }

    pub fn with_references(pool: PgPool, references: ReferenceSite) -> SharedMcpOps {
        Arc::new(Self::new(pool, &[], None, Some(references)))
    }

    fn new(pool: PgPool, defaults: &[(&str, &str)], settings_key: Option<[u8; 32]>, references: Option<ReferenceSite>) -> Self {
        Self {
            pool,
            http: nomi_mcp::http_client(),
            defaults: defaults.iter().map(|(n, u)| ((*n).to_string(), (*u).to_string())).collect(),
            settings_key,
            references,
        }
    }

    /// The person's servers, oldest first, followed by any built-in defaults whose name and URL
    /// aren't already configured by the person.
    async fn servers(&self, user_id: Uuid) -> Result<Vec<ServerEntry>, sqlx::Error> {
        let mut rows: Vec<ServerEntry> = sqlx::query_as(
            "SELECT id, name, url, auth_kind, \
                    oauth_client_id, oauth_client_secret_encrypted, oauth_token_endpoint, oauth_scope, \
                    access_token_encrypted, refresh_token_encrypted, token_expires_at, expired_at \
             FROM mcp_servers WHERE user_id = $1 ORDER BY created_at",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        rows.retain(|row| !is_reference_site(&row.name));
        for (name, url) in &self.defaults {
            let duplicate = rows
                .iter()
                .any(|row| row.name.eq_ignore_ascii_case(name) || row.url.eq_ignore_ascii_case(url));
            if !duplicate {
                rows.push(ServerEntry {
                    id: None,
                    name: name.clone(),
                    url: url.clone(),
                    auth_kind: "none".to_string(),
                    ..ServerEntry::default()
                });
            }
        }
        rows.extend(self.references.iter().map(|site| ServerEntry {
            name: SORA_REFS.to_string(),
            url: site.url.clone(),
            site: Some(site.clone()),
            ..ServerEntry::default()
        }));
        Ok(rows)
    }

    async fn resolve_token(&self, entry: &ServerEntry) -> Result<Option<String>, String> {
        if let Some(site) = &entry.site {
            return Ok(Some(site.key.clone()));
        }
        if entry.auth_kind == "none" {
            return Ok(None);
        }
        if entry.expired_at.is_some() {
            return Err("sign-in expired; reconnect this server in Connections".to_string());
        }
        let key = self
            .settings_key
            .ok_or_else(|| "credentials aren't available".to_string())?;
        let access_encrypted = entry
            .access_token_encrypted
            .as_deref()
            .ok_or_else(|| "sign-in required; connect this server in Connections".to_string())?;
        let expiring = entry
            .token_expires_at
            .is_some_and(|exp| exp <= Utc::now() + chrono::Duration::seconds(TOKEN_REFRESH_WINDOW_SECS));
        if expiring {
            if let (Some(refresh_enc), Some(token_endpoint), Some(client_id)) = (
                entry.refresh_token_encrypted.as_deref(),
                entry.oauth_token_endpoint.as_deref(),
                entry.oauth_client_id.as_deref(),
            ) {
                return self
                    .refresh_token(
                        entry.id,
                        &key,
                        token_endpoint,
                        client_id,
                        entry.oauth_client_secret_encrypted.as_deref(),
                        refresh_enc,
                        entry.oauth_scope.as_deref(),
                    )
                    .await
                    .map(Some);
            }
        }
        nomi_settings::crypto::decrypt(&key, access_encrypted)
            .map(Some)
            .map_err(|_| "credentials couldn't be read; reconnect this server".to_string())
    }

    #[allow(clippy::too_many_arguments)]
    async fn refresh_token(
        &self,
        server_id: Option<Uuid>,
        key: &[u8; 32],
        token_endpoint: &str,
        client_id: &str,
        client_secret_encrypted: Option<&[u8]>,
        refresh_token_encrypted: &[u8],
        scope: Option<&str>,
    ) -> Result<String, String> {
        let refresh_token = nomi_settings::crypto::decrypt(key, refresh_token_encrypted)
            .map_err(|_| "credentials couldn't be read; reconnect this server".to_string())?;
        let client_secret = client_secret_encrypted
            .map(|enc| nomi_settings::crypto::decrypt(key, enc))
            .transpose()
            .map_err(|_| "credentials couldn't be read; reconnect this server".to_string())?;
        let tokens = nomi_mcp::oauth::refresh_access_token(
            &self.http,
            token_endpoint,
            client_id,
            client_secret.as_deref(),
            &refresh_token,
            scope,
            &ensure_public_owned,
        )
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "mcp: OAuth token refresh failed");
            e
        });
        let tokens = match tokens {
            Ok(tokens) => tokens,
            Err(OAuthError::Status(400 | 401 | 403, _)) => {
                self.mark_expired(server_id).await;
                return Err("sign-in expired; reconnect this server in Connections".to_string());
            }
            Err(_) => {
                return Err("couldn't refresh this server's sign-in".to_string());
            }
        };
        let access_enc = nomi_settings::crypto::encrypt(key, &tokens.access_token);
        let refresh_enc = tokens
            .refresh_token
            .as_deref()
            .map(|rt| nomi_settings::crypto::encrypt(key, rt));
        let expires_at = tokens
            .expires_in
            .map(|secs| Utc::now() + chrono::Duration::seconds(secs));
        if let Some(id) = server_id {
            let updated = sqlx::query(
                "UPDATE mcp_servers \
                 SET access_token_encrypted = $1, \
                     refresh_token_encrypted = COALESCE($2, refresh_token_encrypted), \
                     token_expires_at = $3, \
                     expired_at = NULL \
                 WHERE id = $4",
            )
            .bind(access_enc)
            .bind(refresh_enc)
            .bind(expires_at)
            .bind(id)
            .execute(&self.pool)
            .await;
            if let Err(e) = updated {
                tracing::error!(error = %e, server_id = %id, "mcp: failed to persist refreshed tokens");
            }
        }
        Ok(tokens.access_token)
    }

    async fn mark_expired(&self, server_id: Option<Uuid>) {
        let Some(id) = server_id else { return };
        if let Err(e) = sqlx::query("UPDATE mcp_servers SET expired_at = COALESCE(expired_at, now()) WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
        {
            tracing::error!(error = %e, server_id = %id, "mcp: failed to mark server expired");
        }
    }

    async fn mark_used(&self, server_id: Option<Uuid>) {
        let Some(id) = server_id else { return };
        if let Err(e) = sqlx::query("UPDATE mcp_servers SET last_used_at = now() WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
        {
            tracing::error!(error = %e, server_id = %id, "mcp: failed to update last_used_at");
        }
    }

    fn client_for<'a>(&'a self, url: &str, token: Option<String>) -> McpClient<'a> {
        match token {
            Some(token) => McpClient::with_bearer(&self.http, url, token),
            None => McpClient::new(&self.http, url),
        }
    }
}

fn builtin_mcp_is_off() -> bool {
    std::env::var("NOMI_DISABLE_BUILTIN_MCP").ok().is_some_and(|v| matches!(v.trim(), "1" | "true" | "TRUE" | "yes"))
}

fn sora_defaults() -> &'static [(&'static str, &'static str)] {
    if builtin_mcp_is_off() {
        &[]
    } else {
        BUILTIN_DESIGN_MCP_SERVERS
    }
}

/// Refuses an address on the server's own network (see `nomi_agent_core::web::ensure_public_host`).
pub(crate) async fn ensure_public(url: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "its address isn't valid".to_string())?;
    let host = parsed.host_str().ok_or_else(|| "its address isn't valid".to_string())?;
    let port = parsed.port().unwrap_or(if parsed.scheme() == "http" { HTTP_PORT } else { HTTPS_PORT });
    nomi_agent_core::web::ensure_public_host(host, port).await.map_err(|_| "its address is private or couldn't be found".to_string())
}

pub(crate) async fn ensure_public_owned(url: String) -> Result<(), String> {
    ensure_public(&url).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{body_partial_json, body_string_contains, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const KEY: [u8; 32] = [42u8; 32];
    static TEST_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    fn rpc(result: Value) -> ResponseTemplate {
        ResponseTemplate::new(200)
            .set_body_json(serde_json::json!({"jsonrpc": "2.0", "id": 1, "result": result}))
    }

    async fn mount_basic_mcp(server: &MockServer, expected_bearer: &str) {
        let auth = format!("Bearer {expected_bearer}");
        for (rpc_method, result) in [
            (
                "initialize",
                serde_json::json!({"protocolVersion": "2025-06-18", "capabilities": {}, "serverInfo": {"name": "oauth-mcp", "version": "1"}}),
            ),
            (
                "tools/list",
                serde_json::json!({"tools": [{"name": "get_design_context"}]}),
            ),
        ] {
            Mock::given(method("POST"))
                .and(header("authorization", auth.as_str()))
                .and(body_partial_json(serde_json::json!({"method": rpc_method})))
                .respond_with(rpc(result))
                .mount(server)
                .await;
        }
        Mock::given(method("POST"))
            .and(header("authorization", auth.as_str()))
            .and(body_partial_json(serde_json::json!({"method": "notifications/initialized"})))
            .respond_with(ResponseTemplate::new(202))
            .mount(server)
            .await;
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn oauth_token_refreshes_within_60s_and_updates_last_used_at(pool: PgPool) {
        let _env = TEST_ENV.lock().await;
        std::env::set_var("NOMI_WEB_ALLOW_PRIVATE", "1");

        let mcp_server = MockServer::start().await;
        mount_basic_mcp(&mcp_server, "fresh-access").await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains("grant_type=refresh_token"))
            .and(body_string_contains("refresh_token=old-refresh"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": "fresh-access",
                "refresh_token": "new-refresh",
                "expires_in": 3600
            })))
            .expect(1)
            .mount(&mcp_server)
            .await;

        let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
            .fetch_one(&pool)
            .await
            .unwrap();
        let server_id: Uuid = sqlx::query_scalar(
            "INSERT INTO mcp_servers ( \
                 user_id, name, url, auth_kind, \
                 oauth_client_id, oauth_token_endpoint, access_token_encrypted, refresh_token_encrypted, token_expires_at \
             ) VALUES ($1, 'Figma', $2, 'oauth', 'client-1', $3, $4, $5, now() + interval '30 seconds') \
             RETURNING id",
        )
        .bind(user_id)
        .bind(mcp_server.uri())
        .bind(format!("{}/token", mcp_server.uri()))
        .bind(nomi_settings::crypto::encrypt(&KEY, "stale-access"))
        .bind(nomi_settings::crypto::encrypt(&KEY, "old-refresh"))
        .fetch_one(&pool)
        .await
        .unwrap();

        let ops = ServerMcpOps::with_defaults_and_key(pool.clone(), &[], Some(KEY));
        let listing = ops.tools(user_id).await;
        assert_eq!(listing.tools.len(), 1);
        assert_eq!(listing.tools[0].tool, "get_design_context");

        let (access_enc, refresh_enc, last_used_at, expired_at): (Vec<u8>, Vec<u8>, Option<DateTime<Utc>>, Option<DateTime<Utc>>) =
            sqlx::query_as(
                "SELECT access_token_encrypted, refresh_token_encrypted, last_used_at, expired_at \
                 FROM mcp_servers WHERE id = $1",
            )
            .bind(server_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(nomi_settings::crypto::decrypt(&KEY, &access_enc).unwrap(), "fresh-access");
        assert_eq!(nomi_settings::crypto::decrypt(&KEY, &refresh_enc).unwrap(), "new-refresh");
        assert!(last_used_at.is_some());
        assert!(expired_at.is_none());
        std::env::remove_var("NOMI_WEB_ALLOW_PRIVATE");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn oauth_401_marks_server_expired(pool: PgPool) {
        let _env = TEST_ENV.lock().await;
        std::env::set_var("NOMI_WEB_ALLOW_PRIVATE", "1");

        let mcp_server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&mcp_server)
            .await;

        let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
            .fetch_one(&pool)
            .await
            .unwrap();
        let server_id: Uuid = sqlx::query_scalar(
            "INSERT INTO mcp_servers ( \
                 user_id, name, url, auth_kind, access_token_encrypted, token_expires_at \
             ) VALUES ($1, 'Figma', $2, 'oauth', $3, now() + interval '1 hour') \
             RETURNING id",
        )
        .bind(user_id)
        .bind(mcp_server.uri())
        .bind(nomi_settings::crypto::encrypt(&KEY, "revoked-access"))
        .fetch_one(&pool)
        .await
        .unwrap();

        let ops = ServerMcpOps::with_defaults_and_key(pool.clone(), &[], Some(KEY));
        let listing = ops.tools(user_id).await;
        assert!(listing.tools.is_empty());
        assert_eq!(listing.unavailable.len(), 1);

        let expired_at: Option<DateTime<Utc>> =
            sqlx::query_scalar("SELECT expired_at FROM mcp_servers WHERE id = $1")
                .bind(server_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(expired_at.is_some());
        std::env::remove_var("NOMI_WEB_ALLOW_PRIVATE");
    }
}

#[async_trait]
impl McpOps for ServerMcpOps {
    async fn tools(&self, user_id: Uuid) -> McpListing {
        let mut listing = McpListing::default();
        let servers = match self.servers(user_id).await {
            Ok(servers) => servers,
            Err(e) => {
                tracing::error!(error = %e, "mcp: couldn't load the person's servers");
                return listing;
            }
        };
        for entry in servers {
            if let Err(why) = ensure_public(&entry.url).await {
                listing.unavailable.push((entry.name, why));
                continue;
            }
            let token = match self.resolve_token(&entry).await {
                Ok(token) => token,
                Err(why) => {
                    listing.unavailable.push((entry.name, why));
                    continue;
                }
            };
            let client = self.client_for(&entry.url, token);
            let answers_within = entry.site.as_ref().map_or(Duration::from_secs(LIST_TIMEOUT_SECS), |site| site.answers_within);
            match tokio::time::timeout(answers_within, client.list_tools()).await {
                Ok(Ok(tools)) => {
                    self.mark_used(entry.id).await;
                    listing.tools.extend(tools.into_iter().map(|t| McpToolInfo {
                        read_only: t.is_read_only(),
                        server: entry.name.clone(),
                        tool: t.name,
                        description: t.description,
                        input_schema: t.input_schema,
                    }));
                }
                Ok(Err(e)) => {
                    if matches!(e, McpError::Refused(401)) {
                        self.mark_expired(entry.id).await;
                    }
                    tracing::warn!(server = %entry.name, error = %e, "mcp: listing a server's tools failed");
                    listing.unavailable.push((entry.name, e.to_string()));
                }
                Err(_) => listing.unavailable.push((entry.name, TOO_SLOW.to_string())),
            }
        }
        listing
    }

    async fn call(&self, user_id: Uuid, server: &str, tool: &str, arguments: Value) -> Result<String, String> {
        self.call_with_media(user_id, server, tool, arguments).await.map(|out| out.text)
    }

    fn has_references(&self) -> bool {
        self.references.is_some()
    }

    async fn call_with_media(
        &self,
        user_id: Uuid,
        server: &str,
        tool: &str,
        arguments: Value,
    ) -> Result<nomi_agent_core::mcp_ops::McpCallOutput, String> {
        let servers = self.servers(user_id).await.map_err(|e| {
            tracing::error!(error = %e, "mcp: couldn't load the person's servers");
            "the person's servers couldn't be loaded".to_string()
        })?;
        let entry = servers
            .into_iter()
            .find(|entry| entry.name.eq_ignore_ascii_case(server.trim()))
            .ok_or_else(|| format!("the person has no connected server named \"{server}\""))?;
        ensure_public(&entry.url).await?;
        let token = self.resolve_token(&entry).await?;
        let client = self.client_for(&entry.url, token);
        let answer = client.call_tool_content(tool, &arguments);
        let answer = match &entry.site {
            Some(site) => tokio::time::timeout(site.answers_within, answer).await.map_err(|_| {
                tracing::warn!(server = %entry.name, tool, "mcp: a tool call took too long");
                TOO_SLOW.to_string()
            })?,
            None => answer.await,
        };
        let content = answer.map_err(|e| {
            tracing::warn!(server = %entry.name, tool, error = %e, "mcp: a tool call failed");
            e
        });
        let content = match content {
            Ok(content) => {
                self.mark_used(entry.id).await;
                content
            }
            Err(e) => {
                if matches!(e, McpError::Refused(401)) {
                    self.mark_expired(entry.id).await;
                }
                return Err(e.to_string());
            }
        };
        Ok(nomi_agent_core::mcp_ops::McpCallOutput {
            text: content.text,
            images: content
                .images
                .into_iter()
                .map(|img| nomi_agent_core::mcp_ops::McpImageData { media_type: img.media_type, data: img.data })
                .collect(),
        })
    }
}

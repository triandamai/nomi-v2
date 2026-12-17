//! The person's own MCP servers for the crew (`nomi_agent_core::mcp_ops::McpOps`): the rows of
//! `mcp_servers`, reached with `nomi_mcp`. Only public addresses are called, each within a time
//! limit, and one server failing never hides the others.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use nomi_agent_core::mcp_ops::{McpListing, McpOps, McpToolInfo, SharedMcpOps};
use nomi_mcp::McpClient;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

/// How long listing one server's tools may take, in seconds: a slow server is skipped rather
/// than holding the agent up.
const LIST_TIMEOUT_SECS: u64 = 12;
/// The port an address without one is on, by scheme.
const HTTPS_PORT: u16 = 443;
const HTTP_PORT: u16 = 80;

/// Public, zero-auth remote Streamable-HTTP MCP servers attached to Sora by default so she can
/// pull live visual references and moodboards without per-user setup (opt out via
/// `NOMI_DISABLE_BUILTIN_MCP=1`). User-added servers in `mcp_servers` always take precedence.
///
/// Note: `getdesign` (`https://getdesign.md/api/mcp`) currently requires browser OAuth 2.1, so it
/// is exposed as a recommended preset rather than a zero-auth default (its 129 core systems are
/// already compiled into Sora's Local Taste Library).
pub const BUILTIN_DESIGN_MCP_SERVERS: &[(&str, &str)] = &[
    ("internet-aesthetics", "https://internetaesthetics.com/mcp"),
];

pub struct ServerMcpOps {
    pool: PgPool,
    http: reqwest::Client,
    defaults: Vec<(String, String)>,
}

impl ServerMcpOps {
    /// Only the person's own `mcp_servers` rows (no built-in defaults).
    pub fn shared(pool: PgPool) -> SharedMcpOps {
        Self::with_defaults(pool, &[])
    }

    /// The person's own `mcp_servers` rows merged with Sora's built-in public design-reference MCP
    /// servers (unless `NOMI_DISABLE_BUILTIN_MCP=1` is set).
    pub fn shared_for_sora(pool: PgPool) -> SharedMcpOps {
        let disabled = std::env::var("NOMI_DISABLE_BUILTIN_MCP")
            .ok()
            .is_some_and(|v| matches!(v.trim(), "1" | "true" | "TRUE" | "yes"));
        if disabled {
            Self::with_defaults(pool, &[])
        } else {
            Self::with_defaults(pool, BUILTIN_DESIGN_MCP_SERVERS)
        }
    }

    /// Custom default servers (used by `shared_for_sora` and integration tests).
    pub fn with_defaults(pool: PgPool, defaults: &[(&str, &str)]) -> SharedMcpOps {
        Arc::new(Self {
            pool,
            http: nomi_mcp::http_client(),
            defaults: defaults.iter().map(|(n, u)| ((*n).to_string(), (*u).to_string())).collect(),
        })
    }

    /// The person's servers (name, address), oldest first, followed by any built-in defaults whose
    /// name and URL aren't already configured by the person.
    async fn servers(&self, user_id: Uuid) -> Result<Vec<(String, String)>, sqlx::Error> {
        let mut rows: Vec<(String, String)> =
            sqlx::query_as("SELECT name, url FROM mcp_servers WHERE user_id = $1 ORDER BY created_at")
                .bind(user_id)
                .fetch_all(&self.pool)
                .await?;
        for (name, url) in &self.defaults {
            let duplicate = rows
                .iter()
                .any(|(n, u)| n.eq_ignore_ascii_case(name) || u.eq_ignore_ascii_case(url));
            if !duplicate {
                rows.push((name.clone(), url.clone()));
            }
        }
        Ok(rows)
    }
}

/// Refuses an address on the server's own network (see `nomi_agent_core::web::ensure_public_host`).
async fn ensure_public(url: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "its address isn't valid".to_string())?;
    let host = parsed.host_str().ok_or_else(|| "its address isn't valid".to_string())?;
    let port = parsed.port().unwrap_or(if parsed.scheme() == "http" { HTTP_PORT } else { HTTPS_PORT });
    nomi_agent_core::web::ensure_public_host(host, port).await.map_err(|_| "its address is private or couldn't be found".to_string())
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
        for (name, url) in servers {
            if let Err(why) = ensure_public(&url).await {
                listing.unavailable.push((name, why));
                continue;
            }
            let client = McpClient::new(&self.http, &url);
            match tokio::time::timeout(Duration::from_secs(LIST_TIMEOUT_SECS), client.list_tools()).await {
                Ok(Ok(tools)) => listing.tools.extend(tools.into_iter().map(|t| McpToolInfo {
                    server: name.clone(),
                    tool: t.name,
                    description: t.description,
                    input_schema: t.input_schema,
                })),
                Ok(Err(e)) => {
                    tracing::warn!(server = %name, error = %e, "mcp: listing a server's tools failed");
                    listing.unavailable.push((name, e.to_string()));
                }
                Err(_) => listing.unavailable.push((name, "it took too long to answer".to_string())),
            }
        }
        listing
    }

    async fn call(&self, user_id: Uuid, server: &str, tool: &str, arguments: Value) -> Result<String, String> {
        self.call_with_media(user_id, server, tool, arguments).await.map(|out| out.text)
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
        let (name, url) = servers
            .into_iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(server.trim()))
            .ok_or_else(|| format!("the person has no connected server named \"{server}\""))?;
        ensure_public(&url).await?;
        let content = McpClient::new(&self.http, &url).call_tool_content(tool, &arguments).await.map_err(|e| {
            tracing::warn!(server = %name, tool, error = %e, "mcp: a tool call failed");
            e.to_string()
        })?;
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

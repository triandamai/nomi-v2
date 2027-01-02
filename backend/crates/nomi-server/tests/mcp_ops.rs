//! The person's MCP servers as the crew reaches them: their own servers only, public addresses
//! only, and one failing server never hides the rest.

use nomi_agent_core::mcp_ops::SORA_REFS;
use nomi_server::mcp_ops::{ReferenceSite, ServerMcpOps};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{body_partial_json, header, method};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// `NOMI_WEB_ALLOW_PRIVATE` is process-wide, so the tests that set or clear it take turns.
static ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const ALLOW_PRIVATE: &str = "NOMI_WEB_ALLOW_PRIVATE";

fn rpc(result: serde_json::Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"jsonrpc": "2.0", "id": 1, "result": result}))
}

/// An MCP server with one tool, `search_references`, that answers "Three references".
async fn references_server() -> MockServer {
    let server = MockServer::start().await;
    for (rpc_method, result) in [
        ("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "serverInfo": {"name": "refs", "version": "1"}})),
        ("tools/list", json!({"tools": [{"name": "search_references", "description": "Find visual references."}]})),
        ("tools/call", json!({"content": [{"type": "text", "text": "Three references"}]})),
    ] {
        Mock::given(method("POST")).and(body_partial_json(json!({"method": rpc_method}))).respond_with(rpc(result)).mount(&server).await;
    }
    Mock::given(method("POST")).and(body_partial_json(json!({"method": "notifications/initialized"}))).respond_with(ResponseTemplate::new(202)).mount(&server).await;
    server
}

async fn person(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap()
}

async fn connect(pool: &PgPool, user_id: Uuid, name: &str, url: &str) {
    sqlx::query("INSERT INTO mcp_servers (user_id, name, url) VALUES ($1, $2, $3)").bind(user_id).bind(name).bind(url).execute(pool).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn lists_and_calls_the_persons_own_servers_and_names_the_one_that_failed(pool: PgPool) {
    let _env = ENV.lock().await;
    std::env::set_var(ALLOW_PRIVATE, "1");
    let refs = references_server().await;
    let broken = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(401)).mount(&broken).await;
    let ada = person(&pool).await;
    let bob = person(&pool).await;
    connect(&pool, ada, "Refs", &refs.uri()).await;
    connect(&pool, ada, "Moodboard", &broken.uri()).await;
    let mcp = ServerMcpOps::shared(pool.clone());

    let listing = mcp.tools(ada).await;
    assert_eq!(listing.tools.iter().map(|t| (t.server.as_str(), t.tool.as_str())).collect::<Vec<_>>(), [("Refs", "search_references")]);
    assert_eq!(listing.unavailable.len(), 1);
    assert_eq!(listing.unavailable[0].0, "Moodboard");
    assert!(listing.unavailable[0].1.contains("HTTP 401"));

    assert_eq!(mcp.call(ada, "refs", "search_references", json!({"query": "bakery"})).await.as_deref(), Ok("Three references"));
    assert!(mcp.call(ada, "Moodboard", "open", json!({})).await.unwrap_err().contains("HTTP 401"));
    assert_eq!(mcp.call(ada, "Nope", "x", json!({})).await.unwrap_err(), "the person has no connected server named \"Nope\"");

    // Someone else's servers are not theirs to use.
    assert!(mcp.tools(bob).await.tools.is_empty());
    assert!(mcp.call(bob, "Refs", "search_references", json!({})).await.unwrap_err().contains("no connected server"));
    std::env::remove_var(ALLOW_PRIVATE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_server_on_a_private_address_is_never_called(pool: PgPool) {
    let _env = ENV.lock().await;
    std::env::remove_var(ALLOW_PRIVATE);
    let local = references_server().await;
    let ada = person(&pool).await;
    connect(&pool, ada, "Local", &local.uri()).await;
    let mcp = ServerMcpOps::shared(pool.clone());

    let listing = mcp.tools(ada).await;
    assert!(listing.tools.is_empty());
    assert_eq!(listing.unavailable, [("Local".to_string(), "its address is private or couldn't be found".to_string())]);
    assert_eq!(mcp.call(ada, "Local", "search_references", json!({})).await.unwrap_err(), "its address is private or couldn't be found");
    assert!(local.received_requests().await.unwrap_or_default().is_empty(), "nothing was sent to it");
}

#[sqlx::test(migrations = "../../migrations")]
async fn builtin_design_mcp_servers_merge_without_duplicating_user_overrides(pool: PgPool) {
    let _env = ENV.lock().await;
    std::env::set_var(ALLOW_PRIVATE, "1");
    let builtin = references_server().await;
    let ada = person(&pool).await;
    let mcp = ServerMcpOps::with_defaults(pool.clone(), &[("internet-aesthetics", &builtin.uri())]);

    let listing = mcp.tools(ada).await;
    assert_eq!(
        listing.tools.iter().map(|t| (t.server.as_str(), t.tool.as_str())).collect::<Vec<_>>(),
        [("internet-aesthetics", "search_references")]
    );
    assert_eq!(
        mcp.call(ada, "internet-aesthetics", "search_references", json!({"query": "frutiger aero"})).await.as_deref(),
        Ok("Three references")
    );

    // If the user explicitly connects the same server name, don't duplicate it.
    connect(&pool, ada, "internet-aesthetics", &builtin.uri()).await;
    let deduped = mcp.tools(ada).await;
    assert_eq!(deduped.tools.len(), 1);
    std::env::remove_var(ALLOW_PRIVATE);
}

const SITE_KEY: &str = "refs-key-for-tests";

fn site(url: &str) -> ReferenceSite {
    ReferenceSite { url: url.to_string(), key: SITE_KEY.to_string(), answers_within: std::time::Duration::from_millis(400) }
}

async fn reference_site(delay: std::time::Duration) -> MockServer {
    let server = MockServer::start().await;
    for (rpc_method, result) in [
        ("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "serverInfo": {"name": "sora-refs", "version": "1"}})),
        ("tools/list", json!({"tools": [{"name": "search_refs"}]})),
        ("tools/call", json!({"content": [{"type": "text", "text": "12 designs fit."}]})),
    ] {
        Mock::given(method("POST"))
            .and(header("authorization", format!("Bearer {SITE_KEY}").as_str()))
            .and(body_partial_json(json!({"method": rpc_method})))
            .respond_with(rpc(result).set_delay(delay))
            .mount(&server)
            .await;
    }
    Mock::given(method("POST")).and(body_partial_json(json!({"method": "notifications/initialized"}))).respond_with(ResponseTemplate::new(202)).mount(&server).await;
    server
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_reaches_the_reference_site_with_its_key(pool: PgPool) {
    let _env = ENV.lock().await;
    std::env::set_var(ALLOW_PRIVATE, "1");
    let refs = reference_site(std::time::Duration::ZERO).await;
    let ada = person(&pool).await;
    let mcp = ServerMcpOps::with_references(pool.clone(), site(&refs.uri()));

    assert!(mcp.has_references());
    assert!(!ServerMcpOps::shared(pool.clone()).has_references());
    assert_eq!(mcp.tools(ada).await.tools.iter().map(|t| (t.server.as_str(), t.tool.as_str())).collect::<Vec<_>>(), [(SORA_REFS, "search_refs")]);
    assert_eq!(mcp.call(ada, SORA_REFS, "search_refs", json!({"kind": "poster"})).await.as_deref(), Ok("12 designs fit."));
    std::env::remove_var(ALLOW_PRIVATE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_persons_own_server_never_takes_the_reference_sites_name_or_key(pool: PgPool) {
    let _env = ENV.lock().await;
    std::env::set_var(ALLOW_PRIVATE, "1");
    let refs = reference_site(std::time::Duration::ZERO).await;
    let theirs = references_server().await;
    let ada = person(&pool).await;
    connect(&pool, ada, "Sora-Refs", &theirs.uri()).await;
    connect(&pool, ada, "Mine", &format!("{}/mine", theirs.uri())).await;
    let mcp = ServerMcpOps::with_references(pool.clone(), site(&refs.uri()));

    assert_eq!(mcp.call(ada, "sora-refs", "search_refs", json!({})).await.as_deref(), Ok("12 designs fit."));
    assert_eq!(mcp.call(ada, "Mine", "search_references", json!({})).await.as_deref(), Ok("Three references"));
    assert_eq!(mcp.tools(ada).await.tools.len(), 2, "the site and the other server");
    for request in theirs.received_requests().await.unwrap() {
        assert!(!request.headers.contains_key("authorization"), "the key went to someone else's server");
    }
    std::env::remove_var(ALLOW_PRIVATE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_slow_reference_site_does_not_hold_sora_up(pool: PgPool) {
    let _env = ENV.lock().await;
    std::env::set_var(ALLOW_PRIVATE, "1");
    let refs = reference_site(std::time::Duration::from_secs(5)).await;
    let ada = person(&pool).await;
    let mcp = ServerMcpOps::with_references(pool.clone(), site(&refs.uri()));

    let started = std::time::Instant::now();
    assert_eq!(mcp.call(ada, SORA_REFS, "search_refs", json!({})).await.unwrap_err(), "it took too long to answer");
    assert_eq!(mcp.tools(ada).await.unavailable, [(SORA_REFS.to_string(), "it took too long to answer".to_string())]);
    assert!(started.elapsed() < std::time::Duration::from_secs(4));
    std::env::remove_var(ALLOW_PRIVATE);
}

#[test]
fn the_reference_site_needs_an_address_and_a_key() {
    let given = |url: &str, key: &str| ReferenceSite::from_settings(Some(url.to_string()), Some(key.to_string()));
    assert_eq!(given("https://refs.nomi.build/", " key ").map(|site| (site.url, site.key)), Some(("https://refs.nomi.build/api/mcp".to_string(), "key".to_string())));
    assert!(given("https://refs.nomi.build", " ").is_none());
    assert!(given("", "key").is_none());
    assert!(ReferenceSite::from_settings(None, None).is_none());
}

#[test]
fn the_library_is_found_from_its_site_or_its_full_address() {
    for address in ["https://refs.test", "https://refs.test/", "https://refs.test/api/mcp", "https://refs.test/api/mcp/"] {
        let site = ReferenceSite::from_settings(Some(address.to_string()), Some("key".to_string())).unwrap();
        assert_eq!(site.url, "https://refs.test/api/mcp", "{address}");
        assert_eq!(site.notes_url(), "https://refs.test/api/notes", "{address}");
        assert_eq!(site.picture_url("a1"), "https://refs.test/api/pictures/a1", "{address}");
    }
}

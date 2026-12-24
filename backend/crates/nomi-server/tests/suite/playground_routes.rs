use std::sync::Arc;

use crate::support::App;
use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use futures_util::StreamExt;
use nomi_llm::{LlmError, LlmEventStream, LlmProvider, LlmRequest, LlmResponse, StopReason};
use nomi_server::bootstrap::{resolve_llm_model_config_for, ModelPurpose};
use nomi_settings::crypto;
use nomi_test_support::TEST_SETTINGS_KEY;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

async fn admin_model(pool: &PgPool, label: &str, provider: &str, model_id: &str) -> Uuid {
    let by: Uuid = sqlx::query_scalar("INSERT INTO users (is_platform_admin) VALUES (true) RETURNING id").fetch_one(pool).await.unwrap();
    sqlx::query_scalar(
        "INSERT INTO admin_llm_models (label, provider, model_id, api_key_encrypted, is_default, updated_by) VALUES ($1, $2, $3, $4, NOT EXISTS (SELECT 1 FROM admin_llm_models), $5) RETURNING id",
    )
    .bind(label)
    .bind(provider)
    .bind(model_id)
    .bind(crypto::encrypt(&TEST_SETTINGS_KEY, "sk-test"))
    .bind(by)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn deepseek(pool: &PgPool) -> Uuid {
    admin_model(pool, "DeepSeek V4 Flash", "deepseek", "deepseek-chat").await
}

async fn claude(pool: &PgPool) -> Uuid {
    admin_model(pool, "Claude Sonnet", "anthropic", "claude-sonnet-5-5").await
}

async fn switch_on(pool: &PgPool) {
    sqlx::query("INSERT INTO app_config (section, field, value) VALUES ('playground', 'enabled', 'on')").execute(pool).await.unwrap();
}

async fn open_demo(pool: &PgPool) -> Uuid {
    claude(pool).await;
    let model = deepseek(pool).await;
    switch_on(pool).await;
    model
}

async fn start_from(app: &App, address: &str) -> (StatusCode, Value) {
    let request = Request::builder()
        .method("POST")
        .uri("/api/playground/session")
        .header("content-type", "application/json")
        .header("x-forwarded-for", address)
        .body(Body::from(json!({ "locale": "id" }).to_string()))
        .unwrap();
    let (status, _, bytes) = app.raw(request).await;
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

struct Visitor {
    id: Uuid,
    token: String,
}

async fn visitor(app: &App) -> Visitor {
    let (status, body) = start_from(app, "198.51.100.20").await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert!(body["refresh_token"].as_str().is_some_and(|t| !t.is_empty()));
    let token = body["access_token"].as_str().unwrap().to_string();
    let (_, me) = app.call("GET", "/api/platform/access", Some(&token), None).await;
    let id = sqlx::query_scalar("SELECT user_id FROM playground_visitors ORDER BY created_at DESC LIMIT 1").fetch_one(&app.pool).await.unwrap();
    assert_eq!(me["playground"], true);
    Visitor { id, token }
}

struct Spends;

#[async_trait]
impl LlmProvider for Spends {
    async fn complete_stream(&self, _request: LlmRequest) -> Result<LlmEventStream, LlmError> {
        Ok(nomi_llm::response_to_stream(LlmResponse {
            content: vec![nomi_llm::ContentBlock::Text { text: "Kasir warung kopi siap.".into() }],
            stop_reason: StopReason::EndTurn,
            input_tokens: 1200,
            output_tokens: 300,
        }))
    }
}

fn request() -> LlmRequest {
    LlmRequest { system: None, messages: vec![], tools: vec![], max_tokens: 100, enable_reasoning: false, reasoning_effort: Default::default() }
}

fn metered(pool: &PgPool, user_id: Uuid) -> nomi_usage::MeteredProvider {
    let tag = nomi_usage::ModelTag {
        admin_model_id: None,
        own_key: false,
        label: "DeepSeek V4 Flash".into(),
        provider: "deepseek".into(),
        model_id: "deepseek-chat".into(),
        connection_id: None,
    };
    nomi_usage::MeteredProvider::new(Arc::new(Spends), pool.clone(), user_id, tag)
}

async fn used(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT used_tokens FROM playground_budget").fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_visitor_builds_one_project_on_deepseek_without_signing_up(pool: PgPool) {
    let app = App::new(pool.clone());
    open_demo(&pool).await;
    let budi = visitor(&app).await;

    let (status, brief) = app.call("GET", "/api/usage/brief", Some(&budi.token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((brief["plan"]["id"].as_str(), brief["plan"]["monthly_tokens"].as_i64()), (Some("playground"), Some(300_000)));

    for purpose in [ModelPurpose::Chat, ModelPurpose::Coding] {
        let config = resolve_llm_model_config_for(&pool, budi.id, &TEST_SETTINGS_KEY, purpose).await;
        assert_eq!(config.model_id, "deepseek-chat", "the demo only ever runs on DeepSeek");
    }

    let (status, created) = app.call("POST", "/api/projects", Some(&budi.token), Some(json!({}))).await;
    assert!(status.is_success(), "{status} {created}");
    let project = created["project_id"].as_str().unwrap();
    let (_, detail) = app.call("GET", &format!("/api/projects/{project}"), Some(&budi.token), None).await;
    let paths: Vec<&str> = detail["files"].as_array().unwrap().iter().filter_map(|f| f["path"].as_str()).collect();
    assert!(paths.contains(&"index.html"), "it opens on a page, not on nothing: {paths:?}");
    assert_eq!(detail["stack"], "static", "a demo builds a site that previews and publishes as plain files");
    let (status, _) = app.call("POST", "/api/projects", Some(&budi.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED, "one project per visitor");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_demo_stays_shut_until_it_is_on_with_a_deepseek_model(pool: PgPool) {
    let app = App::new(pool.clone());
    let (status, body) = start_from(&app, "198.51.100.21").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::SERVICE_UNAVAILABLE, Some("playground_off")));

    claude(&pool).await;
    switch_on(&pool).await;
    let (status, body) = start_from(&app, "198.51.100.21").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::SERVICE_UNAVAILABLE, Some("playground_off")), "no DeepSeek model, no demo");

    deepseek(&pool).await;
    assert_eq!(start_from(&app, "198.51.100.21").await.0, StatusCode::CREATED);
    let (status, body) = app.call("GET", "/api/playground/status", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((body["open"].as_bool(), body["budget_tokens"].as_i64(), body["used_tokens"].as_i64()), (Some(true), Some(10_000_000), Some(0)));
    assert_eq!((body["model"].as_str(), body["keep_days"].as_i64()), (Some("DeepSeek V4 Flash"), Some(7)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_address_starts_three_demos_a_day(pool: PgPool) {
    let app = App::new(pool.clone());
    open_demo(&pool).await;
    for _ in 0..3 {
        assert_eq!(start_from(&app, "203.0.113.9").await.0, StatusCode::CREATED);
    }
    let (status, body) = start_from(&app, "203.0.113.9").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::TOO_MANY_REQUESTS, Some("rate_limited")));
    assert_eq!(start_from(&app, "203.0.113.10").await.0, StatusCode::CREATED);
    let kept: String = sqlx::query_scalar("SELECT ip_hash FROM playground_visitors LIMIT 1").fetch_one(&pool).await.unwrap();
    assert!(!kept.contains("203.0"), "the address is only kept hashed");
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_demo_token_counts_toward_the_shared_budget(pool: PgPool) {
    let app = App::new(pool.clone());
    open_demo(&pool).await;
    let budi = visitor(&app).await;
    let mut stream = metered(&pool, budi.id).complete_stream(request()).await.expect("the demo answers");
    while stream.next().await.is_some() {}
    assert_eq!(used(&pool).await, 1500);

    let ana = app.person("ana@kopisenja.id").await;
    let mut stream = metered(&pool, ana.id).complete_stream(request()).await.unwrap();
    while stream.next().await.is_some() {}
    assert_eq!(used(&pool).await, 1500, "a real account's tokens are not the demo's");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_spent_budget_stops_the_crew_and_turns_new_visitors_away(pool: PgPool) {
    let app = App::new(pool.clone());
    open_demo(&pool).await;
    let budi = visitor(&app).await;
    sqlx::query("UPDATE playground_budget SET used_tokens = 10000000").execute(&pool).await.unwrap();

    let result = metered(&pool, budi.id).complete_stream(request()).await;
    assert!(matches!(result, Err(LlmError::PlaygroundUsedUp)));
    let (status, body) = start_from(&app, "198.51.100.30").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::CONFLICT, Some("playground_full")));
    let (_, body) = app.call("GET", "/api/playground/status", None, None).await;
    assert_eq!((body["open"].as_bool(), body["full"].as_bool()), (Some(false), Some(true)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_visitor_past_their_own_allowance_hears_it_is_the_demo(pool: PgPool) {
    let app = App::new(pool.clone());
    open_demo(&pool).await;
    let budi = visitor(&app).await;
    sqlx::query("INSERT INTO llm_usage (user_id, source, model_label, provider, model_id, input_tokens, output_tokens) VALUES ($1, 'nomi', 'DeepSeek V4 Flash', 'deepseek', 'deepseek-chat', 250000, 60000)")
        .bind(budi.id)
        .execute(&pool)
        .await
        .unwrap();
    let result = metered(&pool, budi.id).complete_stream(request()).await;
    assert!(matches!(result, Err(LlmError::PlaygroundUsedUp)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_closed_beta_still_lets_visitors_play(pool: PgPool) {
    let app = App::new(pool.clone());
    open_demo(&pool).await;
    sqlx::query("UPDATE platform_access SET beta = 'closed'").execute(&pool).await.unwrap();
    let budi = visitor(&app).await;
    assert!(!nomi_usage::beta_blocks(&pool, budi.id).await.unwrap());
    let (_, access) = app.call("GET", "/api/platform/access", Some(&budi.token), None).await;
    assert_eq!((access["blocked"].as_bool(), access["playground"].as_bool()), (Some(false), Some(true)));
    let ana = app.person("ana@nomi.build").await;
    let (_, access) = app.call("GET", "/api/platform/access", Some(&ana.token), None).await;
    assert_eq!(access["playground"], false);
}

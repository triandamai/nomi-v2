//! The LLM gateway: an internal tool (Nomi Desk) runs one model turn, with its own tools, on the
//! model configured in Nomi Admin, using a support key. No provider key ever leaves the backend.
use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

const SECRET: &str = "test-secret-do-not-use-in-prod";

fn test_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        jwt_secret: SECRET.to_string(),
        http_client: reqwest::Client::new(),
        settings_key: nomi_test_support::TEST_SETTINGS_KEY,
        mqtt_broker_host: nomi_test_support::TEST_MQTT_BROKER_HOST.to_string(),
        mqtt_broker_port: nomi_test_support::TEST_MQTT_BROKER_PORT,
        s3: None,
        project_storage: nomi_test_support::test_project_storage(),
        tool_catalog: std::sync::Arc::new(nomi_agent_core::ToolCatalog::empty()),
        email_codes: nomi_server::sign_in_codes::EmailCodes::Off,
        push: std::sync::Arc::new(nomi_server::push::NoopPush),
        shipyard: None,
    }
}

async fn send(router: axum::Router, method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let body = match body {
        Some(b) => {
            builder = builder.header("content-type", "application/json");
            Body::from(b.to_string())
        }
        None => Body::empty(),
    };
    let response = router.oneshot(builder.body(body).unwrap()).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::Null) })
}

async fn admin_token(router: axum::Router, pool: &PgPool) -> String {
    send(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": "mario@nomi.test", "password": "correct-password", "org": { "mode": "create", "name": "Nomi" } })),
    )
    .await;
    sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1)")
        .bind("mario@nomi.test")
        .execute(pool)
        .await
        .unwrap();
    let (_, body) = send(router, "POST", "/api/auth/login", None, Some(json!({ "email": "mario@nomi.test", "password": "correct-password" }))).await;
    body["access_token"].as_str().unwrap().to_string()
}

fn turn(messages: Value) -> Value {
    json!({
        "system": "You are Nomi, the content teammate.",
        "messages": messages,
        "tools": [{ "name": "get_overview", "description": "The desk at a glance.", "input_schema": { "type": "object", "properties": {} } }],
        "max_tokens": 2000,
    })
}

#[sqlx::test(migrations = "../../migrations")]
async fn gateway_runs_a_turn_on_the_admin_model_with_a_support_key(pool: PgPool) {
    std::env::set_var("LLM_PROVIDER", "fake");
    let router = build_router(test_state(pool.clone()));
    let admin = admin_token(router.clone(), &pool).await;
    let (status, key) = send(router.clone(), "POST", "/api/admin/support/keys", Some(&admin), Some(json!({ "name": "Nomi Desk", "product_name": "Nomi Desk" }))).await;
    assert_eq!(status, StatusCode::CREATED);
    let secret = key["secret"].as_str().unwrap().to_string();

    // A full tool loop history round-trips: text, a tool call, and its result.
    let (status, body) = send(
        router.clone(),
        "POST",
        "/api/support/v1/llm/turn",
        Some(&secret),
        Some(turn(json!([
            { "role": "user", "content": [{ "type": "text", "text": "Plan next week" }] },
            { "role": "assistant", "content": [{ "type": "text", "text": "Reading the desk." }, { "type": "tool_use", "id": "toolu_1", "name": "get_overview", "input": {} }] },
            { "role": "user", "content": [{ "type": "tool_result", "tool_use_id": "toolu_1", "content": "{\"today\":\"2026-12-01\"}" }] },
        ]))),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["stop_reason"], "end_turn");
    assert_eq!(body["content"][0]["type"], "text");
    assert!(body["content"][0]["text"].as_str().unwrap().contains("fake response"));
    assert_eq!(body["model"]["provider"], "fake");
    assert!(body["usage"]["input_tokens"].is_number());
    // The thinking trace is never returned to the caller.
    assert!(body["content"].as_array().unwrap().iter().all(|b| b["type"] != "thinking"));

    // The key was used.
    let used: bool = sqlx::query_scalar("SELECT last_used_at IS NOT NULL FROM support_keys WHERE name = 'Nomi Desk'").fetch_one(&pool).await.unwrap();
    assert!(used);
}

#[sqlx::test(migrations = "../../migrations")]
async fn gateway_rejects_missing_wrong_or_revoked_keys_and_bad_requests(pool: PgPool) {
    std::env::set_var("LLM_PROVIDER", "fake");
    let router = build_router(test_state(pool.clone()));
    let admin = admin_token(router.clone(), &pool).await;
    let hello = turn(json!([{ "role": "user", "content": [{ "type": "text", "text": "hi" }] }]));

    let (status, _) = send(router.clone(), "POST", "/api/support/v1/llm/turn", None, Some(hello.clone())).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(router.clone(), "POST", "/api/support/v1/llm/turn", Some("nsk_wrong"), Some(hello.clone())).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // A signed-in user's token is not a support key.
    let (status, _) = send(router.clone(), "POST", "/api/support/v1/llm/turn", Some(&admin), Some(hello.clone())).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (_, key) = send(router.clone(), "POST", "/api/admin/support/keys", Some(&admin), Some(json!({ "name": "Nomi Desk" }))).await;
    let secret = key["secret"].as_str().unwrap().to_string();

    // The conversation must start with the user and end with a user turn.
    let (status, body) = send(router.clone(), "POST", "/api/support/v1/llm/turn", Some(&secret), Some(turn(json!([])))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, _) = send(
        router.clone(),
        "POST",
        "/api/support/v1/llm/turn",
        Some(&secret),
        Some(turn(json!([{ "role": "assistant", "content": [{ "type": "text", "text": "hi" }] }]))),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // Unknown block types are refused, not ignored.
    let (status, _) = send(
        router.clone(),
        "POST",
        "/api/support/v1/llm/turn",
        Some(&secret),
        Some(turn(json!([{ "role": "user", "content": [{ "type": "image_url", "url": "https://x" }] }]))),
    )
    .await;
    assert!(status == StatusCode::BAD_REQUEST || status == StatusCode::UNPROCESSABLE_ENTITY);
    // Too many tools.
    let many: Vec<Value> = (0..65).map(|i| json!({ "name": format!("t{i}"), "description": "x", "input_schema": { "type": "object" } })).collect();
    let mut big = hello.clone();
    big["tools"] = Value::Array(many);
    let (status, _) = send(router.clone(), "POST", "/api/support/v1/llm/turn", Some(&secret), Some(big)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // GET /api/support/v1/llm/models lists models for valid support keys and rejects unauthorized callers.
    let (status, _) = send(router.clone(), "GET", "/api/support/v1/llm/models", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, models_body) = send(router.clone(), "GET", "/api/support/v1/llm/models", Some(&secret), None).await;
    assert_eq!(status, StatusCode::OK, "{models_body}");
    assert!(models_body["default_model"]["provider"].is_string());
    assert!(models_body["models"].is_array());

    // Unknown admin_model_id override is rejected cleanly.
    let mut bad_override = hello.clone();
    bad_override["admin_model_id"] = json!(uuid::Uuid::new_v4());
    let (status, _) = send(router.clone(), "POST", "/api/support/v1/llm/turn", Some(&secret), Some(bad_override)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Revoked keys stop working.
    let key_id = key["id"].as_str().unwrap().to_string();
    let (status, _) = send(router.clone(), "DELETE", &format!("/api/admin/support/keys/{key_id}"), Some(&admin), None).await;
    assert!(status.is_success());
    let (status, _) = send(router.clone(), "POST", "/api/support/v1/llm/turn", Some(&secret), Some(hello)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

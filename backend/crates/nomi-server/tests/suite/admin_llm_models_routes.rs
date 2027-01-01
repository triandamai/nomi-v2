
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

async fn json_request(
    router: axum::Router,
    method: &str,
    uri: &str,
    body: Value,
    bearer: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri).header("content-type", "application/json");
    if let Some(token) = bearer {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let response = router.oneshot(builder.body(Body::from(body.to_string())).unwrap()).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json_body = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::Null) };
    (status, json_body)
}

async fn register_via_api(router: axum::Router, email: &str) {
    json_request(
        router,
        "POST",
        "/api/auth/register",
        json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } }),
        None,
    )
    .await;
}

async fn login_via_api(router: axum::Router, email: &str) -> String {
    let (_, login_body) = json_request(
        router,
        "POST",
        "/api/auth/login",
        json!({ "email": email, "password": "correct-password" }),
        None,
    )
    .await;
    login_body["access_token"].as_str().unwrap().to_string()
}

async fn make_platform_admin(pool: &PgPool, email: &str) {
    sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1)")
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
}

async fn register_admin_and_login(router: axum::Router, pool: &PgPool, email: &str) -> String {
    register_via_api(router.clone(), email).await;
    make_platform_admin(pool, email).await;
    login_via_api(router, email).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn non_admin_is_forbidden_from_listing_models(pool: PgPool) {
    let router = build_router(test_state(pool));
    register_via_api(router.clone(), "regular@example.com").await;
    let token = login_via_api(router.clone(), "regular@example.com").await;

    let (status, _) = json_request(router, "GET", "/api/admin/settings/llm/models", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_can_create_then_list_a_model(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin1@example.com").await;

    let (status, create_body) = json_request(
        router.clone(),
        "POST",
        "/api/admin/settings/llm/models",
        json!({ "label": "Claude Sonnet", "provider": "anthropic", "model_id": "claude-sonnet-5", "api_key": "sk-abcdefgh1234", "base_url": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(create_body["label"], "Claude Sonnet");
    assert_eq!(create_body["is_default"], true);
    assert_eq!(create_body["api_key_masked"], "...1234");

    let (status, list_body) = json_request(router, "GET", "/api/admin/settings/llm/models", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list_body.as_array().unwrap().len(), 1);
}

/// Every provider ALLOWED_PROVIDERS (and nomi_llm::ProviderKind) claims to support must also be
/// accepted by admin_llm_models' own DB-level CHECK constraint — that constraint is a second,
/// independent gate the application-level allow-list doesn't cover, and OpenRouter and DeepSeek
/// were both silently 500ing here despite being fully wired everywhere else, because no test
/// ever created a real (non-anthropic, non-fake) admin model against a real Postgres instance.
#[sqlx::test(migrations = "../../migrations")]
async fn admin_can_create_a_model_for_every_supported_provider(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin-providers@example.com").await;

    for (provider, model_id) in [
        ("anthropic", "claude-sonnet-5"),
        ("openai", "gpt-4o"),
        ("openrouter", "anthropic/claude-sonnet-5"),
        ("gemini", "gemini-2.5-flash"),
        ("deepseek", "deepseek-flash"),
    ] {
        let (status, body) = json_request(
            router.clone(),
            "POST",
            "/api/admin/settings/llm/models",
            json!({ "label": provider, "provider": provider, "model_id": model_id, "api_key": "sk-test-key", "base_url": null }),
            Some(&token),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "provider {provider} failed to create: {body:?}");
        assert_eq!(body["provider"], provider);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn create_rejects_an_unknown_provider(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin2@example.com").await;

    let (status, _) = json_request(
        router,
        "POST",
        "/api/admin/settings/llm/models",
        json!({ "label": "X", "provider": "not-real", "model_id": "x", "api_key": "key", "base_url": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_keeps_the_existing_key_when_none_given(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin3@example.com").await;

    let (_, create_body) = json_request(
        router.clone(),
        "POST",
        "/api/admin/settings/llm/models",
        json!({ "label": "First", "provider": "anthropic", "model_id": "claude-haiku-4-5", "api_key": "sk-original-key9", "base_url": null }),
        Some(&token),
    )
    .await;
    let id = create_body["id"].as_str().unwrap();

    let (status, update_body) = json_request(
        router,
        "PUT",
        &format!("/api/admin/settings/llm/models/{id}"),
        json!({ "label": "Renamed", "provider": "anthropic", "model_id": "claude-sonnet-5", "api_key": null, "base_url": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(update_body["label"], "Renamed");
    assert_eq!(update_body["api_key_masked"], "...key9");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_default_model_can_be_deleted_even_when_it_is_the_last_one(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin4@example.com").await;

    let (_, create_body) = json_request(
        router.clone(),
        "POST",
        "/api/admin/settings/llm/models",
        json!({ "label": "Only", "provider": "anthropic", "model_id": "claude-haiku-4-5", "api_key": "sk-key", "base_url": null }),
        Some(&token),
    )
    .await;
    let id = create_body["id"].as_str().unwrap();

    let (status, _) = json_request(router.clone(), "DELETE", &format!("/api/admin/settings/llm/models/{id}"), Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, list) = json_request(router, "GET", "/api/admin/settings/llm/models", Value::Null, Some(&token)).await;
    assert_eq!(list.as_array().map(Vec::len), Some(0), "{list}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn deleting_the_default_model_hands_the_default_to_a_model_that_is_on(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin6@example.com").await;
    let mut ids = Vec::new();
    for (label, model_id) in [("First", "claude-haiku-4-5"), ("Off", "gpt-4o-mini"), ("Third", "gpt-4o")] {
        let body = json!({ "label": label, "provider": "openai", "model_id": model_id, "api_key": "sk-key", "base_url": null });
        let (_, created) = json_request(router.clone(), "POST", "/api/admin/settings/llm/models", body, Some(&token)).await;
        ids.push(created["id"].as_str().unwrap().to_string());
    }
    let (status, _) = json_request(router.clone(), "PUT", &format!("/api/admin/settings/llm/models/{}/enabled", ids[1]), json!({ "enabled": false }), Some(&token)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = json_request(router.clone(), "DELETE", &format!("/api/admin/settings/llm/models/{}", ids[0]), Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, list) = json_request(router, "GET", "/api/admin/settings/llm/models", Value::Null, Some(&token)).await;
    let defaults: Vec<&str> = list.as_array().unwrap().iter().filter(|m| m["is_default"] == true).map(|m| m["label"].as_str().unwrap()).collect();
    assert_eq!(defaults, ["Third"], "{list}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn set_default_then_delete_the_old_default_succeeds(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin5@example.com").await;

    let (_, first) = json_request(
        router.clone(),
        "POST",
        "/api/admin/settings/llm/models",
        json!({ "label": "First", "provider": "anthropic", "model_id": "claude-haiku-4-5", "api_key": "sk-key1", "base_url": null }),
        Some(&token),
    )
    .await;
    let first_id = first["id"].as_str().unwrap();

    let (_, second) = json_request(
        router.clone(),
        "POST",
        "/api/admin/settings/llm/models",
        json!({ "label": "Second", "provider": "openai", "model_id": "gpt-4o", "api_key": "sk-key2", "base_url": null }),
        Some(&token),
    )
    .await;
    let second_id = second["id"].as_str().unwrap();

    let (status, _) = json_request(
        router.clone(),
        "PUT",
        &format!("/api/admin/settings/llm/models/{second_id}/default"),
        Value::Null,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = json_request(router, "DELETE", &format!("/api/admin/settings/llm/models/{first_id}"), Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn non_admin_is_forbidden_from_fetching_provider_models(pool: PgPool) {
    let router = build_router(test_state(pool));
    register_via_api(router.clone(), "regular-fetch@example.com").await;
    let token = login_via_api(router.clone(), "regular-fetch@example.com").await;

    let (status, _) = json_request(
        router,
        "POST",
        "/api/admin/settings/llm/models/fetch-models",
        json!({ "provider": "fake", "api_key": "any", "base_url": null, "existing_model_id": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_can_fetch_models_for_the_fake_provider(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin-fetch@example.com").await;

    let (status, body) = json_request(
        router,
        "POST",
        "/api/admin/settings/llm/models/fetch-models",
        json!({ "provider": "fake", "api_key": "any", "base_url": null, "existing_model_id": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let models = body["models"].as_array().unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0]["id"], "fake-model");
}

#[sqlx::test(migrations = "../../migrations")]
async fn fetching_models_with_a_blank_key_reuses_the_stored_key_for_an_existing_model(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin-fetch-reuse@example.com").await;

    let (_, create_body) = json_request(
        router.clone(),
        "POST",
        "/api/admin/settings/llm/models",
        json!({ "label": "Fake", "provider": "fake", "model_id": "fake-model", "api_key": "irrelevant-for-fake", "base_url": null }),
        Some(&token),
    )
    .await;
    let id = create_body["id"].as_str().unwrap();

    let (status, body) = json_request(
        router,
        "POST",
        "/api/admin/settings/llm/models/fetch-models",
        json!({ "provider": "fake", "api_key": null, "base_url": null, "existing_model_id": id }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["models"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn fetching_models_without_a_key_or_existing_model_id_is_rejected_for_a_real_provider(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin-fetch-noargs@example.com").await;

    let (status, _) = json_request(
        router,
        "POST",
        "/api/admin/settings/llm/models/fetch-models",
        json!({ "provider": "anthropic", "api_key": null, "base_url": null, "existing_model_id": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn fetching_models_for_the_fake_provider_never_requires_a_key(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_admin_and_login(router.clone(), &pool, "admin-fetch-fake-nokey@example.com").await;

    let (status, body) = json_request(
        router,
        "POST",
        "/api/admin/settings/llm/models/fetch-models",
        json!({ "provider": "fake", "api_key": null, "base_url": null, "existing_model_id": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["models"].as_array().unwrap().len(), 1);
}

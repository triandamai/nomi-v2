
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

async fn register_and_login(router: axum::Router, email: &str) -> String {
    json_request(
        router.clone(),
        "POST",
        "/api/auth/register",
        json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } }),
        None,
    )
    .await;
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

/// Registers, promotes to platform admin, then logs in — login must happen *after* promotion,
/// since permissions are baked into the JWT at login time (same helper as
/// `tests/admin_llm_models_routes.rs` and `tests/settings_routes.rs`).
async fn register_admin_and_login(router: axum::Router, pool: &PgPool, email: &str) -> String {
    json_request(
        router.clone(),
        "POST",
        "/api/auth/register",
        json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } }),
        None,
    )
    .await;
    make_platform_admin(pool, email).await;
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

#[sqlx::test(migrations = "../../migrations")]
async fn get_models_returns_the_admin_list_and_no_selection_initially(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_and_login(router.clone(), "user1@example.com").await;

    let (status, body) = json_request(router, "GET", "/api/llm/models", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["admin_models"].as_array().unwrap().len(), 0);
    assert!(body["selection"].is_null());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_user_can_select_an_admin_model(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;

    let (_, create_body) = json_request(
        router.clone(),
        "POST",
        "/api/admin/settings/llm/models",
        json!({ "label": "Claude Sonnet", "provider": "fake", "model_id": "", "api_key": "", "base_url": null }),
        Some(&admin_token),
    )
    .await;
    let model_id = create_body["id"].as_str().unwrap();

    let user_token = register_and_login(router.clone(), "user2@example.com").await;
    let (status, _) = json_request(
        router.clone(),
        "PUT",
        "/api/llm/selection",
        json!({ "kind": "admin", "admin_model_id": model_id }),
        Some(&user_token),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, models_body) = json_request(router, "GET", "/api/llm/models", Value::Null, Some(&user_token)).await;
    assert_eq!(models_body["selection"]["kind"], "admin");
    assert_eq!(models_body["selection"]["admin_model_id"], model_id);
}

#[sqlx::test(migrations = "../../migrations")]
async fn selecting_an_unknown_admin_model_returns_404(pool: PgPool) {
    let router = build_router(test_state(pool));
    let token = register_and_login(router.clone(), "user3@example.com").await;

    let (status, _) = json_request(
        router,
        "PUT",
        "/api/llm/selection",
        json!({ "kind": "admin", "admin_model_id": "00000000-0000-0000-0000-000000000000" }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_user_can_save_a_valid_custom_fake_selection(pool: PgPool) {
    let router = build_router(test_state(pool));
    let token = register_and_login(router.clone(), "user4@example.com").await;

    let (status, _) = json_request(
        router.clone(),
        "PUT",
        "/api/llm/selection",
        json!({ "kind": "custom", "label": "My key", "provider": "fake", "model_id": "", "api_key": "", "base_url": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, models_body) = json_request(router, "GET", "/api/llm/models", Value::Null, Some(&token)).await;
    assert_eq!(models_body["selection"]["kind"], "custom");
    assert_eq!(models_body["selection"]["label"], "My key");
}

#[sqlx::test(migrations = "../../migrations")]
async fn custom_selection_rejects_an_unknown_provider(pool: PgPool) {
    let router = build_router(test_state(pool));
    let token = register_and_login(router.clone(), "user5@example.com").await;

    let (status, _) = json_request(
        router,
        "PUT",
        "/api/llm/selection",
        json!({ "kind": "custom", "label": "X", "provider": "not-real", "model_id": "x", "api_key": "key", "base_url": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_regular_user_can_fetch_models_with_their_own_key(pool: PgPool) {
    let router = build_router(test_state(pool));
    let token = register_and_login(router.clone(), "user6@example.com").await;

    let (status, body) = json_request(
        router,
        "POST",
        "/api/llm/fetch-models",
        json!({ "provider": "fake", "api_key": "", "base_url": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["models"].as_array().unwrap().len(), 1);
    assert_eq!(body["models"][0]["id"], "fake-model");
}

#[sqlx::test(migrations = "../../migrations")]
async fn fetch_models_requires_an_api_key_for_a_real_provider(pool: PgPool) {
    let router = build_router(test_state(pool));
    let token = register_and_login(router.clone(), "user7@example.com").await;

    let (status, _) = json_request(
        router,
        "POST",
        "/api/llm/fetch-models",
        json!({ "provider": "anthropic", "api_key": "", "base_url": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn fetch_models_rejects_an_unknown_provider(pool: PgPool) {
    let router = build_router(test_state(pool));
    let token = register_and_login(router.clone(), "user8@example.com").await;

    let (status, _) = json_request(
        router,
        "POST",
        "/api/llm/fetch-models",
        json!({ "provider": "not-real", "api_key": "key", "base_url": null }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admins_pick_what_sora_designs_and_reads_pictures_with(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    let model = json!({"label": "Sora", "provider": "fake", "model_id": "", "api_key": ""});
    let (_, created) = json_request(router.clone(), "POST", "/api/admin/settings/llm/models", model, Some(&admin)).await;
    let id = created["id"].clone();

    for (path, field) in [("design-model", "is_design_model"), ("design-pictures-model", "is_design_pictures_model")] {
        let path = format!("/api/admin/settings/llm/{path}");
        assert_eq!(created[field], false);
        for (pick, picked) in [(id.clone(), true), (json!(null), false)] {
            let (status, _) = json_request(router.clone(), "PUT", &path, json!({"id": pick}), Some(&admin)).await;
            assert_eq!(status, StatusCode::NO_CONTENT);
            let (_, models) = json_request(router.clone(), "GET", "/api/admin/settings/llm/models", json!(null), Some(&admin)).await;
            assert_eq!(models[0][field], picked);
        }
        let (status, _) = json_request(router.clone(), "PUT", &path, json!({"id": uuid::Uuid::new_v4()}), Some(&admin)).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let user = register_and_login(router.clone(), &format!("{field}@example.com")).await;
        let (status, _) = json_request(router.clone(), "PUT", &path, json!({"id": id}), Some(&user)).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_admin_can_test_whether_a_model_reads_pictures(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    for (provider, expected) in [("fake", "cannot_read"), ("deepseek", "connection_cannot_send")] {
        let model = json!({"label": provider, "provider": provider, "model_id": "m", "api_key": "sk"});
        let (_, created) = json_request(router.clone(), "POST", "/api/admin/settings/llm/models", model, Some(&admin)).await;
        let path = format!("/api/admin/settings/llm/models/{}/test-picture", created["id"].as_str().unwrap());
        let (status, tested) = json_request(router.clone(), "POST", &path, json!({}), Some(&admin)).await;
        assert_eq!((status, tested["result"].as_str()), (StatusCode::OK, Some(expected)));
    }
    let missing = format!("/api/admin/settings/llm/models/{}/test-picture", uuid::Uuid::new_v4());
    let (status, _) = json_request(router.clone(), "POST", &missing, json!({}), Some(&admin)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admins_pick_the_coding_model_and_people_can_choose_their_own(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    let (status, created) = json_request(
        router.clone(),
        "POST",
        "/api/admin/settings/llm/models",
        json!({"label": "Coder", "provider": "fake", "model_id": "", "api_key": ""}),
        Some(&admin),
    )
    .await;
    assert!(status.is_success(), "{status} {created}");
    let id = created["id"].as_str().unwrap().to_string();

    let (status, _) = json_request(router.clone(), "PUT", "/api/admin/settings/llm/coding-model", json!({"id": id}), Some(&admin)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, models) = json_request(router.clone(), "GET", "/api/admin/settings/llm/models", json!(null), Some(&admin)).await;
    assert_eq!(models[0]["is_coding_model"], true);

    let user = register_and_login(router.clone(), "person@example.com").await;
    let (_, mine) = json_request(router.clone(), "GET", "/api/llm/models", json!(null), Some(&user)).await;
    assert_eq!((mine["coding"].clone(), mine["default_coding_model_id"].clone()), (json!({"kind": "default"}), json!(id)));

    for choice in [json!({"kind": "same_as_chat"}), json!({"kind": "admin", "admin_model_id": id})] {
        let (status, _) = json_request(router.clone(), "PUT", "/api/llm/coding-selection", choice.clone(), Some(&user)).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, mine) = json_request(router.clone(), "GET", "/api/llm/models", json!(null), Some(&user)).await;
        assert_eq!(mine["coding"], choice);
    }
    let (status, _) = json_request(router.clone(), "PUT", "/api/llm/coding-selection", json!({"kind": "admin", "admin_model_id": uuid::Uuid::new_v4()}), Some(&user)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Only admins pick Nomi's coding model.
    let (status, _) = json_request(router.clone(), "PUT", "/api/admin/settings/llm/coding-model", json!({"id": null}), Some(&user)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

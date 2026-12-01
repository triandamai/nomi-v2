//! Nomi's legal documents: the current versions, and what each person accepted.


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
    let (_, login_body) =
        json_request(router, "POST", "/api/auth/login", json!({ "email": email, "password": "correct-password" }), None).await;
    login_body["access_token"].as_str().unwrap().to_string()
}


async fn user_id(pool: &PgPool, email: &str) -> uuid::Uuid {
    sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1").bind(email).fetch_one(pool).await.unwrap()
}


#[sqlx::test(migrations = "../../migrations")]
async fn anyone_can_read_which_versions_are_current(pool: PgPool) {
    let router = build_router(test_state(pool));
    let (status, body) = json_request(router, "GET", "/api/legal/versions", Value::Null, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"documents": [{"document": "terms", "version": "1.0"}, {"document": "privacy", "version": "1.0"}]}));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_account_is_asked_to_accept_and_accepting_is_recorded(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let ada = register_and_login(router.clone(), "ada@example.com").await;
    let (status, before) = json_request(router.clone(), "GET", "/api/legal/status", Value::Null, Some(&ada)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(before["outdated"], true);
    assert_eq!(before["documents"][0]["accepted_version"], Value::Null);

    let request = Request::builder()
        .method("POST")
        .uri("/api/legal/accept")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {ada}"))
        .header("x-forwarded-for", "203.0.113.7, 10.0.0.1")
        .body(Body::from(json!({"documents": ["terms", "privacy"], "channel": "web"}).to_string()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let (_, after) = json_request(router.clone(), "GET", "/api/legal/status", Value::Null, Some(&ada)).await;
    assert_eq!(after["outdated"], false, "{after}");
    let id = user_id(&pool, "ada@example.com").await;
    let (channel, ip): (String, Option<String>) =
        sqlx::query_as("SELECT channel, ip_hash FROM legal_acceptances WHERE user_id = $1 LIMIT 1").bind(id).fetch_one(&pool).await.unwrap();
    assert_eq!(channel, "web");
    let ip = ip.expect("the address is kept as a hash");
    assert_eq!(ip.len(), 64);
    assert!(!ip.contains("203.0.113.7"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_known_documents_and_channels_are_accepted_and_only_when_signed_in(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let ada = register_and_login(router.clone(), "ada@example.com").await;
    let (status, body) = json_request(router.clone(), "POST", "/api/legal/accept", json!({"documents": ["terms", "cookies-please"]}), Some(&ada)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, _) = json_request(router.clone(), "POST", "/api/legal/accept", json!({"documents": ["terms"], "channel": "fax"}), Some(&ada)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = json_request(router.clone(), "POST", "/api/legal/accept", json!({"documents": []}), Some(&ada)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "accepting nothing isn't an acceptance");
    for (method, uri) in [("GET", "/api/legal/status"), ("POST", "/api/legal/accept")] {
        let (status, _) = json_request(router.clone(), method, uri, json!({"documents": ["terms"]}), None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
    }
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM legal_acceptances").fetch_one(&pool).await.unwrap();
    assert_eq!(kept, 0);
}

//! User-configured Generative UI sources (Settings › Gen UI source): CRUD, selection,
//! validation, and per-user isolation.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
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

async fn json_request_post(router: axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    let response = router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json_body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json_body)
}

async fn register_and_login(router: axum::Router, email: &str) -> String {
    json_request_post(
        router.clone(),
        "/api/auth/register",
        json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } }),
    )
    .await;
    let (_, login_body) = json_request_post(
        router,
        "/api/auth/login",
        json!({ "email": email, "password": "correct-password" }),
    )
    .await;
    login_body["access_token"].as_str().unwrap().to_string()
}

async fn send(
    router: axum::Router,
    method: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"));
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
    (
        status,
        if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        },
    )
}

#[sqlx::test(migrations = "../../migrations")]
async fn markdown_catalog_crud_and_selection(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_and_login(router.clone(), "genui@acme.test").await;

    let (status, empty) = send(router.clone(), "GET", "/api/gen-ui-sources", &token, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty["sources"].as_array().unwrap().len(), 0);
    assert!(empty["selected_id"].is_null());

    let (status, created) = send(
        router.clone(),
        "POST",
        "/api/gen-ui-sources",
        &token,
        Some(json!({
            "name": "Acme Design System",
            "kind": "markdown",
            "content": "# Components\n- Button\n- DataTable",
            "select": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_str().unwrap().to_string();
    assert_eq!(created["selected"], true);
    assert_eq!(created["kind"], "markdown");

    let (status, listed) = send(router.clone(), "GET", "/api/gen-ui-sources", &token, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["selected_id"].as_str(), Some(id.as_str()));
    assert_eq!(listed["sources"].as_array().unwrap().len(), 1);

    let (status, detail) = send(router.clone(), "GET", &format!("/api/gen-ui-sources/{id}"), &token, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["content"], "# Components\n- Button\n- DataTable");

    let (status, updated) = send(
        router.clone(),
        "PUT",
        &format!("/api/gen-ui-sources/{id}"),
        &token,
        Some(json!({ "name": "Acme DS v2", "content": "# Components\n- Button\n- Modal" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["name"], "Acme DS v2");
    assert_eq!(updated["content"], "# Components\n- Button\n- Modal");

    let (status, cleared) = send(
        router.clone(),
        "PUT",
        "/api/gen-ui-sources/selected",
        &token,
        Some(json!({ "source_id": null })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(cleared["selected_id"].is_null());

    let (status, _) = send(router.clone(), "DELETE", &format!("/api/gen-ui-sources/{id}"), &token, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn rejects_private_url_and_isolates_between_users(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let alice = register_and_login(router.clone(), "alice@acme.test").await;
    let bob = register_and_login(router.clone(), "bob@acme.test").await;

    let (status, err) = send(
        router.clone(),
        "POST",
        "/api/gen-ui-sources",
        &alice,
        Some(json!({
            "name": "Local",
            "kind": "llms_txt",
            "source_url": "http://127.0.0.1:8080/llms.txt"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["error"], "private_address");

    let (status, created) = send(
        router.clone(),
        "POST",
        "/api/gen-ui-sources",
        &alice,
        Some(json!({
            "name": "Alice Kit",
            "kind": "markdown",
            "content": "# Alice Components"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_str().unwrap();

    let (status, _) = send(router.clone(), "GET", &format!("/api/gen-ui-sources/{id}"), &bob, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        router.clone(),
        "PUT",
        "/api/gen-ui-sources/selected",
        &bob,
        Some(json!({ "source_id": id })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

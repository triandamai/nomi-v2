//! One-click unsubscribe from news and offers: each person has one token, the link in every
//! promo email carries it, and posting it turns `email_promos` off without signing in.

use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

fn test_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        jwt_secret: "test-secret-do-not-use-in-prod".to_string(),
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

async fn post(router: axum::Router, body: Value) -> StatusCode {
    let request = Request::builder().method("POST").uri("/api/email/unsubscribe").header("content-type", "application/json").body(Body::from(body.to_string())).unwrap();
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let _ = response.into_body().collect().await;
    status
}

async fn user(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users (id) VALUES (gen_random_uuid()) RETURNING id").fetch_one(pool).await.unwrap()
}

async fn promos(pool: &PgPool, id: Uuid) -> Option<bool> {
    sqlx::query_scalar("SELECT email_promos FROM user_preferences WHERE user_id = $1").bind(id).fetch_optional(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_person_keeps_one_token(pool: PgPool) {
    let ana = user(&pool).await;
    let first = nomi_server::unsubscribe::token_for(&pool, ana).await.unwrap();
    let again = nomi_server::unsubscribe::token_for(&pool, ana).await.unwrap();
    assert_eq!(first, again);
    assert_eq!(first.len(), 64);
    assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
    let budi = nomi_server::unsubscribe::token_for(&pool, user(&pool).await).await.unwrap();
    assert_ne!(first, budi);
}

#[sqlx::test(migrations = "../../migrations")]
async fn posting_the_token_turns_news_and_offers_off(pool: PgPool) {
    let ana = user(&pool).await;
    sqlx::query("INSERT INTO user_preferences (user_id, email_promos) VALUES ($1, true)").bind(ana).execute(&pool).await.unwrap();
    let token = nomi_server::unsubscribe::token_for(&pool, ana).await.unwrap();
    let router = build_router(test_state(pool.clone()));

    assert_eq!(post(router.clone(), json!({ "token": token })).await, StatusCode::NO_CONTENT);
    assert_eq!(promos(&pool, ana).await, Some(false));
    assert_eq!(post(router, json!({ "token": token })).await, StatusCode::NO_CONTENT, "twice is fine");
}

#[sqlx::test(migrations = "../../migrations")]
async fn it_works_without_a_preferences_row(pool: PgPool) {
    let ana = user(&pool).await;
    let token = nomi_server::unsubscribe::token_for(&pool, ana).await.unwrap();
    assert_eq!(post(build_router(test_state(pool.clone())), json!({ "token": token })).await, StatusCode::NO_CONTENT);
    assert_eq!(promos(&pool, ana).await, Some(false));
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_unknown_token_changes_nothing(pool: PgPool) {
    let ana = user(&pool).await;
    sqlx::query("INSERT INTO user_preferences (user_id, email_promos) VALUES ($1, true)").bind(ana).execute(&pool).await.unwrap();
    let router = build_router(test_state(pool.clone()));
    assert_eq!(post(router.clone(), json!({ "token": "0".repeat(64) })).await, StatusCode::NOT_FOUND);
    assert_eq!(post(router.clone(), json!({ "token": "" })).await, StatusCode::NOT_FOUND);
    assert_eq!(post(router, json!({})).await, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(promos(&pool, ana).await, Some(true));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_token_goes_with_the_account(pool: PgPool) {
    let ana = user(&pool).await;
    nomi_server::unsubscribe::token_for(&pool, ana).await.unwrap();
    sqlx::query("DELETE FROM users WHERE id = $1").bind(ana).execute(&pool).await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM email_unsubscribe_tokens").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0);
}

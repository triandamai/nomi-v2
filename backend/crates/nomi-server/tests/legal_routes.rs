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


/// The first drafts, with the Privacy Policy and the Terms published at 1.0.
async fn published(pool: &PgPool) {
    nomi_legal::documents::seed(pool).await.unwrap();
    for slug in ["privasi", "ketentuan"] {
        nomi_legal::documents::publish_version(pool, slug, "1.0", uuid::Uuid::nil()).await.unwrap();
    }
}

/// A platform admin's token (permissions are read at sign-in).
async fn admin(router: axum::Router, pool: &PgPool, email: &str) -> String {
    register_and_login(router.clone(), email).await;
    sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1)").bind(email).execute(pool).await.unwrap();
    let (_, login) = json_request(router, "POST", "/api/auth/login", json!({ "email": email, "password": "correct-password" }), None).await;
    login["access_token"].as_str().unwrap().to_string()
}

fn draft(version: &str, material: bool) -> Value {
    json!({
        "version": version,
        "effective_at": "2027-02-01",
        "material": material,
        "id": { "title": "Syarat dan Ketentuan", "summary": "Aturan memakai Nomi.", "body_md": "## 1. Akun\n\nIsi." },
        "en": { "title": "Terms of Service", "summary": "The rules.", "body_md": "## 1. Account\n\nBody." }
    })
}

async fn user_id(pool: &PgPool, email: &str) -> uuid::Uuid {
    sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1").bind(email).fetch_one(pool).await.unwrap()
}


#[sqlx::test(migrations = "../../migrations")]
async fn anyone_can_read_which_versions_are_current(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let (status, body) = json_request(router.clone(), "GET", "/api/legal/versions", Value::Null, None).await;
    assert_eq!((status, body), (StatusCode::OK, json!({"documents": []})), "nothing is published yet, so nothing is asked");
    published(&pool).await;
    let (_, body) = json_request(router, "GET", "/api/legal/versions", Value::Null, None).await;
    assert_eq!(body, json!({"documents": [{"document": "privacy", "version": "1.0"}, {"document": "terms", "version": "1.0"}]}));
}

#[sqlx::test(migrations = "../../migrations")]
async fn anyone_reads_the_published_documents_in_their_language(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    published(&pool).await;
    let (status, list) = json_request(router.clone(), "GET", "/api/legal/documents", Value::Null, None).await;
    assert_eq!(status, StatusCode::OK);
    let slugs: Vec<&str> = list.as_array().unwrap().iter().map(|d| d["slug"].as_str().unwrap()).collect();
    assert_eq!(slugs, ["privasi", "ketentuan"], "drafts aren't listed");
    assert_eq!(list[0]["titles"]["en"], "Privacy Policy");

    let (status, doc) = json_request(router.clone(), "GET", "/api/legal/documents/privasi?lang=en", Value::Null, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((doc["lang"].as_str(), doc["version"].as_str(), doc["title"].as_str()), (Some("en"), Some("1.0"), Some("Privacy Policy")));
    assert!(doc["body_md"].as_str().unwrap().contains("##"));
    assert_eq!(doc["history"].as_array().unwrap().len(), 1);
    let (_, id) = json_request(router.clone(), "GET", "/api/legal/documents/privasi", Value::Null, None).await;
    assert_eq!(id["title"], "Kebijakan Privasi", "Indonesian unless English is asked for");
    let (status, old) = json_request(router.clone(), "GET", "/api/legal/documents/privasi/versions/1.0?lang=id", Value::Null, None).await;
    assert_eq!((status, old["version"].as_str()), (StatusCode::OK, Some("1.0")));

    for uri in ["/api/legal/documents/penggunaan", "/api/legal/documents/nope", "/api/legal/documents/privasi/versions/9.0", "/api/legal/documents/privasi?lang=fr"] {
        let (status, _) = json_request(router.clone(), "GET", uri, Value::Null, None).await;
        assert_eq!(status, if uri.ends_with("fr") { StatusCode::BAD_REQUEST } else { StatusCode::NOT_FOUND }, "{uri}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_admin_writes_publishes_and_withdraws_a_document(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let boss = admin(router.clone(), &pool, "boss@example.com").await;
    let call = |method: &'static str, uri: &'static str, body: Value| json_request(router.clone(), method, uri, body, Some(&boss));

    let (status, body) = call("POST", "/api/admin/legal/documents", json!({ "slug": "ketentuan", "sort": 2, "consent_key": "terms" })).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let (status, _) = call("POST", "/api/admin/legal/documents", json!({ "slug": "ketentuan" })).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = call("POST", "/api/admin/legal/documents", json!({ "slug": "Not OK" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, body) = call("POST", "/api/admin/legal/documents/ketentuan/versions", draft("1.0", false)).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let mut edited = draft("1.0", false);
    edited["id"]["title"] = json!("Syarat & Ketentuan");
    let (status, _) = call("PUT", "/api/admin/legal/documents/ketentuan/versions/1.0", edited).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, doc) = call("GET", "/api/admin/legal/documents/ketentuan", Value::Null).await;
    assert_eq!(doc["versions"][0]["texts"]["id"]["title"], "Syarat & Ketentuan");
    assert_eq!(doc["versions"][0]["status"], "draft");

    let (status, _) = call("POST", "/api/admin/legal/documents/ketentuan/versions/1.0/publish", Value::Null).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call("PUT", "/api/admin/legal/documents/ketentuan/versions/1.0", draft("1.0", false)).await;
    assert_eq!(status, StatusCode::CONFLICT, "published is final");
    let (_, list) = call("GET", "/api/admin/legal/documents", Value::Null).await;
    assert_eq!((list[0]["slug"].as_str(), list[0]["current_version"].as_str()), (Some("ketentuan"), Some("1.0")));
    let (_, public) = json_request(router.clone(), "GET", "/api/legal/documents/ketentuan", Value::Null, None).await;
    assert_eq!(public["title"], "Syarat & Ketentuan");

    let (status, _) = call("POST", "/api/admin/legal/documents/ketentuan/versions", draft("1.1", false)).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = call("DELETE", "/api/admin/legal/documents/ketentuan/versions/1.1", Value::Null).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call("DELETE", "/api/admin/legal/documents/ketentuan/versions/1.0", Value::Null).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _) = call("PATCH", "/api/admin/legal/documents/ketentuan", json!({ "slug": "ketentuan", "sort": 9, "consent_key": "terms" })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call("DELETE", "/api/admin/legal/documents/ketentuan", Value::Null).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = json_request(router.clone(), "GET", "/api/legal/documents/ketentuan", Value::Null, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "withdrawn");
    let (_, doc) = call("GET", "/api/admin/legal/documents/ketentuan", Value::Null).await;
    assert_eq!(doc["deleted"], true, "its published versions are kept");
    let (status, _) = call("GET", "/api/admin/legal/documents/nope", Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_admins_with_legal_access_edit_and_only_managers_publish(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let ada = register_and_login(router.clone(), "ada@example.com").await;
    for (method, uri) in [("GET", "/api/admin/legal/documents"), ("POST", "/api/admin/legal/documents"), ("POST", "/api/admin/legal/documents/privasi/versions/1.0/publish")] {
        let (status, _) = json_request(router.clone(), method, uri, json!({ "slug": "x" }), Some(&ada)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
        let (status, _) = json_request(router.clone(), method, uri, json!({ "slug": "x" }), None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_material_publish_asks_everyone_to_accept_again(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    published(&pool).await;
    let ada = register_and_login(router.clone(), "ada@example.com").await;
    let (status, _) = json_request(router.clone(), "POST", "/api/legal/accept", json!({"documents": ["terms", "privacy"]}), Some(&ada)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let boss = admin(router.clone(), &pool, "boss@example.com").await;
    json_request(router.clone(), "POST", "/api/admin/legal/documents/ketentuan/versions", draft("1.1", false), Some(&boss)).await;
    json_request(router.clone(), "POST", "/api/admin/legal/documents/ketentuan/versions/1.1/publish", Value::Null, Some(&boss)).await;
    let (_, now) = json_request(router.clone(), "GET", "/api/legal/status", Value::Null, Some(&ada)).await;
    assert_eq!(now["outdated"], false, "a small fix doesn't ask again");
    json_request(router.clone(), "POST", "/api/admin/legal/documents/ketentuan/versions", draft("2.0", true), Some(&boss)).await;
    json_request(router.clone(), "POST", "/api/admin/legal/documents/ketentuan/versions/2.0/publish", Value::Null, Some(&boss)).await;
    let (_, now) = json_request(router.clone(), "GET", "/api/legal/status", Value::Null, Some(&ada)).await;
    assert_eq!(now["outdated"], true, "{now}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_account_is_asked_to_accept_and_accepting_is_recorded(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    published(&pool).await;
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
    published(&pool).await;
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

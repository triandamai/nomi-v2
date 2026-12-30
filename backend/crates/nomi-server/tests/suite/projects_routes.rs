use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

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

async fn json_request(router: axum::Router, method: &str, uri: &str, body: Value, bearer: Option<&str>) -> (StatusCode, Value) {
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
    json_request(router.clone(), "POST", "/api/auth/register", json!({"email": email, "password": "correct-password", "org": {"mode": "create", "name": "Acme"}}), None).await;
    let (_, body) = json_request(router, "POST", "/api/auth/login", json!({"email": email, "password": "correct-password"}), None).await;
    body["access_token"].as_str().unwrap().to_string()
}

// sessions has no user_id column (migration 0004_sessions.sql: org_id, channel, chat_id) — seed
// a fresh org per call so this works regardless of whether user_id came from registration (which
// creates its own org) or a raw `INSERT INTO users DEFAULT VALUES`.
async fn seed_project(pool: &PgPool, user_id: Uuid) -> Uuid {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, description, plan) VALUES ($1, $2, 'Todo app', 'a simple list', '1. index.html') RETURNING id")
        .bind(user_id)
        .bind(session_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn user_id_by_email(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1").bind(email).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn projects_are_listed_per_organization_once_one_is_picked(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_and_login(router.clone(), "owner@example.com").await;

    // Nothing is listed, and nothing can be started, until the person picks an organization.
    let (status, body) = json_request(router.clone(), "GET", "/api/projects", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["org_id"], Value::Null);
    let (status, _) = json_request(router.clone(), "POST", "/api/projects", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (_, orgs) = json_request(router.clone(), "GET", "/api/orgs", Value::Null, Some(&token)).await;
    let org_id = orgs["orgs"][0]["id"].as_str().unwrap().to_string();
    let (status, _) = json_request(router.clone(), "PUT", "/api/preferences/project-org", json!({"org_id": org_id}), Some(&token)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = json_request(router.clone(), "POST", "/api/projects", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::CREATED);

    let other_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    seed_project(&pool, other_id).await;

    let (status, body) = json_request(router, "GET", "/api/projects", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["org_id"], org_id.as_str());
    let projects = body["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["name"], "New project");
    assert_eq!(projects[0]["created_by"], "owner");
}

#[sqlx::test(migrations = "../../migrations")]
async fn get_project_includes_plan_and_files(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_and_login(router.clone(), "owner@example.com").await;
    let user_id = user_id_by_email(&pool, "owner@example.com").await;
    let project_id = seed_project(&pool, user_id).await;
    sqlx::query("INSERT INTO project_files (project_id, path, content_type, size_bytes) VALUES ($1, 'index.html', 'text/html', 20)")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();

    let (status, body) = json_request(router, "GET", &format!("/api/projects/{project_id}"), Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["plan"], "1. index.html");
    assert_eq!(body["files"].as_array().unwrap().len(), 1);
    assert_eq!(body["files"][0]["path"], "index.html");
}

#[sqlx::test(migrations = "../../migrations")]
async fn get_project_for_another_users_project_is_not_found(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_and_login(router.clone(), "attacker@example.com").await;

    let owner_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let project_id = seed_project(&pool, owner_id).await;

    let (status, _) = json_request(router, "GET", &format!("/api/projects/{project_id}"), Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn getting_a_file_that_was_never_written_is_not_found(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_and_login(router.clone(), "owner@example.com").await;
    let user_id = user_id_by_email(&pool, "owner@example.com").await;
    let project_id = seed_project(&pool, user_id).await;

    // project_files metadata row exists (seeded in get_project_includes_plan_and_files-style
    // tests), but nothing was ever written to disk for it here — local storage is always
    // available now, so this is a plain 404, not a 503 "storage not configured".
    let (status, _) = json_request(router, "GET", &format!("/api/projects/{project_id}/files/index.html"), Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn writing_then_reading_a_file_round_trips_through_the_http_routes(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register_and_login(router.clone(), "owner@example.com").await;
    let user_id = user_id_by_email(&pool, "owner@example.com").await;
    let project_id = seed_project(&pool, user_id).await;

    let (put_status, _) = json_request(
        router.clone(),
        "PUT",
        &format!("/api/projects/{project_id}/files/index.html"),
        json!({"content": "<h1>hi</h1>"}),
        Some(&token),
    )
    .await;
    assert_eq!(put_status, StatusCode::OK);

    let request = Request::builder()
        .method("GET")
        .uri(format!("/api/projects/{project_id}/files/index.html"))
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = router.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(bytes.as_ref(), b"<h1>hi</h1>");
}

#[sqlx::test(migrations = "../../migrations")]
async fn unauthenticated_requests_are_rejected(pool: PgPool) {
    let router = build_router(test_state(pool));
    let (status, _) = json_request(router, "GET", "/api/projects", Value::Null, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

async fn stalled_storage(delay: std::time::Duration) -> (wiremock::MockServer, nomi_storage::ProjectStore) {
    let bucket = wiremock::MockServer::start().await;
    wiremock::Mock::given(wiremock::matchers::method("PUT"))
        .respond_with(wiremock::ResponseTemplate::new(200).set_delay(delay))
        .mount(&bucket)
        .await;
    let endpoint = bucket.uri();
    let s3 = nomi_storage::build_from(|field| match field {
        "bucket" => Some("nomi".to_string()),
        "access_key_id" | "secret_access_key" => Some("test".to_string()),
        "endpoint_url" => Some(endpoint.clone()),
        _ => None,
    })
    .await;
    (bucket, nomi_storage::build_project_store(s3))
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_project_is_answered_before_its_starter_is_stored(pool: PgPool) {
    let (_bucket, storage) = stalled_storage(std::time::Duration::from_secs(4)).await;
    let mut state = test_state(pool.clone());
    state.project_storage = storage;
    let router = build_router(state);
    let token = register_and_login(router.clone(), "fast@example.com").await;
    let (_, orgs) = json_request(router.clone(), "GET", "/api/orgs", Value::Null, Some(&token)).await;
    let org_id = orgs["orgs"][0]["id"].as_str().unwrap().to_string();

    let started = std::time::Instant::now();
    let created = tokio::time::timeout(
        std::time::Duration::from_secs(1),
        json_request(router.clone(), "POST", "/api/projects", json!({ "org_id": org_id, "include_admin": true }), Some(&token)),
    )
    .await;
    let elapsed = started.elapsed();

    let (status, body) = created.expect("POST /api/projects waited for hung storage");
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert!(elapsed < std::time::Duration::from_secs(1), "took {elapsed:?}");
    let project_id: Uuid = body["project_id"].as_str().unwrap().parse().unwrap();
    let saved: (String, bool) = sqlx::query_as("SELECT stack, include_admin FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(saved, ("sveltekit".to_string(), true));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_first_message_goes_through_while_the_starter_is_being_copied(pool: PgPool) {
    let (_bucket, storage) = stalled_storage(std::time::Duration::from_secs(4)).await;
    let mut state = test_state(pool.clone());
    state.project_storage = storage;
    let router = build_router(state);
    let token = register_and_login(router.clone(), "chatfirst@example.com").await;
    let (_, orgs) = json_request(router.clone(), "GET", "/api/orgs", Value::Null, Some(&token)).await;
    let org_id = orgs["orgs"][0]["id"].as_str().unwrap().to_string();

    let (status, body) = tokio::time::timeout(
        std::time::Duration::from_secs(1),
        json_request(router.clone(), "POST", "/api/projects", json!({ "org_id": org_id }), Some(&token)),
    )
    .await
    .expect("POST /api/projects waited for storage");
    assert_eq!(status, StatusCode::CREATED);
    let session_id = body["session_id"].as_str().unwrap();

    let (msg_status, msg_body) = tokio::time::timeout(
        std::time::Duration::from_secs(1),
        json_request(
            router.clone(),
            "POST",
            &format!("/api/sessions/{session_id}/messages"),
            json!({ "text": "Build a cashier app for my restaurant" }),
            Some(&token),
        ),
    )
    .await
    .expect("first message blocked while starter was copying");
    assert_eq!(msg_status, StatusCode::ACCEPTED, "{msg_body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_admin_choice_and_search_texts_are_in_the_starter_as_before(pool: PgPool) {
    let state = test_state(pool.clone());
    let storage = state.project_storage.clone();
    let router = build_router(state);
    let token = register_and_login(router.clone(), "adminseo@example.com").await;
    let (_, orgs) = json_request(router.clone(), "GET", "/api/orgs", Value::Null, Some(&token)).await;
    let org_id = orgs["orgs"][0]["id"].as_str().unwrap().to_string();

    let (status, body) = json_request(
        router.clone(),
        "POST",
        "/api/projects",
        json!({
            "org_id": org_id,
            "include_admin": true,
            "seo": {
                "title": "Warung Kopi Senja",
                "description": "Pesan kopi segar langsung dari meja."
            }
        }),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let project_id: Uuid = body["project_id"].as_str().unwrap().parse().unwrap();

    let mut ready = false;
    for _ in 0..100 {
        let template: Option<String> = sqlx::query_scalar("SELECT template FROM projects WHERE id = $1")
            .bind(project_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        if template.is_some() {
            if let Ok(Some(bytes)) = storage.get_bytes(&nomi_agent_coding::project_file_key(project_id, "src/app.html")).await {
                let html = String::from_utf8_lossy(&bytes);
                if html.contains("Warung Kopi Senja") && html.contains("Pesan kopi segar langsung dari meja.") {
                    ready = true;
                    break;
                }
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    assert!(ready, "background starter seed did not write SEO into src/app.html");

    let paths: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1")
        .bind(project_id)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(paths.contains(&"src/routes/admin/+page.svelte".to_string()), "{paths:?}");
}

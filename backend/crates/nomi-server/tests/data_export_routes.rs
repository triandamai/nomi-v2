//! "Download my data" (UU PDP Art. 13): a person asks for everything Nomi keeps about them, the
//! worker builds one zip, and they download it signed in for 7 days. Secrets never go in it.

use std::io::Read;

use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use nomi_server::data_export;
use nomi_storage::blob::BlobStore;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const SECRET: &str = "test-secret-do-not-use-in-prod";

fn test_state(pool: PgPool, projects: nomi_storage::ProjectStore) -> AppState {
    AppState {
        pool,
        jwt_secret: SECRET.to_string(),
        http_client: reqwest::Client::new(),
        settings_key: nomi_test_support::TEST_SETTINGS_KEY,
        mqtt_broker_host: nomi_test_support::TEST_MQTT_BROKER_HOST.to_string(),
        mqtt_broker_port: nomi_test_support::TEST_MQTT_BROKER_PORT,
        s3: None,
        project_storage: projects,
        tool_catalog: std::sync::Arc::new(nomi_agent_core::ToolCatalog::empty()),
        email_codes: nomi_server::sign_in_codes::EmailCodes::Off,
        push: std::sync::Arc::new(nomi_server::push::NoopPush),
        shipyard: None,
    }
}

async fn call(router: axum::Router, method: &str, uri: &str, bearer: &str) -> (StatusCode, Vec<u8>, Option<String>) {
    let request = Request::builder().method(method).uri(uri).header("authorization", format!("Bearer {bearer}")).header("content-type", "application/json").body(Body::from("{}")).unwrap();
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let disposition = response.headers().get("content-disposition").map(|v| v.to_str().unwrap().to_string());
    (status, response.into_body().collect().await.unwrap().to_bytes().to_vec(), disposition)
}

async fn register_and_login(router: axum::Router, email: &str) -> String {
    let body = json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } }).to_string();
    let request = Request::builder().method("POST").uri("/api/auth/register").header("content-type", "application/json").body(Body::from(body)).unwrap();
    router.clone().oneshot(request).await.unwrap();
    let body = json!({ "email": email, "password": "correct-password" }).to_string();
    let request = Request::builder().method("POST").uri("/api/auth/login").header("content-type", "application/json").body(Body::from(body)).unwrap();
    let response = router.oneshot(request).await.unwrap();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice::<Value>(&bytes).unwrap()["access_token"].as_str().unwrap().to_string()
}

async fn user_id(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1").bind(email).fetch_one(pool).await.unwrap()
}

/// The attachment store the routes read, on disk in a folder shared by this file's tests.
fn blobs() -> BlobStore {
    std::env::set_var("ATTACHMENTS_DIR", std::env::temp_dir().join("nomi-export-tests"));
    nomi_storage::blob::attachment_store()
}

/// A person with a memory, a chat with a reply and a file, a project with a file, and connections
/// whose secrets must stay out.
async fn person_with_data(pool: &PgPool, store: &BlobStore, projects: &nomi_storage::ProjectStore, ada: Uuid) {
    let embedding = format!("[{}]", vec!["0.1"; 1536].join(","));
    sqlx::query("INSERT INTO memory_items (user_id, content, embedding) VALUES ($1, 'Ada likes kopi susu', $2::vector)").bind(ada).bind(&embedding).execute(pool).await.unwrap();
    let session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id, title) VALUES ((SELECT org_id FROM memberships WHERE user_id = $1 LIMIT 1), 'web', gen_random_uuid()::text, $1, 'Belanja bulanan') RETURNING id").bind(ada).fetch_one(pool).await.unwrap();
    sqlx::query("INSERT INTO messages (session_id, content, created_at) VALUES ($1, 'Berapa belanjaku?', now() - interval '1 minute')").bind(session).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO messages (session_id, content, agent_display_name) VALUES ($1, 'Rp 1.200.000 bulan ini.', 'Dana')").bind(session).execute(pool).await.unwrap();
    let key = format!("attachments/{ada}/receipt.jpg");
    store.put_bytes(&key, b"JPEGDATA".to_vec(), "image/jpeg").await.unwrap();
    sqlx::query("INSERT INTO attachments (user_id, session_id, name, mime, kind, size_bytes, storage_key, status) VALUES ($1, $2, 'receipt.jpg', 'image/jpeg', 'image', 8, $3, 'ready')")
        .bind(ada).bind(session).bind(&key).execute(pool).await.unwrap();
    let project_session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id, title) VALUES ((SELECT org_id FROM memberships WHERE user_id = $1 LIMIT 1), 'web', gen_random_uuid()::text, $1, 'Warung') RETURNING id").bind(ada).fetch_one(pool).await.unwrap();
    let project: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name) VALUES ($1, $2, 'Warung Bu Sri') RETURNING id").bind(ada).bind(project_session).fetch_one(pool).await.unwrap();
    sqlx::query("INSERT INTO project_files (project_id, path, size_bytes) VALUES ($1, 'index.html', 15)").bind(project).execute(pool).await.unwrap();
    projects.put_bytes(&nomi_agent_coding::project_file_key(project, "index.html"), b"<h1>Warung</h1>".to_vec(), "text/html").await.unwrap();
    sqlx::query("INSERT INTO github_connections (user_id, login, kind, token_encrypted) VALUES ($1, 'ada', 'oauth', 'SECRET-GITHUB-TOKEN')").bind(ada).execute(pool).await.unwrap();
}

fn entries(zip_bytes: &[u8]) -> std::collections::BTreeMap<String, String> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes.to_vec())).unwrap();
    let mut out = std::collections::BTreeMap::new();
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).unwrap();
        out.insert(file.name().to_string(), String::from_utf8_lossy(&bytes).to_string());
    }
    out
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_person_asks_and_downloads_everything_without_any_secret(pool: PgPool) {
    let projects = nomi_test_support::test_project_storage();
    let store = blobs();
    let router = build_router(test_state(pool.clone(), projects.clone()));
    let token = register_and_login(router.clone(), "ada@example.com").await;
    let ada = user_id(&pool, "ada@example.com").await;
    person_with_data(&pool, &store, &projects, ada).await;

    let (status, body, _) = call(router.clone(), "GET", "/api/account/export", &token).await;
    assert_eq!((status, serde_json::from_slice::<Value>(&body).unwrap()), (StatusCode::OK, Value::Null), "nothing asked yet");
    let (status, body, _) = call(router.clone(), "POST", "/api/account/export", &token).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let asked: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(asked["status"], "pending");
    let (_, again, _) = call(router.clone(), "POST", "/api/account/export", &token).await;
    assert_eq!(serde_json::from_slice::<Value>(&again).unwrap()["id"], asked["id"], "one export at a time");
    let (status, _, _) = call(router.clone(), "GET", "/api/account/export/download", &token).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "not ready yet");

    assert!(data_export::process_next(&pool, &store, &projects).await.unwrap().is_some());
    let (_, latest, _) = call(router.clone(), "GET", "/api/account/export", &token).await;
    let latest: Value = serde_json::from_slice(&latest).unwrap();
    assert_eq!(latest["status"], "ready", "{latest}");
    assert!(latest["expires_at"].is_string() && latest["size_bytes"].as_i64().unwrap() > 0);
    let notified: i64 = sqlx::query_scalar("SELECT count(*) FROM notifications WHERE user_id = $1 AND link = '/settings/legal'").bind(ada).fetch_one(&pool).await.unwrap();
    assert_eq!(notified, 1, "they're told it's ready");

    let (status, zip_bytes, disposition) = call(router.clone(), "GET", "/api/account/export/download", &token).await;
    assert_eq!(status, StatusCode::OK);
    assert!(disposition.unwrap().contains("nomi-data-"));
    let files = entries(&zip_bytes);
    assert!(files.contains_key("README.txt"));
    assert!(files["account/sign-in.json"].contains("ada@example.com"));
    assert!(files["memory/memories.json"].contains("kopi susu"));
    let chat = files.iter().find(|(name, _)| name.starts_with("chats/")).map(|(_, text)| text).expect("the chat");
    assert!(chat.contains("Belanja bulanan") && chat.contains("Rp 1.200.000") && chat.contains("Dana"));
    assert_eq!(files.iter().find(|(name, _)| name.starts_with("files/") && name.ends_with("receipt.jpg")).map(|(_, t)| t.as_str()), Some("JPEGDATA"));
    assert_eq!(files.get("projects/warung-bu-sri/index.html").map(String::as_str), Some("<h1>Warung</h1>"));
    assert!(files["connections/github.json"].contains("\"login\": \"ada\""));
    let everything: String = files.values().cloned().collect();
    for secret in ["SECRET-GITHUB-TOKEN", "token_encrypted", "password_hash", "$argon2", "embedding\":"] {
        assert!(!everything.contains(secret), "{secret} leaked");
    }

    let bob = register_and_login(router.clone(), "bob@example.com").await;
    let (status, _, _) = call(router, "GET", "/api/account/export/download", &bob).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "only their own");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_export_expires_after_seven_days_and_its_file_goes(pool: PgPool) {
    let projects = nomi_test_support::test_project_storage();
    let store = blobs();
    let router = build_router(test_state(pool.clone(), projects.clone()));
    let token = register_and_login(router.clone(), "ada@example.com").await;
    call(router.clone(), "POST", "/api/account/export", &token).await;
    data_export::process_next(&pool, &store, &projects).await.unwrap();
    let key: String = sqlx::query_scalar("SELECT blob_key FROM data_exports").fetch_one(&pool).await.unwrap();
    assert!(store.get_bytes(&key).await.unwrap().is_some());
    sqlx::query("UPDATE data_exports SET expires_at = now() - interval '1 minute'").execute(&pool).await.unwrap();
    let (status, _, _) = call(router.clone(), "GET", "/api/account/export/download", &token).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(data_export::expire(&pool, &store).await.unwrap(), 1);
    assert!(store.get_bytes(&key).await.unwrap().is_none());
    let (_, latest, _) = call(router.clone(), "GET", "/api/account/export", &token).await;
    assert_eq!(serde_json::from_slice::<Value>(&latest).unwrap(), Value::Null);
    let (status, _, _) = call(router, "POST", "/api/account/export", &token).await;
    assert_eq!(status, StatusCode::ACCEPTED, "a new one can be asked for");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_build_that_died_is_tried_again_and_nothing_waits_when_nothing_was_asked(pool: PgPool) {
    let projects = nomi_test_support::test_project_storage();
    let store = blobs();
    assert!(data_export::process_next(&pool, &store, &projects).await.unwrap().is_none());
    let router = build_router(test_state(pool.clone(), projects.clone()));
    let token = register_and_login(router.clone(), "ada@example.com").await;
    call(router.clone(), "POST", "/api/account/export", &token).await;
    sqlx::query("UPDATE data_exports SET status = 'building', started_at = now() - interval '2 hours'").execute(&pool).await.unwrap();
    assert!(data_export::process_next(&pool, &store, &projects).await.unwrap().is_some(), "a build stuck for an hour starts again");
    let status: String = sqlx::query_scalar("SELECT status FROM data_exports").fetch_one(&pool).await.unwrap();
    assert_eq!(status, "ready");
}

#[sqlx::test(migrations = "../../migrations")]
async fn it_needs_a_sign_in(pool: PgPool) {
    let router = build_router(test_state(pool, nomi_test_support::test_project_storage()));
    for (method, uri) in [("GET", "/api/account/export"), ("POST", "/api/account/export"), ("GET", "/api/account/export/download")] {
        let request = Request::builder().method(method).uri(uri).body(Body::empty()).unwrap();
        assert_eq!(router.clone().oneshot(request).await.unwrap().status(), StatusCode::UNAUTHORIZED, "{uri}");
    }
}

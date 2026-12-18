//! Integration tests for temporary Admin S3 Storage Migration routes (`/api/admin/storage/migration/*`).
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::{matchers::any, Mock, MockServer, Request as WireRequest, Respond, ResponseTemplate};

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

async fn request(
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
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, body)
}

async fn register_and_login(
    router: axum::Router,
    pool: &PgPool,
    email: &str,
    admin: bool,
) -> (Uuid, String) {
    let register = Request::builder()
        .method("POST")
        .uri("/api/auth/register")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "correct-password",
                "org": { "mode": "create", "name": "Acme" }
            })
            .to_string(),
        ))
        .unwrap();
    router.clone().oneshot(register).await.unwrap();
    let user_id: Uuid =
        sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1")
            .bind(email)
            .fetch_one(pool)
            .await
            .unwrap();
    if admin {
        sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = $1")
            .bind(user_id)
            .execute(pool)
            .await
            .unwrap();
    }
    let login = Request::builder()
        .method("POST")
        .uri("/api/auth/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({ "email": email, "password": "correct-password" }).to_string(),
        ))
        .unwrap();
    let response = router.oneshot(login).await.unwrap();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    (user_id, body["access_token"].as_str().unwrap().to_string())
}

async fn grant_configuration(pool: &PgPool, email: &str, actions: &[&str]) {
    sqlx::query(
        "INSERT INTO user_permissions (user_id, scope_type, resource, actions) \
         SELECT user_id, 'admin', 'configuration', $2 FROM web_credentials WHERE email = $1",
    )
    .bind(email)
    .bind(actions.iter().map(|a| a.to_string()).collect::<Vec<_>>())
    .execute(pool)
    .await
    .unwrap();
}

#[derive(Default)]
struct InMemoryS3 {
    bucket: String,
    objects: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
    server: Option<MockServer>,
}

struct S3Responder {
    bucket: String,
    objects: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
}

impl Respond for S3Responder {
    fn respond(&self, req: &WireRequest) -> ResponseTemplate {
        let mut store = self.objects.lock().unwrap();
        let method = req.method.as_str();
        let path = req.url.path().trim_start_matches('/');
        let key = path
            .strip_prefix(&format!("{}/", self.bucket))
            .unwrap_or("")
            .to_string();
        let is_list = req.url.query_pairs().any(|(k, _)| k == "list-type");
        let prefix = req
            .url
            .query_pairs()
            .find(|(k, _)| k == "prefix")
            .map(|(_, v)| v.into_owned())
            .unwrap_or_default();

        match method {
            "GET" if is_list => {
                let contents: String = store
                    .iter()
                    .filter(|(k, _)| k.starts_with(&prefix))
                    .map(|(k, v)| format!("<Contents><Key>{k}</Key><Size>{}</Size></Contents>", v.len()))
                    .collect();
                let count = store.keys().filter(|k| k.starts_with(&prefix)).count();
                ResponseTemplate::new(200)
                    .insert_header("content-type", "application/xml")
                    .set_body_string(format!(
                        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><ListBucketResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><Name>{}</Name><Prefix>{prefix}</Prefix><KeyCount>{count}</KeyCount><MaxKeys>1000</MaxKeys><IsTruncated>false</IsTruncated>{contents}</ListBucketResult>",
                        self.bucket
                    ))
            }
            "HEAD" => match store.get(&key) {
                Some(bytes) => ResponseTemplate::new(200)
                    .insert_header("content-length", bytes.len().to_string())
                    .insert_header("content-type", "application/octet-stream"),
                None => ResponseTemplate::new(404),
            },
            "GET" => match store.get(&key) {
                Some(bytes) => ResponseTemplate::new(200)
                    .insert_header("content-type", "application/octet-stream")
                    .set_body_bytes(bytes.clone()),
                None => ResponseTemplate::new(404)
                    .insert_header("content-type", "application/xml")
                    .set_body_string("<?xml version=\"1.0\" encoding=\"UTF-8\"?><Error><Code>NoSuchKey</Code><Message>missing</Message></Error>"),
            },
            "PUT" => {
                store.insert(key, req.body.clone());
                ResponseTemplate::new(200).insert_header("etag", "\"etag1\"")
            }
            "DELETE" => {
                store.remove(&key);
                ResponseTemplate::new(204)
            }
            _ => ResponseTemplate::new(501),
        }
    }
}

impl InMemoryS3 {
    async fn start(bucket: &str) -> Self {
        let objects = Arc::new(Mutex::new(BTreeMap::new()));
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(S3Responder {
                bucket: bucket.to_string(),
                objects: objects.clone(),
            })
            .mount(&server)
            .await;
        Self {
            bucket: bucket.to_string(),
            objects,
            server: Some(server),
        }
    }

    fn endpoint_input(&self) -> Value {
        json!({
            "use_current": false,
            "bucket": self.bucket,
            "region": "us-east-1",
            "access_key_id": "AKIA_TEST_KEY",
            "secret_access_key": "super_secret_do_not_leak",
            "endpoint_url": self.server.as_ref().unwrap().uri(),
            "public_url_base": ""
        })
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn enforces_rbac_validation_and_never_leaks_secrets(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let (_, nobody) = register_and_login(router.clone(), &pool, "nobody@nomi.test", false).await;
    let _ = register_and_login(router.clone(), &pool, "viewer@nomi.test", false).await;
    grant_configuration(&pool, "viewer@nomi.test", &["view"]).await;
    let (_, viewer) = register_and_login(router.clone(), &pool, "viewer@nomi.test", false).await;
    let (_, root) = register_and_login(router.clone(), &pool, "root@nomi.test", true).await;

    assert_eq!(
        request(router.clone(), "GET", "/api/admin/storage/migration/status", &nobody, None)
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(router.clone(), "POST", "/api/admin/storage/migration/scan", &nobody, Some(json!({})))
            .await
            .0,
        StatusCode::FORBIDDEN
    );

    let (status, viewer_body) =
        request(router.clone(), "GET", "/api/admin/storage/migration/status", &viewer, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(viewer_body["can_manage"], false);

    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/api/admin/storage/migration/scan",
            &viewer,
            Some(json!({
                "source": { "use_current": true },
                "destination": { "use_current": false, "bucket": "b", "access_key_id": "k", "secret_access_key": "s" }
            }))
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );

    let (status, root_status) =
        request(router.clone(), "GET", "/api/admin/storage/migration/status", &root, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(root_status["can_manage"], true);

    let same_endpoint_a = json!({
        "use_current": false,
        "bucket": "same-bucket",
        "region": "us-east-1",
        "access_key_id": "AKIA_SECRET_KEY_ID",
        "secret_access_key": "SECRET_DO_NOT_LEAK_XYZ",
        "endpoint_url": "https://R2.EXAMPLE.COM/"
    });
    let same_endpoint_b = json!({
        "use_current": false,
        "bucket": "same-bucket",
        "region": "auto",
        "access_key_id": "AKIA_SECRET_KEY_ID",
        "secret_access_key": "SECRET_DO_NOT_LEAK_XYZ",
        "endpoint_url": "r2.example.com"
    });

    let (scan_status, scan_err) = request(
        router.clone(),
        "POST",
        "/api/admin/storage/migration/scan",
        &root,
        Some(json!({
            "source": same_endpoint_a,
            "destination": same_endpoint_b,
            "include_public_assets": false,
            "skip_existing": true
        })),
    )
    .await;
    assert_eq!(scan_status, StatusCode::UNPROCESSABLE_ENTITY, "{scan_err}");
    assert!(!scan_err.to_string().contains("SECRET_DO_NOT_LEAK_XYZ"));
    assert!(!scan_err.to_string().contains("AKIA_SECRET_KEY_ID"));

    let (missing_status, missing_body) = request(
        router.clone(),
        "POST",
        "/api/admin/storage/migration/scan",
        &root,
        Some(json!({
            "source": { "use_current": false, "bucket": "only-bucket" },
            "destination": same_endpoint_b
        })),
    )
    .await;
    assert_eq!(missing_status, StatusCode::UNPROCESSABLE_ENTITY, "{missing_body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn end_to_end_http_scan_and_move_matches_users_and_normalizes_avatar(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let (user_id, root) = register_and_login(router.clone(), &pool, "owner@nomi.test", true).await;

    let session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, channel, chat_id, user_id, title) \
         VALUES ((SELECT org_id FROM memberships WHERE user_id = $1 LIMIT 1), 'web', gen_random_uuid()::text, $1, 'Store migration test') \
         RETURNING id",
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO projects (user_id, session_id, name) VALUES ($1, $2, 'Warung App') RETURNING id",
    )
    .bind(user_id)
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let avatar_file = format!("{}.png", Uuid::new_v4());
    let avatar_key = format!("avatars/{user_id}/{avatar_file}");
    let legacy_avatar_url = format!("https://old-bucket.s3.us-east-1.amazonaws.com/{avatar_key}");
    sqlx::query("INSERT INTO user_profiles (user_id, avatar_url) VALUES ($1, $2)")
        .bind(user_id)
        .bind(&legacy_avatar_url)
        .execute(&pool)
        .await
        .unwrap();

    let attachment_key = format!("attachments/{user_id}/{}", Uuid::new_v4());
    sqlx::query(
        "INSERT INTO attachments (user_id, session_id, name, mime, kind, size_bytes, storage_key, status) \
         VALUES ($1, $2, 'notes.txt', 'text/plain', 'text', 11, $3, 'ready')",
    )
    .bind(user_id)
    .bind(session_id)
    .bind(&attachment_key)
    .execute(&pool)
    .await
    .unwrap();

    let old_s3 = InMemoryS3::start("old-bucket").await;
    let new_s3 = InMemoryS3::start("new-bucket").await;

    let project_key = format!("projects/{project_id}/index.html");
    let design_key = format!("design-images/{session_id}/hero.png");
    let public_key = "projects/public/promo.png".to_string();
    let soul_key = "souls/nomi.md".to_string();
    let orphan_key = "unmatched/stray.bin".to_string();

    {
        let mut objects = old_s3.objects.lock().unwrap();
        objects.insert(project_key.clone(), b"<h1>Warung</h1>".to_vec());
        objects.insert(avatar_key.clone(), vec![0x89, 0x50, 0x4E, 0x47]);
        objects.insert(attachment_key.clone(), b"hello world".to_vec());
        objects.insert(design_key.clone(), vec![1, 2, 3, 4, 5]);
        objects.insert(public_key.clone(), b"public-asset".to_vec());
        objects.insert(soul_key.clone(), b"soul-prompt".to_vec());
        objects.insert(orphan_key.clone(), b"stray-bytes".to_vec());
    }

    let (test_read_status, test_read_body) = request(
        router.clone(),
        "POST",
        "/api/admin/storage/migration/test",
        &root,
        Some(json!({ "endpoint": old_s3.endpoint_input(), "mode": "read" })),
    )
    .await;
    assert_eq!(test_read_status, StatusCode::OK, "{test_read_body}");
    assert_eq!(test_read_body["success"], true);

    let (test_write_status, test_write_body) = request(
        router.clone(),
        "POST",
        "/api/admin/storage/migration/test",
        &root,
        Some(json!({ "endpoint": new_s3.endpoint_input(), "mode": "write" })),
    )
    .await;
    assert_eq!(test_write_status, StatusCode::OK, "{test_write_body}");
    assert_eq!(test_write_body["success"], true);

    let (scan_status, scan_body) = request(
        router.clone(),
        "POST",
        "/api/admin/storage/migration/scan",
        &root,
        Some(json!({
            "source": old_s3.endpoint_input(),
            "destination": new_s3.endpoint_input(),
            "include_public_assets": false,
            "skip_existing": true
        })),
    )
    .await;
    assert_eq!(scan_status, StatusCode::OK, "{scan_body}");
    assert_eq!(scan_body["matched_user_count"], 1);
    assert_eq!(scan_body["matched_files"], 4);
    assert_eq!(scan_body["public_assets"]["files"], 1);
    assert_eq!(scan_body["system_souls"]["files"], 1);
    assert_eq!(scan_body["unmatched"]["files"], 1);
    assert_eq!(scan_body["users"][0]["user_id"], user_id.to_string());
    assert_eq!(scan_body["users"][0]["avatar_url_needs_update"], true);

    let (start_status, _start_body) = request(
        router.clone(),
        "POST",
        "/api/admin/storage/migration/start",
        &root,
        Some(json!({
            "source": old_s3.endpoint_input(),
            "destination": new_s3.endpoint_input(),
            "include_public_assets": false,
            "delete_from_source": true,
            "skip_existing": true,
            "user_ids": [user_id]
        })),
    )
    .await;
    assert_eq!(start_status, StatusCode::ACCEPTED);

    let mut final_job = Value::Null;
    for _ in 0..40 {
        let (st, body) =
            request(router.clone(), "GET", "/api/admin/storage/migration/status", &root, None)
                .await;
        assert_eq!(st, StatusCode::OK);
        let phase = body["job"]["phase"].as_str().unwrap_or("");
        if phase == "completed" || phase == "failed" || phase == "cancelled" {
            final_job = body["job"].clone();
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    assert_eq!(final_job["phase"], "completed", "{final_job}");
    assert_eq!(final_job["copied_files"], 4);
    assert_eq!(final_job["deleted_source_files"], 4);
    assert_eq!(final_job["failed_files"], 0);
    assert_eq!(final_job["avatar_urls_updated"], 1);
    assert!(!final_job.to_string().contains("super_secret_do_not_leak"));

    let updated_avatar: Option<String> =
        sqlx::query_scalar("SELECT avatar_url FROM user_profiles WHERE user_id = $1")
            .bind(user_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(updated_avatar.as_deref(), Some(format!("/{avatar_key}").as_str()));

    {
        let new_objects = new_s3.objects.lock().unwrap();
        assert_eq!(new_objects.get(&project_key).map(Vec::as_slice), Some(b"<h1>Warung</h1>".as_slice()));
        assert_eq!(new_objects.get(&avatar_key).map(Vec::as_slice), Some([0x89, 0x50, 0x4E, 0x47].as_slice()));
        assert_eq!(new_objects.get(&attachment_key).map(Vec::as_slice), Some(b"hello world".as_slice()));
        assert_eq!(new_objects.get(&design_key).map(Vec::as_slice), Some([1, 2, 3, 4, 5].as_slice()));
        assert!(!new_objects.contains_key(&public_key));
        assert!(!new_objects.contains_key(&soul_key));
        assert!(!new_objects.contains_key(&orphan_key));
    }

    {
        let old_objects = old_s3.objects.lock().unwrap();
        assert!(!old_objects.contains_key(&project_key));
        assert!(!old_objects.contains_key(&avatar_key));
        assert!(!old_objects.contains_key(&attachment_key));
        assert!(!old_objects.contains_key(&design_key));
        assert!(old_objects.contains_key(&public_key));
        assert!(old_objects.contains_key(&soul_key));
        assert!(old_objects.contains_key(&orphan_key));
    }

    let (clr_status, clr_body) = request(
        router.clone(),
        "POST",
        "/api/admin/storage/migration/clear",
        &root,
        Some(json!({})),
    )
    .await;
    assert_eq!(clr_status, StatusCode::OK, "{clr_body}");
}

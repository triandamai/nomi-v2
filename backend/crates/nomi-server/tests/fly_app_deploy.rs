//! End-to-end integration tests for Fly.io Machines app deployments:
//! Admin Configuration (`hosting`, `build_runner`, connection test), Node/static bundle build,
//! Fly Machines provisioning, HMAC-authenticated artifact download, Monitor logs/usage/metrics,
//! live secret sync, immutable `.fly.dev` domain check/409 rename, zero-rebuild rollback, ACME
//! custom domain removal, take offline, project deletion, and compile-failure recording.

#[path = "support/registry.rs"]
mod registry;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use base64::Engine;
use http_body_util::BodyExt;
use nomi_agent_coding::project_file_key;
use nomi_fly::sign_artifact_token;
use nomi_sandbox::plan::build_archive;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{header, method, path, path_regex, query_param};
use wiremock::{Mock, MockServer, Respond, ResponseTemplate};

const JWT_SECRET: &str = "test-secret-do-not-use-in-prod";

struct MachinesListResponder {
    created: Arc<AtomicBool>,
}

impl Respond for MachinesListResponder {
    fn respond(&self, _req: &wiremock::Request) -> ResponseTemplate {
        if self.created.load(Ordering::SeqCst) {
            ResponseTemplate::new(200).set_body_json(json!([{
                "id": "m-fly-1",
                "name": "web",
                "state": "started",
                "region": "sin",
                "instance_id": "inst-1"
            }]))
        } else {
            ResponseTemplate::new(200).set_body_json(json!([]))
        }
    }
}

struct CreateMachineResponder {
    created: Arc<AtomicBool>,
}

impl Respond for CreateMachineResponder {
    fn respond(&self, _req: &wiremock::Request) -> ResponseTemplate {
        self.created.store(true, Ordering::SeqCst);
        ResponseTemplate::new(200).set_body_json(json!({
            "id": "m-fly-1",
            "name": "web",
            "state": "started",
            "region": "sin",
            "instance_id": "inst-1"
        }))
    }
}

fn test_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        jwt_secret: JWT_SECRET.to_string(),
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

async fn request_raw(
    router: axum::Router,
    verb: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Vec<u8>) {
    let mut builder = Request::builder().method(verb).uri(uri);
    if let Some(t) = token {
        builder = builder.header("authorization", format!("Bearer {t}"));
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
    let bytes = response.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, bytes)
}

async fn request(
    router: axum::Router,
    verb: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, bytes) = request_raw(router, verb, uri, Some(token), body).await;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, parsed)
}

async fn login_admin(router: axum::Router, pool: &PgPool, email: &str) -> (String, Uuid) {
    let reg = Request::builder()
        .method("POST")
        .uri("/api/auth/register")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "correct-password",
                "org": { "mode": "create", "name": "Fly Shop" }
            })
            .to_string(),
        ))
        .unwrap();
    router.clone().oneshot(reg).await.unwrap();
    let user_id: Uuid = sqlx::query_scalar(
        "UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1) RETURNING id",
    )
    .bind(email)
    .fetch_one(pool)
    .await
    .unwrap();

    let login = Request::builder()
        .method("POST")
        .uri("/api/auth/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({ "email": email, "password": "correct-password" }).to_string(),
        ))
        .unwrap();
    let resp = router.oneshot(login).await.unwrap();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    (body["access_token"].as_str().unwrap().to_string(), user_id)
}

async fn seed_sveltekit_project(state: &AppState, user_id: Uuid, name: &str) -> Uuid {
    let org_id: Uuid = sqlx::query_scalar(
        "SELECT org_id FROM memberships WHERE user_id = $1 ORDER BY created_at LIMIT 1",
    )
    .bind(user_id)
    .fetch_one(&state.pool)
    .await
    .unwrap();
    let session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id",
    )
    .bind(org_id)
    .bind(user_id)
    .bind(Uuid::new_v4().to_string())
    .fetch_one(&state.pool)
    .await
    .unwrap();
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO projects (user_id, org_id, session_id, name, stack, files_version, version) \
         VALUES ($1, $2, $3, $4, 'sveltekit', 3, 2) RETURNING id",
    )
    .bind(user_id)
    .bind(org_id)
    .bind(session_id)
    .bind(name)
    .fetch_one(&state.pool)
    .await
    .unwrap();

    for (p, content) in [
        (
            "package.json",
            r#"{"name":"flyshop","private":true,"scripts":{"build":"vite build"},"devDependencies":{"@sveltejs/kit":"^3.0.1","@sveltejs/adapter-node":"^6.0.0"}}"#,
        ),
        ("vite.config.ts", "export default {};\n"),
        ("src/routes/+page.svelte", "<h1>Fly Shop</h1>\n"),
    ] {
        state
            .project_storage
            .put_bytes(
                &project_file_key(project_id, p),
                content.as_bytes().to_vec(),
                "text/plain",
            )
            .await
            .unwrap();
        sqlx::query("INSERT INTO project_files (project_id, path, size_bytes) VALUES ($1, $2, $3)")
            .bind(project_id)
            .bind(p)
            .bind(content.len() as i32)
            .execute(&state.pool)
            .await
            .unwrap();
    }
    project_id
}

#[sqlx::test(migrations = "../../migrations")]
async fn publishes_serves_artifact_rolls_back_syncs_secrets_and_deletes_app_on_fly(pool: PgPool) {
    std::env::set_var("FLY_ARTIFACT_BASE_URL", "https://api.nomi.test");
    let fly_server = MockServer::start().await;
    let builder_server = MockServer::start().await;
    let created = Arc::new(AtomicBool::new(false));

    let built_tar = build_archive(&[
        ("build/index.js".to_string(), b"export default {};".to_vec()),
        ("package.json".to_string(), b"{}".to_vec()),
    ])
    .unwrap();
    let built_tar_b64 = base64::engine::general_purpose::STANDARD.encode(&built_tar);

    Mock::given(method("POST"))
        .and(path("/build"))
        .and(header("authorization", "Bearer builder-key-fly"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ok": true,
            "artifact_tar_b64": built_tar_b64,
            "log_tail": []
        })))
        .expect(1)
        .mount(&builder_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/apps"))
        .and(query_param("org_slug", "acme"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total_apps": 2,
            "apps": []
        })))
        .mount(&fly_server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "id": "fly-app-1" })))
        .mount(&fly_server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/v1/apps/[^/]+/ip_assignments$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ips": [] })))
        .mount(&fly_server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1/apps/[^/]+/ip_assignments$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ip": "66.241.125.1" })))
        .mount(&fly_server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/v1/apps/[^/]+/machines$"))
        .respond_with(MachinesListResponder {
            created: created.clone(),
        })
        .mount(&fly_server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1/apps/[^/]+/machines$"))
        .respond_with(CreateMachineResponder { created })
        .expect(1)
        .mount(&fly_server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1/apps/[^/]+/machines/m-fly-1$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "m-fly-1",
            "name": "web",
            "state": "started",
            "region": "sin",
            "instance_id": "inst-2"
        })))
        .expect(1)
        .mount(&fly_server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/v1/apps/[^/]+/machines/m-fly-1/wait$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true })))
        .mount(&fly_server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/v1/apps/[^/]+/machines/m-fly-1/events$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            { "type": "start", "status": "started" }
        ])))
        .mount(&fly_server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1/apps/[^/]+/machines/m-fly-1/stop$"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&fly_server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1/apps/[^/]+/secrets/[^/]+$"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "version": 3 })))
        .mount(&fly_server)
        .await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/v1/apps/[^/]+/secrets/STRIPE_KEY$"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&fly_server)
        .await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/v1/apps/[^/]+/certificates/[^/]+$"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&fly_server)
        .await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/v1/apps/[^/]+$"))
        .respond_with(ResponseTemplate::new(202))
        .expect(1)
        .mount(&fly_server)
        .await;

    let state = test_state(pool.clone());
    let router = build_router(state.clone());
    let (token, user_id) = login_admin(router.clone(), &pool, "fly-admin@nomi.test").await;

    // 1. Test hosting endpoints before and after saving Fly.io config.
    let (st, missing_shipyard) = request(
        router.clone(),
        "POST",
        "/api/admin/configuration/hosting/test",
        &token,
        Some(json!({ "values": { "provider": "shipyard" } })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(missing_shipyard["success"], false);

    let (st, missing_cf) = request(
        router.clone(),
        "POST",
        "/api/admin/configuration/hosting/test",
        &token,
        Some(json!({ "values": { "provider": "cloudflare" } })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(missing_cf["success"], false);

    let (st, missing_fly) = request(
        router.clone(),
        "POST",
        "/api/admin/configuration/hosting/test",
        &token,
        Some(json!({ "values": { "provider": "fly" } })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(missing_fly["success"], false);

    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/hosting",
        &token,
        Some(json!({
            "values": {
                "provider": "fly",
                "fly_api_token": "fm2_test_token",
                "fly_org_slug": "acme",
                "fly_region": "sin",
                "fly_app_prefix": "nomi-fly",
                "fly_api_base": fly_server.uri()
            }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, test_ok) = request(
        router.clone(),
        "POST",
        "/api/admin/configuration/hosting/test",
        &token,
        Some(json!({ "values": {} })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(test_ok["success"], true);

    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/build_runner",
        &token,
        Some(json!({
            "values": {
                "primary": "shipyard",
                "boat_enabled": "off",
                "nirvana_enabled": "off",
                "fly_enabled": "off",
                "shipyard_enabled": "on",
                "shipyard_builder_url": builder_server.uri(),
                "shipyard_builder_key": "builder-key-fly"
            }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // 2. Seed project, verify pre-publish domain response, and publish to Fly.io.
    let project_id = seed_sveltekit_project(&state, user_id, "Fly Shop").await;
    let (st, pre_dom) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/domain"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(pre_dom["base_domain"], "fly.dev");
    assert_eq!(pre_dom["hostname"], Value::Null);

    let (st, pub_started) = request(
        router.clone(),
        "POST",
        &format!("/api/projects/{project_id}/deploy/publish"),
        &token,
        Some(json!({})),
    )
    .await;
    assert_eq!(st, StatusCode::ACCEPTED, "{pub_started}");
    let publish_id: Uuid = pub_started["id"].as_str().unwrap().parse().unwrap();
    assert_eq!(pub_started["deploy_provider"], "fly");
    assert!(pub_started["url"].as_str().unwrap().ends_with(".fly.dev"));

    let mut final_detail = Value::Null;
    for _ in 0..80 {
        let (st, detail) = request(
            router.clone(),
            "GET",
            &format!("/api/projects/{project_id}/deploy/publishes/{publish_id}"),
            &token,
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        if detail["status"] != "running" {
            final_detail = detail;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(final_detail["status"], "succeeded", "{final_detail}");
    assert_eq!(final_detail["build_runner"], "shipyard");
    assert_eq!(final_detail["can_roll_back"], true);

    // 3. Verify HMAC-authenticated artifact endpoint.
    let art_uri = format!("/api/deploy/fly-artifacts/{project_id}/{publish_id}");
    assert_eq!(request_raw(router.clone(), "GET", &art_uri, None, None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(request_raw(router.clone(), "GET", &art_uri, Some("bad"), None).await.0, StatusCode::UNAUTHORIZED);
    let valid_tok = sign_artifact_token(
        &nomi_test_support::TEST_SETTINGS_KEY,
        &project_id.to_string(),
        &publish_id.to_string(),
    );
    let (st, art_bytes) = request_raw(router.clone(), "GET", &art_uri, Some(&valid_tok), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(art_bytes, built_tar);

    let missing_id = Uuid::new_v4();
    let missing_tok = sign_artifact_token(
        &nomi_test_support::TEST_SETTINGS_KEY,
        &project_id.to_string(),
        &missing_id.to_string(),
    );
    let missing_uri = format!("/api/deploy/fly-artifacts/{project_id}/{missing_id}");
    assert_eq!(
        request_raw(router.clone(), "GET", &missing_uri, Some(&missing_tok), None)
            .await
            .0,
        StatusCode::NOT_FOUND
    );

    // 4. Deploy overview, deployment status, metrics, usage, and logs.
    let (st, overview) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/deploy"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(overview["available"], true);
    assert_eq!(overview["live"]["provider"], "fly");

    let (st, dep) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/deploy/deployments/{publish_id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(dep["provider"], "fly");

    let (st, metrics) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/deploy/metrics?range=24h"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(metrics["provider"], "fly");

    let (st, usage) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/deploy/usage"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(usage["services"][0]["status"], "started");

    let (st, logs) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/deploy/logs?service=web"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(logs["provider"], "fly");
    assert_eq!(logs["lines"][0], "start: started");

    // 5. Secrets sync & mirror + delete.
    for (k, v) in [("STRIPE_KEY", "sk_live"), ("NOMI_URL", "https://r.test"), ("NOMI_ANON_KEY", "anon")] {
        let (st, _) = request(
            router.clone(),
            "PUT",
            &format!("/api/projects/{project_id}/secrets/{k}"),
            &token,
            Some(json!({ "value": v })),
        )
        .await;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }
    let (st, _) = request(
        router.clone(),
        "DELETE",
        &format!("/api/projects/{project_id}/secrets/STRIPE_KEY"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    // 6. Immutable .fly.dev domain get/check/409 change.
    let (st, dom) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/domain"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(dom["can_edit"], false);
    assert_eq!(dom["base_domain"], "fly.dev");

    let (st, chk) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/domain/check?subdomain=other-name"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(chk["available"], true);

    let (st, _) = request(
        router.clone(),
        "PUT",
        &format!("/api/projects/{project_id}/domain"),
        &token,
        Some(json!({ "subdomain": "other-name" })),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // 7. Zero-rebuild rollback updates existing machine and records fly_machine_id.
    let (st, rolled_back) = request(
        router.clone(),
        "POST",
        &format!("/api/projects/{project_id}/deploy/publishes/{publish_id}/rollback"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::ACCEPTED, "{rolled_back}");
    assert_eq!(rolled_back["status"], "succeeded");
    assert_eq!(rolled_back["rollback_of"], publish_id.to_string());

    let stored_machine: Option<String> = sqlx::query_scalar("SELECT fly_machine_id FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored_machine.as_deref(), Some("m-fly-1"));

    // 8. Custom domain remove triggers Fly ACME certificate cleanup.
    sqlx::query(
        "INSERT INTO project_domains (project_id, hostname, token, records) \
         VALUES ($1, 'shop.example.com', 'tok-1', '[]'::jsonb)",
    )
    .bind(project_id)
    .execute(&pool)
    .await
    .unwrap();
    let (st, _) = request(
        router.clone(),
        "DELETE",
        &format!("/api/projects/{project_id}/domains/shop.example.com"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    // 9. Take offline and delete project.
    let (st, _) = request(
        router.clone(),
        "DELETE",
        &format!("/api/projects/{project_id}/deploy/environments/production"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let (st, _) = request(
        router.clone(),
        "DELETE",
        &format!("/api/projects/{project_id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn records_compile_failure_cleanly_on_fly_publish(pool: PgPool) {
    std::env::set_var("FLY_ARTIFACT_BASE_URL", "https://api.nomi.test");
    let builder_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/build"))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "ok": false,
            "message": "vite build failed",
            "log_tail": ["error: syntax error"]
        })))
        .mount(&builder_server)
        .await;

    let state = test_state(pool.clone());
    let router = build_router(state.clone());
    let (token, user_id) = login_admin(router.clone(), &pool, "fly-fail@nomi.test").await;

    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/hosting",
        &token,
        Some(json!({
            "values": {
                "provider": "fly",
                "fly_api_token": "fm2_tok",
                "fly_org_slug": "acme"
            }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/build_runner",
        &token,
        Some(json!({
            "values": {
                "primary": "shipyard",
                "boat_enabled": "off",
                "nirvana_enabled": "off",
                "fly_enabled": "off",
                "shipyard_enabled": "on",
                "shipyard_builder_url": builder_server.uri(),
                "shipyard_builder_key": "k"
            }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let project_id = seed_sveltekit_project(&state, user_id, "Broken App").await;
    let (st, pub_started) = request(
        router.clone(),
        "POST",
        &format!("/api/projects/{project_id}/deploy/publish"),
        &token,
        Some(json!({})),
    )
    .await;
    assert_eq!(st, StatusCode::ACCEPTED);
    let publish_id = pub_started["id"].as_str().unwrap().to_string();

    let mut failed = Value::Null;
    for _ in 0..80 {
        let (st, detail) = request(
            router.clone(),
            "GET",
            &format!("/api/projects/{project_id}/deploy/publishes/{publish_id}"),
            &token,
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        if detail["status"] != "running" {
            failed = detail;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(failed["status"], "failed", "{failed}");
    assert_eq!(failed["error"], "vite build failed");
}

/// A Fly that accepts everything.
async fn agreeable_fly() -> MockServer {
    let fly = MockServer::start().await;
    let machine = json!({ "id": "m-1", "name": "web", "state": "started", "region": "sin", "instance_id": "i-1" });
    for (verb, at, answer) in [
        ("POST", r"^/v1/apps$", json!({ "id": "app" })),
        ("GET", r"/ip_assignments$", json!({ "ips": [] })),
        ("POST", r"/ip_assignments$", json!({ "ip": "66.241.125.1" })),
        ("GET", r"/machines$", json!([])),
        ("POST", r"/machines(/m-1)?$", machine.clone()),
        ("GET", r"/machines/m-1/wait$", json!({ "ok": true })),
    ] {
        Mock::given(method(verb)).and(path_regex(at)).respond_with(ResponseTemplate::new(200).set_body_json(answer)).mount(&fly).await;
    }
    fly
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publish_records_the_image_the_registry_holds(pool: PgPool) {
    std::env::set_var("FLY_ARTIFACT_BASE_URL", "https://api.nomi.test");
    let (registry, fly, builder) = (registry::Fake::start().await, agreeable_fly().await, MockServer::start().await);
    // The saved host takes no port or scheme; this one is the environment's.
    std::env::set_var("SHIPYARD_REGISTRY_URL", &registry.url);
    let state = test_state(pool.clone());
    let router = build_router(state.clone());
    let (token, user_id) = login_admin(router.clone(), &pool, "image@nomi.test").await;
    let hosting = json!({ "provider": "fly", "fly_api_token": "fm2_test_token_value", "fly_org_slug": "acme", "fly_api_base": fly.uri(), "fly_runtime_image": format!("{}/library/node:22-alpine", registry.host()) });
    let runner = json!({ "primary": "shipyard", "boat_enabled": "off", "nirvana_enabled": "off", "fly_enabled": "off", "shipyard_enabled": "on", "shipyard_builder_url": builder.uri(), "shipyard_builder_key": "k", "shipyard_registry_key": registry::KEY, "shipyard_registry_repository": registry::REPOSITORY });
    for (section, values) in [("hosting", hosting), ("build_runner", runner)] {
        let (st, saved) = request(router.clone(), "PUT", &format!("/api/admin/configuration/{section}"), &token, Some(json!({ "values": values }))).await;
        assert_eq!(st, StatusCode::OK, "{saved}");
    }
    let project = seed_sveltekit_project(&state, user_id, "Imaged").await;

    let publish = |entry: &'static str| {
        let (builder, router, token, pool) = (&builder, router.clone(), token.clone(), pool.clone());
        async move {
            builder.reset().await;
            let tar = build_archive(&[("build/index.js".to_string(), entry.as_bytes().to_vec()), ("package.json".to_string(), b"{}".to_vec())]).unwrap();
            Mock::given(method("POST")).and(path("/build")).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "artifact_tar_b64": base64::engine::general_purpose::STANDARD.encode(&tar), "log_tail": [] }))).mount(builder).await;
            let (st, started) = request(router, "POST", &format!("/api/projects/{project}/deploy/publish"), &token, Some(json!({}))).await;
            assert_eq!(st, StatusCode::ACCEPTED, "{started}");
            let id: Uuid = started["id"].as_str().unwrap().parse().unwrap();
            for _ in 0..400 {
                let (status, image): (String, Option<Value>) = sqlx::query_as("SELECT status, manifest->'oci_image' FROM project_publishes WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap();
                if let Some(image) = image {
                    assert_eq!(status, "succeeded");
                    return (id, image);
                }
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
            panic!("no image was recorded");
        }
    };

    let (id, image) = publish("export default {};").await;
    let digest = image["digest"].as_str().unwrap_or_else(|| panic!("{image}"));
    assert_eq!(image["status"], "pushed");
    assert_eq!(image["reference"], format!("{}/{}@{digest}", registry.host(), registry::REPOSITORY));
    let held = registry.pushed(digest).expect("the registry holds what was recorded");
    let config: Value = serde_json::from_slice(&registry.blob(&held["config"]["digest"])).unwrap();
    assert_eq!(config["config"]["Labels"]["io.nomi.publish"], id.to_string());
    assert!(image["base_digest"].as_str().unwrap().starts_with("sha256:"));

    let (st, back) = request(router.clone(), "POST", &format!("/api/projects/{project}/deploy/publishes/{id}/rollback"), &token, None).await;
    assert_eq!(st, StatusCode::ACCEPTED, "{back}");
    let again: Value = sqlx::query_scalar("SELECT manifest->'oci_image' FROM project_publishes WHERE id = $1").bind(back["id"].as_str().unwrap().parse::<Uuid>().unwrap()).fetch_one(&pool).await.unwrap();
    assert_eq!(again, image, "a rollback runs the image it goes back to");

    let uploads = registry.held.lock().unwrap().uploads;
    let (_, refused) = publish("const token = 'fm2_test_token_value';").await;
    assert_eq!(refused["status"], "failed");
    assert!(refused["reason"].as_str().unwrap().contains("build/index.js"), "{refused}");
    assert!(refused.get("digest").is_none() && !refused.to_string().contains("fm2_test_token_value"));
    assert_eq!(registry.held.lock().unwrap().uploads, uploads, "nothing left Nomi");
}

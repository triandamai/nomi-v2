//! Publishing projects on Shipyard (a mock here): publish, webhook events, rollback, taking a
//! project down, and who may open and change a project.
use std::io::Read;

use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

const SECRET: &str = "test-secret-do-not-use-in-prod";
const WEBHOOK_SECRET: &str = "whsec_test";

fn test_state(pool: PgPool, shipyard: Option<&MockServer>) -> AppState {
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
        shipyard: shipyard.map(|server| nomi_shipyard::ShipyardConfig {
            base_url: server.uri(),
            key: "ship_int_manage".into(),
            reveal_key: Some("ship_int_reveal".into()),
            webhook_secret: Some(WEBHOOK_SECRET.into()),
        }),
    }
}

async fn request(router: axum::Router, method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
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
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::Null) })
}

async fn webhook(router: axum::Router, body: &Value, secret: &str) -> StatusCode {
    let raw = body.to_string();
    let now = chrono::Utc::now().timestamp();
    let signature = format!("t={now},v1={}", nomi_shipyard::signature::sign(secret, now, raw.as_bytes()));
    let request = Request::builder()
        .method("POST")
        .uri("/api/hooks/shipyard")
        .header("content-type", "application/json")
        .header("shipyard-signature", signature)
        .body(Body::from(raw))
        .unwrap();
    router.oneshot(request).await.unwrap().status()
}

async fn register(router: axum::Router, email: &str) -> String {
    request(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } })),
    )
    .await;
    let (_, body) = request(router, "POST", "/api/auth/login", None, Some(json!({ "email": email, "password": "correct-password" }))).await;
    body["access_token"].as_str().unwrap().to_string()
}

async fn user_id(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1").bind(email).fetch_one(pool).await.unwrap()
}

/// A SvelteKit project with a Postgres database, in the person's own organization.
async fn project_with_files(router: axum::Router, token: &str) -> (Uuid, Uuid) {
    let (_, orgs) = request(router.clone(), "GET", "/api/orgs", Some(token), None).await;
    let org_id: Uuid = orgs["orgs"][0]["id"].as_str().unwrap().parse().unwrap();
    request(router.clone(), "PUT", "/api/preferences/project-org", Some(token), Some(json!({ "org_id": org_id }))).await;
    let (status, created) = request(router.clone(), "POST", "/api/projects", Some(token), None).await;
    assert_eq!(status, StatusCode::CREATED);
    let project_id: Uuid = created["project_id"].as_str().unwrap().parse().unwrap();
    for (file, content) in [
        ("package.json", r#"{"name":"todo","scripts":{"build":"vite build"}}"#),
        ("drizzle.config.ts", "export default { dialect: 'postgresql' }"),
        ("src/routes/+page.svelte", "<h1>Todo</h1>"),
        (".env", "SECRET=1"),
    ] {
        let (status, _) =
            request(router.clone(), "PUT", &format!("/api/projects/{project_id}/files/{file}"), Some(token), Some(json!({ "content": content }))).await;
        assert_eq!(status, StatusCode::OK, "{file}");
    }
    (project_id, org_id)
}

async fn mount_shipyard(server: &MockServer) {
    Mock::given(method("PUT"))
        .and(path_regex(r"^/orgs/[^/]+$"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": { "created": true }, "error": null })))
        .mount(server)
        .await;
    Mock::given(method("PUT"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+$"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": { "created": true }, "error": null })))
        .mount(server)
        .await;
}

/// The manifest and zip entries of a publish request Shipyard received.
fn publish_parts(body: &[u8]) -> (Value, Vec<String>) {
    let text = String::from_utf8_lossy(body);
    let manifest_start = text.find('{').unwrap();
    let manifest_end = text[manifest_start..].find("\r\n--").unwrap() + manifest_start;
    let manifest: Value = serde_json::from_str(&text[manifest_start..manifest_end]).unwrap();
    // The zip starts at its local file header signature.
    let zip_start = body.windows(4).position(|w| w == b"PK\x03\x04").unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(body[zip_start..].to_vec())).unwrap();
    let names = (0..archive.len()).map(|i| archive.by_index(i).unwrap().name().to_string()).collect();
    let mut dockerfile = String::new();
    archive.by_name("Dockerfile").unwrap().read_to_string(&mut dockerfile).unwrap();
    assert!(dockerfile.contains(r#"CMD ["node", "build"]"#));
    (manifest, names)
}

#[sqlx::test(migrations = "../../migrations")]
async fn publishing_follows_webhooks_and_rolls_back(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/production/publish$"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "data": { "publish_id": "pub-1", "status": "running", "url": "https://todo.apps.test", "warnings": [] }, "error": null
        })))
        .up_to_n_times(1)
        .mount(&shipyard)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/production/publish$"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "data": { "publish_id": "pub-2", "status": "running", "url": "https://todo.apps.test", "warnings": [] }, "error": null
        })))
        .mount(&shipyard)
        .await;

    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let token = register(router.clone(), "ana@acme.test").await;
    let (project_id, org_id) = project_with_files(router.clone(), &token).await;

    let (status, first) = request(router.clone(), "POST", &format!("/api/projects/{project_id}/deploy/publish"), Some(&token), None).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{first}");
    assert_eq!(first["status"], "running");
    assert_eq!(first["can_roll_back"], true);

    // Another publish while one runs is refused.
    let (status, _) = request(router.clone(), "POST", &format!("/api/projects/{project_id}/deploy/publish"), Some(&token), None).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let received = shipyard.received_requests().await.unwrap();
    let org_put = received.iter().find(|r| r.method.as_str() == "PUT" && !r.url.path().contains("/apps/")).unwrap();
    assert_eq!(org_put.url.path(), format!("/orgs/{org_id}"));
    let publish_request = received.iter().find(|r| r.url.path().ends_with("/publish")).unwrap();
    assert_eq!(publish_request.headers.get("authorization").unwrap(), "Bearer ship_int_manage");
    let (manifest, names) = publish_parts(&publish_request.body);
    assert_eq!(manifest["database"]["engine"], "postgres");
    assert_eq!(manifest["services"][0]["env"]["DATABASE_URL"], json!({ "database": "url" }));
    assert!(names.contains(&"package.json".to_string()));
    assert!(names.contains(&"Dockerfile".to_string()));
    assert!(!names.contains(&".env".to_string()), "never send .env files");

    let app: String = sqlx::query_scalar("SELECT shipyard_app FROM projects WHERE id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    assert!(app.starts_with("new-project-"));

    // A forged event is refused; a signed one finishes the publish (once, however often it comes).
    let event = json!({
        "id": "evt-1", "type": "publish.succeeded", "created_at": chrono::Utc::now(),
        "org": { "id": "x", "external_id": org_id }, "app": app, "environment": "production",
        "data": { "publish_id": "pub-1", "urls": ["https://todo.apps.test"], "error": null }
    });
    assert_eq!(webhook(router.clone(), &event, "whsec_wrong").await, StatusCode::UNAUTHORIZED);
    assert_eq!(webhook(router.clone(), &event, WEBHOOK_SECRET).await, StatusCode::NO_CONTENT);
    assert_eq!(webhook(router.clone(), &event, WEBHOOK_SECRET).await, StatusCode::NO_CONTENT);
    let mut overview = Value::Null;
    for _ in 0..50 {
        let (_, body) = request(router.clone(), "GET", &format!("/api/projects/{project_id}/deploy"), Some(&token), None).await;
        overview = body;
        if overview["publishes"][0]["status"] == "succeeded" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(overview["publishes"][0]["status"], "succeeded");
    assert_eq!(overview["url"], "https://todo.apps.test");
    assert_eq!(overview["database"], "postgres");
    assert_eq!(overview["role"], "admin");
    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM shipyard_events WHERE project_id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    assert_eq!(stored, 1);

    // The admins hear the publish went out, as well as reading it in the project's chat.
    let owner = user_id(&pool, "ana@acme.test").await;
    let mut live: Vec<(String, String)> = Vec::new();
    for _ in 0..50 {
        live = sqlx::query_as("SELECT title, body FROM notifications WHERE user_id = $1 AND kind = 'deploy'").bind(owner).fetch_all(&pool).await.unwrap();
        if !live.is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(live.len(), 1, "one notice, however often the event came");
    assert!(live[0].0.contains("is live"), "{live:?}");
    assert!(live[0].1.contains("https://todo.apps.test"), "{live:?}");

    // A crash alert notifies the project's admin.
    let crash = json!({
        "id": "evt-2", "type": "service.crashed", "created_at": chrono::Utc::now(), "app": app,
        "environment": "production", "service": "web", "data": { "exit_code": 137 }
    });
    assert_eq!(webhook(router.clone(), &crash, WEBHOOK_SECRET).await, StatusCode::NO_CONTENT);
    let mut notified = 0i64;
    for _ in 0..50 {
        notified = sqlx::query_scalar("SELECT count(*) FROM notifications WHERE user_id = $1 AND kind = 'deploy'")
            .bind(owner)
            .fetch_one(&pool)
            .await
            .unwrap();
        if notified > 1 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(notified, 2);

    // So does a burst of server errors, with how many there were.
    let errors = json!({
        "id": "evt-3", "type": "service.error_rate_alert", "created_at": chrono::Utc::now(), "app": app,
        "environment": "production", "service": "web", "data": { "error_rate": 12.5, "threshold": 5.0, "requests": 400, "errors_5xx": 50 }
    });
    assert_eq!(webhook(router.clone(), &errors, WEBHOOK_SECRET).await, StatusCode::NO_CONTENT);
    let mut bodies: Vec<String> = Vec::new();
    for _ in 0..50 {
        bodies = sqlx::query_scalar("SELECT body FROM notifications WHERE user_id = $1 AND kind = 'deploy' ORDER BY created_at")
            .bind(owner)
            .fetch_all(&pool)
            .await
            .unwrap();
        if bodies.len() > 2 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(bodies.len(), 3, "{bodies:?}");
    assert!(bodies[2].contains("50 of 400"), "{bodies:?}");

    // Rolling back sends the first publish's source and manifest again.
    let first_id = first["id"].as_str().unwrap();
    let (status, rolled) =
        request(router.clone(), "POST", &format!("/api/projects/{project_id}/deploy/publishes/{first_id}/rollback"), Some(&token), None).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{rolled}");
    assert_eq!(rolled["rollback_of"], first_id);
    let received = shipyard.received_requests().await.unwrap();
    let publishes: Vec<_> = received.iter().filter(|r| r.url.path().ends_with("/publish")).collect();
    assert_eq!(publishes.len(), 2);
    assert_eq!(publish_parts(&publishes[1].body).0, manifest);
}

#[sqlx::test(migrations = "../../migrations")]
async fn secrets_go_to_shipyard_and_are_bound_by_name_on_publish(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    Mock::given(method("PUT"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/secrets/[A-Z_]+$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "ref": "sec-1" }, "error": null })))
        .mount(&shipyard)
        .await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/secrets/[A-Z_]+$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "deleted": true }, "error": null })))
        .mount(&shipyard)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/production/publish$"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "data": { "publish_id": "pub-1", "status": "running", "url": "https://todo.apps.test", "warnings": [] }, "error": null
        })))
        .mount(&shipyard)
        .await;
    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let token = register(router.clone(), "ana@acme.test").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    let secrets = format!("/api/projects/{project_id}/secrets");

    let (status, body) = request(router.clone(), "PUT", &format!("{secrets}/DATABASE_URL"), Some(&token), Some(json!({ "value": "x" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, _) = request(router.clone(), "PUT", &format!("{secrets}/stripe"), Some(&token), Some(json!({ "value": "x" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    for name in ["STRIPE_KEY", "OPENAI_API_KEY"] {
        let (status, body) = request(router.clone(), "PUT", &format!("{secrets}/{name}"), Some(&token), Some(json!({ "value": "sk_live_123" }))).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }
    // The value went to Shipyard, for every environment of the app.
    let received = shipyard.received_requests().await.unwrap();
    let put = received.iter().find(|r| r.url.path().ends_with("/secrets/STRIPE_KEY")).unwrap();
    let sent: Value = serde_json::from_slice(&put.body).unwrap();
    assert_eq!(sent["value"], "sk_live_123");
    assert_eq!(sent["environment"], Value::Null);

    // Only the names come back.
    let (status, listed) = request(router.clone(), "GET", &secrets, Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["can_edit"], true);
    assert_eq!(listed["secrets"].as_array().unwrap().len(), 2);
    assert_eq!(listed["secrets"][1]["name"], "STRIPE_KEY");
    assert!(!listed.to_string().contains("sk_live_123"));

    let (status, _) = request(router.clone(), "DELETE", &format!("{secrets}/OPENAI_API_KEY"), Some(&token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = request(router.clone(), "POST", &format!("/api/projects/{project_id}/deploy/publish"), Some(&token), None).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let received = shipyard.received_requests().await.unwrap();
    let publish_request = received.iter().find(|r| r.url.path().ends_with("/publish")).unwrap();
    let (manifest, _) = publish_parts(&publish_request.body);
    let env = &manifest["services"][0]["env"];
    assert_eq!(env["STRIPE_KEY"], json!({ "secret": "STRIPE_KEY" }));
    assert!(env.get("OPENAI_API_KEY").is_none());
    assert!(!String::from_utf8_lossy(&publish_request.body).contains("sk_live_123"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn publishing_without_shipyard_is_unavailable(pool: PgPool) {
    let router = build_router(test_state(pool.clone(), None));
    let token = register(router.clone(), "ana@acme.test").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    let (status, overview) = request(router.clone(), "GET", &format!("/api/projects/{project_id}/deploy"), Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(overview["available"], false);
    let (status, _) = request(router, "POST", &format!("/api/projects/{project_id}/deploy/publish"), Some(&token), None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_project_can_be_limited_to_its_members(pool: PgPool) {
    let router = build_router(test_state(pool.clone(), None));
    let owner_token = register(router.clone(), "ana@acme.test").await;
    let teammate_token = register(router.clone(), "budi@acme.test").await;
    let (project_id, org_id) = project_with_files(router.clone(), &owner_token).await;
    let teammate = user_id(&pool, "budi@acme.test").await;
    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'member', 'active')")
        .bind(org_id)
        .bind(teammate)
        .execute(&pool)
        .await
        .unwrap();

    // Open to the organization: the teammate sees it, but as a member can't change who's in it.
    let (status, members) = request(router.clone(), "GET", &format!("/api/projects/{project_id}/members"), Some(&teammate_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(members["access"], "org");
    assert_eq!(members["my_role"], "member");
    assert_eq!(members["people"].as_array().unwrap().len(), 2);
    let (status, _) =
        request(router.clone(), "PUT", &format!("/api/projects/{project_id}/access"), Some(&teammate_token), Some(json!({ "access": "members" }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Limited to its members: the teammate loses it until they're added.
    let (status, members) =
        request(router.clone(), "PUT", &format!("/api/projects/{project_id}/access"), Some(&owner_token), Some(json!({ "access": "members" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(members["access"], "members");
    let (status, _) = request(router.clone(), "GET", &format!("/api/projects/{project_id}"), Some(&teammate_token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = request(
        router.clone(),
        "PUT",
        &format!("/api/projects/{project_id}/members/{teammate}"),
        Some(&owner_token),
        Some(json!({ "role": "member" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = request(router.clone(), "GET", &format!("/api/projects/{project_id}"), Some(&teammate_token), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = request(router.clone(), "DELETE", &format!("/api/projects/{project_id}"), Some(&teammate_token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Someone outside the organization can't be added.
    let outsider: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let (status, _) = request(
        router.clone(),
        "PUT",
        &format!("/api/projects/{project_id}/members/{outsider}"),
        Some(&owner_token),
        Some(json!({ "role": "member" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // The owner deletes the project (never published, so Shipyard isn't needed).
    let (status, _) = request(router.clone(), "DELETE", &format!("/api/projects/{project_id}"), Some(&owner_token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM projects WHERE id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn deleting_a_project_deletes_its_backend_app_too(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    let deleted = json!({ "data": { "deleted": true }, "error": null });
    Mock::given(method("DELETE")).and(path_regex(r"^/orgs/[^/]+/apps/todo-del$")).respond_with(ResponseTemplate::new(200).set_body_json(deleted.clone())).expect(1).mount(&shipyard).await;
    Mock::given(method("DELETE")).and(path_regex(r"^/orgs/[^/]+/apps/todo-del-backend$")).respond_with(ResponseTemplate::new(200).set_body_json(deleted)).expect(1).mount(&shipyard).await;
    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let token = register(router.clone(), "ana@acme.test").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    sqlx::query("UPDATE projects SET shipyard_app = 'todo-del' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();

    let (status, body) = request(router.clone(), "DELETE", &format!("/api/projects/{project_id}"), Some(&token), None).await;

    // Its development backend (database and Relay) goes with it, not only the web app.
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
}

/// A publish row as Shipyard's webhooks would have left it.
async fn seed_publish(pool: &PgPool, project_id: Uuid, environment: &str, status: &str, files_version: i64, rollback_of: Option<Uuid>, agent: Option<&str>) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_publishes (project_id, environment, status, manifest, files_version, rollback_of, started_by_agent, created_at) \
         VALUES ($1, $2, $3, '{}'::jsonb, $4, $5, $6, now() + make_interval(secs => $4)) RETURNING id",
    )
    .bind(project_id)
    .bind(environment)
    .bind(status)
    .bind(files_version)
    .bind(rollback_of)
    .bind(agent)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn publish_in<'a>(overview: &'a Value, id: Uuid) -> &'a Value {
    overview["publishes"].as_array().unwrap().iter().find(|p| p["id"] == json!(id)).unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn overview_marks_the_newest_success_per_environment_live(pool: PgPool) {
    let router = build_router(test_state(pool.clone(), None));
    let token = register(router.clone(), "live@example.com").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    let worked = seed_publish(&pool, project_id, "production", "succeeded", 1, None, None).await;
    let broke = seed_publish(&pool, project_id, "production", "failed", 2, None, None).await;
    let staging = seed_publish(&pool, project_id, "staging", "succeeded", 3, None, None).await;

    let (status, overview) = request(router, "GET", &format!("/api/projects/{project_id}/deploy"), Some(&token), None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(publish_in(&overview, worked)["is_live"], json!(true));
    assert_eq!(publish_in(&overview, broke)["is_live"], json!(false));
    assert_eq!(publish_in(&overview, staging)["is_live"], json!(true));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_rollback_row_names_the_version_it_returned_to_and_who_started_it(pool: PgPool) {
    let router = build_router(test_state(pool.clone(), None));
    let token = register(router.clone(), "rolled@example.com").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    let first = seed_publish(&pool, project_id, "production", "succeeded", 1, None, None).await;
    let by_koda = seed_publish(&pool, project_id, "production", "succeeded", 2, None, Some("Koda")).await;
    let back = seed_publish(&pool, project_id, "production", "succeeded", 3, Some(first), None).await;

    let (_, overview) = request(router, "GET", &format!("/api/projects/{project_id}/deploy"), Some(&token), None).await;

    assert_eq!(publish_in(&overview, back)["rollback_of_version"], json!(1));
    assert_eq!(publish_in(&overview, by_koda)["started_by_agent"], json!("Koda"));
    assert_eq!(publish_in(&overview, first)["started_by_agent"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn rolling_back_to_a_failed_publish_is_refused(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    Mock::given(method("POST")).and(path_regex(r"/publish$")).respond_with(ResponseTemplate::new(202)).expect(0).mount(&shipyard).await;
    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let token = register(router.clone(), "nope@example.com").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    let broke = seed_publish(&pool, project_id, "production", "failed", 1, None, None).await;
    sqlx::query("UPDATE project_publishes SET source_key = 'publishes/x.zip' WHERE id = $1").bind(broke).execute(&pool).await.unwrap();

    let (status, body) = request(router, "POST", &format!("/api/projects/{project_id}/deploy/publishes/{broke}/rollback"), Some(&token), None).await;

    assert_eq!(status, StatusCode::CONFLICT, "{body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_relay_projects_secrets_also_go_to_relay(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    Mock::given(method("PUT")).and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/secrets/[A-Z_]+$")).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "ref": "sec-1" }, "error": null }))).mount(&shipyard).await;
    Mock::given(method("DELETE")).and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/secrets/[A-Z_]+$")).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "deleted": true }, "error": null }))).mount(&shipyard).await;
    let relay = MockServer::start().await;
    // Sign-in uses some, and functions get them all as ctx.env.
    Mock::given(method("PUT")).and(path_regex(r"^/control/projects/[^/]+/secrets/(NOMI_OAUTH_GITHUB_SECRET|OTHER_KEY)$")).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {}, "error": null }))).expect(2).mount(&relay).await;
    Mock::given(method("DELETE")).and(path_regex(r"^/control/projects/[^/]+/secrets/NOMI_OAUTH_GITHUB_SECRET$")).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {}, "error": null }))).expect(1).mount(&relay).await;
    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let token = register(router.clone(), "ana@acme.test").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    let owner: uuid::Uuid = sqlx::query_scalar("SELECT user_id FROM projects WHERE id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    nomi_server::relay_connection::save(&pool, &nomi_test_support::TEST_SETTINGS_KEY, &relay.uri(), Some("relay_control_key"), owner).await.unwrap();
    let secrets = format!("/api/projects/{project_id}/secrets");

    // Not on Relay yet: the secret goes to Shipyard only.
    let (status, _) = request(router.clone(), "PUT", &format!("{secrets}/STRIPE_KEY"), Some(&token), Some(json!({ "value": "sk" }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    sqlx::query("UPDATE projects SET backend = 'relay' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    let (status, body) = request(router.clone(), "PUT", &format!("{secrets}/NOMI_OAUTH_GITHUB_SECRET"), Some(&token), Some(json!({ "value": "gh-secret" }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (status, _) = request(router.clone(), "PUT", &format!("{secrets}/OTHER_KEY"), Some(&token), Some(json!({ "value": "x" }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = request(router.clone(), "DELETE", &format!("{secrets}/NOMI_OAUTH_GITHUB_SECRET"), Some(&token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let sent = relay.received_requests().await.unwrap();
    let put: Value = serde_json::from_slice(&sent.iter().find(|r| r.method.as_str() == "PUT").unwrap().body).unwrap();
    assert_eq!(put["value"], "gh-secret");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_first_publish_of_a_project_with_its_own_backend_makes_the_production_backend_first(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let token = register(router.clone(), "backend@deploy.test").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    // Made on Relay with its own development backend, as a new project is; nothing in production yet.
    sqlx::query("UPDATE projects SET backend = 'relay' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    let key = nomi_test_support::TEST_SETTINGS_KEY;
    nomi_server::project_relays::begin(&pool, &key, project_id, "dev", "dev-key", "0.1.5").await.unwrap();
    nomi_server::project_relays::set_url(&pool, project_id, "dev", "https://dev.backend.test").await.unwrap();
    nomi_server::project_relays::set_state(&pool, project_id, "dev", nomi_server::project_relays::READY, None, None).await.unwrap();

    let (status, body) = request(router.clone(), "POST", &format!("/api/projects/{project_id}/deploy/publish"), Some(&token), None).await;

    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(body["preparing"], true, "{body}");
    assert!(body["message"].as_str().unwrap().contains("Publishing starts by itself"));
    let production = nomi_server::project_relays::stack(&pool, project_id, "production").await.unwrap();
    assert!(production.is_some(), "the production backend is being made");
    let publishes: i64 = sqlx::query_scalar("SELECT count(*) FROM project_publishes WHERE project_id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    assert_eq!(publishes, 0, "the app itself waits for its backend");

    // The Deploy sheet shows the backend being set up (or why it couldn't be), until it's ready.
    let overview = |router: axum::Router| {
        let token = token.clone();
        async move { request(router, "GET", &format!("/api/projects/{project_id}/deploy"), Some(&token), None).await.1 }
    };
    let state = overview(router.clone()).await["backend_setup"]["state"].as_str().map(str::to_string);
    assert!(matches!(state.as_deref(), Some("creating" | "failed")), "{state:?}");
    // This Nomi has no Relay images set, so the setup fails, and the sheet says where and why.
    let mut setup = Value::Null;
    for _ in 0..50 {
        setup = overview(router.clone()).await["backend_setup"].clone();
        if setup["state"] == "failed" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(setup["state"], "failed", "{setup}");
    assert!(setup["step"].is_string() && setup["error"].as_str().unwrap().contains("images"), "{setup}");
    nomi_server::project_relays::set_state(&pool, project_id, "production", nomi_server::project_relays::READY, None, None).await.unwrap();
    assert!(overview(router).await["backend_setup"].is_null());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publish_stopped_by_its_backend_is_in_the_list_of_deployments(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let token = register(router.clone(), "stopped@deploy.test").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    sqlx::query("UPDATE projects SET backend = 'relay' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    let key = nomi_test_support::TEST_SETTINGS_KEY;
    nomi_server::project_relays::begin(&pool, &key, project_id, "dev", "dev-key", "0.1.5").await.unwrap();
    nomi_server::project_relays::set_url(&pool, project_id, "dev", "https://dev.backend.test").await.unwrap();
    nomi_server::project_relays::set_state(&pool, project_id, "dev", nomi_server::project_relays::READY, None, None).await.unwrap();

    // This Nomi has no Relay images set, so the production backend can't be made.
    for tries in 1..=2 {
        let (status, body) = request(router.clone(), "POST", &format!("/api/projects/{project_id}/deploy/publish"), Some(&token), None).await;
        assert_eq!((status, &body["preparing"]), (StatusCode::ACCEPTED, &json!(true)), "{body}");

        let mut now = Value::Null;
        for _ in 0..50 {
            now = request(router.clone(), "GET", &format!("/api/projects/{project_id}/deploy"), Some(&token), None).await.1;
            if now["publishes"].as_array().is_some_and(|all| all.len() == tries) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        assert_eq!(now["publishes"].as_array().unwrap().len(), tries, "{now}");
        let stopped = &now["publishes"][0];
        assert_eq!((&stopped["status"], &stopped["environment"], &stopped["can_roll_back"]), (&json!("failed"), &json!("production"), &json!(false)), "{stopped}");
        assert!(stopped["finished_at"].is_string() && stopped["created_by"].is_string(), "{stopped}");
        assert_eq!(stopped["failure"]["step"], "backend", "{stopped}");
        let said = stopped["error"].as_str().unwrap();
        assert!(said.contains("database and backend") && !said.contains("images"), "plain words for the list: {said}");
        assert!(stopped["failure"]["tail"][0].as_str().unwrap().starts_with("finding Relay's images: Relay's images aren't set"), "what really happened is in its log: {stopped}");
    }
    let told: i64 = sqlx::query_scalar("SELECT count(*) FROM notifications WHERE kind = 'deploy'").fetch_one(&pool).await.unwrap();
    assert_eq!(told, 2, "one note for each failure, not two");
}

#[sqlx::test(migrations = "../../migrations")]
async fn metrics_come_from_shipyard_for_the_asked_range(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/orgs/[^/]+/apps/todo-metrics/envs/production/metrics$"))
        .and(wiremock::matchers::query_param("range", "1h"))
        .and(wiremock::matchers::query_param("step", "1m"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "range": "1h", "step": "1m",
                "buckets": [{ "at": "2026-10-28T10:00:00Z", "visitors": 2, "requests": 9, "errors_5xx": 0, "errors_4xx": 1, "p50_ms": 12, "p95_ms": null, "containers": [] }],
                "totals": { "visitors": 2, "requests": 9, "errors_5xx": 0, "errors_4xx": 1, "p50_ms": 12, "p95_ms": null },
                "previous_totals": { "visitors": null, "requests": null, "errors_5xx": null, "errors_4xx": null, "p50_ms": null, "p95_ms": null }
            },
            "error": null
        })))
        .expect(1)
        .mount(&shipyard)
        .await;
    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let token = register(router.clone(), "metrics@deploy.test").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    let metrics = format!("/api/projects/{project_id}/deploy/metrics");

    // Not published yet: nothing to measure.
    let (status, _) = request(router.clone(), "GET", &format!("{metrics}?range=1h"), Some(&token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    sqlx::query("UPDATE projects SET shipyard_app = 'todo-metrics' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();

    let (status, body) = request(router.clone(), "GET", &format!("{metrics}?range=1h"), Some(&token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["totals"]["requests"], json!(9));
    assert!(body["totals"]["p95_ms"].is_null(), "unmeasured stays null");

    let (status, _) = request(router.clone(), "GET", &format!("{metrics}?range=30d"), Some(&token), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let stranger = register(router.clone(), "stranger@deploy.test").await;
    let (status, _) = request(router, "GET", &format!("{metrics}?range=1h"), Some(&stranger), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn runtime_logs_come_back_as_text_lines_whatever_shape_shipyard_sends(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/orgs/[^/]+/apps/todo-logs/envs/production/services/web/logs$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "service": "web", "lines": [
            { "at": "2026-10-28T01:02:03Z", "level": "error", "message": "connect ECONNREFUSED", "service": "web" },
            "plain line"
        ] }, "error": null })))
        .mount(&shipyard)
        .await;
    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let token = register(router.clone(), "ana@acme.test").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    sqlx::query("UPDATE projects SET shipyard_app = 'todo-logs' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();

    let (status, body) = request(router.clone(), "GET", &format!("/api/projects/{project_id}/deploy/logs"), Some(&token), None).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["lines"], json!(["2026-10-28T01:02:03Z error connect ECONNREFUSED", "plain line"]));
}

/// The owner's project with a teammate who works on it but isn't an admin: (project, owner, teammate).
async fn project_with_teammate(router: axum::Router, pool: &PgPool) -> (Uuid, String, String) {
    let owner = register(router.clone(), "ana@acme.test").await;
    let teammate = register(router.clone(), "budi@acme.test").await;
    let (project_id, org_id) = project_with_files(router, &owner).await;
    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'member', 'active')")
        .bind(org_id)
        .bind(user_id(pool, "budi@acme.test").await)
        .execute(pool)
        .await
        .unwrap();
    (project_id, owner, teammate)
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_teammate_asks_to_publish_and_an_admin_approves(pool: PgPool) {
    let shipyard = MockServer::start().await;
    mount_shipyard(&shipyard).await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/production/publish$"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "data": { "publish_id": "pub-1", "status": "running", "url": "https://todo.apps.test", "warnings": [] }, "error": null
        })))
        .mount(&shipyard)
        .await;
    let router = build_router(test_state(pool.clone(), Some(&shipyard)));
    let (project_id, owner, teammate) = project_with_teammate(router.clone(), &pool).await;
    let requests = format!("/api/projects/{project_id}/deploy/requests");

    // The teammate can't publish, so they ask; once is enough until it's answered.
    let (status, _) = request(router.clone(), "POST", &format!("/api/projects/{project_id}/deploy/publish"), Some(&teammate), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, asked) = request(router.clone(), "POST", &requests, Some(&teammate), Some(json!({ "note": "  Ready for the demo  " }))).await;
    assert_eq!(status, StatusCode::CREATED, "{asked}");
    assert_eq!(asked["status"], "pending");
    assert_eq!(asked["note"], "Ready for the demo");
    assert_eq!(asked["requested_by_name"], "budi");
    let (status, _) = request(router.clone(), "POST", &requests, Some(&teammate), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    // An admin publishes themselves.
    let (status, _) = request(router.clone(), "POST", &requests, Some(&owner), None).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // The admins hear of it.
    let owner_id = user_id(&pool, "ana@acme.test").await;
    let heard: String = sqlx::query_scalar("SELECT body FROM notifications WHERE user_id = $1 ORDER BY created_at DESC LIMIT 1")
        .bind(owner_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(heard.contains("budi asked to publish it: “Ready for the demo”"), "{heard}");

    // Only an admin answers it; approving publishes.
    let id = asked["id"].as_str().unwrap();
    let (status, _) = request(router.clone(), "POST", &format!("{requests}/{id}"), Some(&teammate), Some(json!({ "action": "approve" }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, approved) = request(router.clone(), "POST", &format!("{requests}/{id}"), Some(&owner), Some(json!({ "action": "approve" }))).await;
    assert_eq!(status, StatusCode::OK, "{approved}");
    assert_eq!(approved["status"], "approved");
    assert_eq!(approved["decided_by_name"], "ana");
    assert!(approved["publish_id"].is_string());
    assert!(shipyard.received_requests().await.unwrap().iter().any(|r| r.url.path().ends_with("/publish")));
    let (status, _) = request(router.clone(), "POST", &format!("{requests}/{id}"), Some(&owner), Some(json!({ "action": "decline" }))).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // The teammate hears the answer, and sees the queue.
    let budi = user_id(&pool, "budi@acme.test").await;
    let answer: String = sqlx::query_scalar("SELECT body FROM notifications WHERE user_id = $1 ORDER BY created_at DESC LIMIT 1")
        .bind(budi)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(answer.contains("ana approved"), "{answer}");
    let (status, list) = request(router, "GET", &requests, Some(&teammate), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["requests"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_request_can_be_declined_or_taken_back_and_stays_open_when_publishing_fails(pool: PgPool) {
    // No Shipyard: approving can't publish, so the request waits.
    let router = build_router(test_state(pool.clone(), None));
    let (project_id, owner, teammate) = project_with_teammate(router.clone(), &pool).await;
    let requests = format!("/api/projects/{project_id}/deploy/requests");

    let (_, first) = request(router.clone(), "POST", &requests, Some(&teammate), None).await;
    let first_id = first["id"].as_str().unwrap();
    let (status, _) = request(router.clone(), "POST", &format!("{requests}/{first_id}"), Some(&owner), Some(json!({ "action": "approve" }))).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    let (status, declined) = request(router.clone(), "POST", &format!("{requests}/{first_id}"), Some(&owner), Some(json!({ "action": "decline" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(declined["status"], "declined");

    // Answered, so they may ask again; then take it back (only they can).
    let (status, second) = request(router.clone(), "POST", &requests, Some(&teammate), None).await;
    assert_eq!(status, StatusCode::CREATED);
    let second_id = second["id"].as_str().unwrap();
    let (status, _) = request(router.clone(), "POST", &format!("{requests}/{second_id}"), Some(&owner), Some(json!({ "action": "cancel" }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, cancelled) = request(router.clone(), "POST", &format!("{requests}/{second_id}"), Some(&teammate), Some(json!({ "action": "cancel" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cancelled["status"], "cancelled");

    // Open ones first, then newest first.
    let (_, third) = request(router.clone(), "POST", &requests, Some(&teammate), None).await;
    let (_, list) = request(router, "GET", &requests, Some(&owner), None).await;
    let order: Vec<&str> = list["requests"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(order, vec![third["id"].as_str().unwrap(), second_id, first_id]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_running_publish_can_be_cancelled_and_a_finished_one_cannot(pool: PgPool) {
    let router = build_router(test_state(pool.clone(), None));
    let token = register(router.clone(), "cancel@example.com").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    let running = seed_publish(&pool, project_id, "production", "running", 1, None, None).await;
    let done = seed_publish(&pool, project_id, "production", "succeeded", 2, None, None).await;
    let uri = |id: Uuid| format!("/api/projects/{project_id}/deploy/publishes/{id}");

    let (status, body) = request(router.clone(), "DELETE", &uri(running), Some(&token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "cancelled");
    // Cancelling again changes nothing.
    let (status, body) = request(router.clone(), "DELETE", &uri(running), Some(&token), None).await;
    assert_eq!((status, body["status"].as_str()), (StatusCode::OK, Some("cancelled")));
    // Shipyard's webhook arriving later can't bring it back.
    let still: String = sqlx::query_scalar("SELECT status FROM project_publishes WHERE id = $1").bind(running).fetch_one(&pool).await.unwrap();
    assert_eq!(still, "cancelled");

    let (status, _) = request(router.clone(), "DELETE", &uri(done), Some(&token), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = request(router.clone(), "DELETE", &uri(Uuid::new_v4()), Some(&token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Someone who isn't on the project can't stop it.
    let stranger = register(router.clone(), "stranger@example.com").await;
    let other = seed_publish(&pool, project_id, "staging", "running", 3, None, None).await;
    let (status, _) = request(router, "DELETE", &uri(other), Some(&stranger), None).await;
    assert!(status == StatusCode::NOT_FOUND || status == StatusCode::FORBIDDEN, "{status}");
    let untouched: String = sqlx::query_scalar("SELECT status FROM project_publishes WHERE id = $1").bind(other).fetch_one(&pool).await.unwrap();
    assert_eq!(untouched, "running");
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_summaries_carry_the_last_deploy_and_the_build_in_progress(pool: PgPool) {
    let router = build_router(test_state(pool.clone(), None));
    let token = register(router.clone(), "card@example.com").await;
    let (project_id, org_id) = project_with_files(router.clone(), &token).await;
    let list = |router: axum::Router, token: String| async move {
        let (status, body) = request(router, "GET", &format!("/api/projects?org_id={org_id}"), Some(&token), None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["projects"][0].clone()
    };

    // Nothing built or published yet.
    let card = list(router.clone(), token.clone()).await;
    assert!(card["build"].is_null() && card["last_deploy"].is_null(), "{card}");

    // A failed publish says why and which number it was; a cancelled one isn't a deploy.
    let failed = seed_publish(&pool, project_id, "production", "failed", 5, None, None).await;
    sqlx::query("UPDATE project_publishes SET error = 'build error in src/lib/pdf.ts', finished_at = now() WHERE id = $1").bind(failed).execute(&pool).await.unwrap();
    seed_publish(&pool, project_id, "production", "cancelled", 6, None, None).await;
    let card = list(router.clone(), token.clone()).await;
    assert_eq!(card["last_deploy"]["status"], "failed", "{card}");
    assert_eq!(card["last_deploy"]["error"], "build error in src/lib/pdf.ts");
    assert_eq!(card["last_deploy"]["number"], 5);
    assert!(card["last_deploy"]["at"].is_string());

    // The crew at work: the step comes from the plan's checklist, the target from its last tool call.
    let user_id = user_id(&pool, "card@example.com").await;
    let session_id: Uuid = sqlx::query_scalar("SELECT session_id FROM projects WHERE id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    let identity: Uuid = sqlx::query_scalar("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'web', 'card-web') RETURNING id")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let agent: Uuid = sqlx::query_scalar("INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status) VALUES ($1, $2, 'coding', 'active') RETURNING id")
        .bind(session_id)
        .bind(identity)
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO agent_plans (session_id, agent_session_id, user_id, title, content, version) VALUES ($1, $2, $3, 'Menu app', $4, 1)")
        .bind(session_id)
        .bind(agent)
        .bind(user_id)
        .bind("- [x] schema\n- [x] api\n- [ ] menu page\n- [ ] cart\n- [ ] checkout\n- [ ] deploy")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO agent_events (session_id, agent_session_id, agent_type, event_type, payload) VALUES ($1, $2, 'coding', 'ToolCalled', $3)")
        .bind(session_id)
        .bind(agent)
        .bind(json!({ "tool_name": "write_file", "input": { "path": "routes/menu/+page.svelte" }, "result": "ok", "is_error": false }))
        .execute(&pool)
        .await
        .unwrap();
    // The crew is at work while a turn runs for the project's chat.
    let turn: Uuid = sqlx::query_scalar("INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, status, claimed_at) VALUES ($1, $2, 'build the menu', 'processing', now()) RETURNING id")
        .bind(session_id)
        .bind(identity)
        .fetch_one(&pool)
        .await
        .unwrap();
    let card = list(router.clone(), token.clone()).await;
    assert_eq!(card["build"], json!({ "step": 3, "steps": 6, "doing": "routes/menu/+page.svelte" }), "{card}");

    // Done working: the card stops saying it is building.
    sqlx::query("UPDATE turn_jobs SET status = 'completed', completed_at = now() WHERE id = $1").bind(turn).execute(&pool).await.unwrap();
    let card = list(router, token).await;
    assert!(card["build"].is_null(), "{card}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn my_plan_counts_the_months_builds_against_the_plans_allowance(pool: PgPool) {
    let router = build_router(test_state(pool.clone(), None));
    let token = register(router.clone(), "allowance@example.com").await;
    let (project_id, _) = project_with_files(router.clone(), &token).await;
    let me = user_id(&pool, "allowance@example.com").await;

    // No limit set on the plan: unlimited.
    let (status, plan) = request(router.clone(), "GET", "/api/me/plan", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert!(plan["builds"]["limit"].is_null() && plan["builds"]["left"].is_null(), "{plan}");
    assert!(plan["builds"]["resets_at"].is_string());
    assert!(plan["plan"]["name"].is_string());

    sqlx::query("UPDATE plans SET max_builds_month = 30 WHERE id = (SELECT plan_id FROM user_subscriptions WHERE user_id = $1 UNION ALL SELECT id FROM plans WHERE is_default LIMIT 1)")
        .bind(me)
        .execute(&pool)
        .await
        .unwrap();
    for (n, status) in [(1, "succeeded"), (2, "failed"), (3, "cancelled")] {
        let id = seed_publish(&pool, project_id, "production", status, n, None, None).await;
        sqlx::query("UPDATE project_publishes SET created_by = $2, created_at = now() WHERE id = $1").bind(id).bind(me).execute(&pool).await.unwrap();
    }
    // Last month's don't count.
    let old = seed_publish(&pool, project_id, "production", "succeeded", 4, None, None).await;
    sqlx::query("UPDATE project_publishes SET created_by = $2, created_at = now() - interval '40 days' WHERE id = $1").bind(old).bind(me).execute(&pool).await.unwrap();

    let (_, plan) = request(router, "GET", "/api/me/plan", Some(&token), None).await;
    assert_eq!(plan["builds"]["limit"], 30, "{plan}");
    assert_eq!(plan["builds"]["used"], 2);
    assert_eq!(plan["builds"]["left"], 28);
}

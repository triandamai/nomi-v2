//! Provisioning the single shared development Relay on Shipyard, creating dev projects inside
//! it without spinning up a Shipyard stack per project, and keeping production dedicated.
use std::collections::BTreeMap;

use axum::http::StatusCode;
use nomi_agent_core::relay_ops::RelayOps;
use nomi_server::project_relays;
use nomi_server::relay_backend::Deps;
use nomi_server::relay_ops::ServerRelayOps;
use nomi_server::shared_dev_relay::{self, FAILED, NOT_PROVISIONED, READY};
use nomi_shipyard::manifest::{SHARED_DEV_APP, SHARED_DEV_ORG};
use nomi_shipyard::ShipyardConfig;
use nomi_storage::ProjectStore;
use nomi_test_support::TEST_SETTINGS_KEY;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::support::{state as test_state, App};

async fn set_images(pool: &PgPool) {
    let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let changes: BTreeMap<String, String> = [
        ("relay_image", "registry.test/acme/relay"),
        ("functions_image", "registry.test/acme/relay-functions"),
        ("version", "0.1.5"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    nomi_settings::config::save(pool, &TEST_SETTINGS_KEY, &nomi_settings::config::RELAY, &changes, user).await.unwrap();
}

async fn seed_project(pool: &PgPool) -> (Uuid, Uuid) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let project_id: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, backend) VALUES ($1, $2, 'Todo', 'relay') RETURNING id")
        .bind(user_id)
        .bind(session_id)
        .fetch_one(pool)
        .await
        .unwrap();
    (user_id, project_id)
}

fn envelope(data: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "data": data, "error": null }))
}

async fn mock_shipyard_with_secrets(relay_url: &str, outcome: Value, existing_secrets: &[&str]) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("PUT")).and(path(format!("/orgs/{SHARED_DEV_ORG}"))).respond_with(envelope(json!({}))).mount(&server).await;
    Mock::given(method("PUT")).and(path(format!("/orgs/{SHARED_DEV_ORG}/apps/{SHARED_DEV_APP}"))).respond_with(envelope(json!({}))).mount(&server).await;
    let listed: Vec<Value> = existing_secrets
        .iter()
        .map(|name| json!({ "ref": "sec", "name": name, "kind": "secret", "environment": Value::Null }))
        .collect();
    Mock::given(method("GET"))
        .and(path(format!("/orgs/{SHARED_DEV_ORG}/apps/{SHARED_DEV_APP}/secrets")))
        .respond_with(envelope(Value::Array(listed)))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path_regex(format!(r"^/orgs/{SHARED_DEV_ORG}/apps/{SHARED_DEV_APP}/secrets/[A-Z_]+$")))
        .respond_with(envelope(json!({ "ref": "sec" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/orgs/{SHARED_DEV_ORG}/apps/{SHARED_DEV_APP}/envs/dev/publish")))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({ "data": { "publish_id": "p1", "status": "running", "url": relay_url, "warnings": [] }, "error": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/orgs/{SHARED_DEV_ORG}/apps/{SHARED_DEV_APP}/envs/dev/publishes/p1")))
        .respond_with(envelope(outcome))
        .mount(&server)
        .await;
    server
}

async fn mock_shipyard(relay_url: &str, outcome: Value) -> MockServer {
    mock_shipyard_with_secrets(relay_url, outcome, &[]).await
}

async fn mock_shared_relay() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/health")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
    Mock::given(method("PUT")).and(path("/control/settings")).respond_with(envelope(json!({ "configured": true }))).mount(&server).await;
    server
}

fn shipyard_cfg(server: &MockServer) -> ShipyardConfig {
    ShipyardConfig { base_url: server.uri(), key: "ship_int_manage".into(), reveal_key: None, webhook_secret: None }
}

async fn calls(server: &MockServer, verb: &str, ending: &str) -> Vec<Value> {
    server
        .received_requests()
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.method.as_str() == verb && r.url.path().ends_with(ending))
        .map(|r| serde_json::from_slice(&r.body).unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&r.body).into_owned())))
        .collect()
}

#[sqlx::test(migrations = "../../migrations")]
async fn provisioning_shared_dev_relay_deploys_one_path_routed_stack_and_keeps_secrets_on_retry(pool: PgPool) {
    set_images(&pool).await;
    let relay = mock_shared_relay().await;
    let http = reqwest::Client::new();

    // First attempt fails during publish: records step/error and keeps the generated control key.
    let broken = mock_shipyard(&relay.uri(), json!({ "status": "failed", "error": "registry pull failed" })).await;
    let broken_cfg = shipyard_cfg(&broken);
    assert!(!shared_dev_relay::run(&Deps { pool: &pool, http: &http, shipyard: &broken_cfg, settings_key: &TEST_SETTINGS_KEY }, None).await);

    let failed = shared_dev_relay::stack(&pool).await.unwrap().unwrap();
    assert_eq!(failed.state, FAILED);
    assert!(failed.error.as_deref().unwrap().contains("registry pull failed"));
    let control = shared_dev_relay::control_key(&pool, &TEST_SETTINGS_KEY).await.unwrap().unwrap();
    assert_eq!(calls(&broken, "PUT", "/secrets/DEV_RELAY_CONTROL_KEY").await, vec![json!({ "value": control, "environment": null })]);

    // Retry succeeds without regenerating secrets and deploys with path routing & no RELAY_PROJECT.
    let working = mock_shipyard_with_secrets(
        &relay.uri(),
        json!({ "status": "succeeded", "urls": [relay.uri()] }),
        &["DEV_RELAY_CONTROL_KEY", "DEV_RELAY_ENCRYPTION_KEY", "DEV_RELAY_PGRST_PASSWORD", "DEV_RELAY_FUNCTIONS_SECRET"],
    )
    .await;
    let working_cfg = shipyard_cfg(&working);
    assert!(shared_dev_relay::run(&Deps { pool: &pool, http: &http, shipyard: &working_cfg, settings_key: &TEST_SETTINGS_KEY }, None).await);

    let ready = shared_dev_relay::stack(&pool).await.unwrap().unwrap();
    assert_eq!(ready.state, READY);
    assert_eq!(ready.url.as_deref(), Some(relay.uri().as_str()));
    assert_eq!(shared_dev_relay::control_key(&pool, &TEST_SETTINGS_KEY).await.unwrap().as_deref(), Some(control.as_str()));
    assert!(calls(&working, "PUT", "/secrets/DEV_RELAY_ENCRYPTION_KEY").await.is_empty(), "secrets are not rotated on retry");

    let publish = working.received_requests().await.unwrap().into_iter().find(|r| r.url.path().ends_with("/envs/dev/publish")).unwrap();
    let body = String::from_utf8_lossy(&publish.body);
    assert!(!body.contains("RELAY_PROJECT"), "shared dev Relay must not pin one project");
    assert!(body.contains("\"RELAY_ROUTING\":\"path\""), "{body}");
    assert!(body.contains("\"RELAY_ENV\":\"dev\""), "{body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn retrying_shared_dev_relay_recreates_missing_secrets_when_shipyard_app_was_reset(pool: PgPool) {
    set_images(&pool).await;
    shared_dev_relay::begin(&pool, &TEST_SETTINGS_KEY, SHARED_DEV_ORG, SHARED_DEV_APP, "preserved-control-key", "0.1.5", None).await.unwrap();
    shared_dev_relay::mark_secrets_made(&pool).await.unwrap();

    let relay = mock_shared_relay().await;
    let shipyard = mock_shipyard_with_secrets(
        &relay.uri(),
        json!({ "status": "succeeded", "urls": [relay.uri()] }),
        &["DEV_RELAY_ENCRYPTION_KEY"],
    )
    .await;
    let cfg = shipyard_cfg(&shipyard);
    let http = reqwest::Client::new();

    assert!(shared_dev_relay::run(&Deps { pool: &pool, http: &http, shipyard: &cfg, settings_key: &TEST_SETTINGS_KEY }, None).await);

    let ready = shared_dev_relay::stack(&pool).await.unwrap().unwrap();
    assert_eq!(ready.state, READY);
    assert_eq!(
        calls(&shipyard, "PUT", "/secrets/DEV_RELAY_CONTROL_KEY").await,
        vec![json!({ "value": "preserved-control-key", "environment": null })]
    );
    assert_eq!(
        calls(&shipyard, "PUT", "/secrets/DEV_RELAY_PGRST_PASSWORD").await,
        vec![json!({ "generate": "hex32", "environment": null })]
    );
    assert_eq!(
        calls(&shipyard, "PUT", "/secrets/DEV_RELAY_FUNCTIONS_SECRET").await,
        vec![json!({ "generate": "hex32", "environment": null })]
    );
    assert!(calls(&shipyard, "PUT", "/secrets/DEV_RELAY_ENCRYPTION_KEY").await.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn shared_dev_relay_records_human_readable_shipyard_errors(pool: PgPool) {
    set_images(&pool).await;
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path(format!("/orgs/{SHARED_DEV_ORG}")))
        .respond_with(ResponseTemplate::new(404).set_body_string("<html>404</html>"))
        .mount(&server)
        .await;
    let cfg = shipyard_cfg(&server);
    let http = reqwest::Client::new();

    assert!(!shared_dev_relay::run(&Deps { pool: &pool, http: &http, shipyard: &cfg, settings_key: &TEST_SETTINGS_KEY }, None).await);

    let failed = shared_dev_relay::stack(&pool).await.unwrap().unwrap();
    assert_eq!(failed.state, FAILED);
    assert_eq!(failed.step.as_deref(), Some("preparing the backend app"));
    let err = failed.error.as_deref().unwrap_or_default();
    assert!(err.contains("Shipyard has no such thing"), "{err}");
    assert!(!err.contains("NotFound("), "{err}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn new_projects_use_shared_dev_relay_for_dev_without_spawning_per_project_shipyard_dev(pool: PgPool) {
    set_images(&pool).await;
    let (user_id, project_id) = seed_project(&pool).await;
    let relay = mock_shared_relay().await;
    let shipyard = mock_shipyard(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] })).await;
    let cfg = shipyard_cfg(&shipyard);
    let http = reqwest::Client::new();
    let storage = ProjectStore::at(std::env::temp_dir().join(format!("nomi-shared-dev-{}", Uuid::new_v4())));
    let ops = ServerRelayOps::stored(pool.clone(), http.clone(), Some(TEST_SETTINGS_KEY), None).with_shipyard(storage, cfg.clone());

    // Before admin clicks Provision: Relay is unavailable and does not spin up a per-project dev stack.
    assert!(!ops.is_available().await);
    let err = ops.ensure_backend(user_id, project_id).await.unwrap_err();
    assert!(err.contains("Provision"), "{err}");

    // Admin provisions the single shared dev Relay.
    assert!(shared_dev_relay::run(&Deps { pool: &pool, http: &http, shipyard: &cfg, settings_key: &TEST_SETTINGS_KEY }, Some(user_id)).await);
    assert!(ops.is_available().await);

    // Creating a project calls PUT /control/projects/:id on the shared dev Relay directly.
    Mock::given(method("PUT"))
        .and(path(format!("/control/projects/{project_id}")))
        .respond_with(envelope(json!({
            "id": project_id,
            "slug": "todo-123456",
            "tier": "free",
            "environments": {
                "dev": { "url": format!("{}/p/todo-123456", relay.uri()), "anon_key": "dev-anon", "service_key": "dev-service" },
                "production": { "url": format!("{}/p/todo-123456", relay.uri()), "anon_key": "dev-anon", "service_key": "dev-service" }
            }
        })))
        .expect(1)
        .mount(&relay)
        .await;

    let made_id = ops.ensure_backend(user_id, project_id).await.unwrap();
    assert_eq!(made_id, project_id);

    // No per-project `dev` Shipyard row was created, yet `config_for(dev)` resolves to shared dev Relay.
    assert!(project_relays::stack(&pool, project_id, "dev").await.unwrap().is_none());
    let dev_cfg = project_relays::config_for(&pool, Some(&TEST_SETTINGS_KEY), None, project_id, "dev").await.unwrap().unwrap();
    assert_eq!(dev_cfg.control_url, relay.uri());
    // Production is NOT pointed at the shared dev Relay.
    assert!(project_relays::config_for(&pool, Some(&TEST_SETTINGS_KEY), None, project_id, "production").await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_configuration_routes_show_and_provision_shared_dev_relay(pool: PgPool) {
    set_images(&pool).await;
    let relay = mock_shared_relay().await;
    let shipyard = mock_shipyard(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] })).await;
    let mut st = test_state(pool.clone());
    st.shipyard = Some(shipyard_cfg(&shipyard));
    let app = App::with_state(pool.clone(), st);
    let admin = app.admin("admin@shared-dev.test").await;
    let user = app.person("user@shared-dev.test").await;

    // Non-admin is forbidden.
    let (status, _) = app.get("/api/admin/configuration/relay/dev", &user).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Before provisioning: state is not_provisioned, can_provision is true.
    let (status, initial) = app.get("/api/admin/configuration/relay/dev", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(initial["state"], NOT_PROVISIONED);
    assert_eq!(initial["can_provision"], true);

    // Admin clicks Provision: returns 202 and finishes provisioning in background.
    let (status, _) = app.call("POST", "/api/admin/configuration/relay/dev/provision", Some(&admin.token), None).await;
    assert_eq!(status, StatusCode::ACCEPTED);

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    loop {
        let (_, body) = app.get("/api/admin/configuration/relay/dev", &admin).await;
        if body["state"] == READY {
            assert_eq!(body["url"], relay.uri());
            assert_eq!(body["shipyard_app"], SHARED_DEV_APP);
            break;
        }
        assert!(std::time::Instant::now() < deadline, "shared dev Relay never became ready: {body}");
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn publishing_a_shared_dev_project_provisions_a_dedicated_production_backend(pool: PgPool) {
    set_images(&pool).await;
    let dev_relay = mock_shared_relay().await;
    let shipyard = mock_shipyard(&dev_relay.uri(), json!({ "status": "succeeded", "urls": [dev_relay.uri()] })).await;
    let cfg = shipyard_cfg(&shipyard);
    let http = reqwest::Client::new();

    // Provision the shared dev Relay first.
    assert!(shared_dev_relay::run(&Deps { pool: &pool, http: &http, shipyard: &cfg, settings_key: &TEST_SETTINGS_KEY }, None).await);

    let mut st = test_state(pool.clone());
    st.shipyard = Some(cfg);
    let app = App::with_state(pool.clone(), st);
    let owner = app.person("owner@shared-dev.test").await;
    let (project_id, _) = app.project(&owner, "Shop").await;
    sqlx::query("UPDATE projects SET backend = 'relay', relay_project_id = $1 WHERE id = $1")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();

    // No per-project dev row exists (it uses shared dev Relay).
    assert!(project_relays::stack(&pool, project_id, "dev").await.unwrap().is_none());

    // Publishing to production starts provisioning a dedicated production Relay for this project.
    let (status, body) = app.send("POST", &format!("/api/projects/{project_id}/deploy/publish"), &owner, json!({ "environment": "production" })).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let prod = project_relays::stack(&pool, project_id, "production").await.unwrap();
    assert!(prod.is_some(), "publishing must create a dedicated production Relay row");
}

#[sqlx::test(migrations = "../../migrations")]
async fn autoconfig_shared_dev_db_clears_running_sandbox_preview_on_first_connect_only(pool: PgPool) {
    set_images(&pool).await;
    let (_, project_id) = seed_project(&pool).await;
    sqlx::query("UPDATE projects SET backend = 'drizzle', relay_project_id = NULL WHERE id = $1")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO project_sandboxes (project_id, provider, sandbox_id, state, desired, preview_url) \
         VALUES ($1, 'fly', 'sb-1', 'running', 'running', 'https://old.sprites.app')",
    )
    .bind(project_id)
    .execute(&pool)
    .await
    .unwrap();

    let relay = mock_shared_relay().await;
    Mock::given(method("PUT"))
        .and(path(format!("/control/projects/{project_id}")))
        .respond_with(envelope(json!({
            "id": project_id,
            "environments": {
                "dev": { "url": format!("{}/p/{project_id}", relay.uri()), "anon_key": "dev-anon", "service_key": "dev-service" }
            }
        })))
        .mount(&relay)
        .await;
    let shipyard = mock_shipyard(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] })).await;
    let cfg = shipyard_cfg(&shipyard);
    let http = reqwest::Client::new();
    assert!(shared_dev_relay::run(&Deps { pool: &pool, http: &http, shipyard: &cfg, settings_key: &TEST_SETTINGS_KEY }, None).await);

    let first = nomi_server::relay_backend::autoconfig_shared_dev_db(&pool, &http, &TEST_SETTINGS_KEY, project_id)
        .await
        .unwrap();
    assert!(!first.already_connected);
    let preview_after_first: Option<String> = sqlx::query_scalar("SELECT preview_url FROM project_sandboxes WHERE project_id = $1")
        .bind(project_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(preview_after_first, None);

    sqlx::query("UPDATE project_sandboxes SET preview_url = 'https://new.sprites.app' WHERE project_id = $1")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();
    let second = nomi_server::relay_backend::autoconfig_shared_dev_db(&pool, &http, &TEST_SETTINGS_KEY, project_id)
        .await
        .unwrap();
    assert!(second.already_connected);
    let preview_after_second: Option<String> = sqlx::query_scalar("SELECT preview_url FROM project_sandboxes WHERE project_id = $1")
        .bind(project_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(preview_after_second.as_deref(), Some("https://new.sprites.app"));
}

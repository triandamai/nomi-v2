//! Making a project's own Relay on Shipyard (a mock here), and the Relay it starts (another):
//! the steps run in order, each only once, and a failure says where it stopped and can be tried
//! again from there.
use nomi_server::project_relays::{self, FAILED, READY};
use nomi_server::relay_backend::{run, Deps};
use nomi_shipyard::ShipyardConfig;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: [u8; 32] = [3u8; 32];

async fn seed_project(pool: &PgPool) -> Uuid {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, backend) VALUES ($1, $2, 'Todo', 'relay') RETURNING id")
        .bind(user_id)
        .bind(session_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Tells Nomi where Relay's images are, as the admin does under Configuration → Relay.
async fn set_images(pool: &PgPool) {
    use std::collections::BTreeMap;
    let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let changes: BTreeMap<String, String> = [("relay_image", "registry.test/acme/relay"), ("functions_image", "registry.test/acme/relay-functions"), ("version", "0.1.5")]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    nomi_settings::config::save(pool, &KEY, &nomi_settings::config::RELAY, &changes, user).await.unwrap();
}

fn envelope(data: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "data": data, "error": null }))
}

/// A Shipyard that accepts everything and answers the backend's publish with `outcome`.
async fn shipyard_with_secrets(relay_url: &str, outcome: Value, existing_secrets: &[&str]) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("PUT")).and(path_regex(r"^/orgs/[^/]+$")).respond_with(envelope(json!({}))).mount(&server).await;
    Mock::given(method("PUT")).and(path_regex(r"^/orgs/[^/]+/apps/[^/]+$")).respond_with(envelope(json!({}))).mount(&server).await;
    let listed: Vec<Value> = existing_secrets
        .iter()
        .map(|name| json!({ "ref": "sec", "name": name, "kind": "secret", "environment": Value::Null }))
        .collect();
    Mock::given(method("GET")).and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/secrets$")).respond_with(envelope(Value::Array(listed))).mount(&server).await;
    Mock::given(method("PUT")).and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/secrets/[A-Z_]+$")).respond_with(envelope(json!({ "ref": "sec" }))).mount(&server).await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/(dev|production)/publish$"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({ "data": { "publish_id": "p1", "status": "running", "url": relay_url, "warnings": [] }, "error": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET")).and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/(dev|production)/publishes/p1$")).respond_with(envelope(outcome)).mount(&server).await;
    server
}

async fn shipyard(relay_url: &str, outcome: Value) -> MockServer {
    shipyard_with_secrets(relay_url, outcome, &[]).await
}

async fn relay(project: Uuid) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/health")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
    Mock::given(method("PUT")).and(path("/control/settings")).respond_with(envelope(json!({ "configured": true }))).expect(1..).mount(&server).await;
    Mock::given(method("PUT"))
        .and(path(format!("/control/projects/{project}")))
        .respond_with(envelope(json!({
            "id": project, "slug": "todo", "tier": "dedicated",
            "environments": { "dev": { "url": "https://x", "anon_key": "a", "service_key": "s" }, "production": { "url": "https://prod.backend.test", "anon_key": "prod-anon", "service_key": "prod-service" } }
        })))
        .expect(1..)
        .mount(&server)
        .await;
    server
}

fn deps<'a>(pool: &'a PgPool, http: &'a reqwest::Client, config: &'a ShipyardConfig) -> Deps<'a> {
    Deps { pool, http, shipyard: config, settings_key: &KEY }
}

fn config(server: &MockServer) -> ShipyardConfig {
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
async fn a_backend_is_made_in_order_and_recorded(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    let relay = relay(project).await;
    let shipyard = shipyard(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] })).await;
    let http = reqwest::Client::new();

    run(&deps(&pool, &http, &config(&shipyard)), project, "dev", true).await;

    let stack = project_relays::stack(&pool, project, "dev").await.unwrap().unwrap();
    assert_eq!(stack.state, READY, "{stack:?}");
    assert_eq!(stack.url.as_deref(), Some(relay.uri().as_str()));

    // The control key Shipyard was given is the one Nomi keeps, and the rest are Shipyard's to make.
    let control = project_relays::control_key(&pool, &KEY, project, "dev").await.unwrap().unwrap();
    let key_calls = calls(&shipyard, "PUT", "/secrets/DEV_RELAY_CONTROL_KEY").await;
    assert_eq!(key_calls, vec![json!({ "value": control, "environment": null })]);
    for name in ["RELAY_ENCRYPTION_KEY", "RELAY_PGRST_PASSWORD", "RELAY_FUNCTIONS_SECRET"] {
        assert_eq!(calls(&shipyard, "PUT", &format!("/secrets/DEV_{name}")).await, vec![json!({ "generate": "hex32", "environment": null })], "{name}");
    }

    // Relay is told its own address and who may call it from a preview.
    let settings = &calls(&relay, "PUT", "/control/settings").await[0];
    assert_eq!(settings["public_domain"], "127.0.0.1");
    assert_eq!(settings["preview_origins"], json!([".webcontainer-api.io"]));
    let publish = &shipyard.received_requests().await.unwrap().into_iter().find(|r| r.url.path().ends_with("/envs/dev/publish")).unwrap();
    let body = String::from_utf8_lossy(&publish.body);
    assert!(body.contains(&project.to_string()) && body.contains("\"RELAY_ENV\":\"dev\""), "{body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_deploy_says_where_and_trying_again_keeps_what_was_made(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    let relay = relay(project).await;
    let http = reqwest::Client::new();

    let broken = shipyard(&relay.uri(), json!({ "status": "failed", "error": "the image couldn't be pulled" })).await;
    run(&deps(&pool, &http, &config(&broken)), project, "dev", true).await;
    let failed = project_relays::stack(&pool, project, "dev").await.unwrap().unwrap();
    assert_eq!(failed.state, FAILED);
    assert_eq!(failed.step.as_deref(), Some("waiting for it to start"));
    assert!(failed.error.unwrap().contains("the image couldn't be pulled"));
    let control = project_relays::control_key(&pool, &KEY, project, "dev").await.unwrap().unwrap();
    assert!(project_relays::config_for(&pool, Some(&KEY), None, project, "dev").await.unwrap_err().contains("couldn't be set up"));

    // Trying again against a Shipyard that works: it ends ready, with the same control key, and the
    // secrets aren't made a second time (the encryption key would lock Relay out of its own state).
    let working = shipyard_with_secrets(
        &relay.uri(),
        json!({ "status": "succeeded", "urls": [relay.uri()] }),
        &["DEV_RELAY_CONTROL_KEY", "DEV_RELAY_ENCRYPTION_KEY", "DEV_RELAY_PGRST_PASSWORD", "DEV_RELAY_FUNCTIONS_SECRET"],
    )
    .await;
    run(&deps(&pool, &http, &config(&working)), project, "dev", true).await;

    assert_eq!(project_relays::stack(&pool, project, "dev").await.unwrap().unwrap().state, READY);
    assert_eq!(project_relays::control_key(&pool, &KEY, project, "dev").await.unwrap().unwrap(), control);
    assert!(calls(&working, "PUT", "/secrets/DEV_RELAY_ENCRYPTION_KEY").await.is_empty());
    assert!(calls(&working, "PUT", "/secrets/DEV_RELAY_CONTROL_KEY").await.is_empty());
    assert_eq!(calls(&broken, "PUT", "/secrets/DEV_RELAY_ENCRYPTION_KEY").await.len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn retrying_backend_recreates_missing_secrets_when_shipyard_secrets_are_gone(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    project_relays::begin(&pool, &KEY, project, "dev", "preserved-key", "0.1.5").await.unwrap();
    project_relays::mark_secrets_made(&pool, project, "dev").await.unwrap();

    let relay = relay(project).await;
    let shipyard = shipyard_with_secrets(
        &relay.uri(),
        json!({ "status": "succeeded", "urls": [relay.uri()] }),
        &["DEV_RELAY_PGRST_PASSWORD"],
    )
    .await;
    let http = reqwest::Client::new();

    assert!(run(&deps(&pool, &http, &config(&shipyard)), project, "dev", true).await);

    assert_eq!(project_relays::stack(&pool, project, "dev").await.unwrap().unwrap().state, READY);
    assert_eq!(
        calls(&shipyard, "PUT", "/secrets/DEV_RELAY_CONTROL_KEY").await,
        vec![json!({ "value": "preserved-key", "environment": null })]
    );
    assert_eq!(
        calls(&shipyard, "PUT", "/secrets/DEV_RELAY_ENCRYPTION_KEY").await,
        vec![json!({ "generate": "hex32", "environment": null })]
    );
    assert_eq!(
        calls(&shipyard, "PUT", "/secrets/DEV_RELAY_FUNCTIONS_SECRET").await,
        vec![json!({ "generate": "hex32", "environment": null })]
    );
    assert!(calls(&shipyard, "PUT", "/secrets/DEV_RELAY_PGRST_PASSWORD").await.is_empty());
}

// ---- Sleeping and waking ----

use nomi_server::relay_backend::{ensure_awake, sleep_idle};
use nomi_server::project_relays::SLEEPING;
use std::time::Duration;

const IDLE_AFTER: Duration = Duration::from_secs(3600);

/// A ready backend in `env`, last used `idle_hours` ago, in a project with an app on Shipyard.
async fn ready_backend(pool: &PgPool, env: &str, idle_hours: i64, url: &str) -> Uuid {
    let project = seed_project(pool).await;
    // Each project's app name is its own: they're unique.
    sqlx::query("UPDATE projects SET shipyard_app = 'todo-' || left(id::text, 8) WHERE id = $1").bind(project).execute(pool).await.unwrap();
    project_relays::begin(pool, &KEY, project, env, "control-key", "0.1.5").await.unwrap();
    project_relays::set_url(pool, project, env, url).await.unwrap();
    project_relays::set_state(pool, project, env, READY, None, None).await.unwrap();
    sqlx::query("UPDATE project_relays SET last_used_at = now() - make_interval(hours => $3) WHERE project_id = $1 AND env = $2")
        .bind(project)
        .bind(env)
        .bind(idle_hours as i32)
        .execute(pool)
        .await
        .unwrap();
    project
}

async fn scale_mock(replicas: u32, times: u64) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path_regex(r"^/orgs/[^/]+/apps/todo-[0-9a-f]{8}/envs/dev/scale$"))
        .and(wiremock::matchers::body_json(json!({ "replicas": replicas })))
        .respond_with(envelope(json!({ "replicas": replicas })))
        .expect(times)
        .mount(&server)
        .await;
    server
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_idle_development_backend_is_scaled_to_zero_and_a_used_one_is_not(pool: PgPool) {
    let idle = ready_backend(&pool, "dev", 2, "https://a.test").await;
    let busy = ready_backend(&pool, "dev", 0, "https://b.test").await;
    let production = ready_backend(&pool, "production", 48, "https://c.test").await;
    let shipyard = scale_mock(0, 1).await;
    let http = reqwest::Client::new();

    let stopped = sleep_idle(&deps(&pool, &http, &config(&shipyard)), IDLE_AFTER).await.unwrap();

    assert_eq!(stopped, 1);
    let state = |project: Uuid, env: &'static str| {
        let pool = pool.clone();
        async move { project_relays::stack(&pool, project, env).await.unwrap().unwrap().state }
    };
    assert_eq!(state(idle, "dev").await, SLEEPING);
    assert_eq!(state(busy, "dev").await, READY);
    assert_eq!(state(production, "production").await, READY, "production never sleeps");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_shipyard_that_cannot_scale_yet_leaves_the_backends_running(pool: PgPool) {
    let idle = ready_backend(&pool, "dev", 5, "https://a.test").await;
    let shipyard = MockServer::start().await;
    Mock::given(method("PATCH")).respond_with(ResponseTemplate::new(404).set_body_json(json!({ "data": null, "error": { "code": "NOT_FOUND", "message": "no such route" } }))).mount(&shipyard).await;
    let http = reqwest::Client::new();

    let outcome = sleep_idle(&deps(&pool, &http, &config(&shipyard)), IDLE_AFTER).await;

    assert!(outcome.unwrap_err().contains("can't scale"));
    assert_eq!(project_relays::stack(&pool, idle, "dev").await.unwrap().unwrap().state, READY);
}

#[sqlx::test(migrations = "../../migrations")]
async fn calling_a_backend_keeps_it_awake(pool: PgPool) {
    let project = ready_backend(&pool, "dev", 3, "https://a.test").await;

    project_relays::config_for(&pool, Some(&KEY), None, project, "dev").await.unwrap();

    let idle = project_relays::idle_dev(&pool, 3600).await.unwrap();
    assert!(!idle.contains(&project), "a call just used it");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_sleeping_backend_is_woken_once_and_waited_for(pool: PgPool) {
    let relay = MockServer::start().await;
    Mock::given(method("GET")).and(path("/health")).respond_with(ResponseTemplate::new(200)).mount(&relay).await;
    let project = ready_backend(&pool, "dev", 2, &relay.uri()).await;
    project_relays::set_state(&pool, project, "dev", SLEEPING, None, None).await.unwrap();
    let shipyard = scale_mock(1, 1).await;
    let http = reqwest::Client::new();
    let config = config(&shipyard);

    // Two people open the project at once: one starts it, both are answered when it's up.
    let (one, two) = (deps(&pool, &http, &config), deps(&pool, &http, &config));
    let (first, second) = tokio::join!(ensure_awake(&one, project), ensure_awake(&two, project));

    first.unwrap();
    second.unwrap();
    assert_eq!(project_relays::stack(&pool, project, "dev").await.unwrap().unwrap().state, READY);
    assert!(project_relays::config_for(&pool, Some(&KEY), None, project, "dev").await.unwrap().is_some());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_backend_still_being_set_up_is_waited_for(pool: PgPool) {
    let project = ready_backend(&pool, "dev", 0, "http://relay.test").await;
    project_relays::set_state(&pool, project, "dev", project_relays::CREATING, Some("deploying"), None).await.unwrap();
    let shipyard = scale_mock(1, 0).await;
    let http = reqwest::Client::new();
    let config = config(&shipyard);
    let deps = deps(&pool, &http, &config);

    // Setup finishes while Koda's tool call waits: the call goes on instead of failing.
    let finish = async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        project_relays::set_state(&pool, project, "dev", READY, None, None).await.unwrap();
    };
    let (waited, ()) = tokio::join!(ensure_awake(&deps, project), finish);

    waited.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_production_backend_gives_the_published_app_its_keys(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    let relay = relay(project).await;
    let shipyard = shipyard(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] })).await;
    let http = reqwest::Client::new();

    run(&deps(&pool, &http, &config(&shipyard)), project, "production", false).await;

    assert_eq!(project_relays::stack(&pool, project, "production").await.unwrap().unwrap().state, READY);
    // App-wide secrets on the app itself, which every publish binds by name.
    for (name, value) in [("NOMI_URL", "https://prod.backend.test"), ("NOMI_ANON_KEY", "prod-anon"), ("NOMI_SERVICE_KEY", "prod-service")] {
        assert_eq!(calls(&shipyard, "PUT", &format!("/secrets/{name}")).await, vec![json!({ "value": value, "environment": null })], "{name}");
    }
    let names: Vec<String> = sqlx::query_scalar("SELECT name FROM project_secrets WHERE project_id = $1 ORDER BY name").bind(project).fetch_all(&pool).await.unwrap();
    assert_eq!(names, vec!["NOMI_ANON_KEY", "NOMI_SERVICE_KEY", "NOMI_URL"]);
    // Production has no preview origins, and no functions runtime when the app has none.
    assert_eq!(calls(&relay, "PUT", "/control/settings").await[0]["preview_origins"], json!([]));
    let publish = shipyard.received_requests().await.unwrap().into_iter().find(|r| r.url.path().ends_with("/envs/production/publish")).unwrap();
    assert!(!String::from_utf8_lossy(&publish.body).contains("\"name\":\"functions\""));
}

async fn saved(pool: &PgPool, project: Uuid, names: &[&str]) {
    for name in names {
        sqlx::query("INSERT INTO project_secrets (project_id, name) VALUES ($1, $2)").bind(project).bind(name).execute(pool).await.unwrap();
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_key_saved_before_the_first_publish_reaches_the_live_functions(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    saved(&pool, project, &["MIDTRANS_SERVER_KEY", "NOMI_URL"]).await;
    let relay = relay(project).await;
    Mock::given(method("PUT")).and(path_regex(r"^/control/projects/[^/]+/secrets/[A-Z_]+$")).respond_with(envelope(json!({}))).mount(&relay).await;
    let shipyard = shipyard_with_secrets(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] }), &["MIDTRANS_SERVER_KEY", "NOMI_URL"]).await;
    Mock::given(method("POST")).and(path("/secrets/sec/reveal")).respond_with(envelope(json!({ "value": "Mid-server-abc" }))).mount(&shipyard).await;
    let config = ShipyardConfig { reveal_key: Some("ship_int_reveal".into()), ..config(&shipyard) };

    run(&deps(&pool, &reqwest::Client::new(), &config), project, "production", true).await;

    assert_eq!(calls(&relay, "PUT", "/secrets/MIDTRANS_SERVER_KEY").await, vec![json!({ "value": "Mid-server-abc" })]);
    assert!(calls(&relay, "PUT", "/secrets/NOMI_URL").await.is_empty());
    let told: i64 = sqlx::query_scalar("SELECT count(*) FROM notifications").fetch_one(&pool).await.unwrap();
    assert_eq!(told, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_key_that_cant_be_read_back_is_asked_for_again(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    saved(&pool, project, &["MIDTRANS_SERVER_KEY"]).await;
    let relay = relay(project).await;
    let shipyard = shipyard_with_secrets(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] }), &["MIDTRANS_SERVER_KEY"]).await;

    run(&deps(&pool, &reqwest::Client::new(), &config(&shipyard)), project, "production", true).await;

    assert_eq!(project_relays::stack(&pool, project, "production").await.unwrap().unwrap().state, READY);
    let body: String = sqlx::query_scalar("SELECT body FROM notifications").fetch_one(&pool).await.unwrap();
    assert!(body.contains("MIDTRANS_SERVER_KEY") && body.contains("Secrets"), "{body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_the_images_location_the_backend_says_where_to_set_it(pool: PgPool) {
    let project = seed_project(&pool).await;
    let shipyard = MockServer::start().await;
    let http = reqwest::Client::new();

    run(&deps(&pool, &http, &config(&shipyard)), project, "dev", true).await;

    let stack = project_relays::stack(&pool, project, "dev").await.unwrap().unwrap();
    assert_eq!(stack.state, FAILED);
    assert_eq!(stack.step.as_deref(), Some("finding Relay's images"));
    assert!(stack.error.unwrap().contains("Configuration → Relay"));
    assert!(shipyard.received_requests().await.unwrap().is_empty(), "nothing was asked of Shipyard");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_backend_deploys_the_images_the_admin_named(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    let relay = relay(project).await;
    let shipyard = shipyard(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] })).await;
    let http = reqwest::Client::new();

    run(&deps(&pool, &http, &config(&shipyard)), project, "dev", false).await;

    let publish = shipyard.received_requests().await.unwrap().into_iter().find(|r| r.url.path().ends_with("/envs/dev/publish")).unwrap();
    let zip_start = publish.body.windows(4).position(|w| w == b"PK\x03\x04").unwrap();
    let files = nomi_shipyard::bundle::files_under(&publish.body[zip_start..], "").unwrap_or_default();
    let relay_dockerfile = files.iter().find(|(p, _)| p == "relay/Dockerfile").map(|(_, b)| String::from_utf8_lossy(b).to_string());
    assert_eq!(relay_dockerfile.as_deref(), Some("FROM registry.test/acme/relay:0.1.5\n"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_dev_backend_gets_the_migrations_written_while_it_was_being_made(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    let storage = nomi_storage::ProjectStore::at(std::env::temp_dir().join(format!("nomi-relay-backend-{}", Uuid::new_v4())));
    let migration = "nomi/migrations/0001_init.sql";
    storage.put_object(&nomi_agent_coding::project_file_key(project, migration), "create table task (id int);", "text/plain").await.unwrap();
    sqlx::query("INSERT INTO project_files (project_id, path, content_type, size_bytes) VALUES ($1, $2, 'text/plain', 26)")
        .bind(project)
        .bind(migration)
        .execute(&pool)
        .await
        .unwrap();
    let relay = relay(project).await;
    Mock::given(method("POST"))
        .and(path(format!("/control/projects/{project}/environments/dev/migrations")))
        .respond_with(envelope(json!({ "applied": ["0001_init.sql"] })))
        .mount(&relay)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/control/projects/{project}/environments/dev/types")))
        .respond_with(envelope(json!({ "types": "export interface Database {}\n" })))
        .mount(&relay)
        .await;
    let shipyard = shipyard(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] })).await;

    nomi_server::relay_backend::start(pool.clone(), reqwest::Client::new(), config(&shipyard), KEY, storage, project, "dev", false).await.unwrap();

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let sent = calls(&relay, "POST", "/environments/dev/migrations").await;
        if let Some(body) = sent.first() {
            assert_eq!(body["files"][0]["path"], "nomi/migrations/0001_init.sql", "{body}");
            break;
        }
        assert!(std::time::Instant::now() < deadline, "the migration never reached the new backend");
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    assert_eq!(project_relays::stack(&pool, project, "dev").await.unwrap().unwrap().state, READY);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publish_that_404s_while_the_environment_is_created_and_settings_that_wait_for_postgrest_still_succeed(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    let relay = MockServer::start().await;
    Mock::given(method("GET")).and(path("/health")).respond_with(ResponseTemplate::new(200)).mount(&relay).await;
    // PostgREST takes a moment longer than Relay's own /health check to come up.
    Mock::given(method("PUT"))
        .and(path("/control/settings"))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "data": null,
            "error": { "code": "SETTINGS_INVALID", "message": "These didn't work: dev PostgREST" }
        })))
        .up_to_n_times(1)
        .mount(&relay)
        .await;
    Mock::given(method("PUT")).and(path("/control/settings")).respond_with(envelope(json!({ "configured": true }))).mount(&relay).await;
    Mock::given(method("PUT"))
        .and(path(format!("/control/projects/{project}")))
        .respond_with(envelope(json!({
            "id": project, "slug": "todo", "tier": "dedicated",
            "environments": { "dev": { "url": "https://x", "anon_key": "a", "service_key": "s" } }
        })))
        .mount(&relay)
        .await;

    let shipyard = MockServer::start().await;
    Mock::given(method("PUT")).and(path_regex(r"^/orgs/[^/]+$")).respond_with(envelope(json!({}))).mount(&shipyard).await;
    Mock::given(method("PUT")).and(path_regex(r"^/orgs/[^/]+/apps/[^/]+$")).respond_with(envelope(json!({}))).mount(&shipyard).await;
    Mock::given(method("GET")).and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/secrets$")).respond_with(envelope(json!([]))).mount(&shipyard).await;
    Mock::given(method("PUT")).and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/secrets/[A-Z_]+$")).respond_with(envelope(json!({ "ref": "sec" }))).mount(&shipyard).await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/dev/publish$"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({ "data": { "publish_id": "p1", "status": "running", "url": null, "warnings": [] }, "error": null })))
        .mount(&shipyard)
        .await;
    // First poll gets 404 while Shipyard is still creating the dev environment; next poll succeeds.
    Mock::given(method("GET"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/dev/publishes/p1$"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({ "data": null, "error": { "code": "NOT_FOUND", "message": "environment dev not found" } })))
        .up_to_n_times(1)
        .mount(&shipyard)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/dev/publishes/p1$"))
        .respond_with(envelope(json!({ "status": "succeeded", "urls": [relay.uri()] })))
        .mount(&shipyard)
        .await;

    let http = reqwest::Client::new();
    assert!(run(&deps(&pool, &http, &config(&shipyard)), project, "dev", true).await);
    let stack = project_relays::stack(&pool, project, "dev").await.unwrap().unwrap();
    assert_eq!(stack.state, READY, "{stack:?}");
    assert_eq!(stack.url.as_deref(), Some(relay.uri().as_str()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_shipyard_webhook_for_the_backend_app_finishes_a_backend_setup_and_syncs_migrations(pool: PgPool) {
    set_images(&pool).await;
    let project = seed_project(&pool).await;
    sqlx::query("UPDATE projects SET shipyard_app = 'todo-hook' WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    project_relays::begin(&pool, &KEY, project, "dev", "control-key", "0.1.5").await.unwrap();
    project_relays::set_state(&pool, project, "dev", FAILED, Some("waiting for it to start"), Some("NotFound")).await.unwrap();

    let storage = nomi_storage::ProjectStore::at(std::env::temp_dir().join(format!("nomi-relay-hook-{}", Uuid::new_v4())));
    let migration = "nomi/migrations/0001_init.sql";
    storage.put_object(&nomi_agent_coding::project_file_key(project, migration), "create table task (id int);", "text/plain").await.unwrap();
    sqlx::query("INSERT INTO project_files (project_id, path, content_type, size_bytes) VALUES ($1, $2, 'text/plain', 26)")
        .bind(project)
        .bind(migration)
        .execute(&pool)
        .await
        .unwrap();

    let relay = relay(project).await;
    Mock::given(method("POST"))
        .and(path(format!("/control/projects/{project}/environments/dev/migrations")))
        .respond_with(envelope(json!({ "applied": ["0001_init.sql"] })))
        .mount(&relay)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/control/projects/{project}/environments/dev/types")))
        .respond_with(envelope(json!({ "types": "export interface Database {}\n" })))
        .mount(&relay)
        .await;
    let shipyard = MockServer::start().await;
    let http = reqwest::Client::new();
    let shipyard_cfg = config(&shipyard);
    let client = nomi_shipyard::Shipyard::new(&http, &shipyard_cfg);

    let event: nomi_server::shipyard::Event = serde_json::from_value(json!({
        "id": "evt-backend-1",
        "type": "publish.succeeded",
        "created_at": chrono::Utc::now(),
        "app": "todo-hook",
        "environment": "dev",
        "data": { "publish_id": "p1", "urls": [relay.uri()], "error": null }
    }))
    .unwrap();

    // Stored under the project (stripping `-backend`), applied without posting a web-app publish
    // message into the project's chat, and finishes setting up the Relay + syncing `nomi/`.
    let matched = nomi_server::shipyard::store_event(&pool, &event).await.unwrap();
    assert_eq!(matched, Some(project));
    nomi_server::shipyard::apply_event(&pool, Some(&client), project, &event).await.unwrap();
    nomi_server::relay_backend::finish_on_event(&pool, &http, &shipyard_cfg, &KEY, Some(storage), project, &event).await;

    let stack = project_relays::stack(&pool, project, "dev").await.unwrap().unwrap();
    assert_eq!(stack.state, READY, "{stack:?}");
    assert_eq!(stack.url.as_deref(), Some(relay.uri().as_str()));
    let sent = calls(&relay, "POST", "/environments/dev/migrations").await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["files"][0]["path"], "nomi/migrations/0001_init.sql");
    let chat_messages: i64 = sqlx::query_scalar("SELECT count(*) FROM messages m JOIN projects p ON p.session_id = m.session_id WHERE p.id = $1")
        .bind(project)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(chat_messages, 0, "backend deploy events do not post web-app publish notices in chat");
}

#[sqlx::test(migrations = "../../migrations")]
async fn dev_relay_settings_include_fly_preview_and_share_origins(pool: PgPool) {
    use std::collections::BTreeMap;
    set_images(&pool).await;
    let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let sandbox_vals: BTreeMap<String, String> = [
        ("enabled", "on"),
        ("provider", "fly"),
        ("fly_enabled", "on"),
        ("fly_api_token", "fly-tok"),
        ("fly_egress_domains", "registry.npmjs.org"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    nomi_settings::config::save(&pool, &KEY, &nomi_settings::config::SANDBOX, &sandbox_vals, user).await.unwrap();
    let hosting_vals: BTreeMap<String, String> = [("share_domain", "share.nomi.fun")]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    nomi_settings::config::save(&pool, &KEY, &nomi_settings::config::HOSTING, &hosting_vals, user).await.unwrap();

    let project = seed_project(&pool).await;
    let relay = relay(project).await;
    let shipyard = shipyard(&relay.uri(), json!({ "status": "succeeded", "urls": [relay.uri()] })).await;
    let http = reqwest::Client::new();

    run(&deps(&pool, &http, &config(&shipyard)), project, "dev", true).await;

    let settings = &calls(&relay, "PUT", "/control/settings").await[0];
    let origins = settings["preview_origins"].as_array().unwrap();
    assert!(origins.contains(&json!(".webcontainer-api.io")), "{origins:?}");
    assert!(origins.contains(&json!(".sprites.app")), "{origins:?}");
    assert!(origins.contains(&json!(".share.nomi.fun")), "{origins:?}");
}

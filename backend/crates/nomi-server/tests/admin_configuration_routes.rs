//! Admin → Configuration: only people given the area see it, only its managers change it, and
//! a secret is never sent back.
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

async fn request(router: axum::Router, method: &str, uri: &str, token: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri).header("authorization", format!("Bearer {token}"));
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
    // Refusals come back as plain text; they're kept as a string so the reason can be checked.
    let body = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned())) };
    (status, body)
}

async fn login(router: axum::Router, pool: &PgPool, email: &str, admin: bool) -> String {
    let register = Request::builder()
        .method("POST")
        .uri("/api/auth/register")
        .header("content-type", "application/json")
        .body(Body::from(json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } }).to_string()))
        .unwrap();
    router.clone().oneshot(register).await.unwrap();
    if admin {
        sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1)")
            .bind(email)
            .execute(pool)
            .await
            .unwrap();
    }
    let login = Request::builder()
        .method("POST")
        .uri("/api/auth/login")
        .header("content-type", "application/json")
        .body(Body::from(json!({ "email": email, "password": "correct-password" }).to_string()))
        .unwrap();
    let response = router.oneshot(login).await.unwrap();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    body["access_token"].as_str().unwrap().to_string()
}

async fn grant(pool: &PgPool, email: &str, actions: &[&str]) {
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

fn section<'a>(body: &'a Value, name: &str) -> &'a Value {
    body["sections"].as_array().unwrap().iter().find(|s| s["name"] == name).unwrap()
}

fn field<'a>(section: &'a Value, name: &str) -> &'a Value {
    section["fields"].as_array().unwrap().iter().find(|f| f["name"] == name).unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_manager_saves_a_section_and_secrets_never_come_back(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = login(router.clone(), &pool, "root@nomi.test", true).await;

    let (status, saved) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/smtp",
        &token,
        Some(json!({ "values": { "host": "smtp.example.com", "port": "587", "password": "hunter2" } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    let (status, body) = request(router.clone(), "GET", "/api/admin/configuration", &token, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["can_manage"], true);
    let smtp = section(&body, "smtp");
    assert_eq!(field(smtp, "host")["value"], "smtp.example.com");
    assert_eq!(field(smtp, "host")["source"], "saved");
    assert_eq!(field(smtp, "password")["value"], Value::Null);
    assert_eq!(field(smtp, "password")["set"], true);
    assert_eq!(field(smtp, "password")["env"], "SMTP_PASSWORD");
    assert!(!body.to_string().contains("hunter2"));
    for name in ["attachments", "storage", "google", "smtp", "agent_loop", "billing"] {
        section(&body, name);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn bad_values_are_refused_with_the_reason(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = login(router.clone(), &pool, "root@nomi.test", true).await;

    let (status, body) = request(router.clone(), "PUT", "/api/admin/configuration/agent_loop", &token, Some(json!({ "values": { "turn_concurrency": "lots" } }))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.to_string().contains("turn_concurrency"), "{body}");

    // (A bucket without keys is checked in the route's own tests: whether it's refused depends on
    // the AWS keys in the environment the tests run in.)

    let (status, _) = request(router.clone(), "PUT", "/api/admin/configuration/nope", &token, Some(json!({ "values": {} }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_people_given_configuration_see_it_and_only_managers_change_it(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let nobody = login(router.clone(), &pool, "nobody@nomi.test", false).await;
    assert_eq!(request(router.clone(), "GET", "/api/admin/configuration", &nobody, None).await.0, StatusCode::FORBIDDEN);

    login(router.clone(), &pool, "viewer@nomi.test", false).await;
    grant(&pool, "viewer@nomi.test", &["view"]).await;
    let viewer = login(router.clone(), &pool, "viewer@nomi.test", false).await;
    let (status, body) = request(router.clone(), "GET", "/api/admin/configuration", &viewer, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["can_manage"], false);
    let change = Some(json!({ "values": { "max_files": "20" } }));
    assert_eq!(request(router.clone(), "PUT", "/api/admin/configuration/attachments", &viewer, change).await.0, StatusCode::FORBIDDEN);
}

/// `sandbox_config()` reads through the process-wide settings cache and pool, so the tests that
/// call it take turns.
static SANDBOX_GLOBALS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// `current()` decrypts secrets with the key from the environment; give it the one the state saves with.
fn use_test_settings_key() {
    std::env::set_var("SETTINGS_ENCRYPTION_KEY", hex::encode(nomi_test_support::TEST_SETTINGS_KEY));
}

#[sqlx::test(migrations = "../../migrations")]
async fn sandbox_section_saves_encrypts_key_and_hides_it_on_read(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = login(router.clone(), &pool, "root@nomi.test", true).await;

    let (status, saved) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/sandbox",
        &token,
        Some(json!({ "values": { "enabled": "on", "api_key": "boat-key-123", "size": "large", "rollout": "percent", "rollout_percent": "25" } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    let (_, body) = request(router.clone(), "GET", "/api/admin/configuration", &token, None).await;
    let sandbox = section(&body, "sandbox");
    assert_eq!(field(sandbox, "api_key")["value"], Value::Null);
    assert_eq!(field(sandbox, "api_key")["set"], true);
    assert_eq!(field(sandbox, "api_key")["env"], "BOAT_API_KEY");
    assert_eq!(field(sandbox, "size")["value"], "large");
    assert!(!body.to_string().contains("boat-key-123"));

    let (plain, sealed): (Option<String>, Option<Vec<u8>>) =
        sqlx::query_as("SELECT value, value_encrypted FROM app_config WHERE section = 'sandbox' AND field = 'api_key'").fetch_one(&pool).await.unwrap();
    assert!(plain.is_none());
    let sealed = sealed.expect("the key is stored encrypted");
    assert!(!String::from_utf8_lossy(&sealed).contains("boat-key-123"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn enabled_defaults_to_false(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = login(router.clone(), &pool, "root@nomi.test", true).await;
    let (_, body) = request(router.clone(), "GET", "/api/admin/configuration", &token, None).await;
    let enabled = field(section(&body, "sandbox"), "enabled");
    assert_eq!(enabled["kind"], "choice");
    assert_eq!(enabled["choices"], json!(["off", "on"]));
    // Nothing saved: the switch is off.
    assert_eq!(enabled["set"], false);
    assert_eq!(enabled["value"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn disabled_config_returns_none(pool: PgPool) {
    let _guard = SANDBOX_GLOBALS.lock().await;
    use_test_settings_key();
    nomi_settings::config::install(pool.clone());
    nomi_settings::config::forget();
    let router = build_router(test_state(pool.clone()));
    let token = login(router.clone(), &pool, "root@nomi.test", true).await;

    // A key but no switch: off.
    let (status, _) = request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(json!({ "values": { "api_key": "boat-key-123" } }))).await;
    assert_eq!(status, StatusCode::OK);
    assert!(nomi_server::configuration::sandbox_config().await.is_none());

    // Switched off explicitly: off.
    request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(json!({ "values": { "enabled": "off" } }))).await;
    assert!(nomi_server::configuration::sandbox_config().await.is_none());

    // Switched on but no key: off.
    sqlx::query("DELETE FROM app_config WHERE section = 'sandbox' AND field = 'api_key'").execute(&pool).await.unwrap();
    request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(json!({ "values": { "enabled": "on" } }))).await;
    if std::env::var("BOAT_API_KEY").is_err() {
        assert!(nomi_server::configuration::sandbox_config().await.is_none());
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_can_toggle_enabled_and_the_next_read_sees_it(pool: PgPool) {
    let _guard = SANDBOX_GLOBALS.lock().await;
    use_test_settings_key();
    nomi_settings::config::install(pool.clone());
    nomi_settings::config::forget();
    let router = build_router(test_state(pool.clone()));
    let token = login(router.clone(), &pool, "root@nomi.test", true).await;

    let on = json!({ "values": { "enabled": "on", "api_key": "boat-key-123" } });
    assert_eq!(request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(on)).await.0, StatusCode::OK);
    let config = nomi_server::configuration::sandbox_config().await.expect("enabled with a key");
    assert_eq!(config.api_key, "boat-key-123");
    assert_eq!(config.api_base, "https://boat.dev/api/v1");
    assert_eq!(config.size, nomi_sandbox::Size::Small);
    assert_eq!(config.idle_stop_secs, 600);
    assert_eq!((config.starts_per_minute, config.starts_per_hour), (10, 50));
    assert_eq!(config.rollout, nomi_server::configuration::Rollout::All);
    assert_eq!(config.warm_min, 3);

    let none_waiting = json!({ "values": { "warm_min": "0" } });
    assert_eq!(request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(none_waiting)).await.0, StatusCode::OK);
    assert_eq!(nomi_server::configuration::sandbox_config().await.expect("still on").warm_min, 0);
    let refused = json!({ "values": { "warm_min": "-1" } });
    assert_eq!(request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(refused)).await.0, StatusCode::UNPROCESSABLE_ENTITY);

    let off = json!({ "values": { "enabled": "off" } });
    assert_eq!(request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(off)).await.0, StatusCode::OK);
    assert!(nomi_server::configuration::sandbox_config().await.is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_can_switch_providers_and_toggle_each_provider(pool: PgPool) {
    let _guard = SANDBOX_GLOBALS.lock().await;
    use_test_settings_key();
    nomi_settings::config::install(pool.clone());
    nomi_settings::config::forget();
    let router = build_router(test_state(pool.clone()));
    let token = login(router.clone(), &pool, "root@nomi.test", true).await;

    let setup = json!({
        "values": {
            "enabled": "on",
            "provider": "boat",
            "boat_enabled": "off",
            "api_key": "boat-key-123",
            "nirvana_enabled": "on",
            "nirvana_api_key": "nirvana-key-456",
            "nirvana_vm_id": "vm-42"
        }
    });
    assert_eq!(request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(setup)).await.0, StatusCode::OK);
    assert!(nomi_server::configuration::sandbox_config().await.is_none());

    let switch_to_nirvana = json!({ "values": { "provider": "nirvana" } });
    assert_eq!(request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(switch_to_nirvana)).await.0, StatusCode::OK);
    let config = nomi_server::configuration::sandbox_config().await.expect("nirvana enabled");
    assert_eq!(config.backend.name(), "nirvana");
    assert_eq!(config.api_key, "nirvana-key-456");

    let disable_nirvana = json!({ "values": { "nirvana_enabled": "off" } });
    assert_eq!(request(router.clone(), "PUT", "/api/admin/configuration/sandbox", &token, Some(disable_nirvana)).await.0, StatusCode::OK);
    assert!(nomi_server::configuration::sandbox_config().await.is_none());
}

mod sandbox_test_button {
    use super::*;
    use wiremock::matchers::{header, method, path, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const TOKEN: &str = "fly-token-never-shown";
    const TEST: &str = "/api/admin/configuration/sandbox/test";

    fn typed(fly: &MockServer) -> Value {
        json!({ "values": { "provider": "fly", "fly_enabled": "on", "fly_api_base": fly.uri(), "fly_api_token": TOKEN, "fly_egress_domains": "registry.npmjs.org" } })
    }

    fn sprite(status: &str) -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(json!({ "name": "nomi-sandbox-test-x", "status": status, "labels": [] }))
    }

    async fn answers(fly: &MockServer, verb: &str, at: &str, response: ResponseTemplate) {
        Mock::given(method(verb)).and(path_regex(at)).respond_with(response).mount(fly).await;
    }

    async fn deleted(fly: &MockServer) -> usize {
        fly.received_requests().await.unwrap().iter().filter(|r| r.method.as_str() == "DELETE").count()
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn makes_a_real_sandbox_uses_it_and_deletes_it(pool: PgPool) {
        let fly = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/sprites"))
            .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "name": "nomi-sandbox-test-x", "status": "cold", "labels": [] })))
            .expect(1)
            .mount(&fly)
            .await;
        answers(&fly, "POST", "/policy/network$", ResponseTemplate::new(200).set_body_json(json!({ "ok": true }))).await;
        answers(&fly, "POST", "/start$", sprite("running")).await;
        answers(&fly, "GET", "^/v1/sprites/", sprite("running")).await;
        answers(&fly, "POST", "/exec$", ResponseTemplate::new(200).set_body_json(json!({ "type": "exec", "exit_code": 0, "stdout": "nomi-ready\n", "stderr": "" }))).await;
        answers(&fly, "PUT", "/services/http$", ResponseTemplate::new(200).set_body_json(json!({ "endpoint": { "port": 5173, "protocol": "http" } }))).await;
        Mock::given(method("PUT"))
            .and(path_regex("^/v1/sprites/[^/]+$"))
            .and(wiremock::matchers::body_partial_json(json!({ "url_settings": { "auth": "sprite", "private_access": "org_users" } })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": "nomi-sandbox-test-x", "url": "https://nomi-sandbox-test-x.sprites.app" })))
            .expect(1)
            .mount(&fly)
            .await;
        answers(&fly, "DELETE", "^/v1/sprites/", ResponseTemplate::new(204)).await;
        let router = build_router(test_state(pool.clone()));
        let token = login(router.clone(), &pool, "root@nomi.test", true).await;

        let (status, body) = request(router, "POST", TEST, &token, Some(typed(&fly))).await;

        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["success"], true, "{body}");
        assert_eq!(body["provider"], "fly");
        assert_eq!(deleted(&fly).await, 1);
        assert!(!body.to_string().contains(TOKEN));
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_refused_rule_is_told_and_the_sandbox_is_deleted(pool: PgPool) {
        let fly = MockServer::start().await;
        answers(&fly, "POST", "^/v1/sprites$", ResponseTemplate::new(201).set_body_json(json!({ "name": "nomi-sandbox-test-x", "status": "cold", "labels": [] }))).await;
        answers(&fly, "POST", "/policy/network$", ResponseTemplate::new(400).set_body_json(json!({ "error": "invalid_request", "message": "port is not allowed on a domain rule" }))).await;
        answers(&fly, "DELETE", "^/v1/sprites/", ResponseTemplate::new(204)).await;
        let router = build_router(test_state(pool.clone()));
        let token = login(router.clone(), &pool, "root@nomi.test", true).await;

        let (_, body) = request(router, "POST", TEST, &token, Some(typed(&fly))).await;

        assert_eq!((&body["success"], &body["step"], &body["reason"]), (&json!(false), &json!("create"), &json!("refused")), "{body}");
        assert_eq!(body["said"], "port is not allowed on a domain rule");
        assert_eq!(deleted(&fly).await, 1);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn one_that_cannot_be_deleted_is_queued_for_the_worker(pool: PgPool) {
        let fly = MockServer::start().await;
        answers(&fly, "POST", "^/v1/sprites$", ResponseTemplate::new(201).set_body_json(json!({ "name": "nomi-sandbox-test-x", "status": "cold", "labels": [] }))).await;
        answers(&fly, "POST", "/policy/network$", ResponseTemplate::new(400)).await;
        answers(&fly, "DELETE", "^/v1/sprites/", ResponseTemplate::new(503)).await;
        let router = build_router(test_state(pool.clone()));
        let token = login(router.clone(), &pool, "root@nomi.test", true).await;

        let (_, body) = request(router, "POST", TEST, &token, Some(typed(&fly))).await;

        let queued: Vec<(String, String)> = sqlx::query_as("SELECT provider, sandbox_id FROM sandbox_deletions").fetch_all(&pool).await.unwrap();
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].0, "fly");
        assert_eq!(body["left_behind"], queued[0].1, "{body}");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn missing_fields_are_named_before_anything_is_made(pool: PgPool) {
        let router = build_router(test_state(pool.clone()));
        let token = login(router.clone(), &pool, "root@nomi.test", true).await;
        let values = json!({ "values": { "provider": "fly", "fly_api_token": TOKEN } });

        let (status, body) = request(router, "POST", TEST, &token, Some(values)).await;

        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!((&body["success"], &body["reason"]), (&json!(false), &json!("not_set_up")));
        assert_eq!(body["missing"], json!(["fly_egress_domains"]));
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn only_a_manager_may_start_one(pool: PgPool) {
        let router = build_router(test_state(pool.clone()));
        login(router.clone(), &pool, "viewer@nomi.test", false).await;
        grant(&pool, "viewer@nomi.test", &["view"]).await;
        let viewer = login(router.clone(), &pool, "viewer@nomi.test", false).await;

        let (status, _) = request(router, "POST", TEST, &viewer, Some(json!({ "values": {} }))).await;

        assert_eq!(status, StatusCode::FORBIDDEN);
    }
}

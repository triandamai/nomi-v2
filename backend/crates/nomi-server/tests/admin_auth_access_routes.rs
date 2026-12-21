//! Admin → Configuration (`auth_access`): disables registration and/or login except for allowed
//! email domains across password, email-code, password-reset, and Google OAuth flows.

use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use nomi_mail::MemoryMailer;
use nomi_server::app::{build_router, AppState};
use nomi_server::sign_in_codes::EmailCodes;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const SECRET: &str = "test-secret-do-not-use-in-prod";

fn test_state(pool: PgPool, email_codes: EmailCodes) -> AppState {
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
        email_codes,
        push: std::sync::Arc::new(nomi_server::push::NoopPush),
        shipyard: None,
    }
}

async fn request(router: axum::Router, method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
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
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, body)
}

async fn make_admin_token(router: &axum::Router, pool: &PgPool, email: &str) -> String {
    let (status, _) = request(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Nomi" } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE lower(email) = lower($1))")
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    let (status, body) = request(
        router.clone(),
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": email, "password": "correct-password" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    body["access_token"].as_str().unwrap().to_string()
}

async fn put_auth_access(router: &axum::Router, token: &str, values: Value) -> (StatusCode, Value) {
    request(router.clone(), "PUT", "/api/admin/configuration/auth_access", Some(token), Some(json!({ "values": values }))).await
}

fn section<'a>(body: &'a Value, name: &str) -> &'a Value {
    body["sections"].as_array().unwrap().iter().find(|s| s["name"] == name).expect("section present")
}

fn field<'a>(section: &'a Value, name: &str) -> &'a Value {
    section["fields"].as_array().unwrap().iter().find(|f| f["name"] == name).expect("field present")
}

fn code_sent_to(mailer: &MemoryMailer, to: &str) -> String {
    let email = mailer.last_to(to).expect("an email was sent");
    email.subject.rsplit(' ').next().unwrap().to_string()
}

fn state_of(url: &str) -> String {
    reqwest::Url::parse(url).unwrap().query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string()
}

async fn mount_google(server: &MockServer, code: &str, sub: &str, email: &str) {
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains(format!("code={code}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "access_token": format!("at-{code}"), "expires_in": 3600, "scope": "openid email" })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/userinfo"))
        .and(wiremock::matchers::header("authorization", format!("Bearer at-{code}").as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "sub": sub,
            "email": email,
            "email_verified": true,
            "name": "Test Person",
            "given_name": "Test"
        })))
        .mount(server)
        .await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_configuration_saves_and_validates_auth_access_section(pool: PgPool) {
    let router = build_router(test_state(pool.clone(), EmailCodes::Off));
    let admin = make_admin_token(&router, &pool, "root@nomi.build").await;

    let (status, bad) = put_auth_access(&router, &admin, json!({ "allowed_domains": "https://nomi.build" })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");

    let (status, saved) = put_auth_access(
        &router,
        &admin,
        json!({
            "disable_registration": "on",
            "disable_login": "on",
            "allowed_domains": " @Nomi.Build, partner.id., nomi.build "
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    let (status, cfg) = request(router.clone(), "GET", "/api/admin/configuration", Some(&admin), None).await;
    assert_eq!(status, StatusCode::OK);
    let auth_access = section(&cfg, "auth_access");
    assert_eq!(field(auth_access, "disable_registration")["value"], "on");
    assert_eq!(field(auth_access, "disable_login")["value"], "on");
    assert_eq!(field(auth_access, "allowed_domains")["value"], "nomi.build,partner.id");
    assert_eq!(field(auth_access, "allowed_domains")["kind"], "text");
}

#[sqlx::test(migrations = "../../migrations")]
async fn password_auth_enforces_registration_and_login_toggles_and_domain_exceptions(pool: PgPool) {
    let router = build_router(test_state(pool.clone(), EmailCodes::Off));
    let admin = make_admin_token(&router, &pool, "admin@nomi.build").await;

    let (s, _) = request(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": "existing@gmail.com", "password": "correct-password", "org": { "mode": "create", "name": "Existing" } })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // Registration disabled only: new gmail blocked, nomi.build allowed, existing gmail login allowed.
    let (s, _) = put_auth_access(&router, &admin, json!({ "disable_registration": "on", "disable_login": "off", "allowed_domains": "nomi.build" })).await;
    assert_eq!(s, StatusCode::OK);

    let (s, body) = request(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": "new@gmail.com", "password": "correct-password", "org": { "mode": "create", "name": "New" } })),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body, Value::String("registration_disabled".to_string()));

    for spoof in ["evil@evil-nomi.build", "sub@sub.nomi.build"] {
        let (s, body) = request(
            router.clone(),
            "POST",
            "/api/auth/register",
            None,
            Some(json!({ "email": spoof, "password": "correct-password", "org": { "mode": "create", "name": "Spoof" } })),
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{spoof}");
        assert_eq!(body, Value::String("registration_disabled".to_string()));
    }

    let (s, _) = request(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": "staff@nomi.build", "password": "correct-password", "org": { "mode": "create", "name": "Staff" } })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    let (s, _) = request(
        router.clone(),
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": "existing@gmail.com", "password": "correct-password" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // Login disabled only: existing gmail login blocked (and closed-account restore blocked), new gmail register allowed.
    let (s, _) = put_auth_access(&router, &admin, json!({ "disable_registration": "off", "disable_login": "on" })).await;
    assert_eq!(s, StatusCode::OK);

    let (s, body) = request(
        router.clone(),
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": "existing@gmail.com", "password": "correct-password" })),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "login_disabled");

    let (s, _) = request(
        router.clone(),
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": "staff@nomi.build", "password": "correct-password" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    sqlx::query("UPDATE users SET deleted_at = now() WHERE id = (SELECT user_id FROM web_credentials WHERE lower(email) = 'existing@gmail.com')")
        .execute(&pool)
        .await
        .unwrap();
    let (s, body) = request(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": "existing@gmail.com", "password": "correct-password", "org": { "mode": "create", "name": "Restore" } })),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body, Value::String("login_disabled".to_string()));
    sqlx::query("UPDATE users SET deleted_at = NULL WHERE id = (SELECT user_id FROM web_credentials WHERE lower(email) = 'existing@gmail.com')")
        .execute(&pool)
        .await
        .unwrap();

    let (s, _) = request(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": "fresh@gmail.com", "password": "correct-password", "org": { "mode": "create", "name": "Fresh" } })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // Custom domain exception works and toggling back off restores access immediately.
    let (s, _) = put_auth_access(&router, &admin, json!({ "disable_registration": "on", "disable_login": "on", "allowed_domains": "nomi.build,partner.id" })).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = request(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": "ally@partner.id", "password": "correct-password", "org": { "mode": "create", "name": "Partner" } })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    let (s, _) = put_auth_access(&router, &admin, json!({ "disable_registration": "off", "disable_login": "off" })).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = request(
        router.clone(),
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": "existing@gmail.com", "password": "correct-password" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn email_code_and_forgot_password_enforce_policy_including_mid_flight_toggles(pool: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let router = build_router(test_state(pool.clone(), EmailCodes::Required(mailer.clone())));

    // Create admin directly via DB-updated flag after email-code register flow.
    let (s, start_admin) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": "admin@nomi.build" }))).await;
    assert_eq!(s, StatusCode::OK, "{start_admin}");
    let admin_cid = start_admin["verification"]["challenge_id"].as_str().unwrap();
    let admin_code = code_sent_to(&mailer, "admin@nomi.build");
    let (s, verified) = request(router.clone(), "POST", "/api/auth/verify", None, Some(json!({ "challenge_id": admin_cid, "code": admin_code }))).await;
    assert_eq!(s, StatusCode::OK, "{verified}");
    sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE lower(email) = 'admin@nomi.build')")
        .execute(&pool)
        .await
        .unwrap();
    let refresh_token = verified["refresh_token"].as_str().unwrap();
    let (s, refreshed) = request(router.clone(), "POST", "/api/auth/refresh", None, Some(json!({ "refresh_token": refresh_token }))).await;
    assert_eq!(s, StatusCode::OK, "{refreshed}");
    let admin_token = refreshed["access_token"].as_str().unwrap().to_string();

    // Existing gmail user.
    let (s, start_ext) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": "user@gmail.com" }))).await;
    assert_eq!(s, StatusCode::OK);
    let ext_cid = start_ext["verification"]["challenge_id"].as_str().unwrap();
    let ext_code = code_sent_to(&mailer, "user@gmail.com");
    let (s, _) = request(router.clone(), "POST", "/api/auth/verify", None, Some(json!({ "challenge_id": ext_cid, "code": ext_code }))).await;
    assert_eq!(s, StatusCode::OK);

    // Mid-flight toggle: start login & register challenges while open, then lock down.
    let (s, pending_login) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": "user@gmail.com" }))).await;
    assert_eq!(s, StatusCode::OK);
    let pending_login_id = pending_login["verification"]["challenge_id"].as_str().unwrap();
    let pending_login_code = code_sent_to(&mailer, "user@gmail.com");

    let (s, pending_reg) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": "newbie@gmail.com" }))).await;
    assert_eq!(s, StatusCode::OK);
    let pending_reg_id = pending_reg["verification"]["challenge_id"].as_str().unwrap();
    let pending_reg_code = code_sent_to(&mailer, "newbie@gmail.com");

    // Disable login only -> pending login blocked, pending register allowed, start existing blocked, start new allowed, forgot no-op.
    let (s, _) = put_auth_access(&router, &admin_token, json!({ "disable_registration": "off", "disable_login": "on" })).await;
    assert_eq!(s, StatusCode::OK);

    let (s, body) = request(router.clone(), "POST", "/api/auth/verify", None, Some(json!({ "challenge_id": pending_login_id, "code": pending_login_code }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "login_disabled");
    let (s, body) = request(router.clone(), "POST", "/api/auth/resend", None, Some(json!({ "challenge_id": pending_login_id }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "login_disabled");

    let (s, body) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": "user@gmail.com" }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "login_disabled");

    let (s, _) = request(router.clone(), "POST", "/api/auth/verify", None, Some(json!({ "challenge_id": pending_reg_id, "code": pending_reg_code }))).await;
    assert_eq!(s, StatusCode::OK);

    let before_resets: i64 = sqlx::query_scalar("SELECT count(*) FROM password_resets").fetch_one(&pool).await.unwrap();
    let (s, _) = request(router.clone(), "POST", "/api/auth/forgot", None, Some(json!({ "email": "user@gmail.com" }))).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let after_resets: i64 = sqlx::query_scalar("SELECT count(*) FROM password_resets").fetch_one(&pool).await.unwrap();
    assert_eq!(before_resets, after_resets, "forgot must not create reset tokens when login is disabled");

    // Disable registration only -> pending register blocked, start new blocked, start existing allowed.
    let (s, pending_reg2) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": "late@gmail.com" }))).await;
    assert_eq!(s, StatusCode::OK);
    let pending_reg2_id = pending_reg2["verification"]["challenge_id"].as_str().unwrap();
    let pending_reg2_code = code_sent_to(&mailer, "late@gmail.com");

    let (s, _) = put_auth_access(&router, &admin_token, json!({ "disable_registration": "on", "disable_login": "off" })).await;
    assert_eq!(s, StatusCode::OK);

    let (s, body) = request(router.clone(), "POST", "/api/auth/verify", None, Some(json!({ "challenge_id": pending_reg2_id, "code": pending_reg2_code }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "registration_disabled");
    let (s, body) = request(router.clone(), "POST", "/api/auth/resend", None, Some(json!({ "challenge_id": pending_reg2_id }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "registration_disabled");

    let (s, body) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": "other@gmail.com" }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "registration_disabled");

    let (s, _) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": "user@gmail.com" }))).await;
    assert_eq!(s, StatusCode::OK);

    // Disable both -> auth_restricted on start regardless of existence, and on verify/resend.
    let (s, _) = put_auth_access(&router, &admin_token, json!({ "disable_registration": "on", "disable_login": "on" })).await;
    assert_eq!(s, StatusCode::OK);

    for addr in ["user@gmail.com", "nobody@gmail.com"] {
        let (s, body) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": addr }))).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{addr}");
        assert_eq!(body["error"], "auth_restricted");
    }
    let (s, body) = request(router.clone(), "POST", "/api/auth/verify", None, Some(json!({ "challenge_id": pending_reg2_id, "code": pending_reg2_code }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "auth_restricted");

    // @nomi.build remains open.
    let (s, _) = request(router.clone(), "POST", "/api/auth/start", None, Some(json!({ "email": "team@nomi.build" }))).await;
    assert_eq!(s, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn google_oauth_enforces_policy_without_blocking_link(pool: PgPool) {
    let server = MockServer::start().await;
    std::env::set_var("GOOGLE_CLIENT_ID", "client");
    std::env::set_var("GOOGLE_CLIENT_SECRET", "secret");
    std::env::set_var("GOOGLE_REDIRECT_URI", "http://app.test/connections/google/callback");
    std::env::set_var("GOOGLE_FAKE_BASE_URL", server.uri());

    let router = build_router(test_state(pool.clone(), EmailCodes::Off));
    let admin = make_admin_token(&router, &pool, "admin@nomi.build").await;

    let (s, _) = put_auth_access(&router, &admin, json!({ "disable_registration": "on", "disable_login": "on", "allowed_domains": "nomi.build" })).await;
    assert_eq!(s, StatusCode::OK);

    // Blocked new Google user creates zero user rows.
    let users_before: i64 = sqlx::query_scalar("SELECT count(*) FROM users").fetch_one(&pool).await.unwrap();
    mount_google(&server, "blocked-new", "g-out-1", "outsider@gmail.com").await;
    let (s, started) = request(router.clone(), "POST", "/api/auth/google/start", None, Some(json!({}))).await;
    assert_eq!(s, StatusCode::OK, "{started}");
    let (s, body) = request(router.clone(), "POST", "/api/auth/google/callback", None, Some(json!({ "code": "blocked-new", "state": state_of(started["url"].as_str().unwrap()) }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{body}");
    let users_after: i64 = sqlx::query_scalar("SELECT count(*) FROM users").fetch_one(&pool).await.unwrap();
    assert_eq!(users_before, users_after, "blocked Google sign-in must not create a user");

    // Allowed @nomi.build new Google user succeeds.
    mount_google(&server, "allowed-staff", "g-staff-1", "staff@nomi.build").await;
    let (s, started) = request(router.clone(), "POST", "/api/auth/google/start", None, Some(json!({}))).await;
    assert_eq!(s, StatusCode::OK);
    let (s, body) = request(router.clone(), "POST", "/api/auth/google/callback", None, Some(json!({ "code": "allowed-staff", "state": state_of(started["url"].as_str().unwrap()) }))).await;
    assert_eq!(s, StatusCode::OK, "{body}");

    // Linking a non-nomi.build Google account while already signed in still succeeds.
    mount_google(&server, "link-personal", "g-link-1", "personal@gmail.com").await;
    let (s, started) = request(router.clone(), "POST", "/api/auth/google/link", Some(&admin), Some(json!({}))).await;
    assert_eq!(s, StatusCode::OK, "{started}");
    let (s, body) = request(router.clone(), "POST", "/api/auth/google/callback", None, Some(json!({ "code": "link-personal", "state": state_of(started["url"].as_str().unwrap()) }))).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["linked"], true);

    // Turning disable_registration off while keeping disable_login on blocks the returning linked user.
    let (s, _) = put_auth_access(&router, &admin, json!({ "disable_registration": "off", "disable_login": "on" })).await;
    assert_eq!(s, StatusCode::OK);
    let (s, started) = request(router.clone(), "POST", "/api/auth/google/start", None, Some(json!({}))).await;
    assert_eq!(s, StatusCode::OK);
    let (s, body) = request(router.clone(), "POST", "/api/auth/google/callback", None, Some(json!({ "code": "link-personal", "state": state_of(started["url"].as_str().unwrap()) }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{body}");

    // Spoofed domain is blocked when registration is off.
    let (s, _) = put_auth_access(&router, &admin, json!({ "disable_registration": "on", "disable_login": "off" })).await;
    assert_eq!(s, StatusCode::OK);
    mount_google(&server, "spoof", "g-spoof-1", "user@evil-nomi.build").await;
    let (s, started) = request(router.clone(), "POST", "/api/auth/google/start", None, Some(json!({}))).await;
    assert_eq!(s, StatusCode::OK);
    let (s, body) = request(router.clone(), "POST", "/api/auth/google/callback", None, Some(json!({ "code": "spoof", "state": state_of(started["url"].as_str().unwrap()) }))).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{body}");
}

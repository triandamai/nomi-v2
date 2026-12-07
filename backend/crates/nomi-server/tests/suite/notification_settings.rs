//! How each kind of notification reaches a person (Settings › Notifications): defaults per type,
//! what can't be switched off, the old email switches, and delivery honouring each channel.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use nomi_server::notification_settings::{self as settings, Category, Channel, SetError};
use nomi_server::notifications::{self, Kind, Notice};
use nomi_server::push::{DeviceTarget, PushError, PushMessage, PushSender};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

fn test_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        jwt_secret: "test-secret-do-not-use-in-prod".to_string(),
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

/// Records every push, so a test can see which notices were pushed (to whom, by title).
#[derive(Default)]
struct RecordingPush(Mutex<Vec<(Uuid, String)>>);

#[async_trait::async_trait]
impl PushSender for RecordingPush {
    async fn send(&self, device: &DeviceTarget, message: &PushMessage) -> Result<(), PushError> {
        self.0.lock().unwrap().push((device.id, message.title.clone()));
        Ok(())
    }
}

/// The process-wide push and mail doubles (each can only be set once).
fn doubles() -> (Arc<RecordingPush>, Arc<nomi_mail::MemoryMailer>) {
    static DOUBLES: OnceLock<(Arc<RecordingPush>, Arc<nomi_mail::MemoryMailer>)> = OnceLock::new();
    DOUBLES
        .get_or_init(|| {
            let push = Arc::new(RecordingPush::default());
            let mail = Arc::new(nomi_mail::MemoryMailer::default());
            nomi_server::push::init(push.clone());
            notifications::init_mailer(mail.clone());
            (push, mail)
        })
        .clone()
}

/// A person with a sign-in address and a phone; their id and the phone's device id.
async fn person(pool: &PgPool, email: &str) -> (Uuid, Uuid) {
    let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    sqlx::query("INSERT INTO web_credentials (user_id, email, password_hash) VALUES ($1, $2, 'x')").bind(user).bind(email).execute(pool).await.unwrap();
    let device: Uuid = sqlx::query_scalar("INSERT INTO devices (user_id, platform, push_token, app_version) VALUES ($1, 'android', 'token-' || $1::text, '1.0.0') RETURNING id").bind(user).fetch_one(pool).await.unwrap();
    (user, device)
}

fn notice(title: &str) -> Notice {
    Notice { kind: Kind::Deploy, title: title.into(), body: "body".into(), link: None }
}

async fn eventually(check: impl Fn() -> bool) -> bool {
    for _ in 0..40 {
        if check() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    false
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_type_starts_quiet_where_it_should(pool: PgPool) {
    let (ada, _) = person(&pool, "ada@example.com").await;
    let ch = |push, email, web| settings::Channels { push, email, web };
    assert_eq!(settings::channels_for(&pool, ada, Category::DeployFailures).await.unwrap(), ch(true, true, true));
    assert_eq!(settings::channels_for(&pool, ada, Category::DeployReady).await.unwrap(), ch(true, false, true), "a successful deploy isn't emailed");
    assert_eq!(settings::channels_for(&pool, ada, Category::AppHealth).await.unwrap(), ch(true, false, true));
    assert_eq!(settings::channels_for(&pool, ada, Category::Billing).await.unwrap(), ch(true, true, true));
    assert_eq!(settings::channels_for(&pool, ada, Category::ChatReplies).await.unwrap(), ch(true, false, false), "a push-only type");
    assert_eq!(settings::channels_for(&pool, ada, Category::News).await.unwrap(), ch(false, false, true), "news is opt-in");
    assert_eq!(Category::for_kind(Kind::Subscription), Category::Billing);
    assert_eq!(Category::for_kind(Kind::Deploy), Category::DeployFailures);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_switch_changes_one_channel_and_some_cant_change(pool: PgPool) {
    let (ada, _) = person(&pool, "ada@example.com").await;
    settings::set(&pool, ada, Category::DeployFailures, Channel::Email, false).await.unwrap();
    settings::set(&pool, ada, Category::DeployReady, Channel::Email, true).await.unwrap();
    assert!(!settings::channels_for(&pool, ada, Category::DeployFailures).await.unwrap().email);
    assert!(settings::channels_for(&pool, ada, Category::DeployFailures).await.unwrap().push, "the other channels stay");
    assert!(settings::channels_for(&pool, ada, Category::DeployReady).await.unwrap().email);
    assert!(matches!(settings::set(&pool, ada, Category::Billing, Channel::Email, false).await, Err(SetError::Locked)));
    assert!(matches!(settings::set(&pool, ada, Category::TeamAndAccount, Channel::Web, false).await, Err(SetError::Locked)));
    assert!(matches!(settings::set(&pool, ada, Category::ChatReplies, Channel::Email, true).await, Err(SetError::Unavailable)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn reminders_and_news_keep_their_own_switches(pool: PgPool) {
    let (ada, _) = person(&pool, "ada@example.com").await;
    settings::set(&pool, ada, Category::Reminders, Channel::Push, false).await.unwrap();
    let push_reminders: bool = sqlx::query_scalar("SELECT push_reminders FROM user_preferences WHERE user_id = $1").bind(ada).fetch_one(&pool).await.unwrap();
    assert!(!push_reminders, "the reminders worker reads this");
    settings::set(&pool, ada, Category::News, Channel::Email, true).await.unwrap();
    let promos: bool = sqlx::query_scalar("SELECT email_promos FROM user_preferences WHERE user_id = $1").bind(ada).fetch_one(&pool).await.unwrap();
    assert!(promos, "unsubscribe links switch this off");
    assert!(settings::channels_for(&pool, ada, Category::News).await.unwrap().email);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_old_all_emails_switch_still_holds_for_types_not_set_since(pool: PgPool) {
    let (ada, _) = person(&pool, "ada@example.com").await;
    sqlx::query("INSERT INTO user_preferences (user_id, email_account) VALUES ($1, false)").bind(ada).execute(&pool).await.unwrap();
    assert!(!settings::channels_for(&pool, ada, Category::DeployFailures).await.unwrap().email, "they had turned account email off");
    assert!(settings::channels_for(&pool, ada, Category::Billing).await.unwrap().email, "billing email can't be turned off");
    settings::set(&pool, ada, Category::DeployFailures, Channel::Email, true).await.unwrap();
    assert!(settings::channels_for(&pool, ada, Category::DeployFailures).await.unwrap().email, "a choice made here wins");
}

#[sqlx::test(migrations = "../../migrations")]
async fn delivery_follows_each_channel(pool: PgPool) {
    let (push, mail) = doubles();
    let (ada, phone) = person(&pool, "ada-delivery@example.com").await;
    let pushed = |title: &str| push.0.lock().unwrap().iter().any(|(d, t)| *d == phone && t == title);
    let emailed = |subject: &str| mail.sent().iter().any(|e| e.to == "ada-delivery@example.com" && e.subject == subject);
    let rows = |title: &'static str| { let pool = pool.clone(); async move { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM notifications WHERE title = $1").bind(title).fetch_one(&pool).await.unwrap() } };

    // A successful deploy: push and inbox, no email.
    notifications::send_as(&pool, ada, notice("Shop is live"), Category::DeployReady).await.unwrap();
    assert!(eventually(|| pushed("Shop is live")).await);
    assert_eq!(rows("Shop is live").await, 1);
    let category: Option<String> = sqlx::query_scalar("SELECT category FROM notifications WHERE title = 'Shop is live'").fetch_one(&pool).await.unwrap();
    assert_eq!(category.as_deref(), Some("deploy_ready"));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!emailed("Shop is live"));

    // A failure: all three.
    notifications::send_as(&pool, ada, notice("Shop failed"), Category::DeployFailures).await.unwrap();
    assert!(eventually(|| emailed("Shop failed")).await);
    assert!(eventually(|| pushed("Shop failed")).await);

    // Push and web off: only the email goes.
    settings::set(&pool, ada, Category::DeployFailures, Channel::Push, false).await.unwrap();
    settings::set(&pool, ada, Category::DeployFailures, Channel::Web, false).await.unwrap();
    notifications::send_as(&pool, ada, notice("Shop failed again"), Category::DeployFailures).await.unwrap();
    assert!(eventually(|| emailed("Shop failed again")).await);
    assert_eq!(rows("Shop failed again").await, 0, "not in the inbox");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!pushed("Shop failed again"));
}

async fn call(router: axum::Router, method: &str, uri: &str, body: Value, token: &str) -> (StatusCode, Value) {
    let request = Request::builder().method(method).uri(uri).header("content-type", "application/json").header("authorization", format!("Bearer {token}")).body(Body::from(body.to_string())).unwrap();
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::Null) })
}

async fn signed_in(router: axum::Router) -> String {
    let register = json!({ "email": "bob@example.com", "password": "correct-password", "org": { "mode": "create", "name": "Acme" } });
    call(router.clone(), "POST", "/api/auth/register", register, "").await;
    let (_, login) = call(router, "POST", "/api/auth/login", json!({ "email": "bob@example.com", "password": "correct-password" }), "").await;
    login["access_token"].as_str().unwrap().to_string()
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_settings_page_reads_and_changes_them(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = signed_in(router.clone()).await;
    let (status, page) = call(router.clone(), "GET", "/api/notifications/settings", Value::Null, &token).await;
    assert_eq!(status, StatusCode::OK);
    let groups: Vec<&str> = page["groups"].as_array().unwrap().iter().map(|g| g["key"].as_str().unwrap()).collect();
    assert_eq!(groups, ["projects", "account", "crew", "news"]);
    let ready = &page["groups"][0]["types"][1];
    assert_eq!(ready, &json!({ "key": "deploy_ready", "push": true, "email": false, "web": true, "locked": [], "channels": ["push", "email", "web"] }));
    let billing = &page["groups"][1]["types"][0];
    assert_eq!((billing["key"].as_str(), billing["locked"].clone()), (Some("billing"), json!(["email", "web"])));
    assert_eq!(page["groups"][2]["types"][0]["channels"], json!(["push"]));

    let (status, _) = call(router.clone(), "PUT", "/api/notifications/settings", json!({ "category": "deploy_ready", "channel": "email", "enabled": true }), &token).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, page) = call(router.clone(), "GET", "/api/notifications/settings", Value::Null, &token).await;
    assert_eq!(page["groups"][0]["types"][1]["email"], true);
    for (body, want) in [
        (json!({ "category": "billing", "channel": "email", "enabled": false }), StatusCode::CONFLICT),
        (json!({ "category": "chat_replies", "channel": "web", "enabled": true }), StatusCode::BAD_REQUEST),
        (json!({ "category": "nope", "channel": "email", "enabled": true }), StatusCode::BAD_REQUEST),
    ] {
        assert_eq!(call(router.clone(), "PUT", "/api/notifications/settings", body.clone(), &token).await.0, want, "{body}");
    }
    let (status, _) = call(router, "GET", "/api/notifications/settings", Value::Null, "").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_old_email_switch_turns_every_type_email_off_and_on(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = signed_in(router.clone()).await;
    call(router.clone(), "PUT", "/api/notifications/settings", json!({ "category": "deploy_ready", "channel": "email", "enabled": true }), &token).await;
    let (status, prefs) = call(router.clone(), "PUT", "/api/notifications/preferences", json!({ "email_account": false, "email_promos": false }), &token).await;
    assert_eq!((status, prefs), (StatusCode::OK, json!({ "email_account": false, "email_promos": false })));
    let (_, page) = call(router.clone(), "GET", "/api/notifications/settings", Value::Null, &token).await;
    let email_of = |g: usize, t: usize| page["groups"][g]["types"][t]["email"].clone();
    assert_eq!((email_of(0, 0), email_of(0, 1)), (json!(false), json!(false)), "the old switch clears choices made per type");
    assert_eq!(email_of(1, 0), json!(true), "billing stays");
}

//! Closing an account can be undone for 30 days: closing signs out everywhere and stops
//! everything that acts for the person, but keeps their content; signing in again (by password,
//! emailed code, or registering again with the address) restores it. After 30 days a closed
//! account can't sign in, its address is free again, and the hourly erasure removes it.

/// The server tests' shared helpers.
#[path = "../../nomi-server/tests/support/mod.rs"]
mod support;

use std::sync::Arc;

use axum::http::StatusCode;
use chrono::Utc;
use nomi_mail::MemoryMailer;
use nomi_server::notifications::{self, Audience, Kind, Notice};
use nomi_server::sign_in_codes::EmailCodes;
use nomi_storage::blob::BlobStore;
use nomi_storage::ProjectStore;
use nomi_worker::account_erasure::{self as erasure, Stores};
use serde_json::{json, Value};
use sqlx::PgPool;
use support::{App, Person};
use uuid::Uuid;

const PASSWORD: &str = "correct-password";
const EMBEDDING_DIMENSIONS: usize = 1536;

fn with_mailer(pool: &PgPool) -> (App, Arc<MemoryMailer>) {
    let mailer = Arc::new(MemoryMailer::default());
    let mut state = support::state(pool.clone());
    state.email_codes = EmailCodes::Required(mailer.clone());
    (App::with_state(pool.clone(), state), mailer)
}

fn code_sent_to(mailer: &MemoryMailer, to: &str) -> String {
    let email = mailer.last_to(to).expect("an email was sent");
    email.subject.rsplit(' ').next().unwrap().to_string()
}

async fn org_of(pool: &PgPool, person: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT org_id FROM memberships WHERE user_id = $1 ORDER BY created_at LIMIT 1").bind(person).fetch_one(pool).await.unwrap()
}

async fn scalar_bool(pool: &PgPool, sql: &str, id: Uuid) -> bool {
    sqlx::query_scalar(sql).bind(id).fetch_one(pool).await.unwrap_or_else(|e| panic!("{sql}: {e}"))
}

/// Closes the account with its password, then moves the closing `days_ago` into the past.
async fn close(app: &App, person: &Person, days_ago: i32) {
    let (status, body) = app.send("DELETE", "/api/account", person, json!({ "password": PASSWORD })).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    sqlx::query("UPDATE users SET deleted_at = now() - make_interval(days => $2) WHERE id = $1").bind(person.id).bind(days_ago).execute(&app.pool).await.unwrap();
}

async fn login(app: &App, email: &str, password: &str) -> (StatusCode, Value) {
    app.call("POST", "/api/auth/login", None, Some(json!({ "email": email, "password": password }))).await
}

/// What a person leaves behind that must survive the grace: a memory, a reminder and a
/// scheduled job that are due, a shared chat link, a phone and a browser for pushes.
struct Kept {
    share_token: String,
}

async fn keep_things(pool: &PgPool, person: Uuid) -> Kept {
    let org = org_of(pool, person).await;
    let session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id) VALUES ($1, 'web', $2, $3) RETURNING id")
        .bind(org)
        .bind(Uuid::new_v4().to_string())
        .bind(person)
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO messages (session_id, content) VALUES ($1, 'Rencana belanja bulanan')").bind(session).execute(pool).await.unwrap();
    let vector = format!("[{}]", vec!["0"; EMBEDDING_DIMENSIONS].join(","));
    sqlx::query("INSERT INTO memory_items (user_id, content, embedding) VALUES ($1, 'Suka kopi tubruk', $2::vector)").bind(person).bind(&vector).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO reminders (user_id, session_id, title, due_at) VALUES ($1, $2, 'Bayar listrik', now() - interval '1 minute')")
        .bind(person)
        .bind(session)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO scheduled_jobs (session_id, user_id, created_by_agent_type, target_agent_type, label, prompt, run_at) \
         VALUES ($1, $2, 'reminders', 'chitchat', 'Ringkasan pagi', 'ringkas', now() - interval '1 minute')",
    )
    .bind(session)
    .bind(person)
    .execute(pool)
    .await
    .unwrap();
    let share_token = format!("share-{}", Uuid::new_v4());
    sqlx::query("INSERT INTO chat_shares (token, session_id, created_by, scope) VALUES ($1, $2, $3, 'chat')").bind(&share_token).bind(session).bind(person).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO devices (user_id, platform, app_version, push_token) VALUES ($1, 'android', '1.0.0', 'fcm-token')").bind(person).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO web_push_subscriptions (user_id, endpoint, p256dh, auth) VALUES ($1, 'https://push.example.test/b', 'k', 'a')").bind(person).execute(pool).await.unwrap();
    // A paid plan whose period ends tomorrow: the renewal would be invoiced.
    sqlx::query("UPDATE plans SET price_idr = 249000 WHERE slug = 'pro'").execute(pool).await.unwrap();
    sqlx::query(
        "INSERT INTO user_subscriptions (user_id, plan_id, paid_until, term_months) SELECT $1, id, now() + interval '1 day', 1 FROM plans WHERE slug = 'pro' \
         ON CONFLICT (user_id) DO UPDATE SET plan_id = EXCLUDED.plan_id, paid_until = EXCLUDED.paid_until, term_months = 1",
    )
    .bind(person)
    .execute(pool)
    .await
    .unwrap();
    Kept { share_token }
}

#[sqlx::test(migrations = "../../migrations")]
async fn closing_keeps_the_content_but_stops_everything_acting_for_the_person(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi.santoso@example.co.id").await;
    let siti = app.person("siti.rahma@example.co.id").await;
    let kept = keep_things(&pool, budi.id).await;
    let (_, signed_in) = login(&app, &budi.email, PASSWORD).await;
    let (status, _) = app.call("GET", &format!("/api/shared/{}", kept.share_token), None, None).await;
    assert_eq!(status, StatusCode::OK, "the link works while the account is open");
    let candidates = nomi_usage::billing::renewal_candidates(&pool, Utc::now(), &nomi_usage::billing::config().await).await.unwrap();
    assert!(candidates.iter().any(|c| c.user_id == budi.id));

    close(&app, &budi, 0).await;

    // Content and sign-in methods are kept for the grace.
    for (sql, what) in [
        ("SELECT EXISTS (SELECT 1 FROM web_credentials WHERE user_id = $1)", "the password"),
        ("SELECT EXISTS (SELECT 1 FROM memory_items WHERE user_id = $1)", "memories"),
        ("SELECT EXISTS (SELECT 1 FROM reminders WHERE user_id = $1 AND status = 'active')", "reminders"),
        ("SELECT EXISTS (SELECT 1 FROM scheduled_jobs WHERE user_id = $1 AND status = 'active')", "scheduled jobs"),
        ("SELECT EXISTS (SELECT 1 FROM chat_shares WHERE created_by = $1 AND revoked_at IS NULL)", "share links"),
        ("SELECT EXISTS (SELECT 1 FROM messages m JOIN sessions s ON s.id = m.session_id WHERE s.user_id = $1)", "chats"),
    ] {
        assert!(scalar_bool(&pool, sql, budi.id).await, "{what} are kept while the account can be restored");
    }
    // Pushes have nowhere to go, and every sign-in ended.
    assert!(!scalar_bool(&pool, "SELECT EXISTS (SELECT 1 FROM devices WHERE user_id = $1)", budi.id).await);
    assert!(!scalar_bool(&pool, "SELECT EXISTS (SELECT 1 FROM web_push_subscriptions WHERE user_id = $1)", budi.id).await);
    let (status, _) = app.call("POST", "/api/auth/refresh", None, Some(json!({ "refresh_token": signed_in["refresh_token"] }))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Nothing acts for a closed account: reminders and jobs hold, links stop, no email, no renewal.
    let fired = nomi_agent_reminders::fire_due(&pool, 50).await.unwrap();
    assert!(fired.iter().all(|f| f.user_id != budi.id), "a closed account's reminder doesn't fire");
    assert!(nomi_worker::scheduler_worker::claim_next(&pool).await.unwrap().is_none(), "a closed account's job doesn't run");
    let (status, _) = app.call("GET", &format!("/api/shared/{}", kept.share_token), None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a closed account's links stop working");
    assert!(notifications::email_target(&pool, budi.id, Kind::Account).await.is_none(), "no email goes to a closed account");
    assert!(notifications::email_target(&pool, siti.id, Kind::Account).await.is_some());
    let candidates = nomi_usage::billing::renewal_candidates(&pool, Utc::now(), &nomi_usage::billing::config().await).await.unwrap();
    assert!(candidates.iter().all(|c| c.user_id != budi.id), "a closed account isn't invoiced");
    let notice = Notice { kind: Kind::Promo, title: "Promo".into(), body: "Diskon".into(), link: None };
    let (_, reached) = notifications::broadcast(&pool, notice, Audience::Everyone, siti.id).await.unwrap();
    assert_eq!(reached, 1, "a broadcast skips closed accounts");
}

#[sqlx::test(migrations = "../../migrations")]
async fn signing_in_with_the_password_within_30_days_restores_the_account(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@example.co.id").await;
    let siti = app.person("siti@example.co.id").await;
    let own_org = org_of(&pool, budi.id).await;
    let shared = org_of(&pool, siti.id).await;
    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'member', 'active')").bind(shared).bind(budi.id).execute(&pool).await.unwrap();
    let kept = keep_things(&pool, budi.id).await;
    close(&app, &budi, 29).await;
    assert!(scalar_bool(&pool, "SELECT deleted_at IS NOT NULL AND closed_with_account IS NOT NULL FROM organizations WHERE id = $1", own_org).await);
    assert!(scalar_bool(&pool, "SELECT deleted_at IS NULL FROM organizations WHERE id = $1", shared).await, "Siti's workspace stays open");

    let (status, body) = login(&app, &budi.email, PASSWORD).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["restored"], true);
    assert!(body["access_token"].is_string());
    assert!(scalar_bool(&pool, "SELECT deleted_at IS NULL FROM users WHERE id = $1", budi.id).await);
    assert!(scalar_bool(&pool, "SELECT deleted_at IS NULL AND closed_with_account IS NULL FROM organizations WHERE id = $1", own_org).await, "his workspace reopens");
    let active: i64 = sqlx::query_scalar("SELECT count(*) FROM memberships WHERE user_id = $1 AND status = 'active'").bind(budi.id).fetch_one(&pool).await.unwrap();
    assert_eq!(active, 2, "both workspaces have him back");
    assert!(scalar_bool(&pool, "SELECT EXISTS (SELECT 1 FROM memory_items WHERE user_id = $1)", budi.id).await);
    // What was held resumes.
    let fired = nomi_agent_reminders::fire_due(&pool, 50).await.unwrap();
    assert!(fired.iter().any(|f| f.user_id == budi.id));
    let (status, _) = app.call("GET", &format!("/api/shared/{}", kept.share_token), None, None).await;
    assert_eq!(status, StatusCode::OK);

    // A plain sign-in afterwards says nothing about restoring.
    let (status, body) = login(&app, &budi.email, PASSWORD).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.get("restored").is_none(), "{body}");
    // The wrong password still restores nothing.
    close(&app, &Person { token: body["access_token"].as_str().unwrap().into(), ..budi }, 1).await;
    let (status, _) = login(&app, "budi@example.co.id", "wrong-password").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_emailed_code_sign_in_within_30_days_restores_the_account(pool: PgPool) {
    let (codes, mailer) = with_mailer(&pool);
    let app = App::new(pool.clone());
    let budi = app.person("budi@example.co.id").await;
    close(&app, &budi, 10).await;

    let (status, started) = codes.call("POST", "/api/auth/start", None, Some(json!({ "email": budi.email }))).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    assert_eq!(started["verification"]["purpose"], "login");
    let code = code_sent_to(&mailer, &budi.email);
    let (status, verified) = codes
        .call("POST", "/api/auth/verify", None, Some(json!({ "challenge_id": started["verification"]["challenge_id"], "code": code })))
        .await;
    assert_eq!(status, StatusCode::OK, "{verified}");
    assert_eq!((verified["restored"].clone(), verified["is_new"].clone()), (json!(true), json!(false)));
    assert!(scalar_bool(&pool, "SELECT deleted_at IS NULL FROM users WHERE id = $1", budi.id).await);
}

#[sqlx::test(migrations = "../../migrations")]
async fn registering_again_within_30_days_restores_the_account(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@example.co.id").await;
    close(&app, &budi, 3).await;
    let register = |password: &'static str| json!({ "email": "budi@example.co.id", "password": password, "org": { "mode": "create", "name": "Warung" } });

    // Without proof of the address, the account isn't anyone's to take.
    let (status, _) = app.call("POST", "/api/auth/register", None, Some(register("another-password"))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(scalar_bool(&pool, "SELECT deleted_at IS NOT NULL FROM users WHERE id = $1", budi.id).await);
    // Its own password brings it back.
    let (status, body) = app.call("POST", "/api/auth/register", None, Some(register(PASSWORD))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["restored"], true);
    assert!(scalar_bool(&pool, "SELECT deleted_at IS NULL FROM users WHERE id = $1", budi.id).await);
    let accounts: i64 = sqlx::query_scalar("SELECT count(*) FROM web_credentials WHERE email = 'budi@example.co.id'").fetch_one(&pool).await.unwrap();
    assert_eq!(accounts, 1, "no second account");

    // With emailed codes on, registering sends a sign-in code to the address, which restores it.
    let budi = app.login("budi@example.co.id").await;
    close(&app, &budi, 3).await;
    let (codes, mailer) = with_mailer(&pool);
    let (status, started) = codes.call("POST", "/api/auth/register", None, Some(register("whatever-password"))).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    assert_eq!(started["verification"]["purpose"], "login");
    let code = code_sent_to(&mailer, "budi@example.co.id");
    let (status, verified) = codes
        .call("POST", "/api/auth/verify", None, Some(json!({ "challenge_id": started["verification"]["challenge_id"], "code": code })))
        .await;
    assert_eq!(status, StatusCode::OK, "{verified}");
    assert_eq!(verified["restored"], true);
}

#[sqlx::test(migrations = "../../migrations")]
async fn after_30_days_the_account_cant_sign_in_and_the_address_is_free(pool: PgPool) {
    let (codes, mailer) = with_mailer(&pool);
    let app = App::new(pool.clone());
    let budi = app.person("budi@example.co.id").await;
    let ani = app.person("ani@example.co.id").await;
    keep_things(&pool, budi.id).await;
    close(&app, &budi, 31).await;
    close(&app, &ani, 31).await;

    let (status, _) = login(&app, &budi.email, PASSWORD).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "past the grace the account is gone");
    assert!(scalar_bool(&pool, "SELECT deleted_at IS NOT NULL FROM users WHERE id = $1", budi.id).await);

    // The address makes a new account, by email code ...
    let (status, started) = codes.call("POST", "/api/auth/start", None, Some(json!({ "email": budi.email }))).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let code = code_sent_to(&mailer, &budi.email);
    let (status, verified) = codes
        .call("POST", "/api/auth/verify", None, Some(json!({ "challenge_id": started["verification"]["challenge_id"], "code": code })))
        .await;
    assert_eq!(status, StatusCode::OK, "{verified}");
    assert_eq!(verified["is_new"], true);
    assert!(verified.get("restored").is_none());
    let fresh: Uuid = sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1").bind(&budi.email).fetch_one(&pool).await.unwrap();
    assert_ne!(fresh, budi.id);
    // ... or by registering.
    let again = app.person("ani@example.co.id").await;
    assert_ne!(again.id, ani.id);

    // The hourly erasure removes what's left of the old accounts.
    let root = std::env::temp_dir().join(format!("nomi-grace-{}", Uuid::new_v4()));
    let stores = Stores { blobs: BlobStore::Disk(root.join("b")), projects: ProjectStore::at(root.join("p")), http: reqwest::Client::new(), shipyard: None };
    let summary = erasure::run_once(&pool, &stores, Utc::now()).await.unwrap();
    assert_eq!(summary.erased, 2);
    for old in [budi.id, ani.id] {
        assert!(scalar_bool(&pool, "SELECT erased_at IS NOT NULL FROM users WHERE id = $1", old).await);
        assert!(!scalar_bool(&pool, "SELECT EXISTS (SELECT 1 FROM memory_items WHERE user_id = $1)", old).await);
    }
    assert!(scalar_bool(&pool, "SELECT deleted_at IS NULL AND erased_at IS NULL FROM users WHERE id = $1", fresh).await);
}

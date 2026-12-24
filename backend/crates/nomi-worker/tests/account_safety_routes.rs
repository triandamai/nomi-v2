#[path = "../../nomi-server/tests/support/mod.rs"]
mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use nomi_mail::{Email, MemoryMailer};
use nomi_server::data_export;
use nomi_server::sign_in_codes::EmailCodes;
use nomi_storage::blob::BlobStore;
use nomi_worker::account_erasure::{Fate, CLASSIFICATION};
use serde_json::{json, Value};
use sqlx::PgPool;
use support::{App, Person};
use uuid::Uuid;

const PASSWORD: &str = "correct-password";

fn with_mailer(pool: &PgPool) -> (App, Arc<MemoryMailer>) {
    let mailer = Arc::new(MemoryMailer::default());
    let mut state = support::state(pool.clone());
    state.email_codes = EmailCodes::Required(mailer.clone());
    (App::with_state(pool.clone(), state), mailer)
}

fn code_in(email: &Email) -> String {
    email.subject.rsplit(' ').next().unwrap().to_string()
}

async fn email_about(mailer: &MemoryMailer, to: &str, subject: &str) -> Email {
    for _ in 0..100 {
        if let Some(email) = mailer.sent().into_iter().find(|e| e.to == to && e.subject == subject) {
            return email;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let sent: Vec<(String, String)> = mailer.sent().into_iter().map(|e| (e.to, e.subject)).collect();
    panic!("no email {subject:?} to {to}; sent: {sent:?}");
}

async fn sign_in_on(app: &App, email: &str, device: Option<Uuid>) -> String {
    let mut request = Request::builder().method("POST").uri("/api/auth/login").header("content-type", "application/json");
    if let Some(device) = device {
        request = request.header("x-device-id", device.to_string());
    }
    let body = json!({ "email": email, "password": PASSWORD }).to_string();
    let (status, _, bytes) = app.raw(request.body(Body::from(body)).unwrap()).await;
    assert_eq!(status, StatusCode::OK);
    serde_json::from_slice::<Value>(&bytes).unwrap()["refresh_token"].as_str().unwrap().to_string()
}

async fn still_signed_in(app: &App, refresh_token: &str) -> bool {
    let (status, _) = app.call("POST", "/api/auth/refresh", None, Some(json!({ "refresh_token": refresh_token }))).await;
    status == StatusCode::OK
}

async fn device(app: &App, who: &Person, name: &str) -> Uuid {
    let id = Uuid::new_v4();
    let (status, body) = app
        .send("POST", "/api/devices", who, json!({ "device_id": id, "platform": "web", "name": name, "app_version": "1" }))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    id
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_wrong_password_cant_start_an_email_change(pool: PgPool) {
    let ana = App::new(pool.clone()).person("ana@acme.test").await;
    let (codes, mailer) = with_mailer(&pool);

    let (status, body) = codes
        .send("POST", "/api/account/email", &ana, json!({ "email": "ana.new@example.com", "password": "not-hers" }))
        .await;
    assert_eq!((status, body["error"].clone()), (StatusCode::FORBIDDEN, json!("wrong_password")));
    assert!(mailer.sent().is_empty(), "no code goes out");

    let (status, body) = codes
        .send("POST", "/api/account/email", &ana, json!({ "email": "ana.new@example.com", "password": PASSWORD }))
        .await;
    assert_eq!((status, body["purpose"].clone()), (StatusCode::OK, json!("change_email")), "{body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_code_sent_to_the_current_address_starts_an_email_change(pool: PgPool) {
    let app = App::new(pool.clone());
    let ana = app.person("ana@acme.test").await;
    let budi = app.person("budi@acme.test").await;
    let (codes, mailer) = with_mailer(&pool);

    let (status, asked) = codes.call("POST", "/api/account/confirm/code", Some(&ana.token), None).await;
    assert_eq!((status, asked["purpose"].clone()), (StatusCode::OK, json!("confirm_identity")), "{asked}");
    let email = mailer.last_to("ana@acme.test").expect("the code goes to the current address");
    let proof = |code: &str| json!({ "email": "ana.new@example.com", "challenge_id": asked["challenge_id"], "code": code });

    let (status, body) = codes.send("POST", "/api/account/email", &ana, proof("000000")).await;
    assert_eq!((status, body["error"].clone()), (StatusCode::BAD_REQUEST, json!("wrong_code")));
    let mut taken = proof(&code_in(&email));
    taken["email"] = json!("budi@acme.test");
    let (status, _) = codes.send("POST", "/api/account/email", &ana, taken).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = codes.send("POST", "/api/account/email", &budi, proof(&code_in(&email))).await;
    assert_eq!(status, StatusCode::GONE, "someone else's code");

    let (status, body) = codes.send("POST", "/api/account/email", &ana, proof(&code_in(&email))).await;
    assert_eq!(status, StatusCode::OK, "a taken address didn't use the code up: {body}");
    assert!(mailer.last_to("ana.new@example.com").is_some());
    let (status, _) = codes.send("POST", "/api/account/email", &ana, proof(&code_in(&email))).await;
    assert_eq!(status, StatusCode::GONE, "it works once");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_code_to_confirm_its_you_neither_signs_in_nor_closes_the_account(pool: PgPool) {
    let ana = App::new(pool.clone()).person("ana@acme.test").await;
    let (codes, mailer) = with_mailer(&pool);
    let (_, asked) = codes.call("POST", "/api/account/confirm/code", Some(&ana.token), None).await;
    let proof = json!({ "challenge_id": asked["challenge_id"], "code": code_in(&mailer.last_to("ana@acme.test").unwrap()) });

    let (status, _) = codes.call("POST", "/api/auth/verify", None, Some(proof.clone())).await;
    assert_eq!(status, StatusCode::GONE);
    let (status, _) = codes.send("DELETE", "/api/account", &ana, proof).await;
    assert_eq!(status, StatusCode::GONE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_old_address_hears_that_the_email_changed(pool: PgPool) {
    let ana = App::new(pool.clone()).person("ana@acme.test").await;
    let (codes, mailer) = with_mailer(&pool);
    let (_, asked) = codes
        .send("POST", "/api/account/email", &ana, json!({ "email": "ana.new@example.com", "password": PASSWORD }))
        .await;
    let code = code_in(&mailer.last_to("ana.new@example.com").unwrap());
    assert!(mailer.last_to("ana@acme.test").is_none(), "nothing has changed yet");
    let (status, _) = codes
        .send("POST", "/api/account/email/verify", &ana, json!({ "challenge_id": asked["challenge_id"], "code": code }))
        .await;
    assert_eq!(status, StatusCode::OK);

    let told = email_about(&mailer, "ana@acme.test", "Your Nomi email was changed").await;
    assert!(told.text.contains("a******@example.com"), "{}", told.text);
    assert!(!told.text.contains("ana.new@example.com"), "the new address stays masked");
    assert!(told.text.contains("legal@nomi.build"), "says who to write to: {}", told.text);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_changed_password_is_told_by_email_in_the_persons_language(pool: PgPool) {
    let ana = App::new(pool.clone()).person("ana@acme.test").await;
    let (codes, mailer) = with_mailer(&pool);
    let (status, _) = codes.send("PUT", "/api/preferences", &ana, json!({ "language": "id" })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = codes
        .send("PUT", "/api/auth/password", &ana, json!({ "current_password": "not-hers", "new_password": "another-password" }))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = codes
        .send("PUT", "/api/auth/password", &ana, json!({ "current_password": PASSWORD, "new_password": "another-password" }))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    email_about(&mailer, "ana@acme.test", "Kata sandi Nomi kamu sudah diganti").await;
    assert_eq!(mailer.sent().len(), 1, "the refused try sends nothing");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_first_password_can_be_confirmed_with_a_code(pool: PgPool) {
    let ana = App::new(pool.clone()).person("ana@acme.test").await;
    sqlx::query("UPDATE web_credentials SET password_login = false WHERE user_id = $1").bind(ana.id).execute(&pool).await.unwrap();
    let (codes, mailer) = with_mailer(&pool);
    let (_, asked) = codes.call("POST", "/api/account/confirm/code", Some(&ana.token), None).await;
    let code = code_in(&mailer.last_to("ana@acme.test").unwrap());
    let set = |code: &str, password: &str| json!({ "new_password": password, "challenge_id": asked["challenge_id"], "code": code });
    let has_password = || async {
        sqlx::query_scalar::<_, bool>("SELECT password_login FROM web_credentials WHERE user_id = $1").bind(ana.id).fetch_one(&pool).await.unwrap()
    };

    let (status, body) = codes.send("PUT", "/api/auth/password", &ana, set("000000", "another-password")).await;
    assert_eq!((status, body["error"].clone()), (StatusCode::BAD_REQUEST, json!("wrong_code")));
    assert!(!has_password().await);
    let (status, body) = codes.send("PUT", "/api/auth/password", &ana, set(&code, "short")).await;
    assert_eq!((status, body["error"].clone()), (StatusCode::BAD_REQUEST, json!("too_short")));
    let (status, body) = codes.send("PUT", "/api/auth/password", &ana, set(&code, "another-password")).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "a short password didn't use the code up: {body}");
    assert!(has_password().await);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_password_reset_by_link_is_told_too(pool: PgPool) {
    let app = App::new(pool.clone());
    app.person("ana@acme.test").await;
    let (codes, mailer) = with_mailer(&pool);
    let started = nomi_auth::password_reset::start(&pool, "ana@acme.test").await.unwrap().unwrap();
    let (status, _) = codes
        .call("POST", "/api/auth/reset", None, Some(json!({ "token": started.token, "password": "another-password" })))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    email_about(&mailer, "ana@acme.test", "Your Nomi password was changed").await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn closing_the_account_is_told_with_the_last_day_to_come_back(pool: PgPool) {
    let ana = App::new(pool.clone()).person("ana@acme.test").await;
    let (codes, mailer) = with_mailer(&pool);
    let (status, _) = codes.send("PUT", "/api/preferences", &ana, json!({ "timezone": "Pacific/Kiritimati" })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = codes.send("DELETE", "/api/account", &ana, json!({ "password": PASSWORD })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let told = email_about(&mailer, "ana@acme.test", "Your Nomi account is closed").await;
    let last_day: chrono::NaiveDate =
        sqlx::query_scalar("SELECT ((deleted_at + interval '30 days') AT TIME ZONE 'Pacific/Kiritimati')::date FROM users WHERE id = $1")
            .bind(ana.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let last_day = nomi_server::waitlist::short_date(last_day, nomi_i18n::Locale::En);
    assert!(told.text.contains(&last_day), "{last_day} in {}", told.text);
}

#[sqlx::test(migrations = "../../migrations")]
async fn signing_out_the_others_ends_every_sign_in_but_this_one(pool: PgPool) {
    let app = App::new(pool.clone());
    let ana = app.person("ana@acme.test").await;
    app.person("budi@acme.test").await;
    let (laptop, phone) = (device(&app, &ana, "Chrome").await, device(&app, &ana, "Safari").await);
    let here = sign_in_on(&app, "ana@acme.test", Some(laptop)).await;
    let listed = sign_in_on(&app, "ana@acme.test", Some(phone)).await;
    let unlisted = sign_in_on(&app, "ana@acme.test", None).await;
    let budis = sign_in_on(&app, "budi@acme.test", None).await;
    sqlx::query("INSERT INTO web_push_subscriptions (user_id, endpoint, p256dh, auth) VALUES ($1, 'https://push.test/1', 'k', 'a')")
        .bind(ana.id)
        .execute(&pool)
        .await
        .unwrap();

    let (status, body) = app.send("POST", "/api/auth/sign-out-others", &ana, json!({ "refresh_token": here })).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    assert!(still_signed_in(&app, &here).await);
    assert!(!still_signed_in(&app, &listed).await);
    assert!(!still_signed_in(&app, &unlisted).await, "a sign-in no device was noted for ends too");
    assert!(still_signed_in(&app, &budis).await);
    let (_, devices) = app.get("/api/devices", &ana).await;
    let left: Vec<&Value> = devices.as_array().unwrap().iter().map(|d| &d["id"]).collect();
    assert_eq!(left, [&json!(laptop)]);
    let pushes: i64 = sqlx::query_scalar("SELECT count(*) FROM web_push_subscriptions WHERE user_id = $1").bind(ana.id).fetch_one(&pool).await.unwrap();
    assert_eq!(pushes, 0, "a signed-out browser gets no more pushes");
}

#[sqlx::test(migrations = "../../migrations")]
async fn signing_out_the_others_needs_the_callers_own_live_sign_in(pool: PgPool) {
    let app = App::new(pool.clone());
    let ana = app.person("ana@acme.test").await;
    app.person("budi@acme.test").await;
    let anas = sign_in_on(&app, "ana@acme.test", None).await;
    let ended = sign_in_on(&app, "ana@acme.test", None).await;
    app.call("POST", "/api/auth/logout", None, Some(json!({ "refresh_token": ended }))).await;
    let budis = sign_in_on(&app, "budi@acme.test", None).await;

    for token in [budis.as_str(), ended.as_str(), "made-up"] {
        let (status, body) = app.send("POST", "/api/auth/sign-out-others", &ana, json!({ "refresh_token": token })).await;
        assert_eq!((status, body["error"].clone()), (StatusCode::BAD_REQUEST, json!("unknown_sign_in")));
    }
    assert!(still_signed_in(&app, &anas).await && still_signed_in(&app, &budis).await);
}

async fn routine(pool: &PgPool, who: &Person) -> Uuid {
    let session: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, channel, chat_id, user_id) SELECT org_id, 'web', gen_random_uuid()::text, user_id FROM memberships WHERE user_id = $1 RETURNING id",
    )
    .bind(who.id)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO scheduled_jobs (session_id, user_id, created_by_agent_type, target_agent_type, label, prompt, run_at) \
         VALUES ($1, $2, 'nomi', 'nomi', 'Ringkas komplain', 'Ringkas komplain pelanggan', now()) RETURNING id",
    )
    .bind(session)
    .bind(who.id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn exported(pool: &PgPool, who: &Person) -> BTreeMap<String, String> {
    let path = std::env::temp_dir().join(format!("nomi-account-safety-{}.zip", Uuid::new_v4()));
    std::env::set_var("ATTACHMENTS_DIR", std::env::temp_dir().join("nomi-account-safety-tests"));
    let blobs: BlobStore = nomi_storage::blob::attachment_store();
    data_export::build(pool, &blobs, &nomi_test_support::test_project_storage(), who.id, &path).await.unwrap();
    let mut archive = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
    let mut files = BTreeMap::new();
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        let mut text = String::new();
        if file.read_to_string(&mut text).is_ok() {
            files.insert(file.name().to_string(), text);
        }
    }
    std::fs::remove_file(&path).unwrap();
    files
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_export_holds_soras_taste_and_the_results_of_my_routines_only(pool: PgPool) {
    let app = App::new(pool.clone());
    let ana = app.person("ana@acme.test").await;
    let budi = app.person("budi@acme.test").await;
    for (who, taste, result) in [(&ana, "Ana suka warna hangat", "Tiga komplain baru"), (&budi, "Budi suka biru", "Stok kopi habis")] {
        sqlx::query("INSERT INTO design_memory_lessons (scope, user_id, lesson_kind, summary) VALUES ('user', $1, 'feedback_resolved', $2)")
            .bind(who.id)
            .bind(taste)
            .execute(&pool)
            .await
            .unwrap();
        let job = routine(&pool, who).await;
        sqlx::query("INSERT INTO routine_runs (job_id, trigger, status, summary) VALUES ($1, 'schedule', 'done', $2)")
            .bind(job)
            .bind(result)
            .execute(&pool)
            .await
            .unwrap();
    }

    let files = exported(&pool, &ana).await;
    assert!(files["memory/design-taste.json"].contains("Ana suka warna hangat"));
    assert!(files["reminders/routine-results.json"].contains("Tiga komplain baru"));
    let everything: String = files.into_values().collect();
    assert!(!everything.contains("Budi suka biru") && !everything.contains("Stok kopi habis"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_personal_table_is_exported_or_left_out_for_a_reason(pool: PgPool) {
    let exported = |table: &str| data_export::SECTIONS.iter().any(|s| s.table == table) || data_export::ADDED_WHOLE.contains(&table);
    let left_out = |table: &str| data_export::LEFT_OUT.iter().any(|l| l.table == table);

    let parents: Vec<String> =
        data_export::SECTIONS.iter().map(|s| s.table).chain(["sessions", "messages", "attachments"]).map(str::to_string).collect();
    let children: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT c.conrelid::regclass::text FROM pg_constraint c \
         WHERE c.contype = 'f' AND c.confrelid::regclass::text = ANY($1) \
           AND NOT EXISTS (SELECT 1 FROM pg_constraint u WHERE u.contype = 'f' AND u.confrelid = 'users'::regclass AND u.conrelid = c.conrelid) \
         ORDER BY 1",
    )
    .bind(&parents)
    .fetch_all(&pool)
    .await
    .unwrap();
    let personal = CLASSIFICATION.iter().filter(|c| c.fate == Fate::Erase).map(|c| c.table.to_string());
    let undecided: BTreeSet<String> = personal.chain(children).filter(|t| !exported(t) && !left_out(t)).collect();
    assert!(
        undecided.is_empty(),
        "these tables hold something about a person but \"Download my data\" neither includes them (data_export::SECTIONS) nor says why not (LEFT_OUT): {undecided:?}"
    );

    for l in data_export::LEFT_OUT {
        assert!(!exported(l.table), "{} is both exported and left out", l.table);
        assert!(!l.why.trim().is_empty(), "{} needs a reason", l.table);
    }
    let named = data_export::SECTIONS.iter().map(|s| s.table).chain(data_export::LEFT_OUT.iter().map(|l| l.table));
    for table in named {
        let found: bool = sqlx::query_scalar("SELECT to_regclass('public.' || $1) IS NOT NULL").bind(table).fetch_one(&pool).await.unwrap();
        assert!(found, "{table} doesn't exist");
    }
}

const SAFE: &[(&str, &str)] = &[
    ("chat_shares", "token"),
    ("mcp_servers", "oauth_token_endpoint"),
    ("mcp_servers", "token_expires_at"),
    ("user_preferences", "show_reply_tokens"),
    ("waitlist_entries", "referral_reward_tokens"),
];

#[sqlx::test(migrations = "../../migrations")]
async fn no_exported_column_holds_a_secret(pool: PgPool) {
    for section in data_export::SECTIONS {
        let columns: Vec<String> =
            sqlx::query_scalar("SELECT column_name::text FROM information_schema.columns WHERE table_schema = 'public' AND table_name = $1")
                .bind(section.table)
                .fetch_all(&pool)
                .await
                .unwrap();
        for hidden in section.hidden {
            assert!(columns.iter().any(|c| c == hidden), "{}.{hidden} doesn't exist", section.table);
        }
        let leaking: Vec<&String> = columns
            .iter()
            .filter(|c| !section.hidden.contains(&c.as_str()))
            .filter(|c| c.contains("token") || c.contains("secret") || c.contains("encrypted") || c.contains("_hash") || c.as_str() == "embedding")
            .filter(|c| !SAFE.contains(&(section.table, c.as_str())))
            .collect();
        assert!(leaking.is_empty(), "{} would export {leaking:?}", section.table);
    }
}

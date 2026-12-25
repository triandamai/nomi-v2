use crate::support::{self, App};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use nomi_mail::MemoryMailer;
use serde_json::{json, Value};
use sqlx::PgPool;

async fn join_from(app: &App, body: Value, address: &str) -> (StatusCode, Value) {
    let _ = support::dns();
    let request = Request::builder()
        .method("POST")
        .uri("/api/waitlist")
        .header("content-type", "application/json")
        .header("x-forwarded-for", address)
        .body(Body::from(body.to_string()))
        .unwrap();
    let (status, _, bytes) = app.raw(request).await;
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn join(app: &App, email: &str) -> StatusCode {
    join_from(app, json!({ "email": email, "name": "Budi Santoso", "business_type": "umkm", "building": "Kasir warung kopi" }), "198.51.100.7").await.0
}

async fn entry_status(pool: &PgPool, email: &str) -> Option<String> {
    sqlx::query_scalar("SELECT status FROM waitlist_entries WHERE lower(email) = lower($1)").bind(email).fetch_optional(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn joining_twice_keeps_one_entry_and_answers_the_same(pool: PgPool) {
    let app = App::new(pool.clone());
    assert_eq!(join(&app, "budi@kopisenja.id").await, StatusCode::ACCEPTED);
    assert_eq!(join(&app, "Budi@KopiSenja.id").await, StatusCode::ACCEPTED);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM waitlist_entries").fetch_one(&pool).await.unwrap();
    assert_eq!(rows, 1);
    let (business_type, ip_hash): (String, String) = sqlx::query_as("SELECT business_type, ip_hash FROM waitlist_entries").fetch_one(&pool).await.unwrap();
    assert_eq!(business_type, "umkm");
    assert!(!ip_hash.contains("198.51"), "the address is only kept hashed");
}

async fn verify_email(app: &App, pool: &PgPool, email: &str) -> (StatusCode, Value) {
    let token: String = sqlx::query_scalar("SELECT verify_token FROM waitlist_entries WHERE lower(email) = lower($1)")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap();
    app.call("POST", "/api/waitlist/verify", None, Some(json!({ "token": token }))).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn bad_addresses_are_refused(pool: PgPool) {
    let app = App::new(pool);
    let (status, body) = join_from(&app, json!({ "email": "bukan-email" }), "198.51.100.7").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("invalid_email")));
    let (status, body) = join_from(&app, json!({ "email": "x@mailinator.com" }), "198.51.100.7").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("disposable_email")));
    let (status, body) = join_from(&app, json!({ "email": "budi@no-mx.invalid" }), "198.51.100.7").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("invalid_email_domain")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn verification_confirms_pending_entry_and_is_idempotent(pool: PgPool) {
    let app = App::new(pool.clone());
    assert_eq!(join(&app, "budi@kopisenja.id").await, StatusCode::ACCEPTED);
    assert_eq!(entry_status(&pool, "budi@kopisenja.id").await.as_deref(), Some("pending"));

    let (status, body) = verify_email(&app, &pool, "budi@kopisenja.id").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((body["email"].as_str(), body["status"].as_str(), body["already_verified"].as_bool()), (Some("budi@kopisenja.id"), Some("waiting"), Some(false)));
    assert_eq!(entry_status(&pool, "budi@kopisenja.id").await.as_deref(), Some("waiting"));

    let (status, body) = verify_email(&app, &pool, "budi@kopisenja.id").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["already_verified"].as_bool(), Some(true));

    let (status, body) = app.call("POST", "/api/waitlist/verify", None, Some(json!({ "token": "nonexistent" }))).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::NOT_FOUND, Some("invalid_token")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_address_can_add_five_an_hour(pool: PgPool) {
    let app = App::new(pool);
    for n in 0..5 {
        assert_eq!(join_from(&app, json!({ "email": format!("toko{n}@contoh.id") }), "203.0.113.5").await.0, StatusCode::ACCEPTED);
    }
    let (status, body) = join_from(&app, json!({ "email": "toko6@contoh.id" }), "203.0.113.5").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::TOO_MANY_REQUESTS, Some("rate_limited")));
    assert_eq!(join_from(&app, json!({ "email": "lain@contoh.id" }), "203.0.113.6").await.0, StatusCode::ACCEPTED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_closed_list_takes_no_one_new_and_says_when_launch_is(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("mario@nomi.build").await;
    let (status, body) = app.call("GET", "/api/waitlist/status", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((body["open"].as_bool(), body["launch_date"].as_str(), body["beta"].as_str()), (Some(true), Some("2027-02-07"), Some("open")));

    let (status, _) = app.send("PUT", "/api/admin/waitlist/settings", &admin, json!({ "status": "closed", "closed_message": "Udah penuh dulu", "launch_date": "2027-02-07" })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = join_from(&app, json!({ "email": "telat@contoh.id" }), "198.51.100.9").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::CONFLICT, Some("waitlist_closed")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn page_events_are_counted_and_unknown_kinds_refused(pool: PgPool) {
    let app = App::new(pool.clone());
    let (status, _) = app.call("POST", "/api/waitlist/events", None, Some(json!({ "kind": "view", "path": "/waitlist", "visitor_id": "v1", "utm_source": "instagram" }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.call("POST", "/api/waitlist/events", None, Some(json!({ "kind": "purchase" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    join(&app, "budi@kopisenja.id").await;
    let admin = app.admin("mario@nomi.build").await;
    let (status, summary) = app.get("/api/admin/waitlist/summary", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((summary["visitors"].as_i64(), summary["submits"].as_i64(), summary["total"].as_i64()), (Some(1), Some(1), Some(1)));
    assert_eq!(summary["conversion"].as_f64(), Some(1.0));
    assert_eq!(summary["days"].as_array().unwrap().len(), 30);
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_waitlist_admins_see_the_list(pool: PgPool) {
    let app = App::new(pool);
    let member = app.person("siti@contoh.id").await;
    for uri in [
        "/api/admin/waitlist/summary",
        "/api/admin/waitlist/entries",
        "/api/admin/waitlist/referrals",
        "/api/admin/waitlist/referrals.csv",
        "/api/admin/waitlist/campaigns",
        "/api/admin/platform/beta",
    ] {
        assert_eq!(app.get(uri, &member).await.0, StatusCode::FORBIDDEN, "{uri}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn entries_filter_and_export_without_formulas(pool: PgPool) {
    let app = App::new(pool);
    join_from(&app, json!({ "email": "budi@kopisenja.id", "name": "=cmd", "business_type": "umkm" }), "198.51.100.1").await;
    join_from(&app, json!({ "email": "rina@pt-maju.co.id", "business_type": "company" }), "198.51.100.2").await;
    let admin = app.admin("mario@nomi.build").await;
    let (_, page) = app.get("/api/admin/waitlist/entries?business_type=company", &admin).await;
    assert_eq!(page["total"].as_i64(), Some(1));
    assert_eq!(page["entries"][0]["email"].as_str(), Some("rina@pt-maju.co.id"));
    let (status, csv) = app.get("/api/admin/waitlist/entries.csv", &admin).await;
    assert_eq!(status, StatusCode::OK);
    let csv = csv.as_str().unwrap();
    assert!(csv.starts_with("email,name,"));
    assert!(csv.contains("'=cmd"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_wave_goes_to_its_audience_once_and_respects_unsubscribes(pool: PgPool) {
    let app = App::new(pool.clone());
    for email in ["a@contoh.id", "b@contoh.id", "c@contoh.id", "unverified@contoh.id"] {
        join_from(&app, json!({ "email": email }), email).await;
    }
    for email in ["a@contoh.id", "b@contoh.id", "c@contoh.id"] {
        assert_eq!(verify_email(&app, &pool, email).await.0, StatusCode::OK);
    }
    let token: String = sqlx::query_scalar("SELECT unsubscribe_token FROM waitlist_entries WHERE email = 'c@contoh.id'").fetch_one(&pool).await.unwrap();
    let (status, _) = app.call("POST", "/api/email/unsubscribe", None, Some(json!({ "token": token }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(entry_status(&pool, "c@contoh.id").await.as_deref(), Some("unsubscribed"));
    assert_eq!(entry_status(&pool, "unverified@contoh.id").await.as_deref(), Some("pending"));

    let admin = app.admin("mario@nomi.build").await;
    let (status, draft) = app
        .send("POST", "/api/admin/waitlist/campaigns", &admin, json!({ "subject": "Kabar dari Nomi", "body": "Rilisnya makin deket.", "action_label": "Baca manifesto", "action_url": "/manifesto", "audience": { "limit": 1 } }))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!((draft["reach"].as_i64(), draft["wave"].as_i64()), (Some(1), Some(1)));
    let id = draft["id"].as_str().unwrap().to_string();

    let (status, sent) = app.send("POST", &format!("/api/admin/waitlist/campaigns/{id}/send"), &admin, json!({})).await;
    assert_eq!((status, sent["queued"].as_i64()), (StatusCode::OK, Some(1)));
    assert_eq!(app.send("POST", &format!("/api/admin/waitlist/campaigns/{id}/send"), &admin, json!({})).await.0, StatusCode::CONFLICT);
    assert_eq!(entry_status(&pool, "a@contoh.id").await.as_deref(), Some("emailed"));
    assert_eq!(entry_status(&pool, "b@contoh.id").await.as_deref(), Some("waiting"));

    let mailer = MemoryMailer::default();
    assert_eq!(nomi_server::waitlist::drain_outbox(&pool, &mailer, 20).await.unwrap(), 1);
    let email = mailer.last_to("a@contoh.id").expect("the wave reached its audience");
    assert_eq!(email.subject, "Kabar dari Nomi");
    assert_eq!(nomi_server::waitlist::drain_outbox(&pool, &mailer, 20).await.unwrap(), 0);
    let (_, campaigns) = app.get("/api/admin/waitlist/campaigns", &admin).await;
    assert_eq!((campaigns[0]["status"].as_str(), campaigns[0]["sent"].as_i64()), (Some("sent"), Some(1)));
}

async fn wave(app: &App, admin: &support::Person, body: Value) -> String {
    let mut draft = json!({ "subject": "Nomi udah kebuka buat kamu", "body": "Masuk pake email ini.", "action_label": "Buka Nomi", "action_url": "/sign-in" });
    draft.as_object_mut().unwrap().extend(body.as_object().unwrap().clone());
    let (status, made) = app.send("POST", "/api/admin/waitlist/campaigns", admin, draft).await;
    assert_eq!(status, StatusCode::CREATED);
    made["id"].as_str().unwrap().to_string()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_wave_can_open_nomi_for_its_people_while_the_beta_is_closed(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@kopisenja.id").await;
    for email in ["a@contoh.id", "b@contoh.id"] {
        join_from(&app, json!({ "email": email }), email).await;
        verify_email(&app, &pool, email).await;
    }
    let admin = app.admin("ops@nomi.build").await;
    app.send("PUT", "/api/admin/platform/beta", &admin, json!({ "beta": "closed" })).await;
    let start = |email: &'static str| app.call("POST", "/api/auth/start", None, Some(json!({ "email": email })));

    let news = wave(&app, &admin, json!({ "audience": { "q": "a@contoh.id" } })).await;
    app.send("POST", &format!("/api/admin/waitlist/campaigns/{news}/send"), &admin, json!({})).await;
    assert_eq!(start("a@contoh.id").await.0, StatusCode::FORBIDDEN, "news alone doesn't let anyone in");

    sqlx::query("UPDATE waitlist_entries SET status = 'waiting' WHERE email = 'budi@kopisenja.id'").execute(&pool).await.unwrap();
    let first = wave(&app, &admin, json!({ "opens_nomi": true, "audience": { "limit": 2 } })).await;
    assert_eq!(start("a@contoh.id").await.0, StatusCode::FORBIDDEN, "a draft lets nobody in");
    assert_eq!(app.send("POST", &format!("/api/admin/waitlist/campaigns/{first}/send"), &admin, json!({})).await.1["queued"].as_i64(), Some(2));
    assert_eq!(start("a@contoh.id").await.0, StatusCode::OK);
    assert_eq!(start("b@contoh.id").await.0, StatusCode::FORBIDDEN);
    assert!(!nomi_usage::beta_blocks(&pool, budi.id).await.unwrap(), "someone from the beta is let back in");

    let second = wave(&app, &admin, json!({ "opens_nomi": true, "audience": { "limit": 2 } })).await;
    assert_eq!(app.send("POST", &format!("/api/admin/waitlist/campaigns/{second}/send"), &admin, json!({})).await.1["queued"].as_i64(), Some(1), "nobody is invited twice");
    assert_eq!(start("b@contoh.id").await.0, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_day_of_invites_is_never_more_than_the_sandboxes_can_take(pool: PgPool) {
    use nomi_server::waitlist::{send_campaign, Sent};
    let app = App::new(pool.clone());
    for email in ["a@contoh.id", "b@contoh.id", "c@contoh.id"] {
        join_from(&app, json!({ "email": email }), email).await;
        verify_email(&app, &pool, email).await;
    }
    let admin = app.admin("ops@nomi.build").await;
    let id = |text: String| text.parse::<uuid::Uuid>().unwrap();
    let everyone = id(wave(&app, &admin, json!({ "opens_nomi": true })).await);
    assert_eq!(send_campaign(&pool, everyone, Some(2)).await.unwrap(), Sent::TooMany { people: 3, room: 2 });
    assert_eq!(entry_status(&pool, "a@contoh.id").await.as_deref(), Some("waiting"), "nothing went out");

    let two = id(wave(&app, &admin, json!({ "opens_nomi": true, "audience": { "limit": 2 } })).await);
    assert_eq!(send_campaign(&pool, two, Some(2)).await.unwrap(), Sent::Queued(2));
    assert_eq!(send_campaign(&pool, everyone, Some(2)).await.unwrap(), Sent::TooMany { people: 1, room: 0 });
    sqlx::query("UPDATE waitlist_entries SET invited_at = invited_at - interval '1 day'").execute(&pool).await.unwrap();
    assert_eq!(send_campaign(&pool, everyone, Some(2)).await.unwrap(), Sent::Queued(1), "the next day has room again");

    let news = id(wave(&app, &admin, json!({})).await);
    assert_eq!(send_campaign(&pool, news, Some(2)).await.unwrap(), Sent::Queued(3), "plain news has no limit");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_test_send_goes_only_to_the_admin(pool: PgPool) {
    let app = App::new(pool.clone());
    join(&app, "budi@kopisenja.id").await;
    verify_email(&app, &pool, "budi@kopisenja.id").await;
    let admin = app.admin("mario@nomi.build").await;
    let (_, draft) = app.send("POST", "/api/admin/waitlist/campaigns", &admin, json!({ "subject": "Coba", "body": "Tes." })).await;
    let id = draft["id"].as_str().unwrap();
    assert_eq!(app.send("POST", &format!("/api/admin/waitlist/campaigns/{id}/test"), &admin, json!({})).await.0, StatusCode::ACCEPTED);
    let mailer = MemoryMailer::default();
    nomi_server::waitlist::drain_outbox(&pool, &mailer, 20).await.unwrap();
    assert_eq!(mailer.sent().iter().map(|e| e.to.as_str()).collect::<Vec<_>>(), ["mario@nomi.build"]);
    assert_eq!(entry_status(&pool, "budi@kopisenja.id").await.as_deref(), Some("waiting"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn closing_the_beta_moves_users_to_the_front_and_stops_new_accounts(pool: PgPool) {
    let app = App::new(pool.clone());
    join(&app, "pendaftar@contoh.id").await;
    let budi = app.person("budi@kopisenja.id").await;
    app.person("diam@contoh.id").await;
    sqlx::query("INSERT INTO user_preferences (user_id, email_promos) VALUES ($1, true)").bind(budi.id).execute(&pool).await.unwrap();
    let trian = app.person("trian@nomi.build").await;
    let admin = app.admin("ops@contoh.id").await;

    let (_, preview) = app.get("/api/admin/platform/beta", &admin).await;
    assert_eq!((preview["beta"].as_str(), preview["beta_users"].as_i64(), preview["staff"].as_i64()), (Some("open"), Some(2), Some(2)));

    let (status, closed) = app.send("PUT", "/api/admin/platform/beta", &admin, json!({ "beta": "closed" })).await;
    assert_eq!((status, closed["moved_to_waitlist"].as_i64()), (StatusCode::OK, Some(2)));
    let (_, again) = app.send("PUT", "/api/admin/platform/beta", &admin, json!({ "beta": "closed" })).await;
    assert_eq!(again["moved_to_waitlist"].as_i64(), Some(2), "closing again changes nothing new");
    let entries: i64 = sqlx::query_scalar("SELECT count(*) FROM waitlist_entries").fetch_one(&pool).await.unwrap();
    assert_eq!(entries, 3);

    let (_, page) = app.get("/api/admin/waitlist/entries", &admin).await;
    let first = &page["entries"][0];
    assert_eq!((first["source"].as_str(), first["priority"].as_bool()), (Some("beta"), Some(true)));
    assert_eq!(entry_status(&pool, "diam@contoh.id").await.as_deref(), Some("unsubscribed"));
    assert_eq!(entry_status(&pool, "budi@kopisenja.id").await.as_deref(), Some("waiting"), "opted in to news, so the launch emails reach them");
    assert_eq!(entry_status(&pool, "trian@nomi.build").await, None);

    assert!(nomi_usage::beta_blocks(&pool, budi.id).await.unwrap());
    let (_, access) = app.get("/api/platform/access", &budi).await;
    assert_eq!((access["beta"].as_str(), access["blocked"].as_bool()), (Some("closed"), Some(true)));
    assert_eq!(access["story"]["builders"].as_i64(), Some(2), "staff aren't counted among the beta's builders");
    let (_, staff_access) = app.get("/api/platform/access", &trian).await;
    assert_eq!((staff_access["blocked"].as_bool(), staff_access["story"].is_null()), (Some(false), true));
    assert!(!nomi_usage::beta_blocks(&pool, trian.id).await.unwrap());
    assert!(!nomi_usage::beta_blocks(&pool, admin.id).await.unwrap());

    let (status, body) = app.call("POST", "/api/auth/register", None, Some(json!({ "email": "baru@contoh.id", "password": "correct-password", "org": { "mode": "create", "name": "Baru" } }))).await;
    assert_eq!((status, body.as_str()), (StatusCode::FORBIDDEN, Some("beta_closed")));
    let (status, body) = app.call("POST", "/api/auth/start", None, Some(json!({ "email": "baru@contoh.id" }))).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::FORBIDDEN, Some("beta_closed")));
    app.person("herry@nomi.build").await;
    app.login("budi@kopisenja.id").await;

    let (status, _) = app.send("PUT", "/api/admin/platform/beta", &admin, json!({ "beta": "open" })).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!nomi_usage::beta_blocks(&pool, budi.id).await.unwrap());
    app.person("pendaftar@contoh.id").await;
    assert_eq!(entry_status(&pool, "pendaftar@contoh.id").await.as_deref(), Some("joined"));
}

fn request() -> nomi_llm::LlmRequest {
    nomi_llm::LlmRequest { system: None, messages: vec![], tools: vec![], max_tokens: 100, enable_reasoning: false, reasoning_effort: Default::default() }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_closed_beta_stops_the_crew_before_any_model_call(pool: PgPool) {
    use futures_util::StreamExt;
    use nomi_llm::{LlmError, LlmProvider};
    let app = App::new(pool.clone());
    let budi = app.person("budi@kopisenja.id").await;
    sqlx::query("UPDATE platform_access SET beta = 'closed'").execute(&pool).await.unwrap();
    let inner = std::sync::Arc::new(nomi_llm::fake::FakeLlmProvider);
    let tag = nomi_usage::ModelTag { admin_model_id: None, own_key: true, label: "fake".into(), provider: "fake".into(), model_id: "fake".into(), connection_id: None };
    let metered = nomi_usage::MeteredProvider::new(inner, pool.clone(), budi.id, tag);
    let result = metered.complete_stream(request()).await;
    assert!(matches!(result, Err(LlmError::BetaClosed)), "even someone on their own key is paused while the beta is closed");
    sqlx::query("UPDATE platform_access SET beta = 'open'").execute(&pool).await.unwrap();
    let mut stream = metered.complete_stream(request()).await.expect("open again");
    while stream.next().await.is_some() {}
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_summary_compares_periods_and_shows_where_signups_come_from(pool: PgPool) {
    let app = App::new(pool.clone());
    let visit = |visitor: &str, path: &str, referrer: &str, utm: [&str; 3]| {
        json!({ "kind": "view", "path": path, "visitor_id": visitor, "referrer_host": referrer, "utm_source": utm[0], "utm_medium": utm[1], "utm_campaign": utm[2] })
    };
    for event in [
        visit("v1", "/waitlist", "instagram.com", ["instagram", "reel", "launch-7feb"]),
        visit("v2", "/waitlist", "instagram.com", ["instagram", "reel", "launch-7feb"]),
        visit("v3", "/manifesto", "", ["", "", ""]),
        visit("v4", "/waitlist", "google.com", ["", "", ""]),
        json!({ "kind": "cta_click", "path": "/waitlist", "visitor_id": "v1" }),
        json!({ "kind": "cta_click", "path": "/waitlist", "visitor_id": "v2" }),
        json!({ "kind": "submit", "path": "/waitlist", "visitor_id": "v1" }),
        json!({ "kind": "submit", "path": "/waitlist", "visitor_id": "v2" }),
        json!({ "kind": "submit", "path": "/manifesto", "visitor_id": "v3" }),
    ] {
        assert_eq!(app.call("POST", "/api/waitlist/events", None, Some(event)).await.0, StatusCode::NO_CONTENT);
    }
    let reel = json!({ "utm_source": "instagram", "utm_medium": "reel", "utm_campaign": "launch-7feb", "referrer_host": "instagram.com", "business_type": "umkm" });
    for (n, email) in ["budi@kopisenja.id", "siti@contoh.id"].iter().enumerate() {
        let mut body = reel.clone();
        body["email"] = json!(email);
        assert_eq!(join_from(&app, body, &format!("198.51.100.{}", 20 + n)).await.0, StatusCode::ACCEPTED);
    }
    assert_eq!(join_from(&app, json!({ "email": "agus@pt-maju.co.id", "business_type": "company" }), "198.51.100.30").await.0, StatusCode::ACCEPTED);
    assert_eq!(verify_email(&app, &pool, "budi@kopisenja.id").await.0, StatusCode::OK);
    assert_eq!(join_from(&app, json!({ "email": "dewi@gmail.com" }), "198.51.100.31").await.0, StatusCode::ACCEPTED);
    sqlx::query("UPDATE waitlist_entries SET status = 'waiting', created_at = now() - interval '10 days', verified_at = now() - interval '10 days' WHERE email = 'dewi@gmail.com'").execute(&pool).await.unwrap();

    let admin = app.admin("mario@nomi.build").await;
    let today = chrono::Utc::now().date_naive();
    let from = today - chrono::Duration::days(6);
    let (status, s) = app.get(&format!("/api/admin/waitlist/summary?from={from}&to={today}"), &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((s["submits"].as_i64(), s["verified"].as_i64(), s["campaign"].as_i64(), s["pending"].as_i64()), (Some(3), Some(1), Some(2), Some(2)));
    assert_eq!((s["previous"]["submits"].as_i64(), s["previous"]["verified"].as_i64(), s["previous"]["visitors"].as_i64()), (Some(1), Some(1), Some(0)));
    assert_eq!(s["funnel"], json!({ "visitors": 4, "manifesto_clicks": 2, "submitted": 3, "verified": 1, "joined": 0 }));
    assert_eq!(s["landing_pages"], json!([{ "key": "/waitlist", "visits": 3, "signups": 2 }, { "key": "/manifesto", "visits": 1, "signups": 1 }]));
    assert_eq!(s["referrers"], json!([{ "key": "instagram.com", "visits": 2, "signups": 2 }, { "key": "direct", "visits": 1, "signups": 1 }, { "key": "google.com", "visits": 1, "signups": 0 }]));
    assert_eq!(s["utm_sources"], json!([{ "key": "instagram", "visits": 2, "signups": 2 }]));
    assert_eq!(s["utm_mediums"], json!([{ "key": "reel", "visits": 2, "signups": 2 }]));
    assert_eq!(s["utm_campaigns"], json!([{ "key": "launch-7feb", "visits": 2, "signups": 2 }]));
    assert_eq!(s["period_business_types"], json!([{ "key": "umkm", "count": 2 }, { "key": "company", "count": 1 }]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn referrals_leaderboard_prizes_anti_abuse_and_admin_controls(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("mario@nomi.build").await;

    assert_eq!(join_from(&app, json!({ "email": "alice@kopisenja.id", "name": "Alice Wijaya" }), "198.51.100.10").await.0, StatusCode::ACCEPTED);
    let (status, alice_v) = verify_email(&app, &pool, "alice@kopisenja.id").await;
    assert_eq!(status, StatusCode::OK);
    let alice_code = alice_v["referral_code"].as_str().unwrap().to_string();
    assert_eq!(alice_code.len(), 8);
    assert_eq!(alice_v["display_name"].as_str(), Some("Alice W."));
    assert_eq!(alice_v["verified_referrals"].as_i64(), Some(0));
    assert!(alice_v["rank"].is_null());
    assert_eq!(alice_v["reward_tokens"].as_i64(), Some(0));

    let alice_token: String = sqlx::query_scalar("SELECT verify_token FROM waitlist_entries WHERE email = 'alice@kopisenja.id'").fetch_one(&pool).await.unwrap();
    let alice_id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM waitlist_entries WHERE email = 'alice@kopisenja.id'").fetch_one(&pool).await.unwrap();

    let (status, info) = app.call("GET", &format!("/api/waitlist/referrer/{alice_code}"), None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((info["valid"].as_bool(), info["display_name"].as_str()), (Some(true), Some("Alice W.")));

    let (status, prof) = app.call("PATCH", "/api/waitlist/profile", None, Some(json!({ "token": alice_token, "display_name": "Warung Alice" }))).await;
    assert_eq!((status, prof["display_name"].as_str()), (StatusCode::OK, Some("Warung Alice")));
    let (status, _) = app.call("PATCH", "/api/waitlist/profile", None, Some(json!({ "token": "bad-token", "display_name": "Nope" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let intro = nomi_server::waitlist::welcome_email(
        "alice@kopisenja.id",
        "Alice Wijaya",
        "unsub-tok",
        &alice_token,
        &alice_code,
        nomi_i18n::Locale::En,
        chrono::NaiveDate::from_ymd_opt(2027, 2, 7).unwrap(),
    );
    assert_eq!(intro.from.as_deref(), Some(nomi_server::waitlist::CEO_EMAIL_FROM));
    assert_eq!(intro.reply_to.as_deref(), Some(nomi_server::waitlist::CEO_EMAIL_FROM));
    assert!(intro.text.contains("Trian"));
    assert!(intro.text.contains("100M"));

    assert_eq!(join_from(&app, json!({ "email": "alice+spam@kopisenja.id", "ref_code": alice_code }), "198.51.100.11").await.0, StatusCode::ACCEPTED);
    assert_eq!(verify_email(&app, &pool, "alice+spam@kopisenja.id").await.0, StatusCode::OK);
    let self_ref: Option<uuid::Uuid> = sqlx::query_scalar("SELECT referred_by_id FROM waitlist_entries WHERE email = 'alice+spam@kopisenja.id'").fetch_one(&pool).await.unwrap();
    assert_eq!(self_ref, None, "canonical self-referral is ignored");

    assert_eq!(join_from(&app, json!({ "email": "bob@kopisenja.id", "ref_code": alice_code }), "198.51.100.12").await.0, StatusCode::ACCEPTED);
    let (_, alice_pending) = verify_email(&app, &pool, "alice@kopisenja.id").await;
    assert_eq!((alice_pending["verified_referrals"].as_i64(), alice_pending["pending_referrals"].as_i64()), (Some(0), Some(1)));
    assert!(alice_pending["rank"].is_null(), "pending referrals do not rank");

    assert_eq!(verify_email(&app, &pool, "bob@kopisenja.id").await.0, StatusCode::OK);
    for idx in 1..=3 {
        let email = format!("sameip{idx}@kopisenja.id");
        assert_eq!(join_from(&app, json!({ "email": email, "ref_code": alice_code }), "198.51.100.77").await.0, StatusCode::ACCEPTED);
        assert_eq!(verify_email(&app, &pool, &email).await.0, StatusCode::OK);
    }

    let (_, alice_ranked) = verify_email(&app, &pool, "alice@kopisenja.id").await;
    assert_eq!(alice_ranked["verified_referrals"].as_i64(), Some(3), "bob + max 2 from same IP");
    assert_eq!(alice_ranked["rank"].as_i64(), Some(1));
    assert_eq!(alice_ranked["reward_tokens"].as_i64(), Some(100_000_000));
    assert_eq!(alice_ranked["leaderboard"][0]["is_you"].as_bool(), Some(true));

    for (ref_email, ref_name, count, ip_base) in [
        ("citra@contoh.id", "Citra Lestari", 2, 120),
        ("doni@contoh.id", "Doni Pratama", 1, 130),
        ("eka@contoh.id", "Eka Putra", 1, 140),
    ] {
        assert_eq!(join_from(&app, json!({ "email": ref_email, "name": ref_name }), &format!("198.51.100.{ip_base}")).await.0, StatusCode::ACCEPTED);
        let (_, v) = verify_email(&app, &pool, ref_email).await;
        let code = v["referral_code"].as_str().unwrap().to_string();
        for n in 1..=count {
            let child = format!("child_{ip_base}_{n}@contoh.id");
            assert_eq!(join_from(&app, json!({ "email": child, "ref_code": code }), &format!("198.51.100.{}", ip_base + n)).await.0, StatusCode::ACCEPTED);
            assert_eq!(verify_email(&app, &pool, &child).await.0, StatusCode::OK);
        }
    }

    let (status, board) = app.call("GET", "/api/waitlist/leaderboard", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(board["total_prize_pool_tokens"].as_i64(), Some(174_000_000));
    let entries = board["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 4);
    assert_eq!((entries[0]["display_name"].as_str(), entries[0]["rank"].as_i64(), entries[0]["reward_tokens"].as_i64()), (Some("Warung Alice"), Some(1), Some(100_000_000)));
    assert_eq!((entries[1]["display_name"].as_str(), entries[1]["rank"].as_i64(), entries[1]["reward_tokens"].as_i64()), (Some("Citra L."), Some(2), Some(50_000_000)));
    assert_eq!((entries[2]["display_name"].as_str(), entries[2]["rank"].as_i64(), entries[2]["reward_tokens"].as_i64()), (Some("Doni P."), Some(3), Some(10_000_000)));
    assert_eq!((entries[3]["display_name"].as_str(), entries[3]["rank"].as_i64(), entries[3]["reward_tokens"].as_i64()), (Some("Eka P."), Some(4), Some(2_000_000)));
    assert!(!board.to_string().contains("alice@kopisenja.id"), "public leaderboard never leaks raw emails");

    let (status, report) = app.get("/api/admin/waitlist/referrals", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["summary"]["total_referrers"].as_i64(), Some(4));
    assert_eq!(report["entries"][0]["email"].as_str(), Some("alice@kopisenja.id"));
    assert_eq!(report["entries"][0]["same_ip_flagged_count"].as_i64(), Some(1));

    let (status, _) = app
        .send("PATCH", &format!("/api/admin/waitlist/referrals/{alice_id}/eligibility"), &admin, json!({ "disqualified": true, "reason": "Suspicious IP burst" }))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, after_disq) = app.call("GET", "/api/waitlist/leaderboard", None, None).await;
    let promoted = after_disq["entries"].as_array().unwrap();
    assert_eq!(promoted.len(), 3);
    assert_eq!((promoted[0]["display_name"].as_str(), promoted[0]["reward_tokens"].as_i64()), (Some("Citra L."), Some(100_000_000)));
    assert_eq!((promoted[1]["display_name"].as_str(), promoted[1]["reward_tokens"].as_i64()), (Some("Doni P."), Some(50_000_000)));
    assert_eq!((promoted[2]["display_name"].as_str(), promoted[2]["reward_tokens"].as_i64()), (Some("Eka P."), Some(10_000_000)));

    let (_, invalid_ref) = app.call("GET", &format!("/api/waitlist/referrer/{alice_code}"), None, None).await;
    assert_eq!(invalid_ref["valid"].as_bool(), Some(false));

    let (status, _) = app
        .send("PATCH", &format!("/api/admin/waitlist/referrals/{alice_id}/eligibility"), &admin, json!({ "disqualified": false }))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, csv) = app.get("/api/admin/waitlist/referrals.csv", &admin).await;
    assert_eq!(status, StatusCode::OK);
    let csv = csv.as_str().unwrap();
    assert!(csv.starts_with("rank,email,display_name,referral_code,verified_referrals,pending_referrals,same_ip_flagged,reward_tokens,disqualified,disqualified_reason\n"));
    assert!(csv.contains("1,alice@kopisenja.id,Warung Alice,"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn ceo_campaign_sends_from_trian_email(pool: PgPool) {
    let app = App::new(pool.clone());
    join(&app, "budi@kopisenja.id").await;
    verify_email(&app, &pool, "budi@kopisenja.id").await;
    let admin = app.admin("mario@nomi.build").await;
    let (status, draft) = app
        .send(
            "POST",
            "/api/admin/waitlist/campaigns",
            &admin,
            json!({
                "subject": "Salam kenal dari Trian",
                "body": "Terima kasih sudah gabung daftar tunggu Nomi.",
                "action_label": "Baca manifesto",
                "action_url": "/manifesto",
                "sender": "ceo"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(draft["sender"].as_str(), Some("ceo"));
    let id = draft["id"].as_str().unwrap();
    assert_eq!(app.send("POST", &format!("/api/admin/waitlist/campaigns/{id}/send"), &admin, json!({})).await.0, StatusCode::OK);

    let mailer = MemoryMailer::default();
    assert_eq!(nomi_server::waitlist::drain_outbox(&pool, &mailer, 20).await.unwrap(), 1);
    let email = mailer.last_to("budi@kopisenja.id").expect("ceo wave email sent");
    assert_eq!(email.from.as_deref(), Some(nomi_server::waitlist::CEO_EMAIL_FROM));
    assert_eq!(email.reply_to.as_deref(), Some(nomi_server::waitlist::CEO_EMAIL_FROM));
    assert!(email.text.contains("Trian Damai"));
}

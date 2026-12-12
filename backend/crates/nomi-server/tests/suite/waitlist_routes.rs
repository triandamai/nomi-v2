use crate::support::App;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use nomi_mail::MemoryMailer;
use serde_json::{json, Value};
use sqlx::PgPool;

async fn join_from(app: &App, body: Value, address: &str) -> (StatusCode, Value) {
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

#[sqlx::test(migrations = "../../migrations")]
async fn bad_addresses_are_refused(pool: PgPool) {
    let app = App::new(pool);
    let (status, body) = join_from(&app, json!({ "email": "bukan-email" }), "198.51.100.7").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("invalid_email")));
    let (status, body) = join_from(&app, json!({ "email": "x@mailinator.com" }), "198.51.100.7").await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("disposable_email")));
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
    for uri in ["/api/admin/waitlist/summary", "/api/admin/waitlist/entries", "/api/admin/waitlist/campaigns", "/api/admin/platform/beta"] {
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
    for email in ["a@contoh.id", "b@contoh.id", "c@contoh.id"] {
        join_from(&app, json!({ "email": email }), email).await;
    }
    let token: String = sqlx::query_scalar("SELECT unsubscribe_token FROM waitlist_entries WHERE email = 'c@contoh.id'").fetch_one(&pool).await.unwrap();
    let (status, _) = app.call("POST", "/api/email/unsubscribe", None, Some(json!({ "token": token }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(entry_status(&pool, "c@contoh.id").await.as_deref(), Some("unsubscribed"));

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

#[sqlx::test(migrations = "../../migrations")]
async fn a_test_send_goes_only_to_the_admin(pool: PgPool) {
    let app = App::new(pool.clone());
    join(&app, "budi@kopisenja.id").await;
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

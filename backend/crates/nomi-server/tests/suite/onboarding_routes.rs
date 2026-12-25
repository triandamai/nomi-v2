use crate::support;
use std::sync::Arc;

use axum::http::StatusCode;
use nomi_mail::MemoryMailer;
use nomi_server::sign_in_codes::EmailCodes;
use serde_json::{json, Value};
use sqlx::PgPool;
use support::App;
use uuid::Uuid;

fn with_codes(pool: PgPool) -> (App, Arc<MemoryMailer>) {
    let mailer = Arc::new(MemoryMailer::default());
    let mut state = support::state(pool.clone());
    state.email_codes = EmailCodes::Required(mailer.clone());
    (App::with_state(pool, state), mailer)
}

fn code_sent_to(mailer: &MemoryMailer, to: &str) -> String {
    mailer.last_to(to).expect("an email was sent").subject.rsplit(' ').next().unwrap().to_string()
}

const NO_ANSWERS: &str = r#"{"goal":null,"code_comfort":null,"heard_from":null,"heard_from_other":null,"business_description":null,"business_link":null,"role":null,"business_type":null,"team_size":null}"#;

type SignupSource = (Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>);

async fn signup_source(pool: &PgPool, user_id: Uuid) -> SignupSource {
    sqlx::query_as(
        "SELECT signup_utm_source, signup_utm_medium, signup_utm_campaign, signup_utm_term, signup_utm_content, signup_referrer_host \
         FROM user_onboarding WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn registered(app: &App, email: &str) -> Uuid {
    let (status, body) = app
        .call("POST", "/api/auth/register", None, Some(json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Warung Kopi Budi" } })))
        .await;
    assert!(status.is_success(), "{status} {body}");
    sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1").bind(email).fetch_one(&app.pool).await.unwrap()
}

async fn forget_onboarding(pool: &PgPool, user_id: Uuid) {
    sqlx::query("DELETE FROM user_onboarding WHERE user_id = $1").bind(user_id).execute(pool).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_account_needs_onboarding_and_an_account_from_before_it_does_not(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@warungkopi.id").await;
    let (status, body) = app.get("/api/onboarding", &budi).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["needed"], true);
    assert_eq!(body["step"], 1);
    assert_eq!(body["skipped"], false);
    assert_eq!(body["answers"], serde_json::from_str::<Value>(NO_ANSWERS).unwrap());

    forget_onboarding(&pool, budi.id).await;
    let (status, body) = app.get("/api/onboarding", &budi).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["needed"], false);
}

#[sqlx::test(migrations = "../../migrations")]
async fn answers_are_saved_step_by_step_and_a_return_visit_resumes_there(pool: PgPool) {
    let app = App::new(pool);
    let budi = app.person("budi@warungkopi.id").await;

    let (status, body) = app.send("PUT", "/api/onboarding", &budi, json!({ "step": 3, "goal": "business_app", "code_comfort": "never" })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!((body["step"].as_i64(), body["answers"]["goal"].as_str()), (Some(3), Some("business_app")));

    let description = "Warung kopi di Bandung, jual kopi susu dan roti bakar, mau terima QRIS";
    let (status, _) = app
        .send("PUT", "/api/onboarding", &budi, json!({ "step": 4, "business_description": format!("  {description}  "), "business_link": "instagram.com/kopibudi" }))
        .await;
    assert_eq!(status, StatusCode::OK);

    let (_, body) = app.get("/api/onboarding", &budi).await;
    assert_eq!(body["needed"], true);
    assert_eq!(body["step"], 4);
    assert_eq!(body["answers"]["goal"], "business_app");
    assert_eq!(body["answers"]["code_comfort"], "never");
    assert_eq!(body["answers"]["business_description"], description);
    assert_eq!(body["answers"]["business_link"], "instagram.com/kopibudi");

    let (_, body) = app.send("PUT", "/api/onboarding", &budi, json!({ "business_link": "" })).await;
    assert_eq!(body["answers"]["business_link"], Value::Null, "an empty answer clears it");
    assert_eq!(body["step"], 4, "a save without a step keeps the step");
}

#[sqlx::test(migrations = "../../migrations")]
async fn who_you_are_and_the_size_of_your_business_are_saved(pool: PgPool) {
    let app = App::new(pool);
    let budi = app.person("budi@warungkopi.id").await;

    let (status, body) = app.send("PUT", "/api/onboarding", &budi, json!({ "step": 3, "role": "business_owner" })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, body) = app.send("PUT", "/api/onboarding", &budi, json!({ "step": 4, "business_type": "food_beverage", "team_size": "6_10" })).await;

    assert_eq!(body["answers"]["role"], "business_owner");
    assert_eq!(body["answers"]["business_type"], "food_beverage");
    assert_eq!(body["answers"]["team_size"], "6_10");
}

#[sqlx::test(migrations = "../../migrations")]
async fn answers_outside_the_choices_or_too_long_are_refused(pool: PgPool) {
    let app = App::new(pool);
    let budi = app.person("budi@warungkopi.id").await;
    for (body, error) in [
        (json!({ "goal": "crypto" }), "invalid_goal"),
        (json!({ "code_comfort": "expert" }), "invalid_code_comfort"),
        (json!({ "heard_from": "radio" }), "invalid_heard_from"),
        (json!({ "role": "astronaut" }), "invalid_role"),
        (json!({ "business_type": "casino" }), "invalid_business_type"),
        (json!({ "team_size": "1000" }), "invalid_team_size"),
        (json!({ "step": 0 }), "invalid_step"),
        (json!({ "step": 6 }), "invalid_step"),
        (json!({ "business_description": "x".repeat(1001) }), "business_description_too_long"),
        (json!({ "business_link": "x".repeat(301) }), "business_link_too_long"),
        (json!({ "heard_from": "other", "heard_from_other": "x".repeat(121) }), "heard_from_other_too_long"),
    ] {
        let (status, answer) = app.send("PUT", "/api/onboarding", &budi, body.clone()).await;
        assert_eq!((status, answer["error"].as_str()), (StatusCode::BAD_REQUEST, Some(error)), "{body}");
    }
    let (_, body) = app.get("/api/onboarding", &budi).await;
    assert_eq!(body["answers"], serde_json::from_str::<Value>(NO_ANSWERS).unwrap(), "nothing was saved");
}

#[sqlx::test(migrations = "../../migrations")]
async fn finishing_ends_onboarding_once_and_remembers_a_skip(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@warungkopi.id").await;
    app.send("PUT", "/api/onboarding", &budi, json!({ "step": 2 })).await;

    let (status, body) = app.send("POST", "/api/onboarding/complete", &budi, json!({ "skipped": true })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!((body["needed"].as_bool(), body["skipped"].as_bool()), (Some(false), Some(true)));
    let first: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT completed_at FROM user_onboarding WHERE user_id = $1").bind(budi.id).fetch_one(&pool).await.unwrap();

    let (status, body) = app.send("POST", "/api/onboarding/complete", &budi, json!({ "skipped": false })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["skipped"], true, "the first finish stands");
    let again: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT completed_at FROM user_onboarding WHERE user_id = $1").bind(budi.id).fetch_one(&pool).await.unwrap();
    assert_eq!(again, first);

    let (status, body) = app.send("PUT", "/api/onboarding", &budi, json!({ "goal": "website" })).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::CONFLICT, Some("onboarding_completed")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_account_without_onboarding_cannot_save_answers_or_finish(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@warungkopi.id").await;
    forget_onboarding(&pool, budi.id).await;
    let (status, body) = app.send("PUT", "/api/onboarding", &budi, json!({ "goal": "website" })).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::NOT_FOUND, Some("no_onboarding")));
    let (status, body) = app.send("POST", "/api/onboarding/complete", &budi, json!({ "skipped": false })).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::NOT_FOUND, Some("no_onboarding")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn onboarding_needs_a_signed_in_person(pool: PgPool) {
    let app = App::new(pool);
    let (status, _) = app.call("GET", "/api/onboarding", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn where_a_code_sign_up_came_from_is_kept_through_the_code(pool: PgPool) {
    let (app, mailer) = with_codes(pool.clone());
    let attribution = json!({
        "utm_source": " instagram ", "utm_medium": "reel", "utm_campaign": "launch-2027-02", "utm_term": "", "utm_content": "x".repeat(200),
        "referrer_host": "l.instagram.com"
    });
    let (status, body) = app.call("POST", "/api/auth/start", None, Some(json!({ "email": "sari@warungkopi.id", "attribution": attribution }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let challenge = body["verification"]["challenge_id"].clone();
    let code = code_sent_to(&mailer, "sari@warungkopi.id");
    let (status, body) = app.call("POST", "/api/auth/verify", None, Some(json!({ "challenge_id": challenge, "code": code }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let user_id: Uuid = sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = 'sari@warungkopi.id'").fetch_one(&pool).await.unwrap();
    assert_eq!(
        signup_source(&pool, user_id).await,
        (Some("instagram".into()), Some("reel".into()), Some("launch-2027-02".into()), None, Some("x".repeat(120)), Some("l.instagram.com".into()))
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_code_sign_in_to_an_existing_account_opens_no_onboarding(pool: PgPool) {
    let (app, mailer) = with_codes(pool.clone());
    let budi = registered(&app, "budi@warungkopi.id").await;
    forget_onboarding(&pool, budi).await;
    let (_, body) = app.call("POST", "/api/auth/start", None, Some(json!({ "email": "budi@warungkopi.id", "attribution": { "utm_source": "tiktok" } }))).await;
    let code = code_sent_to(&mailer, "budi@warungkopi.id");
    let (status, _) = app.call("POST", "/api/auth/verify", None, Some(json!({ "challenge_id": body["verification"]["challenge_id"], "code": code }))).await;
    assert_eq!(status, StatusCode::OK);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM user_onboarding WHERE user_id = $1").bind(budi).fetch_one(&pool).await.unwrap();
    assert_eq!(rows, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn where_a_password_sign_up_came_from_is_kept(pool: PgPool) {
    let app = App::new(pool.clone());
    let (status, body) = app
        .call(
            "POST",
            "/api/auth/register",
            None,
            Some(json!({
                "email": "dewi@tokobunga.id", "password": "correct-password", "org": { "mode": "create", "name": "Toko Bunga Dewi" },
                "attribution": { "utm_source": "google", "referrer_host": "www.google.com" }
            })),
        )
        .await;
    assert!(status.is_success(), "{status} {body}");
    let user_id: Uuid = sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = 'dewi@tokobunga.id'").fetch_one(&pool).await.unwrap();
    assert_eq!(signup_source(&pool, user_id).await, (Some("google".into()), None, None, None, None, Some("www.google.com".into())));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_account_from_an_invite_still_gets_onboarding(pool: PgPool) {
    let (app, mailer) = with_codes(pool.clone());
    let owner = registered(&app, "budi@warungkopi.id").await;
    let org: Uuid = sqlx::query_scalar("SELECT org_id FROM memberships WHERE user_id = $1").bind(owner).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO org_invites (code, org_id, role, invited_by, expires_at) VALUES ('KOPI', $1, 'member', $2, now() + interval '1 day')")
        .bind(org)
        .bind(owner)
        .execute(&pool)
        .await
        .unwrap();
    let (_, body) = app.call("POST", "/api/auth/start", None, Some(json!({ "email": "rina@warungkopi.id", "invite_code": "KOPI" }))).await;
    let code = code_sent_to(&mailer, "rina@warungkopi.id");
    let (status, body) = app.call("POST", "/api/auth/verify", None, Some(json!({ "challenge_id": body["verification"]["challenge_id"], "code": code }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["access_token"].as_str().unwrap();
    let (_, body) = app.call("GET", "/api/onboarding", Some(token), None).await;
    assert_eq!(body["needed"], true);
}

async fn first_version_of(app: &App, who: &support::Person) {
    let (project, _) = app.build_first(who, "Kasir Kopi Budi").await;
    sqlx::query("INSERT INTO build_journeys (project_id, first_version_at) VALUES ($1, now())").bind(project).execute(&app.pool).await.unwrap();
}

async fn asks_later(app: &App, who: &support::Person) -> bool {
    let (status, body) = app.get("/api/onboarding", who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["ask_later"].as_bool().unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_name_is_enough_to_start(pool: PgPool) {
    let app = App::new(pool);
    let budi = app.person("budi@warungkopi.id").await;
    app.send("PUT", "/api/profile", &budi, json!({ "display_name": "Budi Santoso" })).await;

    let (status, body) = app.send("POST", "/api/onboarding/complete", &budi, json!({})).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!((body["needed"].as_bool(), body["ask_later"].as_bool()), (Some(false), Some(false)), "nothing is asked before the first version");
    first_version_of(&app, &budi).await;
    assert!(asks_later(&app, &budi).await);
}

#[sqlx::test(migrations = "../../migrations")]
async fn we_ask_later_only_once(pool: PgPool) {
    let app = App::new(pool);
    let mut asked = Vec::new();
    for (email, answer) in [("budi@warungkopi.id", json!({ "role": "business_owner", "business_type": "food_beverage", "heard_from": "tiktok" })), ("sari@warungkopi.id", json!({}))] {
        let person = app.person(email).await;
        app.send("POST", "/api/onboarding/complete", &person, json!({})).await;
        first_version_of(&app, &person).await;
        assert!(asks_later(&app, &person).await);

        let (status, body) = app.send("POST", "/api/onboarding/later", &person, answer).await;

        assert_eq!((status, body["ask_later"].as_bool()), (StatusCode::OK, Some(false)), "{body}");
        assert!(!asks_later(&app, &person).await);
        asked.push(body["answers"].clone());
    }
    assert_eq!((asked[0]["role"].as_str(), asked[0]["business_type"].as_str(), asked[0]["heard_from"].as_str()), (Some("business_owner"), Some("food_beverage"), Some("tiktok")));
    assert_eq!(asked[1], serde_json::from_str::<Value>(NO_ANSWERS).unwrap(), "\"Nanti\" keeps nothing");
}

#[sqlx::test(migrations = "../../migrations")]
async fn someone_who_already_answered_or_is_still_signing_up_is_not_asked_later(pool: PgPool) {
    let app = App::new(pool);
    let budi = app.person("budi@warungkopi.id").await;
    first_version_of(&app, &budi).await;
    assert!(!asks_later(&app, &budi).await, "sign-up comes first");

    app.send("PUT", "/api/onboarding", &budi, json!({ "role": "business_owner", "business_type": "retail" })).await;
    app.send("POST", "/api/onboarding/complete", &budi, json!({})).await;
    assert!(!asks_later(&app, &budi).await, "there is nothing left to ask");

    let sari = app.person("sari@warungkopi.id").await;
    let (status, body) = app.send("POST", "/api/onboarding/later", &sari, json!({ "role": "founder" })).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::CONFLICT, Some("onboarding_not_finished")));
    app.send("POST", "/api/onboarding/complete", &sari, json!({})).await;
    let (status, body) = app.send("POST", "/api/onboarding/later", &sari, json!({ "role": "astronaut" })).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("invalid_role")));
}

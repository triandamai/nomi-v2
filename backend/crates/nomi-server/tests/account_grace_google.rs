//! Signing in with Google within 30 days of closing an account restores it; after that, the same
//! Google account makes a new one. Its own test binary: the OAuth client comes from the
//! environment, read once per process.

mod support;

use axum::http::StatusCode;
use serde_json::{json, Value};
use sqlx::PgPool;
use support::App;
use uuid::Uuid;
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn state_of(url: &str) -> String {
    reqwest::Url::parse(url).unwrap().query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string()
}

async fn google(server: &MockServer, code: &str, sub: &str, email: &str) {
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains(format!("code={code}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"access_token": format!("at-{code}"), "expires_in": 3600, "scope": "openid email"})))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/userinfo"))
        .and(wiremock::matchers::header("authorization", format!("Bearer at-{code}").as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"sub": sub, "email": email, "email_verified": true, "name": "Budi Santoso", "given_name": "Budi"})))
        .mount(server)
        .await;
}

async fn sign_in(app: &App, code: &str) -> (StatusCode, Value) {
    let (status, started) = app.call("POST", "/api/auth/google/start", None, Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let state = state_of(started["url"].as_str().unwrap());
    app.call("POST", "/api/auth/google/callback", None, Some(json!({ "code": code, "state": state }))).await
}

/// What closing records (a Google-only account closes with an emailed code), dated `days_ago`.
async fn close(app: &App, user: Uuid, days_ago: i32) {
    sqlx::query("UPDATE memberships SET status = 'removed', removed_with_account = true WHERE user_id = $1").bind(user).execute(&app.pool).await.unwrap();
    sqlx::query(
        "UPDATE organizations SET deleted_at = now(), closed_with_account = $1 WHERE id IN (SELECT org_id FROM memberships WHERE user_id = $1)",
    )
    .bind(user)
    .execute(&app.pool)
    .await
    .unwrap();
    sqlx::query("UPDATE users SET deleted_at = now() - make_interval(days => $2) WHERE id = $1").bind(user).bind(days_ago).execute(&app.pool).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn google_sign_in_restores_within_30_days_and_starts_afresh_after(pool: PgPool) {
    let server = MockServer::start().await;
    std::env::set_var("GOOGLE_CLIENT_ID", "client");
    std::env::set_var("GOOGLE_CLIENT_SECRET", "secret");
    std::env::set_var("GOOGLE_REDIRECT_URI", "http://app.test/connections/google/callback");
    std::env::set_var("GOOGLE_FAKE_BASE_URL", server.uri());
    let app = App::new(pool.clone());

    google(&server, "first", "g-budi", "budi@gmail.test").await;
    let (status, first) = sign_in(&app, "first").await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["is_new"], true);
    let budi: Uuid = sqlx::query_scalar("SELECT user_id FROM google_identities WHERE google_sub = 'g-budi'").fetch_one(&pool).await.unwrap();
    assert!(first.get("restored").is_none(), "{first}");

    close(&app, budi, 20).await;
    google(&server, "back", "g-budi", "budi@gmail.test").await;
    let (status, back) = sign_in(&app, "back").await;
    assert_eq!(status, StatusCode::OK, "{back}");
    assert_eq!((back["restored"].clone(), back["is_new"].clone()), (json!(true), json!(false)));
    let (closed, orgs_closed): (bool, i64) = sqlx::query_as(
        "SELECT (SELECT deleted_at IS NOT NULL FROM users WHERE id = $1), \
                (SELECT count(*) FROM organizations o JOIN memberships m ON m.org_id = o.id WHERE m.user_id = $1 AND o.deleted_at IS NOT NULL)",
    )
    .bind(budi)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((closed, orgs_closed), (false, 0));

    close(&app, budi, 31).await;
    google(&server, "later", "g-budi", "budi@gmail.test").await;
    let (status, later) = sign_in(&app, "later").await;
    assert_eq!(status, StatusCode::OK, "{later}");
    assert_eq!(later["is_new"], true, "past the grace, Google makes a new account");
    let now_owner: Uuid = sqlx::query_scalar("SELECT user_id FROM google_identities WHERE google_sub = 'g-budi'").fetch_one(&pool).await.unwrap();
    assert_ne!(now_owner, budi);
}

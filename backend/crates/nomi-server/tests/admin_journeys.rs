use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const JWT_SECRET: &str = "test-secret-do-not-use-in-prod";

fn test_state(pool: PgPool) -> AppState {
    let project_storage = nomi_test_support::test_project_storage();
    let tool_catalog = nomi_server::build_tool_catalog(project_storage.clone());
    AppState {
        pool,
        jwt_secret: JWT_SECRET.to_string(),
        http_client: reqwest::Client::new(),
        settings_key: nomi_test_support::TEST_SETTINGS_KEY,
        mqtt_broker_host: nomi_test_support::TEST_MQTT_BROKER_HOST.to_string(),
        mqtt_broker_port: nomi_test_support::TEST_MQTT_BROKER_PORT,
        s3: None,
        project_storage,
        tool_catalog,
        email_codes: nomi_server::sign_in_codes::EmailCodes::Off,
        push: std::sync::Arc::new(nomi_server::push::NoopPush),
        shipyard: None,
    }
}

async fn send(
    router: axum::Router,
    verb: &str,
    uri: &str,
    token: Option<&str>,
    content_type: &str,
    body: Option<String>,
) -> (StatusCode, String) {
    let mut builder = Request::builder().method(verb).uri(uri);
    if let Some(tok) = token {
        builder = builder.header("authorization", format!("Bearer {tok}"));
    }
    let body = match body {
        Some(raw) => {
            builder = builder.header("content-type", content_type);
            Body::from(raw)
        }
        None => Body::empty(),
    };
    let res = router.oneshot(builder.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

async fn register_and_login(
    router: axum::Router,
    pool: &PgPool,
    email: &str,
    is_admin: bool,
) -> (String, Uuid, Uuid) {
    let reg = Request::builder()
        .method("POST")
        .uri("/api/auth/register")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "correct-password",
                "org": { "mode": "create", "name": "Analytics Org" }
            })
            .to_string(),
        ))
        .unwrap();
    router.clone().oneshot(reg).await.unwrap();
    let user_id: Uuid = if is_admin {
        sqlx::query_scalar(
            "UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1) RETURNING id",
        )
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap()
    } else {
        sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1")
            .bind(email)
            .fetch_one(pool)
            .await
            .unwrap()
    };
    let org_id: Uuid = sqlx::query_scalar("SELECT org_id FROM memberships WHERE user_id = $1 LIMIT 1")
        .bind(user_id)
        .fetch_one(pool)
        .await
        .unwrap();

    let (_, login_raw) = send(
        router,
        "POST",
        "/api/auth/login",
        None,
        "application/json",
        Some(json!({ "email": email, "password": "correct-password" }).to_string()),
    )
    .await;
    let parsed: Value = serde_json::from_str(&login_raw).unwrap();
    (parsed["access_token"].as_str().unwrap().to_string(), user_id, org_id)
}

async fn project(pool: &PgPool, user: Uuid, name: &str) -> (Uuid, Uuid) {
    let identity = nomi_turn::bootstrap::ensure_web_channel_identity(pool, user).await.unwrap();
    let org: Uuid = sqlx::query_scalar("SELECT org_id FROM memberships WHERE user_id = $1 LIMIT 1").bind(user).fetch_one(pool).await.unwrap();
    let chat: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id) VALUES ($1, 'web', $2, $3) RETURNING id")
        .bind(org)
        .bind(Uuid::new_v4().to_string())
        .bind(user)
        .fetch_one(pool)
        .await
        .unwrap();
    let project = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name) VALUES ($1, $2, $3) RETURNING id").bind(user).bind(chat).bind(name).fetch_one(pool).await.unwrap();
    for text in ["Bikin web kasir buat warung kopi aku", "tambah laporan"] {
        let mut tx = pool.begin().await.unwrap();
        nomi_turn::queue::enqueue(&mut tx, chat, identity, text, None).await.unwrap();
        tx.commit().await.unwrap();
    }
    (project, chat)
}

async fn times(pool: &PgPool, project: Uuid) -> (Option<chrono::DateTime<chrono::Utc>>, i32) {
    sqlx::query_as("SELECT first_word_at, stops FROM build_journeys WHERE project_id = $1").bind(project).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_moment_is_kept_only_the_first_time(pool: PgPool) {
    let app = build_router(test_state(pool.clone()));
    let (_, user, _) = register_and_login(app, &pool, "budi@example.com", false).await;
    let (project, _) = project(&pool, user, "Kasir").await;
    let mut conn = pool.acquire().await.unwrap();
    nomi_agent_core::journey::mark(&mut conn, project, nomi_agent_core::journey::Moment::FirstWord).await;
    let first = times(&pool, project).await.0;
    assert!(first.is_some());
    nomi_agent_core::journey::mark(&mut conn, project, nomi_agent_core::journey::Moment::FirstWord).await;
    assert_eq!(times(&pool, project).await.0, first);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_stop_after_the_first_version_does_not_count(pool: PgPool) {
    let app = build_router(test_state(pool.clone()));
    let (_, user, _) = register_and_login(app, &pool, "budi@example.com", false).await;
    let (project, _) = project(&pool, user, "Kasir").await;
    let mut conn = pool.acquire().await.unwrap();
    nomi_agent_core::journey::stopped(&mut conn, project).await;
    nomi_agent_core::journey::mark(&mut conn, project, nomi_agent_core::journey::Moment::FirstVersion).await;
    nomi_agent_core::journey::stopped(&mut conn, project).await;
    assert_eq!(times(&pool, project).await.1, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_project_that_was_there_before_has_no_journey(pool: PgPool) {
    let app = build_router(test_state(pool.clone()));
    let (_, user, _) = register_and_login(app, &pool, "budi@example.com", false).await;
    let (project, chat) = project(&pool, user, "Kasir").await;
    sqlx::query("DELETE FROM build_journeys").execute(&pool).await.unwrap();
    let identity = nomi_turn::bootstrap::ensure_web_channel_identity(&pool, user).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    nomi_turn::queue::enqueue(&mut tx, chat, identity, "ganti warna", None).await.unwrap();
    tx.commit().await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    nomi_agent_core::journey::mark(&mut conn, project, nomi_agent_core::journey::Moment::FirstVersion).await;
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM build_journeys").fetch_one(&pool).await.unwrap();
    assert_eq!(kept, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_admin_table_says_nothing_about_who_the_person_is(pool: PgPool) {
    let app = build_router(test_state(pool.clone()));
    let (token, user, _) = register_and_login(app.clone(), &pool, "budi.santoso@example.com", true).await;
    let (outsider, _, _) = register_and_login(app.clone(), &pool, "rina@example.com", false).await;
    for (seconds, stops) in [(60, 1), (120, 3), (600, 4)] {
        let (id, chat) = project(&pool, user, "Kasir Warung Kopi").await;
        sqlx::query("UPDATE build_journeys SET prompted_at = now() - interval '1 hour', first_version_at = now() - interval '1 hour' + make_interval(secs => $2), stops = $3 WHERE project_id = $1")
            .bind(id)
            .bind(f64::from(seconds))
            .bind(stops)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO llm_usage (user_id, source, model_label, provider, model_id, input_tokens, output_tokens, cost_usd, session_id, created_at) VALUES ($1, 'nomi', 'm', 'p', 'm', 1, 1, 0.25, $2, now() - interval '1 hour' + interval '30 seconds')")
            .bind(user)
            .bind(chat)
            .execute(&pool)
            .await
            .unwrap();
    }
    let slowest: Uuid = sqlx::query_scalar("SELECT project_id FROM build_journeys WHERE stops = 4").fetch_one(&pool).await.unwrap();
    let (_, one) = send(app.clone(), "GET", &format!("/api/admin/journeys?project={slowest}"), Some(&token), "", None).await;
    let one: Value = serde_json::from_str(&one).unwrap();
    assert_eq!((&one["projects"], &one["moments"][4]["seconds"]), (&json!(1), &json!(600.0)));
    let (status, _) = send(app.clone(), "GET", "/api/admin/journeys", Some(&outsider), "", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, body) = send(app, "GET", "/api/admin/journeys?days=7", Some(&token), "", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    for personal in ["budi", "Kasir", "Warung", "example.com", &user.to_string()] {
        assert!(!body.contains(personal), "{personal} is in {body}");
    }
    let said: Value = serde_json::from_str(&body).unwrap();
    assert_eq!((&said["projects"], &said["stops"], &said["cost_per_first_version_usd"]), (&json!(3), &json!(3.0), &json!(0.25)));
    let moments = said["moments"].as_array().unwrap();
    assert_eq!(moments.iter().map(|m| m["moment"].as_str().unwrap()).collect::<Vec<_>>(), ["first_word", "opened", "preview_running", "first_page", "first_version", "first_link"]);
    assert_eq!(moments[4], json!({ "moment": "first_version", "reached": 3, "seconds": 120.0 }));
    assert_eq!(moments[5], json!({ "moment": "first_link", "reached": 0, "seconds": null }));
}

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

#[sqlx::test(migrations = "../../migrations")]
async fn analytics_ingestion_admin_endpoints_and_csv_export(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let (admin_tok, _admin_id, _admin_org) =
        register_and_login(router.clone(), &pool, "admin-an@example.com", true).await;
    let (user_tok, user_id, org_id) =
        register_and_login(router.clone(), &pool, "builder-an@example.com", false).await;

    let (unauth_status, _) = send(router.clone(), "GET", "/api/admin/analytics/overview", None, "application/json", None).await;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);

    let (forbid_status, _) = send(
        router.clone(),
        "GET",
        "/api/admin/analytics/overview",
        Some(&user_tok),
        "application/json",
        None,
    )
    .await;
    assert_eq!(forbid_status, StatusCode::FORBIDDEN);

    let (bad_status, _) = send(
        router.clone(),
        "POST",
        "/api/analytics/events",
        Some(&user_tok),
        "application/json",
        Some(json!({ "events": [] }).to_string()),
    )
    .await;
    assert_eq!(bad_status, StatusCode::BAD_REQUEST);

    let batch = json!({
        "events": [
            { "surface": "home", "event_name": "home.view", "viewport": "desktop", "org_id": org_id, "props": { "theme": "dark", "has_active_threads": true, "prompt_text": "NEVER_STORE" } },
            { "surface": "home", "event_name": "home.starter_click", "viewport": "desktop", "props": { "starter_key": "pos_qris", "agent": "koda", "mode": "app" } },
            { "surface": "home", "event_name": "home.composer_submit", "viewport": "desktop", "props": { "mode": "app", "has_files": true, "used_voice": true } },
            { "surface": "home", "event_name": "home.community_click", "viewport": "mobile", "props": { "stack": "sveltekit", "action": "remix" } },
            { "surface": "home", "event_name": "home.palette_open", "viewport": "desktop", "props": { "trigger": "shortcut" } },
            { "surface": "home", "event_name": "home.palette_select", "viewport": "desktop", "props": { "group": "chats", "zero_results": false } },
            { "surface": "home", "event_name": "home.palette_select", "viewport": "desktop", "props": { "group": "none", "zero_results": true } },
            { "surface": "home", "event_name": "home.custom_crew_step", "viewport": "desktop", "props": { "step": "open" } },
            { "surface": "home", "event_name": "home.custom_crew_step", "viewport": "desktop", "props": { "step": "step1_done" } },
            { "surface": "home", "event_name": "home.custom_crew_step", "viewport": "desktop", "props": { "step": "created" } },
            { "surface": "chat", "event_name": "chat.reply_action", "viewport": "desktop", "props": { "action": "regenerate_model", "style": "model" } },
            { "surface": "chat", "event_name": "chat.attachment_issue", "viewport": "desktop", "props": { "diagnostic": "vision_blocked", "resolution": "switch_model" } },
            { "surface": "chat", "event_name": "chat.made_file_action", "viewport": "desktop", "props": { "action": "download", "ext": "csv" } },
            { "surface": "home", "event_name": "home.not_allowed", "viewport": "desktop" }
        ]
    });

    let (ingest_status, _) = send(
        router.clone(),
        "POST",
        "/api/analytics/events",
        Some(&user_tok),
        "text/plain",
        Some(batch.to_string()),
    )
    .await;
    assert_eq!(ingest_status, StatusCode::NO_CONTENT);

    let stored_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM product_events").fetch_one(&pool).await.unwrap();
    assert_eq!(stored_count, 13, "unknown event is ignored");

    let leaked: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM product_events WHERE props ? 'prompt_text'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(leaked, 0, "PII props are stripped");

    let ci_id: Uuid = sqlx::query_scalar(
        "INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'web', 'an-ext-1') RETURNING id",
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, user_id, channel, chat_type, chat_id) VALUES ($1, $2, 'web', 'dm', 'an-chat-1') RETURNING id",
    )
    .bind(org_id)
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let _user_msg: Uuid = sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, 'Build me a POS') RETURNING id",
    )
    .bind(session_id)
    .bind(ci_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let reply_msg: Uuid = sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, content, agent_display_name) VALUES ($1, NULL, 'Done!', 'Koda') RETURNING id",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO agent_events (session_id, agent_type, event_type, payload) VALUES \
         ($1, 'coding', 'AgentReplied', '{}'::jsonb), \
         ($1, 'money', 'AgentReplied', '{}'::jsonb), \
         ($1, 'coding', 'ToolExecuted', '{\"is_error\": true}'::jsonb)",
    )
    .bind(session_id)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO message_feedback (message_id, user_id, rating, reasons) VALUES ($1, $2, 'down', ARRAY['wrong_crew'])",
    )
    .bind(reply_msg)
    .bind(user_id)
    .execute(&pool)
    .await
    .unwrap();

    let share_id: Uuid = sqlx::query_scalar(
        "INSERT INTO chat_shares (token, session_id, created_by, scope, mask, files_open, views) VALUES ('tok-an-1', $1, $2, 'chat', true, false, 7) RETURNING id",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    sqlx::query("INSERT INTO shared_page_reports (share_id, reason, reporter) VALUES ($1, 'spam', 'r1')")
        .bind(share_id)
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "INSERT INTO attachments (user_id, session_id, name, mime, kind, size_bytes, storage_key, status, made_by) VALUES \
         ($1, $2, 'note.pdf', 'application/pdf', 'pdf', 1200, 'k1', 'ready', NULL), \
         ($1, $2, 'report.csv', 'text/csv', 'spreadsheet', 500, 'k2', 'ready', 'files')",
    )
    .bind(user_id)
    .bind(session_id)
    .execute(&pool)
    .await
    .unwrap();

    let (ov_status, ov_body) = send(
        router.clone(),
        "GET",
        "/api/admin/analytics/overview?range=7d&viewport=all",
        Some(&admin_tok),
        "application/json",
        None,
    )
    .await;
    assert_eq!(ov_status, StatusCode::OK);
    let ov: Value = serde_json::from_str(&ov_body).unwrap();
    assert_eq!(ov["range"], "7d");
    assert_eq!(ov["daily"].as_array().unwrap().len(), 7);
    assert!(ov["kpis"]["dau"].as_i64().unwrap() >= 1);
    assert_eq!(ov["kpis"]["total_prompts"], 1);
    assert_eq!(ov["kpis"]["total_replies"], 1);
    assert_eq!(ov["kpis"]["shares_created"], 1);
    assert_eq!(ov["kpis"]["shared_views"], 7);
    assert_eq!(ov["kpis"]["positive_feedback_pct"], 0.0);

    let (home_status, home_body) = send(
        router.clone(),
        "GET",
        "/api/admin/analytics/home?range=30d&viewport=desktop",
        Some(&admin_tok),
        "application/json",
        None,
    )
    .await;
    assert_eq!(home_status, StatusCode::OK);
    let home: Value = serde_json::from_str(&home_body).unwrap();
    assert_eq!(home["composer_modes"][0]["key"], "app");
    assert_eq!(home["top_starters"][0]["starter_key"], "pos_qris");
    assert_eq!(home["palette"]["opens"], 1);
    assert_eq!(home["palette"]["zero_result_pct"], 50.0);
    assert_eq!(home["custom_crew_funnel"]["created"], 1);

    let (chat_status, chat_body) = send(
        router.clone(),
        "GET",
        "/api/admin/analytics/chat?range=30d&viewport=all",
        Some(&admin_tok),
        "application/json",
        None,
    )
    .await;
    assert_eq!(chat_status, StatusCode::OK);
    let chat: Value = serde_json::from_str(&chat_body).unwrap();
    assert_eq!(chat["thread_mix"]["group_sessions"], 1);
    assert_eq!(chat["crew_leaderboard"].as_array().unwrap().len(), 2);
    assert_eq!(chat["feature_adoption"]["attachments"], 1);
    assert_eq!(chat["feature_adoption"]["made_files_ready"], 1);
    assert_eq!(chat["feature_adoption"]["made_files_downloaded"], 1);
    assert_eq!(chat["feature_adoption"]["vision_switches"], 1);
    assert_eq!(chat["feature_adoption"]["model_switches"], 1);
    assert_eq!(chat["feedback_reasons"][0]["key"], "wrong_crew");
    assert_eq!(chat["attachment_issues"][0]["diagnostic"], "vision_blocked");
    assert_eq!(chat["shares"]["total_views"], 7);
    assert_eq!(chat["shares"]["open_reports"], 1);

    for section in ["overview", "home", "chat"] {
        let (csv_status, csv_body) = send(
            router.clone(),
            "GET",
            &format!("/api/admin/analytics/export?section={section}&range=7d"),
            Some(&admin_tok),
            "application/json",
            None,
        )
        .await;
        assert_eq!(csv_status, StatusCode::OK);
        assert!(csv_body.lines().count() >= 2, "csv for {section} has header + rows");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn analytics_empty_db_validation_and_rate_limit(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let (admin_tok, _admin_id, _admin_org) =
        register_and_login(router.clone(), &pool, "admin-empty@example.com", true).await;
    let (user_tok, user_id, _user_org) =
        register_and_login(router.clone(), &pool, "builder-limit@example.com", false).await;

    for path in [
        "/api/admin/analytics/overview?range=90d&viewport=mobile",
        "/api/admin/analytics/home?range=7d&viewport=tablet",
        "/api/admin/analytics/chat?range=30d&viewport=desktop",
        "/api/admin/analytics/export?section=unknown&range=90d",
    ] {
        let (status, _) = send(router.clone(), "GET", path, Some(&admin_tok), "application/json", None).await;
        assert_eq!(status, StatusCode::OK, "empty db path {path}");
    }

    let (bad_json, _) = send(
        router.clone(),
        "POST",
        "/api/analytics/events",
        Some(&user_tok),
        "application/json",
        Some("{not-json".to_string()),
    )
    .await;
    assert_eq!(bad_json, StatusCode::BAD_REQUEST);

    let (empty_body, _) = send(
        router.clone(),
        "POST",
        "/api/analytics/events",
        Some(&user_tok),
        "application/json",
        None,
    )
    .await;
    assert_eq!(empty_body, StatusCode::BAD_REQUEST);

    let (only_unknown, _) = send(
        router.clone(),
        "POST",
        "/api/analytics/events",
        Some(&user_tok),
        "application/json",
        Some(json!({ "events": [{ "surface": "home", "event_name": "not.allowed", "viewport": "desktop" }] }).to_string()),
    )
    .await;
    assert_eq!(only_unknown, StatusCode::NO_CONTENT);

    sqlx::query(
        "INSERT INTO product_events (user_id, surface, event_name, viewport, props) \
         SELECT $1, 'home', 'home.view', 'desktop', '{}'::jsonb FROM generate_series(1, 120)",
    )
    .bind(user_id)
    .execute(&pool)
    .await
    .unwrap();

    let (limited, _) = send(
        router.clone(),
        "POST",
        "/api/analytics/events",
        Some(&user_tok),
        "application/json",
        Some(json!({ "events": [{ "surface": "home", "event_name": "home.view", "viewport": "desktop" }] }).to_string()),
    )
    .await;
    assert_eq!(limited, StatusCode::TOO_MANY_REQUESTS);
}

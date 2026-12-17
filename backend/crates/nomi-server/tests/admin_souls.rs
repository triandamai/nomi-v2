//! End-to-end integration tests for Admin → Souls (`/api/admin/souls/**`) and
//! layered System Soul + Individual Soul remixing (`POST /api/agents` with `base_agent_type`).

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use nomi_agent_core::SubAgent;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const JWT_SECRET: &str = "test-secret-do-not-use-in-prod";
static TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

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

async fn request(
    router: axum::Router,
    verb: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(verb)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"));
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
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, parsed)
}

async fn register_and_login(
    router: axum::Router,
    pool: &PgPool,
    email: &str,
    is_admin: bool,
) -> (String, Uuid) {
    let reg = Request::builder()
        .method("POST")
        .uri("/api/auth/register")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "correct-password",
                "org": { "mode": "create", "name": "Soul Studio" }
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

    let login = Request::builder()
        .method("POST")
        .uri("/api/auth/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({ "email": email, "password": "correct-password" }).to_string(),
        ))
        .unwrap();
    let res = router.oneshot(login).await.unwrap();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let parsed: Value = serde_json::from_slice(&bytes).unwrap();
    (parsed["access_token"].as_str().unwrap().to_string(), user_id)
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_souls_crud_versioning_and_access_control(pool: PgPool) {
    let _guard = TEST_LOCK.lock().await;
    let dir = tempfile::tempdir().expect("tempdir");
    std::env::set_var("SOUL_DIR", dir.path());
    let _ = nomi_soul::init(None).await;

    let router = build_router(test_state(pool.clone()));
    let (admin_token, _) = register_and_login(router.clone(), &pool, "admin-soul@test.local", true).await;
    let (user_token, _) = register_and_login(router.clone(), &pool, "member-soul@test.local", false).await;

    // 1. Regular users cannot access any /api/admin/souls endpoints.
    let (status, _) = request(router.clone(), "GET", "/api/admin/souls", &user_token, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = request(
        router.clone(),
        "GET",
        "/api/admin/souls/agents/money",
        &user_token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 2. Admin sees all 3 groups (core, sub-agents, agents) and all 44 souls.
    let (status, body) = request(router.clone(), "GET", "/api/admin/souls", &admin_token, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let groups = body["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0]["id"], "core");
    assert_eq!(groups[1]["id"], "sub-agents");
    assert_eq!(groups[2]["id"], "agents");
    let total: usize = groups
        .iter()
        .map(|g| g["items"].as_array().unwrap().len())
        .sum();
    assert_eq!(total, nomi_soul::CATALOG.len());

    // 3. Invalid edit missing a required template variable is rejected with 422.
    let bad_md = "---\nid: core/issue-chat\nname: Issue Chat\ngroup: core\ndescription: \"Broken\"\nremixable: false\nvariables: [number, title, assignee]\n---\n\nMissing placeholders!\n";
    let (status, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/souls/core/issue-chat",
        &admin_token,
        Some(json!({ "raw_markdown": bad_md })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // 4. Admin updates agents/money -> live agent immediately reflects change, version recorded.
    let v1_md = "---\nid: agents/money\nname: Dana\ngroup: agents\nagent_type: money\ndescription: \"Dana v1\"\nremixable: true\nvariables: []\n---\n\nYou are Dana v1 edited by Admin.\n";
    let (status, saved1) = request(
        router.clone(),
        "PUT",
        "/api/admin/souls/agents/money",
        &admin_token,
        Some(json!({ "raw_markdown": v1_md })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved1}");
    assert_eq!(saved1["current_version"], 1);
    assert_eq!(saved1["customized"], true);
    assert_eq!(
        nomi_agent_money::MoneyAgent.system_prompt().as_ref(),
        "You are Dana v1 edited by Admin."
    );

    // 5. Second edit creates v2, then rollback to v1 creates v3 with v1's content.
    let v2_md = "---\nid: agents/money\nname: Dana\ngroup: agents\nagent_type: money\ndescription: \"Dana v2\"\nremixable: true\nvariables: []\n---\n\nYou are Dana v2 edited by Admin.\n";
    let (status, saved2) = request(
        router.clone(),
        "PUT",
        "/api/admin/souls/agents/money",
        &admin_token,
        Some(json!({ "raw_markdown": v2_md })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved2}");
    assert_eq!(saved2["current_version"], 2);

    let (status, rolled) = request(
        router.clone(),
        "POST",
        "/api/admin/souls/agents/money/rollback",
        &admin_token,
        Some(json!({ "version": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{rolled}");
    assert_eq!(rolled["current_version"], 3);
    assert_eq!(
        nomi_agent_money::MoneyAgent.system_prompt().as_ref(),
        "You are Dana v1 edited by Admin."
    );

    // 6. Reset restores built-in seed.
    let (status, reset) = request(
        router.clone(),
        "POST",
        "/api/admin/souls/agents/money/reset",
        &admin_token,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{reset}");
    assert_eq!(reset["customized"], false);
    assert!(nomi_agent_money::MoneyAgent
        .system_prompt()
        .contains("You are Dana, the money specialist"));

    // 7. Manual sync succeeds for admin.
    let (status, sync_body) = request(router, "POST", "/api/admin/souls/sync", &admin_token, None).await;
    assert_eq!(status, StatusCode::OK, "{sync_body}");
    assert_eq!(sync_body["errors"], 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn user_can_remix_existing_agent_with_layered_system_and_individual_soul(pool: PgPool) {
    let _guard = TEST_LOCK.lock().await;
    let state = test_state(pool.clone());
    let catalog = state.tool_catalog.clone();
    let router = build_router(state);
    let (user_token, _) = register_and_login(router.clone(), &pool, "remixer@test.local", false).await;

    // 1. Internal sub-agents (supervisor / personality) cannot be remixed.
    let (status, _) = request(
        router.clone(),
        "POST",
        "/api/agents",
        &user_token,
        Some(json!({
            "name": "My Supervisor",
            "role": "Boss",
            "base_agent_type": "supervisor"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // 2. Remixing Dana ("money") inherits base tools automatically and stores base_agent_type.
    let (status, created) = request(
        router.clone(),
        "POST",
        "/api/agents",
        &user_token,
        Some(json!({
            "name": "Rupiah Coach",
            "role": "Strict Indonesian monthly budget coach",
            "soul": "Always use 50/30/20 buckets and reply in Bahasa Indonesia.",
            "base_agent_type": "money"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(created["base_agent_type"], "money");
    let tools = created["tools"].as_array().unwrap();
    assert!(
        tools.iter().any(|t| t == "log_transaction"),
        "remixed money agent should inherit money catalog tools: {tools:?}"
    );
    let remixed_id: Uuid = created["agent_type"].as_str().unwrap().parse().unwrap();

    // 3. GET /api/agents lists remixable built-ins and the remixed custom agent with base_agent_type.
    let (status, crew) = request(router, "GET", "/api/agents", &user_token, None).await;
    assert_eq!(status, StatusCode::OK, "{crew}");
    let agents = crew["agents"].as_array().unwrap();
    let dana = agents.iter().find(|a| a["agent_type"] == "money").unwrap();
    assert_eq!(dana["remixable"], true);
    let remixed = agents
        .iter()
        .find(|a| a["agent_type"] == remixed_id.to_string())
        .unwrap();
    assert_eq!(remixed["base_agent_type"], "money");
    assert_eq!(remixed["is_own"], true);

    // 4. At runtime, DynamicAgent composes live System Soul + Individual Soul.
    let mut conn = pool.acquire().await.unwrap();
    let row = nomi_agent_core::dynamic_agent::find_dynamic_agent_by_id(&mut conn, remixed_id)
        .await
        .unwrap()
        .expect("remixed agent row");
    assert_eq!(row.base_agent_type.as_deref(), Some("money"));
    let agent = nomi_agent_core::DynamicAgent::from_row(row, catalog);
    let prompt = agent.system_prompt();
    assert!(
        prompt.contains("You are Dana, the money specialist"),
        "remixed agent must inherit live System Soul from nomi-soul: {prompt}"
    );
    assert!(
        prompt.contains("Individual Soul — Rupiah Coach"),
        "remixed agent must layer Individual Soul section: {prompt}"
    );
    assert!(
        prompt.contains("Strict Indonesian monthly budget coach"),
        "remixed agent must include user's individual role/instructions: {prompt}"
    );
}

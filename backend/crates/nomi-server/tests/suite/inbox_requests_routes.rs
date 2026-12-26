use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const REQUESTS: &str = "/api/inbox/requests";
const LONG_DESCRIPTION: &str = "Send the September invoice for Rp 1.150.000 to budi@warungkopi.id with the PDF attached and a copy to the finance address";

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

async fn call(router: &axum::Router, method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let body = match body {
        Some(body) => {
            builder = builder.header("content-type", "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };
    let response = router.clone().oneshot(builder.body(body).unwrap()).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

struct Person {
    token: String,
    id: Uuid,
    org: Uuid,
}

async fn person(router: &axum::Router, pool: &PgPool, name: &str) -> Person {
    let email = format!("{name}@example.com");
    let credentials = json!({ "email": email, "password": "correct-password" });
    let account = json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": format!("{name} space") } });
    call(router, "POST", "/api/auth/register", None, Some(account)).await;
    let (_, login) = call(router, "POST", "/api/auth/login", None, Some(credentials)).await;
    let (id, org) = sqlx::query_as(
        "SELECT w.user_id, m.org_id FROM web_credentials w JOIN memberships m ON m.user_id = w.user_id WHERE w.email = $1 LIMIT 1",
    )
    .bind(&email)
    .fetch_one(pool)
    .await
    .unwrap();
    Person { token: login["access_token"].as_str().unwrap().to_string(), id, org }
}

async fn chat(pool: &PgPool, owner: &Person, title: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id, title) VALUES ($1, $2, 'web', gen_random_uuid()::text, $3) RETURNING id")
        .bind(owner.org)
        .bind(owner.id)
        .bind(title)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn paused_approval(pool: &PgPool, owner: &Person, session: Uuid) -> Uuid {
    let blocks = json!([{
        "kind": "approval_request", "id": Uuid::nil(), "tool_name": "gmail.send", "description": LONG_DESCRIPTION,
        "input": { "to": "budi@warungkopi.id", "subject": "Invoice" }, "status": "pending", "decided_at": null
    }]);
    let message: Uuid = sqlx::query_scalar("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, 'Approval', $2, 'Tara') RETURNING id")
        .bind(session)
        .bind(blocks)
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'web', $1::text) ON CONFLICT DO NOTHING")
        .bind(owner.id)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status, state) \
         SELECT $1, ci.id, 'workspace', 'awaiting_approval', jsonb_build_object('pending_approval_message_id', $3::text, 'paused_for_approval', true) \
         FROM channel_identities ci WHERE ci.user_id = $2 LIMIT 1",
    )
    .bind(session)
    .bind(owner.id)
    .bind(message.to_string())
    .execute(pool)
    .await
    .unwrap();
    message
}

async fn project(pool: &PgPool, owner: &Person, name: &str) -> Uuid {
    let session = chat(pool, owner, name).await;
    sqlx::query_scalar("INSERT INTO projects (org_id, user_id, session_id, name) VALUES ($1, $2, $3, $4) RETURNING id")
        .bind(owner.org)
        .bind(owner.id)
        .bind(session)
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn requests(router: &axum::Router, who: &Person) -> Value {
    let (status, body) = call(router, "GET", REQUESTS, Some(&who.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

async fn needs_you(router: &axum::Router, who: &Person) -> Value {
    call(router, "GET", "/api/notifications/unread", Some(&who.token), None).await.1["needs_you"].clone()
}

#[sqlx::test(migrations = "../../migrations")]
async fn nothing_waits_on_a_new_person_and_a_visitor_is_refused(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let ana = person(&router, &pool, "ana").await;

    assert_eq!(requests(&router, &ana).await, json!({ "approvals": [], "publish_requests": [], "invites": [], "transfers": [], "count": 0 }));
    assert_eq!(needs_you(&router, &ana).await, json!(0));
    assert_eq!(call(&router, "GET", REQUESTS, None, None).await.0, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_waiting_approval_carries_everything_needed_to_decide_it(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let ana = person(&router, &pool, "ana").await;
    let bo = person(&router, &pool, "bo").await;
    let session = chat(&pool, &ana, "September invoices").await;
    let message = paused_approval(&pool, &ana, session).await;

    let waiting = requests(&router, &ana).await;
    let approval = &waiting["approvals"][0];
    assert_eq!(approval["session_id"], json!(session));
    assert_eq!(approval["message_id"], json!(message));
    assert_eq!(approval["chat"], "September invoices");
    assert_eq!(approval["agent"], "workspace");
    assert_eq!(approval["agent_name"], "Tara");
    assert_eq!(approval["tool_name"], "gmail.send");
    assert_eq!(approval["description"], LONG_DESCRIPTION);
    assert_eq!(approval["input"]["to"], "budi@warungkopi.id");
    assert!(approval["at"].is_string());
    assert_eq!(waiting["count"], 1);
    assert_eq!(needs_you(&router, &ana).await, json!(1));
    assert_eq!(requests(&router, &bo).await["count"], 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_approval_leaves_as_soon_as_its_decided_and_returns_when_a_deny_is_undone(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let ana = person(&router, &pool, "ana").await;
    let session = chat(&pool, &ana, "Invoices").await;
    let message = paused_approval(&pool, &ana, session).await;
    let decide = format!("/api/sessions/{session}/messages/{message}/approval");

    let (status, body) = call(&router, "PUT", &decide, Some(&ana.token), Some(json!({ "decision": "deny" }))).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(requests(&router, &ana).await["approvals"], json!([]));
    assert_eq!(needs_you(&router, &ana).await, json!(0));

    let (status, body) = call(&router, "POST", &format!("{decide}/undo"), Some(&ana.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(requests(&router, &ana).await["approvals"][0]["message_id"], json!(message));
}

#[sqlx::test(migrations = "../../migrations")]
async fn publish_requests_reach_the_projects_admins_only_and_only_while_open(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let ana = person(&router, &pool, "ana").await;
    let bo = person(&router, &pool, "bo").await;
    let stranger = person(&router, &pool, "cici").await;
    let app = project(&pool, &ana, "Kedai Senja").await;
    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'member', 'active')").bind(ana.org).bind(bo.id).execute(&pool).await.unwrap();
    let asked: Uuid = sqlx::query_scalar("INSERT INTO publish_requests (project_id, requested_by, environment, note, files) VALUES ($1, $2, 'production', 'New menu page', '{}') RETURNING id")
        .bind(app)
        .bind(bo.id)
        .fetch_one(&pool)
        .await
        .unwrap();

    let waiting = requests(&router, &ana).await;
    let request = &waiting["publish_requests"][0];
    assert_eq!(request["id"], json!(asked));
    assert_eq!(request["project_id"], json!(app));
    assert_eq!(request["project_name"], "Kedai Senja");
    assert_eq!(request["requested_by_name"], "bo");
    assert_eq!(request["note"], "New menu page");
    assert_eq!(request["environment"], "production");
    assert_eq!(needs_you(&router, &ana).await, json!(1));
    assert_eq!(requests(&router, &bo).await["count"], 0);
    assert_eq!(requests(&router, &stranger).await["count"], 0);

    let (status, body) = call(&router, "POST", &format!("/api/projects/{app}/deploy/requests/{asked}"), Some(&ana.token), Some(json!({ "action": "decline" }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(requests(&router, &ana).await["publish_requests"], json!([]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn invites_and_moves_count_and_survive_mark_all_read_and_reminders_dont_count(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let ana = person(&router, &pool, "ana").await;
    let bo = person(&router, &pool, "bo").await;
    let (status, body) = call(&router, "POST", &format!("/api/orgs/{}/invites", ana.org), Some(&ana.token), Some(json!({ "email": "bo@example.com", "role": "member" }))).await;
    assert!(status.is_success(), "{status} {body}");
    let app = project(&pool, &ana, "Prezip").await;
    let (status, body) = call(&router, "POST", &format!("/api/projects/{app}/transfer"), Some(&ana.token), Some(json!({ "target_org_id": bo.org, "confirm_name": "Prezip" }))).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let session = chat(&pool, &bo, "Kala").await;
    for (title, state) in [("Pay PLN", "fired"), ("Call Siti", "active"), ("Buy milk", "done")] {
        sqlx::query("INSERT INTO reminders (user_id, session_id, title, due_at, status) VALUES ($1, $2, $3, now(), $4)").bind(bo.id).bind(session).bind(title).bind(state).execute(&pool).await.unwrap();
    }

    let waiting = requests(&router, &bo).await;
    assert_eq!(waiting["invites"][0]["org_name"], "ana space");
    assert_eq!(waiting["invites"][0]["inviter"], "ana");
    assert!(waiting["invites"][0]["created_at"].is_string());
    assert_eq!(waiting["transfers"][0]["project_name"], "Prezip");
    assert_eq!(waiting["reminders"], Value::Null);
    assert_eq!(waiting["count"], 2);
    assert_eq!(needs_you(&router, &bo).await, json!(2));

    let (status, _) = call(&router, "POST", "/api/notifications/read-all", Some(&bo.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, unread) = call(&router, "GET", "/api/notifications/unread", Some(&bo.token), None).await;
    assert_eq!((unread["unread"].as_i64(), unread["needs_you"].as_i64()), (Some(0), Some(2)));

    let code = waiting["invites"][0]["code"].as_str().unwrap();
    assert!(call(&router, "POST", &format!("/api/invites/{code}/decline"), Some(&bo.token), None).await.0.is_success());
    assert_eq!(needs_you(&router, &bo).await, json!(1));
}

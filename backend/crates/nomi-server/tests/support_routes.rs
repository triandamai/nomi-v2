//! The support agent and its knowledge base, admins switching models off, maintenance mode,
//! and importing code into a project.
use std::io::Write;

use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const SECRET: &str = "test-secret-do-not-use-in-prod";

fn test_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        jwt_secret: SECRET.to_string(),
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

async fn send(router: axum::Router, method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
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
    (status, if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::Null) })
}

async fn register(router: axum::Router, pool: &PgPool, email: &str, admin: bool) -> String {
    send(
        router.clone(),
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } })),
    )
    .await;
    if admin {
        sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1)")
            .bind(email)
            .execute(pool)
            .await
            .unwrap();
    }
    let (_, body) = send(router, "POST", "/api/auth/login", None, Some(json!({ "email": email, "password": "correct-password" }))).await;
    body["access_token"].as_str().unwrap().to_string()
}

#[sqlx::test(migrations = "../../migrations")]
async fn support_answers_from_articles_and_drafts_the_gaps(pool: PgPool) {
    std::env::set_var("LLM_PROVIDER", "fake");
    let router = build_router(test_state(pool.clone()));
    let admin = register(router.clone(), &pool, "admin@acme.test", true).await;
    let member = register(router.clone(), &pool, "ana@acme.test", false).await;

    // Only admins manage the knowledge base.
    let (status, _) = send(router.clone(), "GET", "/api/admin/support/articles", Some(&member), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, article) = send(
        router.clone(),
        "POST",
        "/api/admin/support/articles",
        Some(&admin),
        Some(json!({ "title": "Getting a refund", "body": "Refunds are issued within 14 days from Settings > Billing.", "tags": ["billing"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{article}");

    let (status, key) = send(router.clone(), "POST", "/api/admin/support/keys", Some(&admin), Some(json!({ "name": "Acme web", "product_name": "Acme" }))).await;
    assert_eq!(status, StatusCode::CREATED);
    let secret = key["secret"].as_str().unwrap().to_string();
    assert!(secret.starts_with("nsk_"));

    // Without a key, or with a wrong one, nothing is answered.
    let (status, _) = send(router.clone(), "POST", "/api/support/v1/ask", None, Some(json!({ "question": "refund?" }))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(router.clone(), "POST", "/api/support/v1/ask", Some("nsk_wrong"), Some(json!({ "question": "refund?" }))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // A question the knowledge base covers is answered (the fake model gives no JSON, so a
    // reply grounded in found articles counts).
    let (status, answer) = send(router.clone(), "POST", "/api/support/v1/ask", Some(&secret), Some(json!({ "question": "How do I get a refund?", "customer": "c-1" }))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["answered"], true);
    assert_eq!(answer["gen_ui_enabled"], false);
    assert_eq!(answer["sources"][0]["title"], "Getting a refund");

    // One it doesn't cover is drafted for the admins, once however often it's asked.
    for _ in 0..2 {
        let (status, answer) = send(router.clone(), "POST", "/api/support/v1/ask", Some(&secret), Some(json!({ "question": "Can I export my data to CSV?" }))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(answer["answered"], false);
    }
    let (_, drafts) = send(router.clone(), "GET", "/api/admin/support/drafts", Some(&admin), None).await;
    assert_eq!(drafts.as_array().unwrap().len(), 1, "{drafts}");
    assert_eq!(drafts[0]["times_asked"], 2);
    let draft_id = drafts[0]["id"].as_str().unwrap();

    // Publishing the draft makes an article and closes the draft.
    let (status, published) = send(
        router.clone(),
        "POST",
        &format!("/api/admin/support/drafts/{draft_id}/publish"),
        Some(&admin),
        Some(json!({ "title": "Exporting your data", "body": "Use Settings > Export to download a CSV." })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{published}");
    let (_, open) = send(router.clone(), "GET", "/api/admin/support/drafts", Some(&admin), None).await;
    assert!(open.as_array().unwrap().is_empty());
    let (status, _) = send(
        router.clone(),
        "POST",
        "/api/gen-ui-sources",
        Some(&admin),
        Some(json!({ "name": "Support UI", "kind": "markdown", "content": "# Button", "select": true })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, answer) = send(router.clone(), "POST", "/api/support/v1/ask", Some(&secret), Some(json!({ "question": "How do I export data?" }))).await;
    assert_eq!(answer["answered"], true);
    assert_eq!(answer["gen_ui_enabled"], true);

    let (_, questions) = send(router.clone(), "GET", "/api/admin/support/questions", Some(&admin), None).await;
    assert_eq!(questions.as_array().unwrap().len(), 4);
    assert_eq!(questions[0]["gen_ui_enabled"], true);

    // A revoked key stops working.
    let key_id = key["id"].as_str().unwrap();
    let (status, _) = send(router.clone(), "DELETE", &format!("/api/admin/support/keys/{key_id}"), Some(&admin), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(router, "POST", "/api/support/v1/ask", Some(&secret), Some(json!({ "question": "refund?" }))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn switched_off_models_are_not_offered_and_the_default_stays_on(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin = register(router.clone(), &pool, "admin@acme.test", true).await;
    let member = register(router.clone(), &pool, "ana@acme.test", false).await;
    let mut ids = Vec::new();
    for label in ["Main", "Spare"] {
        let (status, model) = send(
            router.clone(),
            "POST",
            "/api/admin/settings/llm/models",
            Some(&admin),
            Some(json!({ "label": label, "provider": "fake", "model_id": "", "api_key": "" })),
        )
        .await;
        assert!(status.is_success(), "{model}");
        ids.push(model["id"].as_str().unwrap().to_string());
    }
    // The first one is the default: it can't be switched off.
    let (status, _) = send(router.clone(), "PUT", &format!("/api/admin/settings/llm/models/{}/enabled", ids[0]), Some(&admin), Some(json!({ "enabled": false }))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = send(router.clone(), "PUT", &format!("/api/admin/settings/llm/models/{}/enabled", ids[1]), Some(&admin), Some(json!({ "enabled": false }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, models) = send(router.clone(), "GET", "/api/llm/models", Some(&member), None).await;
    let offered: Vec<_> = models["admin_models"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_string()).collect();
    assert_eq!(offered, vec![ids[0].clone()]);
    let (status, _) = send(router.clone(), "PUT", "/api/llm/selection", Some(&member), Some(json!({ "kind": "admin", "admin_model_id": ids[1] }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, listed) = send(router, "GET", "/api/admin/settings/llm/models", Some(&admin), None).await;
    assert_eq!(listed[1]["enabled"], false);
}

#[sqlx::test(migrations = "../../migrations")]
async fn maintenance_mode_is_public_to_read_and_admin_to_change(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin = register(router.clone(), &pool, "admin@acme.test", true).await;
    let member = register(router.clone(), &pool, "ana@acme.test", false).await;
    let (status, state) = send(router.clone(), "GET", "/api/maintenance", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(state["enabled"], false);
    let (status, _) = send(router.clone(), "PUT", "/api/admin/maintenance", Some(&member), Some(json!({ "enabled": true }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, state) = send(router.clone(), "PUT", "/api/admin/maintenance", Some(&admin), Some(json!({ "enabled": true, "message": "Upgrading the database" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(state["message"], "Upgrading the database");
    let (_, state) = send(router.clone(), "GET", "/api/maintenance", None, None).await;
    assert_eq!(state["enabled"], true);
    // The admin page reads it back from the admin route; members can't.
    let (status, state) = send(router.clone(), "GET", "/api/admin/maintenance", Some(&admin), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(state["message"], "Upgrading the database");
    let (status, _) = send(router, "GET", "/api/admin/maintenance", Some(&member), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_zip_of_existing_code_is_imported_into_the_project(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let token = register(router.clone(), &pool, "ana@acme.test", false).await;
    let (_, orgs) = send(router.clone(), "GET", "/api/orgs", Some(&token), None).await;
    let org_id = orgs["orgs"][0]["id"].as_str().unwrap().to_string();
    send(router.clone(), "PUT", "/api/preferences/project-org", Some(&token), Some(json!({ "org_id": org_id }))).await;
    let (_, created) = send(router.clone(), "POST", "/api/projects", Some(&token), None).await;
    let project_id: Uuid = created["project_id"].as_str().unwrap().parse().unwrap();

    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (path, content) in [
        ("shop-main/package.json", r#"{"dependencies":{"react":"^18"}}"#),
        ("shop-main/src/App.tsx", "export default () => null"),
        ("shop-main/node_modules/react/index.js", "x"),
    ] {
        writer.start_file(path, zip::write::SimpleFileOptions::default()).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    let bytes = writer.finish().unwrap().into_inner();
    let request = Request::builder()
        .method("POST")
        .uri(format!("/api/projects/{project_id}/import"))
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/zip")
        .body(Body::from(bytes))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let result: Value = serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(result["imported"], 2);
    assert_eq!(result["skipped"], 1);
    assert_eq!(result["stack"], "react");

    let (_, project) = send(router, "GET", &format!("/api/projects/{project_id}"), Some(&token), None).await;
    let paths: Vec<_> = project["files"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap().to_string()).collect();
    assert_eq!(paths, ["package.json", "src/App.tsx"]);
    assert_eq!(project["stack"], "react");
}

#[sqlx::test(migrations = "../../migrations")]
async fn org_support_keys_respect_admin_whitelist_and_track_sub_sessions(pool: PgPool) {
    std::env::set_var("LLM_PROVIDER", "fake");
    let router = build_router(test_state(pool.clone()));
    let admin = register(router.clone(), &pool, "admin@acme.test", true).await;
    let creator = register(router.clone(), &pool, "creator@acme.test", false).await;
    let other = register(router.clone(), &pool, "other@acme.test", false).await;

    let creator_id: String = sqlx::query_scalar::<_, Uuid>("SELECT user_id FROM web_credentials WHERE email = $1")
        .bind("creator@acme.test")
        .fetch_one(&pool)
        .await
        .unwrap()
        .to_string();
    let (_, creator_orgs) = send(router.clone(), "GET", "/api/orgs", Some(&creator), None).await;
    let creator_org_id = creator_orgs["orgs"][0]["id"].as_str().unwrap().to_string();
    let (_, other_orgs) = send(router.clone(), "GET", "/api/orgs", Some(&other), None).await;
    let other_org_id = other_orgs["orgs"][0]["id"].as_str().unwrap().to_string();

    // Default mode is off: neither user can create org support keys.
    let (status, list) = send(router.clone(), "GET", &format!("/api/orgs/{creator_org_id}/support/keys"), Some(&creator), None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list["enabled"], false);
    let (status, _) = send(
        router.clone(),
        "POST",
        &format!("/api/orgs/{creator_org_id}/support/keys"),
        Some(&creator),
        Some(json!({ "name": "Portfolio" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Admin enables whitelist for creator only.
    let (status, cfg) = send(
        router.clone(),
        "PUT",
        "/api/admin/configuration/support_feature",
        Some(&admin),
        Some(json!({ "values": { "mode": "whitelist", "whitelist": creator_id } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{cfg}");

    // Other user is still blocked.
    let (status, other_list) = send(router.clone(), "GET", &format!("/api/orgs/{other_org_id}/support/keys"), Some(&other), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(other_list["enabled"], false);

    // Whitelisted creator creates a key with GenUI catalog + markdown KB.
    let (status, created) = send(
        router.clone(),
        "POST",
        &format!("/api/orgs/{creator_org_id}/support/keys"),
        Some(&creator),
        Some(json!({
            "name": "Portfolio AI",
            "product_name": "Trianda Portfolio",
            "gen_ui_enabled": true,
            "gen_ui_catalog": "- ProjectCard { title, url }\n- ContactCTA { email }",
            "kb_source_type": "markdown",
            "kb_markdown": "# About\nI build AI-native apps and Rust backends."
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let key_id = created["id"].as_str().unwrap().to_string();
    let secret = created["secret"].as_str().unwrap().to_string();
    let webhook_secret = created["webhook_secret"].as_str().unwrap().to_string();
    let parent_session_id: Uuid = created["parent_session_id"].as_str().unwrap().parse().unwrap();
    assert!(secret.starts_with("nsk_"));
    assert!(webhook_secret.starts_with("whsec_"));

    // Parent session was created in sessions table.
    let parent_chat_type: String = sqlx::query_scalar("SELECT chat_type FROM sessions WHERE id = $1")
        .bind(parent_session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(parent_chat_type, "support_parent");

    // Visitor asks with session_id -> creates sub-session under parent_session_id and persists messages.
    let (status, ans1) = send(
        router.clone(),
        "POST",
        "/api/support/v1/ask",
        Some(&secret),
        Some(json!({ "question": "What do you build?", "session_id": "visitor-42", "customer": "Recruiter" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ans1}");
    assert_eq!(ans1["answered"], true);
    assert_eq!(ans1["gen_ui_enabled"], true);
    assert_eq!(ans1["session_id"], "visitor-42");
    let sub_session_id: Uuid = ans1["sub_session_id"].as_str().unwrap().parse().unwrap();

    let (sub_parent, ext_ref): (Option<Uuid>, Option<String>) =
        sqlx::query_as("SELECT parent_session_id, external_ref_id FROM sessions WHERE id = $1")
            .bind(sub_session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(sub_parent, Some(parent_session_id));
    assert_eq!(ext_ref.as_deref(), Some("visitor-42"));

    // Follow-up with the same session_id reuses the exact same sub-session.
    let (status, ans2) = send(
        router.clone(),
        "POST",
        "/api/support/v1/ask",
        Some(&secret),
        Some(json!({ "question": "Do you write Rust?", "session_id": "visitor-42" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ans2}");
    assert_eq!(ans2["sub_session_id"].as_str().unwrap(), sub_session_id.to_string());

    let msg_count: i64 = sqlx::query_scalar("SELECT count(*) FROM messages WHERE session_id = $1")
        .bind(sub_session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(msg_count, 4);

    // Top-level GET /api/sessions shows the parent support chat (with sub_session_count = 1),
    // NOT individual visitor sub-sessions.
    let (status, top_sessions) = send(router.clone(), "GET", "/api/sessions", Some(&creator), None).await;
    assert_eq!(status, StatusCode::OK, "{top_sessions}");
    let sessions_arr = top_sessions["sessions"].as_array().unwrap();
    assert!(sessions_arr.iter().any(|s| s["id"] == parent_session_id.to_string() && s["sub_session_count"] == 1));
    assert!(!sessions_arr.iter().any(|s| s["id"] == sub_session_id.to_string()));

    // GET /api/sessions/:parent_id/sub-sessions returns the visitor sub-session.
    let (status, sub_list) = send(
        router.clone(),
        "GET",
        &format!("/api/sessions/{parent_session_id}/sub-sessions"),
        Some(&creator),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sub_list}");
    assert_eq!(sub_list["parent"]["id"], parent_session_id.to_string());
    let sub_arr = sub_list["sessions"].as_array().unwrap();
    assert_eq!(sub_arr.len(), 1);
    assert_eq!(sub_arr[0]["id"], sub_session_id.to_string());
    assert_eq!(sub_arr[0]["external_ref_id"], "visitor-42");

    // GET /api/sessions/:sub_id returns metadata including parent_session_id and parent_title.
    let (status, single_sub) = send(router.clone(), "GET", &format!("/api/sessions/{sub_session_id}"), Some(&creator), None).await;
    assert_eq!(status, StatusCode::OK, "{single_sub}");
    assert_eq!(single_sub["parent_session_id"], parent_session_id.to_string());
    assert_eq!(single_sub["parent_title"], "Support: Portfolio AI");

    // PATCH rotates webhook secret and supports switching GenUI source to llms_txt/url.
    let (status, updated) = send(
        router.clone(),
        "PATCH",
        &format!("/api/orgs/{creator_org_id}/support/keys/{key_id}"),
        Some(&creator),
        Some(json!({
            "rotate_webhook_secret": true,
            "gen_ui_source_type": "llms_txt",
            "gen_ui_url": "https://example.com/llms.txt"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_ne!(updated["webhook_secret"].as_str().unwrap(), webhook_secret);
    assert_eq!(updated["gen_ui_source_type"], "llms_txt");
    assert_eq!(updated["gen_ui_url"], "https://example.com/llms.txt");

    // Admin switches mode to "on" -> other user now sees feature enabled.
    let (status, _) = send(
        router.clone(),
        "PUT",
        "/api/admin/configuration/support_feature",
        Some(&admin),
        Some(json!({ "values": { "mode": "on", "whitelist": "" } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, other_list) = send(router.clone(), "GET", &format!("/api/orgs/{other_org_id}/support/keys"), Some(&other), None).await;
    assert_eq!(other_list["enabled"], true);

    // Revoking the org key stops /api/support/v1/ask.
    let (status, _) = send(router.clone(), "DELETE", &format!("/api/orgs/{creator_org_id}/support/keys/{key_id}"), Some(&creator), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(router, "POST", "/api/support/v1/ask", Some(&secret), Some(json!({ "question": "Still active?" }))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}


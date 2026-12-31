use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const SECRET: &str = "test-secret-do-not-use-in-prod";

fn test_state(pool: PgPool) -> AppState {
    // The fake providers below listen on 127.0.0.1, which connections otherwise refuse.
    std::env::set_var("NOMI_WEB_ALLOW_PRIVATE", "1");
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

async fn request(router: axum::Router, method: &str, uri: &str, body: Value, bearer: Option<&str>) -> (StatusCode, Value, String) {
    let mut builder = Request::builder().method(method).uri(uri).header("content-type", "application/json");
    if let Some(token) = bearer {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let response = router.oneshot(builder.body(Body::from(body.to_string())).unwrap()).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&bytes).to_string();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null), text)
}

async fn sign_up(router: axum::Router, email: &str) -> String {
    let body = json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } });
    request(router.clone(), "POST", "/api/auth/register", body, None).await;
    let (_, login, _) = request(router, "POST", "/api/auth/login", json!({ "email": email, "password": "correct-password" }), None).await;
    login["access_token"].as_str().unwrap().to_string()
}

async fn sign_up_admin(router: axum::Router, pool: &PgPool, email: &str) -> String {
    let body = json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } });
    request(router.clone(), "POST", "/api/auth/register", body, None).await;
    sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1)")
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    let (_, login, _) = request(router, "POST", "/api/auth/login", json!({ "email": email, "password": "correct-password" }), None).await;
    login["access_token"].as_str().unwrap().to_string()
}

/// A provider speaking OpenAI's API: lists one model and answers chats, for `key` only.
async fn openai_like(key: &str) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(header("authorization", format!("Bearer {key}").as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [{ "id": "gpt-5" }] })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .and(header("authorization", format!("Bearer {key}").as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n",
            "text/event-stream",
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET")).and(path("/v1/models")).respond_with(ResponseTemplate::new(401)).mount(&server).await;
    server
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_catalog_lists_providers_but_not_their_models(pool: PgPool) {
    let router = build_router(test_state(pool));
    let token = sign_up(router.clone(), "cat@example.com").await;

    let (status, _, _) = request(router.clone(), "GET", "/api/llm/providers", Value::Null, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, body, _) = request(router.clone(), "GET", "/api/llm/providers", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    let providers = body["providers"].as_array().unwrap();
    assert_eq!(providers[0]["id"], "opencode");
    assert_eq!(providers[0]["recommended"], true);
    assert_eq!(providers[0]["icon"], "/provider-logos/opencode.svg");
    assert!(providers[0]["model_count"].as_u64().unwrap() > 0);
    assert!(providers[0].get("models").is_none());
    assert!(providers.iter().all(|p| p["id"] != "github-copilot"));
    assert_eq!(providers.last().unwrap()["auth_type"], "custom_endpoint");

    let (status, body, _) = request(router.clone(), "GET", "/api/llm/providers/anthropic/models", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["models"].as_array().unwrap().iter().any(|m| m["id"] == "claude-haiku-4-5" && m["cost"]["input"].as_f64().is_some()));

    let (status, body, _) = request(router, "GET", "/api/llm/providers/nope/models", Value::Null, Some(&token)).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::NOT_FOUND, Some("not_found")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_person_connects_a_provider_and_its_key_never_comes_back(pool: PgPool) {
    let provider = openai_like("sk-ana-1234").await;
    let router = build_router(test_state(pool));
    let ana = sign_up(router.clone(), "ana@example.com").await;
    let budi = sign_up(router.clone(), "budi@example.com").await;

    let connect = json!({ "provider_id": "openai", "api_key": "sk-ana-1234", "base_url": provider.uri() });
    let (status, body, text) = request(router.clone(), "POST", "/api/llm/connections", connect.clone(), Some(&ana)).await;
    assert_eq!(status, StatusCode::CREATED, "{text}");
    assert_eq!(body["provider_id"], "openai");
    assert_eq!(body["auth_type"], "api_key");
    assert_eq!(body["api_key_masked"], "...1234");
    assert!(!text.contains("sk-ana-1234"));

    let (_, list, text) = request(router.clone(), "GET", "/api/llm/connections", Value::Null, Some(&ana)).await;
    assert_eq!(list["connections"].as_array().unwrap().len(), 1);
    assert!(!text.contains("sk-ana-1234"));
    // No call has been made with it yet.
    assert_eq!((&list["connections"][0]["status"], &list["connections"][0]["checked_at"]), (&json!("ok"), &Value::Null));
    let (_, theirs, _) = request(router.clone(), "GET", "/api/llm/connections", Value::Null, Some(&budi)).await;
    assert!(theirs["connections"].as_array().unwrap().is_empty());

    let (status, body, _) = request(router, "POST", "/api/llm/connections", connect, Some(&ana)).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::CONFLICT, Some("already_connected")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_key_the_provider_refuses_is_not_saved(pool: PgPool) {
    let provider = openai_like("sk-real").await;
    let router = build_router(test_state(pool));
    let ana = sign_up(router.clone(), "ana@example.com").await;

    let connect = json!({ "provider_id": "openai", "api_key": "sk-wrong", "base_url": provider.uri() });
    let (status, body, _) = request(router.clone(), "POST", "/api/llm/connections", connect, Some(&ana)).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("key_rejected")));

    let (status, body, _) = request(router.clone(), "POST", "/api/llm/connections", json!({ "provider_id": "openai" }), Some(&ana)).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("key_required")));
    let (status, body, _) = request(router.clone(), "POST", "/api/llm/connections", json!({ "provider_id": "github-copilot", "api_key": "x" }), Some(&ana)).await;
    assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("unknown_provider")));

    let (_, list, _) = request(router, "GET", "/api/llm/connections", Value::Null, Some(&ana)).await;
    assert!(list["connections"].as_array().unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_custom_endpoint_connects_with_its_own_url_and_headers(pool: PgPool) {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/gw/v1/models"))
        .and(header("x-team", "nomi"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [{ "id": "llama-4" }] })))
        .mount(&server)
        .await;
    let router = build_router(test_state(pool));
    let ana = sign_up(router.clone(), "ana@example.com").await;

    let custom = |extra: Value| {
        let mut body = json!({ "provider_id": "custom", "label": "Team gateway", "base_url": format!("{}/gw/v1", server.uri()), "headers": [{ "name": "X-Team", "value": "nomi" }] });
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        body
    };
    for (extra, code) in [
        (json!({ "label": "" }), "label_required"),
        (json!({ "base_url": null }), "base_url_required"),
        (json!({ "base_url": "ftp://gw.example.com" }), "base_url_invalid"),
        (json!({ "headers": [{ "name": "Bad Name", "value": "x" }] }), "header_invalid"),
        (json!({ "headers": [{ "name": "Authorization", "value": "x" }] }), "header_invalid"),
    ] {
        let (status, body, _) = request(router.clone(), "POST", "/api/llm/connections", custom(extra.clone()), Some(&ana)).await;
        assert_eq!((status, body["error"].as_str()), (StatusCode::BAD_REQUEST, Some(code)), "{extra}");
    }

    let (status, body, text) = request(router.clone(), "POST", "/api/llm/connections", custom(json!({})), Some(&ana)).await;
    assert_eq!(status, StatusCode::CREATED, "{text}");
    assert_eq!(body["auth_type"], "custom_endpoint");
    assert_eq!(body["kind"], "openai_compatible");
    assert_eq!(body["header_names"], json!(["X-Team"]));
    assert!(body["api_key_masked"].is_null());
    assert!(!text.contains("\"nomi\""), "header values never come back");

    let id = body["id"].as_str().unwrap();
    let (status, models, _) = request(router, "POST", &format!("/api/llm/connections/{id}/models"), Value::Null, Some(&ana)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(models["models"], json!([{ "id": "llama-4", "label": null, "context": null, "capabilities": [], "recommended": false }]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_person_runs_on_a_model_from_their_provider_until_they_disconnect_it(pool: PgPool) {
    let provider = openai_like("sk-ana").await;
    let router = build_router(test_state(pool));
    let ana = sign_up(router.clone(), "ana@example.com").await;
    let budi = sign_up(router.clone(), "budi@example.com").await;
    let connect = json!({ "provider_id": "openai", "api_key": "sk-ana", "base_url": provider.uri() });
    let (_, connection, _) = request(router.clone(), "POST", "/api/llm/connections", connect, Some(&ana)).await;
    let id = connection["id"].as_str().unwrap();

    // Someone else can't pick, read the models of, or remove it.
    let pick = json!({ "kind": "connection", "connection_id": id, "model_id": "gpt-5", "label": "GPT-5" });
    let (status, _, _) = request(router.clone(), "PUT", "/api/llm/selection", pick.clone(), Some(&budi)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = request(router.clone(), "POST", &format!("/api/llm/connections/{id}/models"), Value::Null, Some(&budi)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = request(router.clone(), "DELETE", &format!("/api/llm/connections/{id}"), Value::Null, Some(&budi)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _, text) = request(router.clone(), "PUT", "/api/llm/selection", pick, Some(&ana)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{text}");
    let (_, models, _) = request(router.clone(), "GET", "/api/llm/models", Value::Null, Some(&ana)).await;
    assert_eq!(models["selection"], json!({ "kind": "connection", "connection_id": id, "provider_id": "openai", "label": "GPT-5", "model_id": "gpt-5" }));

    let (status, _, _) = request(router.clone(), "DELETE", &format!("/api/llm/connections/{id}"), Value::Null, Some(&ana)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, models, _) = request(router, "GET", "/api/llm/models", Value::Null, Some(&ana)).await;
    assert!(models["selection"].is_null());
}

#[sqlx::test(migrations = "../../migrations")]
async fn admins_connect_providers_for_everyone_and_add_their_models(pool: PgPool) {
    let provider = openai_like("sk-shared").await;
    let router = build_router(test_state(pool.clone()));
    let admin = sign_up_admin(router.clone(), &pool, "admin@example.com").await;
    let person = sign_up(router.clone(), "person@example.com").await;

    let (status, _, _) = request(router.clone(), "GET", "/api/admin/settings/llm/connections", Value::Null, Some(&person)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let connect = json!({ "provider_id": "openai", "api_key": "sk-shared", "base_url": provider.uri() });
    let (status, connection, text) = request(router.clone(), "POST", "/api/admin/settings/llm/connections", connect, Some(&admin)).await;
    assert_eq!(status, StatusCode::CREATED, "{text}");
    let id = connection["id"].as_str().unwrap();
    // It's the instance's: not in the admin's own list.
    let (_, own, _) = request(router.clone(), "GET", "/api/llm/connections", Value::Null, Some(&admin)).await;
    assert!(own["connections"].as_array().unwrap().is_empty());

    let (status, live, _) = request(router.clone(), "POST", &format!("/api/admin/settings/llm/connections/{id}/models"), Value::Null, Some(&admin)).await;
    assert_eq!((status, live["models"][0]["id"].as_str()), (StatusCode::OK, Some("gpt-5")));

    let model = json!({ "label": "GPT-5", "connection_id": id, "model_id": "gpt-5", "input_usd_per_mtok": 1.25 });
    let (status, created, text) = request(router.clone(), "POST", "/api/admin/settings/llm/models", model, Some(&admin)).await;
    assert_eq!(status, StatusCode::CREATED, "{text}");
    assert_eq!(created["connection_id"], id);
    assert_eq!(created["connection_label"], "OpenAI");
    assert_eq!(created["provider"], "openai");
    assert_eq!(created["api_key_masked"], "");

    let (_, list, _) = request(router.clone(), "GET", "/api/admin/settings/llm/connections", Value::Null, Some(&admin)).await;
    assert_eq!(list["connections"][0]["models_in_use"], json!(["GPT-5"]));

    // People see where the model runs by name, not the client Nomi uses for it.
    let (_, offered, _) = request(router.clone(), "GET", "/api/llm/models", Value::Null, Some(&person)).await;
    assert_eq!(offered["admin_models"][0]["provider_label"], "OpenAI");

    // Disconnecting a provider its models still run on takes those models with it, the default too.
    let (status, _, text) = request(router.clone(), "DELETE", &format!("/api/admin/settings/llm/connections/{id}"), Value::Null, Some(&admin)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{text}");
    let (_, list, _) = request(router.clone(), "GET", "/api/admin/settings/llm/connections", Value::Null, Some(&admin)).await;
    assert!(list["connections"].as_array().unwrap().is_empty());
    let (_, models, _) = request(router, "GET", "/api/admin/settings/llm/models", Value::Null, Some(&admin)).await;
    assert_eq!(models, json!([]));
}

/// A provider speaking OpenAI's API that lists an embedding model, for these keys only.
async fn openai_embeddings(keys: &[&str]) -> MockServer {
    let server = MockServer::start().await;
    for key in keys {
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .and(header("authorization", format!("Bearer {key}").as_str()))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [{ "id": "gpt-5" }, { "id": "text-embedding-3-small" }] })))
            .mount(&server)
            .await;
    }
    server
}

#[sqlx::test(migrations = "../../migrations")]
async fn embedding_runs_on_a_provider_already_connected(pool: PgPool) {
    let provider = openai_embeddings(&["sk-shared", "sk-rotated"]).await;
    let router = build_router(test_state(pool.clone()));
    let admin = sign_up_admin(router.clone(), &pool, "admin@example.com").await;
    let connect = json!({ "provider_id": "openai", "api_key": "sk-shared", "base_url": provider.uri() });
    let (_, connection, _) = request(router.clone(), "POST", "/api/admin/settings/llm/connections", connect, Some(&admin)).await;
    let id = connection["id"].as_str().unwrap();

    // Its models are found with the connection's own key: nothing is typed again.
    let (status, found, text) = request(router.clone(), "POST", "/api/admin/settings/embedding/fetch-models", json!({ "connection_id": id }), Some(&admin)).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert_eq!(found["models"], json!([{ "id": "text-embedding-3-small", "label": null }]));

    let save = json!({ "connection_id": id, "model_id": "text-embedding-3-small" });
    let (status, saved, text) = request(router.clone(), "PUT", "/api/admin/settings/embedding", save, Some(&admin)).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert_eq!((saved["provider"].as_str(), saved["connection_id"].as_str(), saved["connection_label"].as_str()), (Some("openai"), Some(id), Some("OpenAI")));
    let (_, read, _) = request(router.clone(), "GET", "/api/admin/settings/embedding", Value::Null, Some(&admin)).await;
    assert_eq!((read["connection_id"].as_str(), read["model_id"].as_str()), (Some(id), Some("text-embedding-3-small")));

    // A key changed on the provider is the key embedding uses.
    let (status, _, text) = request(router.clone(), "PUT", &format!("/api/admin/settings/llm/connections/{id}"), json!({ "api_key": "sk-rotated" }), Some(&admin)).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let config = nomi_server::bootstrap::stored_embedding_config(&pool, &nomi_test_support::TEST_SETTINGS_KEY).await.unwrap();
    assert_eq!((config.api_key.as_str(), config.base_url.as_deref(), config.model_id.as_str()), ("sk-rotated", Some(provider.uri().as_str()), "text-embedding-3-small"));

    // Disconnected, embedding keeps the last key it had rather than stopping.
    request(router.clone(), "DELETE", &format!("/api/admin/settings/llm/connections/{id}"), Value::Null, Some(&admin)).await;
    let (_, read, _) = request(router, "GET", "/api/admin/settings/embedding", Value::Null, Some(&admin)).await;
    assert_eq!((read["connection_id"].clone(), read["provider"].as_str()), (Value::Null, Some("openai")));
    let config = nomi_server::bootstrap::stored_embedding_config(&pool, &nomi_test_support::TEST_SETTINGS_KEY).await.unwrap();
    assert_eq!(config.api_key, "sk-rotated");
}

#[sqlx::test(migrations = "../../migrations")]
async fn embedding_refuses_a_provider_that_cannot_embed(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin = sign_up_admin(router.clone(), &pool, "admin@example.com").await;
    sqlx::query("INSERT INTO llm_provider_connections (provider_id, label, kind, auth_type) VALUES ('deepseek', 'DeepSeek', 'deepseek', 'api_key')").execute(&pool).await.unwrap();
    let (id,): (uuid::Uuid,) = sqlx::query_as("SELECT id FROM llm_provider_connections").fetch_one(&pool).await.unwrap();
    let save = json!({ "connection_id": id, "model_id": "embed" });
    let (status, _, text) = request(router.clone(), "PUT", "/api/admin/settings/embedding", save, Some(&admin)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{text}");
    let (status, _, _) = request(router, "PUT", "/api/admin/settings/embedding", json!({ "connection_id": uuid::Uuid::new_v4(), "model_id": "embed" }), Some(&admin)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_admin_edits_a_model_from_a_provider_without_a_key(pool: PgPool) {
    let provider = openai_like("sk-shared").await;
    let router = build_router(test_state(pool.clone()));
    let admin = sign_up_admin(router.clone(), &pool, "admin@example.com").await;
    let connect = json!({ "provider_id": "openai", "api_key": "sk-shared", "base_url": provider.uri() });
    let (_, connection, _) = request(router.clone(), "POST", "/api/admin/settings/llm/connections", connect, Some(&admin)).await;
    let id = connection["id"].as_str().unwrap();
    let (_, model, _) = request(router.clone(), "POST", "/api/admin/settings/llm/models", json!({ "label": "GPT-5", "connection_id": id, "model_id": "gpt-5" }), Some(&admin)).await;
    let model_id = model["id"].as_str().unwrap();

    let edit = json!({ "label": "GPT-5 mini", "connection_id": id, "model_id": "gpt-5-mini", "output_usd_per_mtok": 2.0, "media_inputs": ["image"] });
    let (status, updated, text) = request(router, "PUT", &format!("/api/admin/settings/llm/models/{model_id}"), edit, Some(&admin)).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert_eq!((updated["label"].as_str(), updated["model_id"].as_str()), (Some("GPT-5 mini"), Some("gpt-5-mini")));
    assert_eq!((updated["connection_id"].as_str(), updated["provider"].as_str()), (Some(id), Some("openai")));
    assert_eq!(updated["output_usd_per_mtok"], 2.0);
    assert_eq!(updated["api_key_masked"], "");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_providers_models_say_what_they_read_and_are_good_at(pool: PgPool) {
    let provider = openai_like("sk-ana").await;
    let router = build_router(test_state(pool));
    let ana = sign_up(router.clone(), "ana@example.com").await;
    let connect = json!({ "provider_id": "openai", "api_key": "sk-ana", "base_url": provider.uri() });
    let (_, connection, _) = request(router.clone(), "POST", "/api/llm/connections", connect, Some(&ana)).await;
    let id = connection["id"].as_str().unwrap();

    let (status, models, _) = request(router, "POST", &format!("/api/llm/connections/{id}/models"), Value::Null, Some(&ana)).await;
    assert_eq!(status, StatusCode::OK);
    let gpt = &models["models"][0];
    assert_eq!(gpt["id"], "gpt-5");
    assert_eq!(gpt["context"].as_u64(), nomi_llm::catalog::model("openai", "gpt-5").and_then(|m| m.context));
    assert!(gpt["capabilities"].as_array().unwrap().contains(&json!("reasoning")));
    assert_eq!(gpt["recommended"], false);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_key_whose_balance_ran_out_says_so_on_its_connection(pool: PgPool) {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [{ "id": "gpt-5" }] })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({ "error": { "code": "insufficient_quota", "message": "You exceeded your current quota" } })))
        .mount(&server)
        .await;
    let router = build_router(test_state(pool.clone()));
    let ana = sign_up(router.clone(), "ana@example.com").await;
    let connect = json!({ "provider_id": "openai", "api_key": "sk-broke", "base_url": server.uri() });
    let (_, connection, _) = request(router.clone(), "POST", "/api/llm/connections", connect, Some(&ana)).await;
    let id: uuid::Uuid = connection["id"].as_str().unwrap().parse().unwrap();
    let user: uuid::Uuid = sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = 'ana@example.com'").fetch_one(&pool).await.unwrap();
    // Picked while it still had a balance (picking checks the model with a call).
    assert!(nomi_settings::llm_models::set_user_llm_selection_connection(&pool, user, id, "gpt-5", "GPT-5").await.unwrap());
    let provider = nomi_server::bootstrap::build_llm_provider_for_user(&pool, user, &nomi_test_support::TEST_SETTINGS_KEY, reqwest::Client::new()).await;
    let request_body = nomi_llm::LlmRequest {
        system: None,
        messages: vec![nomi_llm::LlmMessage { role: nomi_llm::LlmRole::User, content: vec![nomi_llm::ContentBlock::Text { text: "hi".into() }] }],
        tools: vec![],
        max_tokens: 10,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    };
    assert!(nomi_llm::complete(provider.as_ref(), request_body).await.is_err());

    let (_, list, _) = request(router, "GET", "/api/llm/connections", Value::Null, Some(&ana)).await;
    let row = &list["connections"][0];
    assert_eq!(row["status"], "balance_empty");
    assert!(row["checked_at"].is_string());
}

const REPLY: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"},\"finish_reason\":null}]}\n\n",
    "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
    "data: [DONE]\n\n",
);

fn say_hi() -> nomi_llm::LlmRequest {
    nomi_llm::LlmRequest {
        system: None,
        messages: vec![nomi_llm::LlmMessage { role: nomi_llm::LlmRole::User, content: vec![nomi_llm::ContentBlock::Text { text: "hi".into() }] }],
        tools: vec![],
        max_tokens: 10,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    }
}

async fn user_id_of(pool: &PgPool, email: &str) -> uuid::Uuid {
    sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1").bind(email).fetch_one(pool).await.unwrap()
}

/// Connects a provider of the person's own at `server` and runs their chats on it.
async fn runs_on_their_own(pool: &PgPool, user: uuid::Uuid, provider_id: &str, server: &MockServer) -> uuid::Uuid {
    use nomi_settings::provider_connections::{create_connection, NewConnection, Scope};
    let connection = create_connection(
        pool,
        Scope::User(user),
        NewConnection {
            provider_id,
            label: provider_id,
            kind: "openai_compatible",
            auth_type: "api_key",
            api_key_encrypted: Some(nomi_settings::crypto::encrypt(&nomi_test_support::TEST_SETTINGS_KEY, "sk-theirs")),
            base_url: Some(&server.uri()),
            headers_encrypted: None,
            updated_by: user,
        },
    )
    .await
    .unwrap()
    .id;
    assert!(nomi_settings::llm_models::set_user_llm_selection_connection(pool, user, connection, "their/model", "Theirs").await.unwrap());
    connection
}

async fn nomis_model(pool: &PgPool, by: uuid::Uuid) {
    sqlx::query("INSERT INTO admin_llm_models (label, provider, model_id, api_key_encrypted, is_default, updated_by) VALUES ('Nomi model', 'fake', 'fake', $1, true, $2)")
        .bind(nomi_settings::crypto::encrypt(&nomi_test_support::TEST_SETTINGS_KEY, "nomi-key"))
        .bind(by)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn memory_runs_on_nomis_model_never_on_a_persons_own_provider(pool: PgPool) {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream")).expect(0).mount(&server).await;
    let router = build_router(test_state(pool.clone()));
    sign_up(router, "ana@example.com").await;
    let ana = user_id_of(&pool, "ana@example.com").await;
    runs_on_their_own(&pool, ana, "commandcode", &server).await;
    nomis_model(&pool, ana).await;
    let key = nomi_test_support::TEST_SETTINGS_KEY;

    let provider = nomi_server::bootstrap::build_llm_provider_for_memory(&pool, ana, &key, reqwest::Client::new()).await;
    assert!(nomi_llm::complete(provider.as_ref(), say_hi()).await.is_ok());

    // Past the allowance, memory waits: it doesn't turn to their key.
    sqlx::query("INSERT INTO user_subscriptions (user_id, plan_id, quota_override) SELECT $1, id, 0 FROM plans WHERE is_default ON CONFLICT (user_id) DO UPDATE SET quota_override = 0, override_until = NULL")
        .bind(ana)
        .execute(&pool)
        .await
        .unwrap();
    let provider = nomi_server::bootstrap::build_llm_provider_for_memory(&pool, ana, &key, reqwest::Client::new()).await;
    assert!(matches!(nomi_llm::complete(provider.as_ref(), say_hi()).await, Err(nomi_llm::LlmError::QuotaExceeded)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn commandcode_gets_one_session_id_per_chat(pool: PgPool) {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream")).mount(&server).await;
    let router = build_router(test_state(pool.clone()));
    sign_up(router, "ana@example.com").await;
    let ana = user_id_of(&pool, "ana@example.com").await;
    runs_on_their_own(&pool, ana, "commandcode", &server).await;
    let key = nomi_test_support::TEST_SETTINGS_KEY;
    let chat = uuid::Uuid::new_v4();

    for _ in 0..2 {
        let purpose = nomi_server::bootstrap::ModelPurpose::Chat;
        let provider = nomi_server::bootstrap::build_llm_provider_in_session(&pool, ana, chat, &key, reqwest::Client::new(), purpose).await;
        nomi_llm::complete(provider.as_ref(), say_hi()).await.unwrap();
    }
    let provider = nomi_server::bootstrap::build_llm_provider_for_user(&pool, ana, &key, reqwest::Client::new()).await;
    nomi_llm::complete(provider.as_ref(), say_hi()).await.unwrap();

    let sent: Vec<Vec<String>> = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|r| r.headers.get_all("CommandCode-Session-Id").iter().map(|v| v.to_str().unwrap().to_string()).collect())
        .collect();
    assert_eq!(sent[0], vec![chat.to_string()]);
    assert_eq!(sent[1], sent[0], "the same chat keeps its id");
    assert_eq!(sent[2].len(), 1, "work outside a chat has an id too");
    assert_ne!(sent[2], sent[0]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_admin_sees_and_deletes_the_models_a_person_added(pool: PgPool) {
    let server = MockServer::start().await;
    let router = build_router(test_state(pool.clone()));
    let boss = sign_up_admin(router.clone(), &pool, "boss@example.com").await;
    let ana_token = sign_up(router.clone(), "ana@example.com").await;
    sign_up(router.clone(), "budi@example.com").await;
    let ana = user_id_of(&pool, "ana@example.com").await;
    let budi = user_id_of(&pool, "budi@example.com").await;
    let connection = runs_on_their_own(&pool, ana, "commandcode", &server).await;
    let uri = format!("/api/admin/users/{ana}/models");

    let (status, listed, text) = request(router.clone(), "GET", &uri, Value::Null, Some(&boss)).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let models = listed["models"].as_array().unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0]["id"], connection.to_string());
    assert_eq!(models[0]["provider"], "CommandCode");
    assert_eq!(models[0]["model_id"], "their/model");
    assert_eq!(models[0]["in_use"], true);
    assert!(!text.contains("theirs\"") && !text.contains("sk-"), "no part of the key: {text}");

    // Only through its owner, and only for people who may manage users.
    let one = format!("{uri}/{connection}");
    assert_eq!(request(router.clone(), "DELETE", &format!("/api/admin/users/{budi}/models/{connection}"), Value::Null, Some(&boss)).await.0, StatusCode::NOT_FOUND);
    assert_eq!(request(router.clone(), "GET", &uri, Value::Null, Some(&ana_token)).await.0, StatusCode::FORBIDDEN);
    assert_eq!(request(router.clone(), "DELETE", &one, Value::Null, Some(&ana_token)).await.0, StatusCode::FORBIDDEN);

    assert_eq!(request(router.clone(), "DELETE", &one, Value::Null, Some(&boss)).await.0, StatusCode::NO_CONTENT);
    assert_eq!(request(router.clone(), "GET", &uri, Value::Null, Some(&boss)).await.1["models"], json!([]));
    assert_eq!(request(router.clone(), "DELETE", &one, Value::Null, Some(&boss)).await.0, StatusCode::NOT_FOUND);

    // A key saved the old way, without a connection, is listed and deleted too.
    nomi_settings::llm_models::set_user_llm_selection_custom(
        &pool,
        ana,
        nomi_settings::llm_models::CustomLlmSelection {
            label: "My key",
            provider: "openai",
            model_id: "gpt-5",
            api_key_encrypted: nomi_settings::crypto::encrypt(&nomi_test_support::TEST_SETTINGS_KEY, "sk-old"),
            base_url: None,
        },
    )
    .await
    .unwrap();
    let (_, listed, _) = request(router.clone(), "GET", &uri, Value::Null, Some(&boss)).await;
    assert_eq!(listed["models"][0]["id"], "saved-key");
    assert_eq!(listed["models"][0]["label"], "My key");
    assert_eq!(request(router.clone(), "DELETE", &format!("{uri}/saved-key"), Value::Null, Some(&boss)).await.0, StatusCode::NO_CONTENT);
    assert_eq!(request(router.clone(), "GET", &uri, Value::Null, Some(&boss)).await.1["models"], json!([]));
    let left = nomi_settings::llm_models::get_user_llm_selection(&pool, ana).await.unwrap().unwrap();
    assert!(left.custom_api_key_encrypted.is_none() && left.custom_provider.is_none());
}

use nomi_server::direction_worker::ServerDirectionWorker;
use nomi_settings::{
    crypto,
    llm_models::{create_admin_llm_model, set_default_admin_llm_model, NewAdminLlmModel},
};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

const SETTINGS_KEY: [u8; 32] = [7u8; 32];

async fn admin_model(pool: &PgPool, by: Uuid, model_id: &str, base_url: &str) -> Uuid {
    create_admin_llm_model(
        pool,
        NewAdminLlmModel {
            label: model_id,
            provider: "openai_compatible",
            model_id,
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk"),
            base_url: Some(base_url),
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: by,
        },
    )
    .await
    .unwrap()
    .id
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_first_designs_are_drawn_by_soras_design_model(pool: PgPool) {
    let server = MockServer::start().await;
    let reply = json!({"choices": [{"index": 0, "delta": {"content": "{}"}, "finish_reason": "stop"}]});
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(format!("data: {reply}\n\ndata: [DONE]\n\n"), "text/event-stream"))
        .mount(&server)
        .await;
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let chat_model = admin_model(&pool, user_id, "zai-org/GLM-5.4", &server.uri()).await;
    set_default_admin_llm_model(&pool, chat_model).await.unwrap();
    admin_model(&pool, user_id, "Qwen/Qwen4-Max", &server.uri()).await;

    let worker = ServerDirectionWorker::shared(pool.clone(), SETTINGS_KEY, reqwest::Client::new());
    let drawn = worker.generate_artboard(Uuid::new_v4(), user_id, "Draw".into(), "Warung kopi".into(), &|_| {}).await;

    assert_eq!(drawn.as_deref(), Ok("{}"));
    let asked: Value = server.received_requests().await.unwrap()[0].body_json().unwrap();
    assert_eq!(asked["model"], "Qwen/Qwen4-Max");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_design_can_be_watched_while_the_model_writes_it(pool: PgPool) {
    let server = MockServer::start().await;
    let written: String = ["{\"children\":", "[]", "}"]
        .iter()
        .map(|piece| format!("data: {}\n\n", json!({"choices": [{"index": 0, "delta": {"content": piece}, "finish_reason": null}]})))
        .collect();
    let end = json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]});
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(format!("{written}data: {end}\n\ndata: [DONE]\n\n"), "text/event-stream"))
        .mount(&server)
        .await;
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let model = admin_model(&pool, user_id, "zai-org/GLM-5.4", &server.uri()).await;
    set_default_admin_llm_model(&pool, model).await.unwrap();
    let looks = std::sync::Mutex::new(Vec::new());

    let worker = ServerDirectionWorker::shared(pool.clone(), SETTINGS_KEY, reqwest::Client::new());
    let drawn = worker
        .generate_artboard(Uuid::new_v4(), user_id, "Draw".into(), "Warung kopi".into(), &|text| looks.lock().unwrap().push(text.to_string()))
        .await;

    assert_eq!(drawn.as_deref(), Ok("{\"children\":[]}"));
    assert_eq!(looks.into_inner().unwrap().first().map(String::as_str), Some("{\"children\":"), "the first words show at once");
}

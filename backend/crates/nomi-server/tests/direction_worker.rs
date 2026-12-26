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

fn piece(text: &str, finish: &str) -> ResponseTemplate {
    let said = json!({"choices": [{"index": 0, "delta": {"content": text}, "finish_reason": finish}]});
    ResponseTemplate::new(200).set_body_raw(format!("data: {said}\n\ndata: [DONE]\n\n"), "text/event-stream")
}

async fn drawn_from(pool: &PgPool, pieces: &[(&str, &str)]) -> (Result<String, String>, Vec<Value>, Vec<String>) {
    let server = MockServer::start().await;
    for (text, finish) in pieces {
        Mock::given(method("POST")).respond_with(piece(text, finish)).up_to_n_times(1).mount(&server).await;
    }
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let model = admin_model(pool, user_id, "zai-org/GLM-5.4", &server.uri()).await;
    set_default_admin_llm_model(pool, model).await.unwrap();
    let looks = std::sync::Mutex::new(Vec::new());
    let worker = ServerDirectionWorker::shared(pool.clone(), SETTINGS_KEY, reqwest::Client::new());
    let drawn = worker.generate_artboard(Uuid::new_v4(), user_id, "Draw".into(), "Warung kopi".into(), &|text| looks.lock().unwrap().push(text.to_string())).await;
    let asked = server.received_requests().await.unwrap().iter().map(|request| request.body_json().unwrap()).collect();
    (drawn, asked, looks.into_inner().unwrap())
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_drawing_that_is_cut_off_goes_on_from_where_it_stopped(pool: PgPool) {
    let (drawn, asked, looks) = drawn_from(&pool, &[("{\"children\":[{\"id\":\"menu\"}", "length"), (",{\"id\":\"cart\"}]}", "stop")]).await;
    assert_eq!(drawn.as_deref(), Ok("{\"children\":[{\"id\":\"menu\"},{\"id\":\"cart\"}]}"));
    assert_eq!(asked.len(), 2);
    let again = asked[1]["messages"].as_array().unwrap();
    assert_eq!((again[2]["role"].as_str(), again[2]["content"].as_str()), (Some("assistant"), Some("{\"children\":[{\"id\":\"menu\"}")));
    assert_eq!(again[3]["role"], "user");
    assert_eq!(looks.last().map(String::as_str), drawn.as_deref().ok(), "the person sees it grow, not start over");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_piece_that_repeats_the_end_or_starts_over_still_gives_one_drawing(pool: PgPool) {
    let (repeated, _, _) = drawn_from(&pool, &[("{\"children\":[{\"id\":\"menu\",\"name\":\"Es kopi", "length"), ("```json\n\"name\":\"Es kopi susu\"}]}\n```", "stop")]).await;
    assert_eq!(repeated.as_deref(), Ok("{\"children\":[{\"id\":\"menu\",\"name\":\"Es kopi susu\"}]}"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_drawing_that_starts_over_replaces_the_cut_off_one(pool: PgPool) {
    let (fresh, _, _) = drawn_from(&pool, &[("{\"version\":\"1.0\",\"children\":[{\"id\":\"menu\",\"x\":1", "length"), ("{\"version\":\"1.0\",\"children\":[]}", "stop")]).await;
    assert_eq!(fresh.as_deref(), Ok("{\"version\":\"1.0\",\"children\":[]}"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_drawing_goes_on_twice_at_most(pool: PgPool) {
    let (drawn, asked, _) = drawn_from(&pool, &[("{\"a\":1", "length"), (",\"b\":2", "length"), (",\"c\":3", "length"), (",\"d\":4}", "stop")]).await;
    assert!(drawn.unwrap_err().contains("cut off"));
    assert_eq!(asked.len(), 3);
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

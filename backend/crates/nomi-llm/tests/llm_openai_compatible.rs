use nomi_llm::{build_provider, collect_stream, list_provider_models, ContentBlock, LlmMessage, LlmRequest, LlmRole, ModelConfig, ProviderKind};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn hello() -> LlmRequest {
    LlmRequest {
        system: None,
        messages: vec![LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: "hello".to_string() }] }],
        tools: vec![],
        max_tokens: 100,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    }
}

const REPLY: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"},\"finish_reason\":null}]}\n\n",
    "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
    "data: [DONE]\n\n",
);

fn compatible(base_url: String, headers: Vec<(String, String)>) -> ModelConfig {
    ModelConfig {
        provider: ProviderKind::OpenAiCompatible,
        model_id: "some/model".to_string(),
        api_key: "gw-key".to_string(),
        base_url: Some(base_url),
        extra_headers: headers,
    }
}

#[tokio::test]
async fn an_openai_compatible_endpoint_is_called_at_its_own_base_url() {
    // Gateways document their base URL with the version in it (https://…/v1); nothing is added.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .and(header("authorization", "Bearer gw-key"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream"))
        .expect(1)
        .mount(&server)
        .await;

    let provider = build_provider(compatible(format!("{}/v1", server.uri()), vec![]), reqwest::Client::new());
    let response = collect_stream(provider.complete_stream(hello()).await.unwrap()).await.unwrap();

    assert_eq!(response.content, vec![ContentBlock::Text { text: "hi".to_string() }]);
}

#[tokio::test]
async fn custom_headers_go_with_every_request() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/gateway/chat/completions"))
        .and(header("x-team", "nomi"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/gateway/models"))
        .and(header("x-team", "nomi"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({ "data": [{ "id": "some/model" }] })))
        .expect(1)
        .mount(&server)
        .await;

    let config = compatible(format!("{}/gateway", server.uri()), vec![("X-Team".to_string(), "nomi".to_string())]);
    let provider = build_provider(config.clone(), reqwest::Client::new());
    collect_stream(provider.complete_stream(hello()).await.unwrap()).await.unwrap();
    let models = list_provider_models(config, reqwest::Client::new()).await.unwrap();

    assert_eq!(models.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["some/model"]);
}

#[tokio::test]
async fn native_openai_still_adds_its_version_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream"))
        .expect(1)
        .mount(&server)
        .await;

    let config = ModelConfig { provider: ProviderKind::OpenAi, base_url: Some(server.uri()), ..compatible(String::new(), vec![]) };
    let provider = build_provider(config, reqwest::Client::new());
    collect_stream(provider.complete_stream(hello()).await.unwrap()).await.unwrap();
}

async fn asked_for(server: &MockServer) -> Vec<serde_json::Value> {
    server.received_requests().await.unwrap().iter().map(|request| request.body_json::<serde_json::Value>().unwrap()["reasoning_effort"].clone()).collect()
}

async fn answers(server: &MockServer, effort: Option<&'static str>) {
    Mock::given(method("POST"))
        .and(move |request: &wiremock::Request| request.body_json::<serde_json::Value>().unwrap().get("reasoning_effort").and_then(|effort| effort.as_str()) == effort)
        .respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream"))
        .with_priority(1)
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_string("{\"error\":{\"param\":\"reasoning_effort\"}}"))
        .with_priority(2)
        .mount(server)
        .await;
}

async fn ask(server: &MockServer, model: &str, thinking: bool) -> Result<(), nomi_llm::LlmError> {
    let provider = build_provider(ModelConfig { model_id: model.to_string(), ..compatible(server.uri(), vec![]) }, reqwest::Client::new());
    collect_stream(provider.complete_stream(LlmRequest { enable_reasoning: thinking, ..hello() }).await?).await.map(|_| ())
}

#[tokio::test]
async fn a_request_without_thinking_says_so() {
    let server = MockServer::start().await;
    answers(&server, Some("off")).await;

    ask(&server, "a_request_without_thinking_says_so/model", false).await.unwrap();

    assert_eq!(asked_for(&server).await, ["off"]);
}

#[tokio::test]
async fn a_request_that_thinks_leaves_the_setting_to_the_service() {
    let server = MockServer::start().await;
    answers(&server, None).await;

    ask(&server, "a_request_that_thinks_leaves_the_setting_to_the_service/model", true).await.unwrap();

    assert_eq!(asked_for(&server).await, [serde_json::Value::Null]);
}

#[tokio::test]
async fn a_service_with_another_word_for_no_thinking_is_asked_in_that_word_from_then_on() {
    let server = MockServer::start().await;
    answers(&server, Some("none")).await;

    ask(&server, "a_service_with_another_word_for_no_thinking_is_asked_in_that_word_from_then_on/model", false).await.unwrap();
    ask(&server, "a_service_with_another_word_for_no_thinking_is_asked_in_that_word_from_then_on/model", false).await.unwrap();

    assert_eq!(asked_for(&server).await, ["off", "none", "none"]);
}

#[tokio::test]
async fn a_service_that_does_not_know_the_setting_still_answers() {
    let server = MockServer::start().await;
    answers(&server, None).await;

    ask(&server, "a_service_that_does_not_know_the_setting_still_answers/model", false).await.unwrap();
    ask(&server, "a_service_that_does_not_know_the_setting_still_answers/model", false).await.unwrap();

    let sent = asked_for(&server).await;
    assert_eq!(sent, [serde_json::json!("off"), serde_json::json!("none"), serde_json::Value::Null, serde_json::Value::Null]);
}

#[tokio::test]
async fn each_model_of_a_service_learns_its_own_word() {
    let server = MockServer::start().await;
    answers(&server, Some("none")).await;

    ask(&server, "one/model", false).await.unwrap();
    ask(&server, "other/model", false).await.unwrap();

    assert_eq!(asked_for(&server).await, ["off", "none", "off", "none"]);
}

#[tokio::test]
async fn a_request_that_is_wrong_for_another_reason_teaches_nothing() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_string("the conversation is too long"))
        .up_to_n_times(3)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream")).with_priority(2).mount(&server).await;

    let error = ask(&server, "a_request_that_is_wrong_for_another_reason_teaches_nothing/model", false).await.unwrap_err();
    assert!(error.to_string().contains("too long"), "{error}");
    ask(&server, "a_request_that_is_wrong_for_another_reason_teaches_nothing/model", false).await.unwrap();

    assert_eq!(asked_for(&server).await.last().unwrap(), "off");
}

#[tokio::test]
async fn a_busy_or_refusing_service_is_not_asked_three_times() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(429).set_body_string("slow down")).mount(&server).await;

    ask(&server, "a_busy_or_refusing_service_is_not_asked_three_times/model", false).await.unwrap_err();

    assert_eq!(asked_for(&server).await, ["off"]);
}

const ONLY_THOUGHTS: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"let me look\"},\"finish_reason\":null}]}\n\n",
    "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"length\"}]}\n\n",
    "data: [DONE]\n\n",
);

fn room(request: &wiremock::Request) -> u64 {
    request.body_json::<serde_json::Value>().unwrap()["max_tokens"].as_u64().unwrap()
}

#[tokio::test]
async fn a_model_that_thinks_without_being_asked_still_has_room_to_answer() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(|request: &wiremock::Request| room(request) > 4_000)
        .respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream"))
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(ONLY_THOUGHTS, "text/event-stream")).with_priority(2).mount(&server).await;

    let provider = build_provider(compatible(server.uri(), vec![]), reqwest::Client::new());
    let response = collect_stream(provider.complete_stream(hello()).await.unwrap()).await.unwrap();

    assert_eq!(response.content, vec![ContentBlock::Text { text: "hi".to_string() }]);
}

#[tokio::test]
async fn a_service_with_a_lower_limit_gets_the_smaller_one_from_then_on() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(|request: &wiremock::Request| room(request) <= 4_096)
        .respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream"))
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_string("max_tokens is too large: this model supports at most 4096"))
        .with_priority(2)
        .mount(&server)
        .await;

    ask(&server, "a_service_with_a_lower_limit_gets_the_smaller_one_from_then_on/model", false).await.unwrap();
    let first = server.received_requests().await.unwrap().len();
    ask(&server, "a_service_with_a_lower_limit_gets_the_smaller_one_from_then_on/model", false).await.unwrap();

    let sent = server.received_requests().await.unwrap();
    assert_eq!(sent.len(), first + 1);
    assert_eq!(room(sent.last().unwrap()), 100);
}

const KEY_BUDGET_TOO_LOW: &str = "{\"error\":{\"type\":\"payment_required\",\"message\":\"This API key's remaining budget does not cover this request. Raise the key's budget to continue.\"}}";

#[tokio::test]
async fn a_key_whose_budget_cannot_cover_the_extra_room_is_asked_again_without_it() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(|request: &wiremock::Request| room(request) <= 4_096)
        .respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream"))
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(402).set_body_string(KEY_BUDGET_TOO_LOW)).with_priority(2).mount(&server).await;

    ask(&server, "budget/model", false).await.unwrap();

    let sent = server.received_requests().await.unwrap();
    assert_eq!(sent.iter().map(room).collect::<Vec<_>>(), [100 + 8192, 100]);
}

#[tokio::test]
async fn a_key_out_of_budget_even_without_the_extra_room_says_so() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(402).set_body_string(KEY_BUDGET_TOO_LOW)).mount(&server).await;

    let error = ask(&server, "empty-budget/model", false).await.unwrap_err();

    assert!(error.to_string().contains("402"), "{error}");
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

async fn ask_for_a_long_reply(server: &MockServer, model: &str, thinking: bool) -> Result<(), nomi_llm::LlmError> {
    let provider = build_provider(ModelConfig { model_id: model.to_string(), ..compatible(server.uri(), vec![]) }, reqwest::Client::new());
    let request = LlmRequest { max_tokens: 16_384, enable_reasoning: thinking, ..hello() };
    collect_stream(provider.complete_stream(request).await?).await.map(|_| ())
}

#[tokio::test]
async fn a_long_reply_the_key_cannot_cover_is_asked_for_shorter_until_it_can() {
    for thinking in [false, true] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(|request: &wiremock::Request| room(request) <= 8_192)
            .respond_with(ResponseTemplate::new(200).set_body_raw(REPLY, "text/event-stream"))
            .with_priority(1)
            .mount(&server)
            .await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(402).set_body_string(KEY_BUDGET_TOO_LOW)).with_priority(2).mount(&server).await;

        ask_for_a_long_reply(&server, "long-budget/model", thinking).await.unwrap();

        let sent: Vec<u64> = server.received_requests().await.unwrap().iter().map(room).collect();
        assert!(sent.ends_with(&[16_384, 8_192]), "thinking {thinking}: {sent:?}");
    }
}

#[tokio::test]
async fn a_key_with_nothing_left_stops_at_the_shortest_useful_reply() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(402).set_body_string(KEY_BUDGET_TOO_LOW)).mount(&server).await;

    let error = ask_for_a_long_reply(&server, "long-empty/model", false).await.unwrap_err();

    assert!(error.to_string().contains("402"), "{error}");
    assert_eq!(server.received_requests().await.unwrap().iter().map(room).collect::<Vec<_>>(), [16_384 + 8_192, 16_384, 8_192, 4_096]);
}

/// Gateways answer 200 first, then put what went wrong inside the stream.
#[tokio::test]
async fn an_error_inside_a_reply_is_an_error_on_every_provider() {
    let refused = "data: {\"error\":{\"message\":\"No endpoint serves this model\",\"code\":503}}\n\ndata: [DONE]\n\n";
    for provider in [ProviderKind::OpenAiCompatible, ProviderKind::OpenAi, ProviderKind::OpenRouter, ProviderKind::DeepSeek, ProviderKind::Gemini] {
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(refused, "text/event-stream")).mount(&server).await;
        let config = ModelConfig { provider: provider.clone(), ..compatible(server.uri(), vec![]) };
        let error = collect_stream(build_provider(config, reqwest::Client::new()).complete_stream(hello()).await.unwrap()).await.expect_err("an error isn't an empty reply");
        let details = error.failure_details();
        assert_eq!((details.status, details.kind), (Some(503), "provider_down"), "{provider:?}: {error}");
        assert_eq!(details.provider_message.as_deref(), Some("No endpoint serves this model"), "{provider:?}");
        assert!(error.is_retryable());
    }
}

#[tokio::test]
async fn an_error_without_a_status_keeps_the_providers_words_and_an_empty_one_is_none() {
    let answer = |body: &'static str| async move {
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream")).mount(&server).await;
        collect_stream(build_provider(compatible(server.uri(), vec![]), reqwest::Client::new()).complete_stream(hello()).await.unwrap()).await
    };
    let error = answer("data: {\"error\":{\"message\":\"This model only makes videos\",\"code\":\"invalid_model\"}}\n\ndata: [DONE]\n\n").await.unwrap_err();
    let details = error.failure_details();
    assert_eq!((details.status, details.provider_message.as_deref()), (None, Some("This model only makes videos")));

    let fine = answer("data: {\"error\":null,\"choices\":[{\"delta\":{\"content\":\"hi\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n").await.unwrap();
    assert_eq!(fine.content, vec![ContentBlock::Text { text: "hi".to_string() }]);
}

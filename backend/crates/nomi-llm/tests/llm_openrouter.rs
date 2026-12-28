use nomi_llm::openrouter::OpenRouterProvider;
use nomi_llm::{collect_stream, ContentBlock, LlmError, LlmMessage, LlmProvider, LlmRequest, LlmRole, StopReason, ToolDefinition};
use serde_json::json;
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn text_request() -> LlmRequest {
    LlmRequest {
        system: Some("be helpful".to_string()),
        messages: vec![LlmMessage {
            role: LlmRole::User,
            content: vec![ContentBlock::Text { text: "hello".to_string() }],
        }],
        tools: vec![],
        max_tokens: 100,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    }
}

#[tokio::test]
async fn streamed_text_reply_collects_into_the_same_text_block() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"hi \"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"there\"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
        "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":5}}\n\n",
        "data: [DONE]\n\n",
    );
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = OpenRouterProvider::new(reqwest::Client::new(), "test-key".to_string(), "anthropic/claude-sonnet-5".to_string(), server.uri());

    let stream = provider.complete_stream(text_request()).await.unwrap();
    let response = collect_stream(stream).await.unwrap();

    assert_eq!(response.content, vec![ContentBlock::Text { text: "hi there".to_string() }]);
    assert_eq!(response.stop_reason, StopReason::EndTurn);
    assert_eq!(response.input_tokens, 10);
    assert_eq!(response.output_tokens, 5);
}

#[tokio::test]
async fn streamed_tool_call_reassembles_fragmented_arguments_by_index() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_1\",\"function\":{\"name\":\"get_weather\",\"arguments\":\"\"}}]},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{\\\"city\\\":\\\"Paris\\\"}\"}}]},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
        "data: [DONE]\n\n",
    );
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = OpenRouterProvider::new(reqwest::Client::new(), "test-key".to_string(), "anthropic/claude-sonnet-5".to_string(), server.uri());

    let mut request = text_request();
    request.tools = vec![ToolDefinition {
        name: "get_weather".to_string(),
        description: "Get the weather".to_string(),
        input_schema: json!({"type": "object", "properties": {"city": {"type": "string"}}}),
    }];

    let stream = provider.complete_stream(request).await.unwrap();
    let response = collect_stream(stream).await.unwrap();

    assert_eq!(
        response.content,
        vec![ContentBlock::ToolUse {
            id: "call_1".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "Paris"}),
            thought_signature: None,
        }]
    );
    assert_eq!(response.stop_reason, StopReason::ToolUse);
}

#[tokio::test]
async fn enabling_reasoning_sends_the_unified_reasoning_param() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
        "data: [DONE]\n\n",
    );
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(body_partial_json(json!({"reasoning": {"max_tokens": 1024}, "max_tokens": 1124})))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = OpenRouterProvider::new(reqwest::Client::new(), "test-key".to_string(), "deepseek/deepseek-r1".to_string(), server.uri());

    let mut request = text_request();
    request.enable_reasoning = true;

    // If the `reasoning` param wasn't sent, wiremock's mock never matches and this 404s.
    let stream = provider.complete_stream(request).await.unwrap();
    collect_stream(stream).await.unwrap();
}

#[tokio::test]
async fn a_reasoning_delta_is_captured_as_a_thinking_block_before_the_reply_text() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "data: {\"choices\":[{\"delta\":{\"reasoning\":\"working it out\"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
        "data: [DONE]\n\n",
    );
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = OpenRouterProvider::new(reqwest::Client::new(), "test-key".to_string(), "deepseek/deepseek-r1".to_string(), server.uri());

    let mut request = text_request();
    request.enable_reasoning = true;

    let stream = provider.complete_stream(request).await.unwrap();
    let response = collect_stream(stream).await.unwrap();

    assert_eq!(
        response.content,
        vec![
            ContentBlock::Thinking { text: "working it out".to_string(), signature: None },
            ContentBlock::Text { text: "hi".to_string() },
        ]
    );
}

#[tokio::test]
async fn non_success_status_is_returned_before_any_stream_is_produced() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(401).set_body_string("unauthorized"))
        .mount(&server)
        .await;

    let provider = OpenRouterProvider::new(reqwest::Client::new(), "test-key".to_string(), "anthropic/claude-sonnet-5".to_string(), server.uri());

    let result = provider.complete_stream(text_request()).await;
    assert!(matches!(result, Err(LlmError::ProviderError(_))));
}

#[tokio::test]
async fn a_request_without_thinking_turns_it_off_and_a_model_that_must_think_still_answers() {
    let sse_body = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
        "data: [DONE]\n\n",
    );
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"model": "must/think", "reasoning": {"enabled": false}})))
        .respond_with(ResponseTemplate::new(400).set_body_string("Reasoning is mandatory for this endpoint and cannot be disabled."))
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream")).with_priority(2).mount(&server).await;

    for model in ["can/stop", "must/think", "must/think"] {
        let provider = OpenRouterProvider::new(reqwest::Client::new(), "test-key".to_string(), model.to_string(), server.uri());
        collect_stream(provider.complete_stream(text_request()).await.unwrap()).await.unwrap();
    }

    let sent: Vec<(String, serde_json::Value)> = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|request| request.body_json::<serde_json::Value>().unwrap())
        .map(|body| (body["model"].as_str().unwrap().to_string(), body["reasoning"].clone()))
        .collect();
    let off = json!({"enabled": false});
    assert_eq!(sent, [("can/stop".into(), off.clone()), ("must/think".into(), off), ("must/think".into(), json!(null)), ("must/think".into(), json!(null))]);
}

#[tokio::test]
async fn tool_calls_with_stop_finish_reason_still_return_tool_use() {
    let sse_body = concat!(
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_1\",\"type\":\"function\",\"function\":{\"name\":\"search\",\"arguments\":\"{\\\"q\\\":\\\"kopi\\\"}\"}}]},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
        "data: [DONE]\n\n",
    );
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = OpenRouterProvider::new(reqwest::Client::new(), "test-key".to_string(), "google/gemini-2.5-flash".to_string(), server.uri());
    let response = collect_stream(provider.complete_stream(text_request()).await.unwrap()).await.unwrap();
    assert_eq!(response.stop_reason, StopReason::ToolUse);
    assert!(matches!(&response.content[0], ContentBlock::ToolUse { name, .. } if name == "search"));
}

#[tokio::test]
async fn stream_ending_at_done_without_finish_reason_flushes_open_blocks() {
    let sse_body = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"Halo, ini jawabannya!\"},\"finish_reason\":null}]}\n\n",
        "data: [DONE]\n\n",
    );
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = OpenRouterProvider::new(reqwest::Client::new(), "test-key".to_string(), "openai/gpt-4o-mini".to_string(), server.uri());
    let response = collect_stream(provider.complete_stream(text_request()).await.unwrap()).await.unwrap();
    assert_eq!(response.content, vec![ContentBlock::Text { text: "Halo, ini jawabannya!".to_string() }]);
}

#[tokio::test]
async fn openrouter_accepts_reasoning_content_delta() {
    let sse_body = concat!(
        "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"thinking...\"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"Jawabannya 42.\"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
        "data: [DONE]\n\n",
    );
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = OpenRouterProvider::new(reqwest::Client::new(), "test-key".to_string(), "deepseek/deepseek-r1".to_string(), server.uri());
    let response = collect_stream(provider.complete_stream(text_request()).await.unwrap()).await.unwrap();
    assert_eq!(response.content.len(), 2);
    assert!(matches!(&response.content[0], ContentBlock::Thinking { text, .. } if text == "thinking..."));
    assert!(matches!(&response.content[1], ContentBlock::Text { text } if text == "Jawabannya 42."));
}

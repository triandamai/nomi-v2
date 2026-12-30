use nomi_llm::anthropic::AnthropicProvider;
use nomi_llm::{collect_stream, ContentBlock, LlmError, LlmMessage, LlmProvider, LlmRequest, LlmRole, ReasoningEffort, StopReason, ToolDefinition};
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
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":10}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"hi \"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"there\"}}\n\n",
        "event: content_block_stop\n",
        "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":5}}\n\n",
        "event: message_stop\n",
        "data: {\"type\":\"message_stop\"}\n\n",
    );
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(body_partial_json(json!({"stream": true})))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(sse_body, "text/event-stream"),
        )
        .mount(&server)
        .await;

    let provider = AnthropicProvider::new(
        reqwest::Client::new(),
        "test-key".to_string(),
        "claude-haiku-4-5".to_string(),
        server.uri(),
    );

    let stream = provider.complete_stream(text_request()).await.unwrap();
    let response = collect_stream(stream).await.unwrap();

    assert_eq!(response.content, vec![ContentBlock::Text { text: "hi there".to_string() }]);
    assert_eq!(response.stop_reason, StopReason::EndTurn);
    assert_eq!(response.input_tokens, 10);
    assert_eq!(response.output_tokens, 5);
}

#[tokio::test]
async fn streamed_tool_use_reply_reassembles_the_fragmented_input_json() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":20}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"get_weather\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"city\\\":\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"\\\"Paris\\\"}\"}}\n\n",
        "event: content_block_stop\n",
        "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":8}}\n\n",
        "event: message_stop\n",
        "data: {\"type\":\"message_stop\"}\n\n",
    );
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = AnthropicProvider::new(
        reqwest::Client::new(),
        "test-key".to_string(),
        "claude-haiku-4-5".to_string(),
        server.uri(),
    );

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
            id: "toolu_1".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "Paris"}),
            thought_signature: None,
        }]
    );
    assert_eq!(response.stop_reason, StopReason::ToolUse);
}

#[tokio::test]
async fn enabling_reasoning_sends_the_thinking_param_and_bumps_max_tokens() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":10}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"let me think\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig-abc\"}}\n\n",
        "event: content_block_stop\n",
        "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"hi\"}}\n\n",
        "event: content_block_stop\n",
        "data: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":5}}\n\n",
        "event: message_stop\n",
        "data: {\"type\":\"message_stop\"}\n\n",
    );
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(body_partial_json(json!({"thinking": {"type": "enabled", "budget_tokens": 1024}, "max_tokens": 1124})))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = AnthropicProvider::new(reqwest::Client::new(), "test-key".to_string(), "claude-haiku-4-5".to_string(), server.uri());

    let mut request = text_request();
    request.enable_reasoning = true;
    request.max_tokens = 100; // the reply's room; the thinking budget is added on top

    let stream = provider.complete_stream(request).await.unwrap();
    let response = collect_stream(stream).await.unwrap();

    assert_eq!(
        response.content,
        vec![
            ContentBlock::Thinking { text: "let me think".to_string(), signature: Some("sig-abc".to_string()) },
            ContentBlock::Text { text: "hi".to_string() },
        ]
    );
}

#[tokio::test]
async fn a_thinking_block_is_replayed_with_its_signature_intact() {
    let request = LlmRequest {
        system: None,
        messages: vec![LlmMessage {
            role: LlmRole::Assistant,
            content: vec![ContentBlock::Thinking { text: "reasoning here".to_string(), signature: Some("sig-xyz".to_string()) }],
        }],
        tools: vec![],
        max_tokens: 100,
        enable_reasoning: true,
        reasoning_effort: Default::default(),
    };

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(body_partial_json(json!({
            "messages": [{"role": "assistant", "content": [{"type": "thinking", "thinking": "reasoning here", "signature": "sig-xyz"}]}]
        })))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(
                concat!(
                    "event: message_start\n",
                    "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":1}}}\n\n",
                    "event: message_delta\n",
                    "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":1}}\n\n",
                    "event: message_stop\n",
                    "data: {\"type\":\"message_stop\"}\n\n",
                ),
                "text/event-stream",
            ),
        )
        .mount(&server)
        .await;

    let provider = AnthropicProvider::new(reqwest::Client::new(), "test-key".to_string(), "claude-haiku-4-5".to_string(), server.uri());
    let stream = provider.complete_stream(request).await.unwrap();
    collect_stream(stream).await.unwrap();
    // The mock only matches if the signature round-tripped exactly — reaching here proves it did.
}

#[tokio::test]
async fn a_mid_stream_error_event_surfaces_as_an_err() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: error\n",
        "data: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"overloaded\"}}\n\n",
    );
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = AnthropicProvider::new(
        reqwest::Client::new(),
        "test-key".to_string(),
        "claude-haiku-4-5".to_string(),
        server.uri(),
    );

    let stream = provider.complete_stream(text_request()).await.unwrap();
    let result = collect_stream(stream).await;
    assert!(matches!(result, Err(LlmError::ProviderError(_))));
}

#[tokio::test]
async fn non_success_status_is_returned_before_any_stream_is_produced() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(400).set_body_string("bad request"))
        .mount(&server)
        .await;

    let provider = AnthropicProvider::new(
        reqwest::Client::new(),
        "test-key".to_string(),
        "claude-haiku-4-5".to_string(),
        server.uri(),
    );

    let result = provider.complete_stream(text_request()).await;
    assert!(matches!(result, Err(LlmError::ProviderError(_))));
}

#[tokio::test]
async fn the_prompt_is_marked_for_caching_and_cache_reads_are_reported() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":100,\"cache_creation_input_tokens\":200,\"cache_read_input_tokens\":5000}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"ok\"}}\n\n",
        "event: content_block_stop\n",
        "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":3}}\n\n",
    );
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(body_partial_json(json!({
            "system": [{"type": "text", "text": "be helpful", "cache_control": {"type": "ephemeral"}}],
            "tools": [{"name": "get_weather", "cache_control": {"type": "ephemeral"}}],
            "messages": [{"role": "user", "content": [{"type": "text", "text": "hello", "cache_control": {"type": "ephemeral"}}]}]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = AnthropicProvider::new(reqwest::Client::new(), "test-key".to_string(), "claude-haiku-4-5".to_string(), server.uri());
    let mut request = text_request();
    request.tools = vec![ToolDefinition { name: "get_weather".into(), description: "weather".into(), input_schema: json!({"type": "object"}) }];
    let mut stream = provider.complete_stream(request).await.unwrap();
    let mut events = Vec::new();
    while let Some(event) = futures_util::StreamExt::next(&mut stream).await {
        events.push(event.unwrap());
    }
    assert!(events.contains(&nomi_llm::StreamEvent::CacheUsage { cached_input_tokens: 5000 }));
    // Every input token counts: uncached, written to the cache and read from it.
    assert!(events.iter().any(|e| matches!(e, nomi_llm::StreamEvent::Done { input_tokens: 5300, output_tokens: 3, .. })));
}

const DONE: &str = concat!(
    "event: message_start\n",
    "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":10}}}\n\n",
    "event: message_delta\n",
    "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":5}}\n\n",
    "event: message_stop\n",
    "data: {\"type\":\"message_stop\"}\n\n",
);

async fn thinking_sent_for(server: &MockServer, model: &str, requests: Vec<LlmRequest>) -> Vec<serde_json::Value> {
    for request in requests {
        let provider = AnthropicProvider::new(reqwest::Client::new(), "test-key".to_string(), model.to_string(), server.uri());
        collect_stream(provider.complete_stream(request).await.unwrap()).await.unwrap();
    }
    server.received_requests().await.unwrap().iter().map(|request| request.body_json::<serde_json::Value>().unwrap()["thinking"].clone()).collect()
}

#[tokio::test]
async fn a_newer_model_that_sets_its_own_thinking_budget_is_asked_that_way_from_then_on() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"thinking": {"type": "enabled"}})))
        .respond_with(ResponseTemplate::new(400).set_body_string("\"thinking.type.enabled\" is not supported for this model."))
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(DONE, "text/event-stream")).with_priority(2).mount(&server).await;
    let thinks = LlmRequest { enable_reasoning: true, ..text_request() };

    let sent = thinking_sent_for(&server, "claude-opus-5-6", vec![thinks.clone(), thinks]).await;

    let adaptive = json!({"type": "adaptive"});
    assert_eq!(sent, [json!({"type": "enabled", "budget_tokens": 1024}), adaptive.clone(), adaptive]);
}

#[tokio::test]
async fn a_run_that_began_with_thinking_keeps_it_until_the_next_message() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(DONE, "text/event-stream")).mount(&server).await;
    let mut in_the_run = text_request();
    in_the_run.messages.push(LlmMessage {
        role: LlmRole::Assistant,
        content: vec![
            ContentBlock::Thinking { text: "look first".to_string(), signature: Some("sig".to_string()) },
            ContentBlock::ToolUse { id: "t1".to_string(), name: "read_file".to_string(), input: json!({}), thought_signature: None },
        ],
    });
    in_the_run.messages.push(LlmMessage { role: LlmRole::User, content: vec![ContentBlock::ToolResult { tool_use_id: "t1".to_string(), content: "page".to_string(), is_error: false }] });
    let mut after_it = in_the_run.clone();
    after_it.messages.push(LlmMessage { role: LlmRole::Assistant, content: vec![ContentBlock::Text { text: "Done.".to_string() }] });
    after_it.messages.push(LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: "thanks".to_string() }] });

    let sent = thinking_sent_for(&server, "claude-haiku-4-5", vec![text_request(), in_the_run, after_it]).await;

    assert_eq!(sent, [json!(null), json!({"type": "enabled", "budget_tokens": 1024}), json!(null)]);
}

async fn bodies_sent_for(server: &MockServer, model: &str, requests: Vec<LlmRequest>) -> Vec<serde_json::Value> {
    for request in requests {
        let provider = AnthropicProvider::new(reqwest::Client::new(), "test-key".to_string(), model.to_string(), server.uri());
        collect_stream(provider.complete_stream(request).await.unwrap()).await.unwrap();
    }
    server.received_requests().await.unwrap().iter().map(|request| request.body_json::<serde_json::Value>().unwrap()).collect()
}

async fn refuses_a_budget() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"thinking": {"type": "enabled"}})))
        .respond_with(ResponseTemplate::new(400).set_body_string("\"thinking.type.enabled\" is not supported for this model."))
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(DONE, "text/event-stream")).with_priority(2).mount(&server).await;
    server
}

#[tokio::test]
async fn a_model_that_sets_its_own_thinking_is_given_the_chats_level_on_every_step_of_the_run() {
    let server = refuses_a_budget().await;
    let thinks = LlmRequest { enable_reasoning: true, ..text_request() };

    let sent = bodies_sent_for(&server, "claude-sonnet-5-5", vec![thinks, text_request()]).await;

    // The budget is refused once; after that the thinking step and the plain step alike ask at the
    // chat's level, so a step that needn't think isn't left at the model's own default (high).
    assert_eq!(sent.len(), 3);
    for body in &sent[1..] {
        assert_eq!(body["thinking"], json!({"type": "adaptive"}));
        assert_eq!(body["output_config"], json!({"effort": "medium"}));
    }
}

#[tokio::test]
async fn each_thinking_level_reaches_a_model_that_sets_its_own_thinking_as_its_effort() {
    for (effort, said) in [(ReasoningEffort::Low, "low"), (ReasoningEffort::Medium, "medium"), (ReasoningEffort::High, "high"), (ReasoningEffort::Max, "max")] {
        let server = refuses_a_budget().await;
        let thinks = LlmRequest { enable_reasoning: true, reasoning_effort: effort, ..text_request() };

        let sent = bodies_sent_for(&server, "claude-opus-5-5", vec![thinks]).await;

        assert_eq!(sent.last().unwrap()["output_config"]["effort"], said, "{effort:?}");
    }
}

#[tokio::test]
async fn a_model_that_sets_its_own_thinking_has_room_to_think_on_a_plain_step() {
    let server = refuses_a_budget().await;
    let thinks = LlmRequest { enable_reasoning: true, ..text_request() };

    let sent = bodies_sent_for(&server, "claude-sonnet-5-5", vec![thinks, text_request()]).await;

    assert!(sent[2]["max_tokens"].as_u64().unwrap() >= 100 + 8192, "{}", sent[2]["max_tokens"]);
}

#[tokio::test]
async fn a_model_that_takes_a_budget_is_never_sent_an_effort() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_raw(DONE, "text/event-stream")).mount(&server).await;
    let thinks = LlmRequest { enable_reasoning: true, ..text_request() };

    let sent = bodies_sent_for(&server, "claude-haiku-4-5", vec![thinks, text_request()]).await;

    assert!(sent.iter().all(|body| body.get("output_config").is_none()));
    assert_eq!(sent[1]["max_tokens"], 100);
}

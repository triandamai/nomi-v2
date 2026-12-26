use nomi_llm::gemini::GeminiProvider;
use nomi_llm::{collect_stream, ContentBlock, LlmError, LlmMessage, LlmProvider, LlmRequest, LlmRole, StopReason, ToolDefinition};
use serde_json::json;
use wiremock::matchers::{body_string_contains, method, path_regex};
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
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hi \"}]}}]}\n\n",
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"there\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":10,\"candidatesTokenCount\":5}}\n\n",
    );
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/.*:streamGenerateContent$"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = GeminiProvider::new(
        reqwest::Client::new(),
        "test-key".to_string(),
        "gemini-2.0-flash".to_string(),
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
async fn streamed_function_call_arrives_whole_in_one_chunk() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"functionCall\":{\"name\":\"get_weather\",\"args\":{\"city\":\"Paris\"}}}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":20,\"candidatesTokenCount\":8}}\n\n",
    );
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/.*:streamGenerateContent$"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = GeminiProvider::new(
        reqwest::Client::new(),
        "test-key".to_string(),
        "gemini-2.0-flash".to_string(),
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
            id: "get_weather".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "Paris"}),
            thought_signature: None,
        }]
    );
    assert_eq!(response.stop_reason, StopReason::ToolUse);
}

// Gemini's "thinking" models attach a thoughtSignature to functionCall parts and reject any
// later turn that replays that function call without echoing the signature back verbatim
// (see the 400 "Function call is missing a thought_signature" error this reproduces). This test
// proves the signature survives the parse.
#[tokio::test]
async fn a_streamed_function_call_captures_its_thought_signature() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"functionCall\":{\"name\":\"get_weather\",\"args\":{\"city\":\"Paris\"}},\"thoughtSignature\":\"sig-abc\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":20,\"candidatesTokenCount\":8}}\n\n",
    );
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/.*:streamGenerateContent$"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = GeminiProvider::new(
        reqwest::Client::new(),
        "test-key".to_string(),
        "gemini-2.0-flash".to_string(),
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
            id: "get_weather".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "Paris"}),
            thought_signature: Some("sig-abc".to_string()),
        }]
    );
}

// The other half of the round trip: when a ToolUse block carrying a thought_signature is
// replayed into a later turn (exactly what the tool-calling loop does), the outgoing request
// must include that signature on the corresponding functionCall part, or Gemini 400s.
#[tokio::test]
async fn a_replayed_tool_use_with_a_thought_signature_includes_it_on_the_request() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"done\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":5,\"candidatesTokenCount\":2}}\n\n",
    );
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/.*:streamGenerateContent$"))
        .and(body_string_contains("\"thoughtSignature\":\"sig-abc\""))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = GeminiProvider::new(
        reqwest::Client::new(),
        "test-key".to_string(),
        "gemini-2.0-flash".to_string(),
        server.uri(),
    );

    let mut request = text_request();
    request.messages.push(LlmMessage {
        role: LlmRole::Assistant,
        content: vec![ContentBlock::ToolUse {
            id: "get_weather".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "Paris"}),
            thought_signature: Some("sig-abc".to_string()),
        }],
    });
    request.messages.push(LlmMessage {
        role: LlmRole::User,
        content: vec![ContentBlock::ToolResult {
            tool_use_id: "get_weather".to_string(),
            content: "72F and sunny".to_string(),
            is_error: false,
        }],
    });

    // If the outgoing request body doesn't contain the signature, wiremock's mock above never
    // matches and this request 404s — collect_stream then returns an Err, failing this test.
    let stream = provider.complete_stream(request).await.unwrap();
    let response = collect_stream(stream).await.unwrap();

    assert_eq!(response.content, vec![ContentBlock::Text { text: "done".to_string() }]);
}

#[tokio::test]
async fn a_thought_part_is_captured_separately_from_the_reply_text() {
    let server = MockServer::start().await;
    let sse_body = concat!(
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"pondering the question\",\"thought\":true}]}}]}\n\n",
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hi\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":10,\"candidatesTokenCount\":5}}\n\n",
    );
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/.*:streamGenerateContent$"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = GeminiProvider::new(reqwest::Client::new(), "test-key".to_string(), "gemini-2.0-flash".to_string(), server.uri());

    let mut request = text_request();
    request.enable_reasoning = true;

    let stream = provider.complete_stream(request).await.unwrap();
    let response = collect_stream(stream).await.unwrap();

    assert_eq!(
        response.content,
        vec![
            ContentBlock::Thinking { text: "pondering the question".to_string(), signature: None },
            ContentBlock::Text { text: "hi".to_string() },
        ]
    );
}

#[tokio::test]
async fn enabling_reasoning_sets_thinking_config_on_the_request() {
    let server = MockServer::start().await;
    let sse_body = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hi\"}]},\"finishReason\":\"STOP\"}]}\n\n";
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/.*:streamGenerateContent$"))
        .and(body_string_contains("\"includeThoughts\":true"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = GeminiProvider::new(reqwest::Client::new(), "test-key".to_string(), "gemini-2.0-flash".to_string(), server.uri());

    let mut request = text_request();
    request.enable_reasoning = true;

    // If the request body didn't contain includeThoughts, wiremock's mock never matches and
    // this 404s — collect_stream then returns an Err, failing this test.
    let stream = provider.complete_stream(request).await.unwrap();
    collect_stream(stream).await.unwrap();
}

#[tokio::test]
async fn without_reasoning_a_model_stops_thinking_and_one_that_cannot_still_has_room_for_the_answer() {
    let server = MockServer::start().await;
    let sse_body = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hi\"}]},\"finishReason\":\"STOP\"}]}\n\n";
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/gemini-2.5-pro:streamGenerateContent$"))
        .and(body_string_contains("\"thinkingBudget\":0"))
        .respond_with(ResponseTemplate::new(400).set_body_string("Budget 0 is invalid. This model only works in thinking mode."))
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/.*:streamGenerateContent$"))
        .and(body_string_contains("\"maxOutputTokens\":8292"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .with_priority(2)
        .mount(&server)
        .await;

    for model in ["gemini-2.5-flash", "gemini-2.5-pro", "gemini-2.5-pro"] {
        let provider = GeminiProvider::new(reqwest::Client::new(), "test-key".to_string(), model.to_string(), server.uri());
        collect_stream(provider.complete_stream(text_request()).await.unwrap()).await.unwrap();
    }

    let sent: Vec<serde_json::Value> = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|request| request.body_json::<serde_json::Value>().unwrap()["generationConfig"]["thinkingConfig"].clone())
        .collect();
    let off = json!({"thinkingBudget": 0});
    assert_eq!(sent, [off.clone(), off, json!(null), json!(null)]);
}

#[tokio::test]
async fn non_success_status_is_returned_before_any_stream_is_produced() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/.*:streamGenerateContent$"))
        .respond_with(ResponseTemplate::new(403).set_body_string("forbidden"))
        .mount(&server)
        .await;

    let provider = GeminiProvider::new(
        reqwest::Client::new(),
        "test-key".to_string(),
        "gemini-2.0-flash".to_string(),
        server.uri(),
    );

    let result = provider.complete_stream(text_request()).await;
    assert!(matches!(result, Err(LlmError::ProviderError(_))));
}

#[tokio::test]
async fn api_key_is_sent_in_header_not_query_string() {
    let server = MockServer::start().await;
    let sse_body = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"ok\"}]},\"finishReason\":\"STOP\"}]}\n\n";
    Mock::given(method("POST"))
        .and(path_regex(r"^/v1beta/models/.*:streamGenerateContent$"))
        .and(wiremock::matchers::header("x-goog-api-key", "my-secret-key"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse_body, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = GeminiProvider::new(
        reqwest::Client::new(),
        "my-secret-key".to_string(),
        "gemini-2.0-flash".to_string(),
        server.uri(),
    );

    let stream = provider.complete_stream(text_request()).await.unwrap();
    let response = collect_stream(stream).await.unwrap();
    assert_eq!(response.content, vec![ContentBlock::Text { text: "ok".to_string() }]);
}

#[test]
fn clean_gemini_schema_flattens_array_types_and_sanitizes_enums() {
    use nomi_llm::gemini::clean_gemini_schema;

    let input = json!({
        "type": "object",
        "properties": {
            "description": { "type": ["string", "null"] },
            "weight_kg": { "type": ["number", "null"] },
            "status": { "type": "string", "enum": ["active", "inactive", null] },
            "rpe": {
                "type": ["number", "null"],
                "enum": [6, 7, 7.5, 8, 8.5, 9, 9.5, 10, null],
                "description": "Rate of perceived exertion"
            },
            "nested": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "notes": { "type": ["string", "null"] },
                        "reps": { "type": ["integer", "null"] }
                    }
                }
            }
        }
    });

    let cleaned = clean_gemini_schema(&input);

    // description becomes single type with nullable: true
    assert_eq!(cleaned["properties"]["description"]["type"], "string");
    assert_eq!(cleaned["properties"]["description"]["nullable"], true);

    // weight_kg becomes single type with nullable: true
    assert_eq!(cleaned["properties"]["weight_kg"]["type"], "number");
    assert_eq!(cleaned["properties"]["weight_kg"]["nullable"], true);

    // status string enum keeps only string values
    assert_eq!(cleaned["properties"]["status"]["enum"], json!(["active", "inactive"]));

    // rpe numeric enum is stripped and values appended to description
    assert_eq!(cleaned["properties"]["rpe"]["type"], "number");
    assert_eq!(cleaned["properties"]["rpe"]["nullable"], true);
    assert!(cleaned["properties"]["rpe"].get("enum").is_none());
    let rpe_desc = cleaned["properties"]["rpe"]["description"].as_str().unwrap();
    assert!(rpe_desc.contains("Allowed values: 6, 7, 7.5, 8, 8.5, 9, 9.5, 10"));

    // nested items are recursively cleaned
    let nested_props = &cleaned["properties"]["nested"]["items"]["properties"];
    assert_eq!(nested_props["notes"]["type"], "string");
    assert_eq!(nested_props["notes"]["nullable"], true);
    assert_eq!(nested_props["reps"]["type"], "integer");
    assert_eq!(nested_props["reps"]["nullable"], true);
}

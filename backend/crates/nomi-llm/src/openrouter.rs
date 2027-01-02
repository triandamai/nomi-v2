use async_stream::try_stream;
use async_trait::async_trait;
use eventsource_stream::Eventsource;
use futures_util::StreamExt;
use serde_json::json;
use std::collections::BTreeMap;

use super::types::{ContentBlock, LlmError, LlmEventStream, LlmRequest, LlmRole, PartialBlock, StopReason, StreamEvent};
use super::LlmProvider;
use crate::thinking_words::{as_it_is, first_understood, Way};

pub struct OpenRouterProvider {
    client: reqwest::Client,
    api_key: String,
    model: String,
    base_url: String,
}

impl OpenRouterProvider {
    pub fn new(client: reqwest::Client, api_key: String, model: String, base_url: String) -> Self {
        Self { client, api_key, model, base_url }
    }

    pub fn default_base_url() -> String {
        "https://openrouter.ai/api/v1".to_string()
    }

    fn build_body(&self, request: &LlmRequest, stream: bool) -> serde_json::Value {
        let mut messages: Vec<serde_json::Value> = Vec::new();
        if let Some(system) = &request.system {
            messages.push(json!({ "role": "system", "content": system }));
        }

        for m in &request.messages {
            let mut text_parts = Vec::new();
            let mut media_parts = Vec::new();
            let mut tool_calls = Vec::new();
            let mut tool_result_messages = Vec::new();

            for block in &m.content {
                match block {
                    ContentBlock::Text { text } => text_parts.push(text.clone()),
                    // Dropped when replaying history: OpenRouter's own reasoning field is
                    // provider-dependent to round-trip correctly, and the reasoning is only
                    // useful live (surfaced as it streams), not as conversational context.
                    ContentBlock::Thinking { .. } => {}
                    ContentBlock::Media { media_type, data, name } => match crate::media::openai_style_part(media_type, data, name) {
                        Some(part) => media_parts.push(part),
                        None => text_parts.push(crate::media::unreadable_note(name, media_type)),
                    },
                    ContentBlock::ToolUse { id, name, input, .. } => {
                        tool_calls.push(json!({
                            "id": id,
                            "type": "function",
                            "function": { "name": name, "arguments": input.to_string() }
                        }));
                    }
                    ContentBlock::ToolResult { tool_use_id, content, .. } => {
                        tool_result_messages.push(json!({
                            "role": "tool",
                            "tool_call_id": tool_use_id,
                            "content": content,
                        }));
                    }
                }
            }

            messages.extend(tool_result_messages);
            if !text_parts.is_empty() || !media_parts.is_empty() || !tool_calls.is_empty() {
                let mut msg = json!({ "role": role_to_str(&m.role) });
                msg["content"] = if !media_parts.is_empty() {
                    // Files go as content parts after the text.
                    let mut parts = Vec::new();
                    let joined = text_parts.join("");
                    if !joined.is_empty() {
                        parts.push(json!({ "type": "text", "text": joined }));
                    }
                    parts.extend(media_parts);
                    json!(parts)
                } else if !text_parts.is_empty() {
                    json!(text_parts.join(""))
                } else {
                    serde_json::Value::Null
                };
                if !tool_calls.is_empty() {
                    msg["tool_calls"] = json!(tool_calls);
                }
                messages.push(msg);
            }
        }

        let tools: Vec<serde_json::Value> = request
            .tools
            .iter()
            .map(|t| json!({
                "type": "function",
                "function": { "name": t.name, "description": t.description, "parameters": t.input_schema }
            }))
            .collect();

        // Reasoning tokens count against max_tokens, so thinking gets its own budget on top of
        // the reply's room. A share-based `effort` would take most of max_tokens for thinking at
        // high and leave a plan or draft cut off.
        let reasoning_budget = request.reasoning_effort.budget_tokens();
        // Models that think anyway (Gemini 2.5, o-series) still need room when it wasn't asked for.
        let max_tokens = if request.enable_reasoning {
            request.max_tokens + reasoning_budget
        } else {
            request.max_tokens + crate::types::UNREQUESTED_THINKING_ALLOWANCE
        };
        let mut body = json!({
            "model": self.model,
            "max_tokens": max_tokens,
            "messages": messages,
        });
        if !tools.is_empty() {
            body["tools"] = json!(tools);
        }
        if request.enable_reasoning {
            body["reasoning"] = json!({ "max_tokens": reasoning_budget });
        }
        if stream {
            body["stream"] = json!(true);
            body["stream_options"] = json!({ "include_usage": true });
        }
        body
    }
}

fn role_to_str(role: &LlmRole) -> &'static str {
    match role {
        LlmRole::User => "user",
        LlmRole::Assistant => "assistant",
    }
}

pub async fn list_models(client: &reqwest::Client, api_key: &str, base_url: &str) -> Result<Vec<crate::ModelSummary>, LlmError> {
    let response = client.get(format!("{base_url}/models")).bearer_auth(api_key).send().await?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(LlmError::ProviderError(format!("openrouter returned {status}: {text}")));
    }

    let body: serde_json::Value = response.json().await.map_err(|e| LlmError::ParseError(e.to_string()))?;
    let data = body.get("data").and_then(|d| d.as_array()).ok_or_else(|| LlmError::ParseError("missing data".to_string()))?;

    Ok(data
        .iter()
        .filter_map(|m| {
            let id = m.get("id").and_then(|v| v.as_str())?.to_string();
            let label = m.get("name").and_then(|v| v.as_str()).map(|s| s.to_string());
            Some(crate::ModelSummary { id, label })
        })
        .collect())
}

#[async_trait]
impl LlmProvider for OpenRouterProvider {
    async fn complete_stream(&self, request: LlmRequest) -> Result<LlmEventStream, LlmError> {
        let body = self.build_body(&request, true);

        let ways: &[Way] = if request.enable_reasoning { &[as_it_is] } else { &[|body| body["reasoning"] = json!({ "enabled": false }), as_it_is] };
        let url = format!("{}/chat/completions", self.base_url);
        let response = first_understood(&format!("{url} {}", self.model), ways, body, |body| self.client.post(&url).bearer_auth(&self.api_key).json(&body).send()).await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(LlmError::ProviderError(format!("openrouter returned {status}: {text}")));
        }

        let mut events = response.bytes_stream().eventsource();

        let stream = try_stream! {
            let mut next_index: usize = 0;
            let mut text_index: Option<usize> = None;
            let mut thinking_index: Option<usize> = None;
            let mut tool_index_map: BTreeMap<u64, usize> = BTreeMap::new();
            let mut open_indices: Vec<usize> = Vec::new();
            let mut saw_tool_calls = false;
            let mut stop_reason = StopReason::Other("unknown".to_string());
            let mut input_tokens: u32 = 0;
            let mut cached_input_tokens: u32 = 0;
            let mut output_tokens: u32 = 0;

            loop {
                let event = match events.next().await {
                    Some(event) => event.map_err(|e| LlmError::ParseError(format!("sse stream error: {e}")))?,
                    None => Err(LlmError::ParseError("stream ended without a Done event".to_string()))?,
                };

                if event.data == "[DONE]" {
                    for index in open_indices.drain(..) {
                        yield StreamEvent::ContentBlockDone { index };
                    }
                    if saw_tool_calls && stop_reason != StopReason::MaxTokens {
                        stop_reason = StopReason::ToolUse;
                    }
                    if cached_input_tokens > 0 {
                        yield StreamEvent::CacheUsage { cached_input_tokens };
                    }
                    yield StreamEvent::Done { stop_reason, input_tokens, output_tokens };
                    return;
                }

                let data: serde_json::Value = serde_json::from_str(&event.data)
                    .map_err(|e| LlmError::ParseError(format!("invalid stream chunk json: {e}")))?;
                if let Some(error) = LlmError::inside_a_reply("openrouter", &data) {
                    Err(error)?;
                }

                if let Some(usage) = data.get("usage") {
                    if !usage.is_null() {
                        input_tokens = usage.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                        cached_input_tokens = usage.pointer("/prompt_tokens_details/cached_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                        output_tokens = usage.get("completion_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    }
                }

                let choice = data.get("choices").and_then(|c| c.as_array()).and_then(|c| c.first());
                let Some(choice) = choice else {
                    continue;
                };

                let delta = choice.get("delta");

                if let Some(text) = delta
                    .and_then(|d| d.get("reasoning").or_else(|| d.get("reasoning_content")))
                    .and_then(|c| c.as_str())
                {
                    let is_first = thinking_index.is_none();
                    let index = *thinking_index.get_or_insert_with(|| {
                        let idx = next_index;
                        next_index += 1;
                        open_indices.push(idx);
                        idx
                    });
                    if is_first {
                        yield StreamEvent::ContentBlockStart { index, block: PartialBlock::Thinking };
                    }
                    yield StreamEvent::ThinkingDelta { index, text: text.to_string() };
                }

                if let Some(text) = delta.and_then(|d| d.get("content")).and_then(|c| c.as_str()) {
                    let is_first = text_index.is_none();
                    let index = *text_index.get_or_insert_with(|| {
                        let idx = next_index;
                        next_index += 1;
                        open_indices.push(idx);
                        idx
                    });
                    if is_first {
                        yield StreamEvent::ContentBlockStart { index, block: PartialBlock::Text };
                    }
                    yield StreamEvent::TextDelta { index, text: text.to_string() };
                }

                if let Some(tool_calls) = delta.and_then(|d| d.get("tool_calls")).and_then(|t| t.as_array()) {
                    for tc in tool_calls {
                        saw_tool_calls = true;
                        let raw_index = tc.get("index").and_then(|v| v.as_u64()).unwrap_or(0);
                        let is_new = !tool_index_map.contains_key(&raw_index);
                        let index = *tool_index_map.entry(raw_index).or_insert_with(|| {
                            let idx = next_index;
                            next_index += 1;
                            idx
                        });
                        if is_new {
                            let id = tc.get("id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                            let name = tc
                                .get("function")
                                .and_then(|f| f.get("name"))
                                .and_then(|v| v.as_str())
                                .unwrap_or_default()
                                .to_string();
                            yield StreamEvent::ContentBlockStart {
                                index,
                                block: PartialBlock::ToolUse { id, name, thought_signature: None },
                            };
                            open_indices.push(index);
                        }
                        if let Some(args) = tc.get("function").and_then(|f| f.get("arguments")).and_then(|v| v.as_str()) {
                            yield StreamEvent::ToolInputDelta { index, partial_json: args.to_string() };
                        }
                    }
                }

                if let Some(finish_reason) = choice.get("finish_reason").and_then(|f| f.as_str()) {
                    stop_reason = match finish_reason {
                        "stop" if saw_tool_calls => StopReason::ToolUse,
                        "stop" => StopReason::EndTurn,
                        "tool_calls" => StopReason::ToolUse,
                        "length" => StopReason::MaxTokens,
                        other => StopReason::Other(other.to_string()),
                    };
                    for index in open_indices.drain(..) {
                        yield StreamEvent::ContentBlockDone { index };
                    }
                }
            }
        };

        Ok(Box::pin(stream))
    }
}

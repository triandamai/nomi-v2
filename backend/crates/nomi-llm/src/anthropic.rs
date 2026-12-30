use async_stream::try_stream;
use async_trait::async_trait;
use eventsource_stream::Eventsource;
use futures_util::StreamExt;
use serde_json::json;

use super::types::{ContentBlock, LlmError, LlmEventStream, LlmMessage, LlmRequest, LlmRole, PartialBlock, ReasoningEffort, StopReason, StreamEvent, UNREQUESTED_THINKING_ALLOWANCE};
use super::LlmProvider;
use crate::thinking_words::{as_it_is, first_understood, Way};

pub struct AnthropicProvider {
    client: reqwest::Client,
    api_key: String,
    model: String,
    base_url: String,
}

impl AnthropicProvider {
    pub fn new(client: reqwest::Client, api_key: String, model: String, base_url: String) -> Self {
        Self { client, api_key, model, base_url }
    }

    #[cfg(test)]
    pub(crate) fn body_for_test(&self, request: &LlmRequest) -> serde_json::Value {
        self.build_body(request, false)
    }

    pub fn default_base_url() -> String {
        "https://api.anthropic.com".to_string()
    }

    fn build_body(&self, request: &LlmRequest, stream: bool) -> serde_json::Value {
        let messages: Vec<serde_json::Value> = request
            .messages
            .iter()
            .map(|m| {
                json!({
                    "role": role_to_str(&m.role),
                    "content": m.content.iter().map(content_block_to_json).collect::<Vec<_>>(),
                })
            })
            .collect();

        let tools: Vec<serde_json::Value> = request
            .tools
            .iter()
            .map(|t| json!({ "name": t.name, "description": t.description, "input_schema": t.input_schema }))
            .collect();

        // Thinking tokens count against max_tokens, so the thinking budget is added on top of
        // the reply's own room rather than taken out of it.
        let budget = request.reasoning_effort.budget_tokens();
        let thinks = request.enable_reasoning || this_run_thinks(&request.messages);
        let max_tokens = if thinks { request.max_tokens + budget } else { request.max_tokens };

        let mut messages = messages;
        let mut tools = tools;
        // Prompt caching: everything up to each marked block is cached for the next request, so
        // a tool loop (and a chat's next turn) pays a tenth of the input price for what it
        // already sent. Marked: the tools, the system prompt and the newest message (a rolling
        // mark: each request reads the previous one's prefix from the cache).
        if let Some(last) = tools.last_mut() {
            last["cache_control"] = json!({ "type": "ephemeral" });
        }
        mark_newest_for_cache(&mut messages);

        let mut body = json!({
            "model": self.model,
            "max_tokens": max_tokens,
            "messages": messages,
            "stream": stream,
        });
        if let Some(system) = &request.system {
            body["system"] = json!([{ "type": "text", "text": system, "cache_control": { "type": "ephemeral" } }]);
        }
        if !tools.is_empty() {
            body["tools"] = json!(tools);
        }
        if thinks {
            body["thinking"] = json!({ "type": "enabled", "budget_tokens": budget });
        }
        body
    }
}

/// Marks the newest message's last cacheable block (thinking blocks can't carry the mark).
fn mark_newest_for_cache(messages: &mut [serde_json::Value]) {
    let Some(content) = messages.last_mut().and_then(|m| m.get_mut("content")).and_then(|c| c.as_array_mut()) else {
        return;
    };
    if let Some(block) = content.iter_mut().rev().find(|b| !matches!(b.get("type").and_then(|t| t.as_str()), Some("thinking" | "redacted_thinking"))) {
        block["cache_control"] = json!({ "type": "ephemeral" });
    }
}

fn this_run_thinks(messages: &[LlmMessage]) -> bool {
    let answers_a_tool = |message: &LlmMessage| message.content.iter().any(|block| matches!(block, ContentBlock::ToolResult { .. }));
    messages
        .iter()
        .rev()
        .take_while(|message| message.role == LlmRole::Assistant || answers_a_tool(message))
        .any(|message| message.content.iter().any(|block| matches!(block, ContentBlock::Thinking { .. })))
}

fn adaptive_at(effort: ReasoningEffort) -> Way {
    match effort {
        ReasoningEffort::Low => adaptive::<0>,
        ReasoningEffort::Medium => adaptive::<1>,
        ReasoningEffort::High => adaptive::<2>,
        ReasoningEffort::Max => adaptive::<3>,
    }
}

/// Adaptive thinking at one of the chat's levels, with room to think on top of the reply's own
/// (it counts against max_tokens like a budget did, and a plain step had none).
fn adaptive<const LEVEL: usize>(body: &mut serde_json::Value) {
    const LEVELS: [ReasoningEffort; 4] = [ReasoningEffort::Low, ReasoningEffort::Medium, ReasoningEffort::High, ReasoningEffort::Max];
    let budget = body["thinking"]["budget_tokens"].as_u64().unwrap_or(0);
    if let Some(max_tokens) = body["max_tokens"].as_u64() {
        body["max_tokens"] = json!(max_tokens - budget + budget.max(u64::from(UNREQUESTED_THINKING_ALLOWANCE)));
    }
    body["thinking"] = json!({ "type": "adaptive" });
    body["output_config"] = json!({ "effort": LEVELS[LEVEL].as_str() });
}

fn role_to_str(role: &LlmRole) -> &'static str {
    match role {
        LlmRole::User => "user",
        LlmRole::Assistant => "assistant",
    }
}

pub async fn list_models(client: &reqwest::Client, api_key: &str, base_url: &str) -> Result<Vec<crate::ModelSummary>, LlmError> {
    let response = client
        .get(format!("{base_url}/v1/models"))
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(LlmError::ProviderError(format!("anthropic returned {status}: {text}")));
    }

    let body: serde_json::Value = response.json().await.map_err(|e| LlmError::ParseError(e.to_string()))?;
    let data = body.get("data").and_then(|d| d.as_array()).ok_or_else(|| LlmError::ParseError("missing data".to_string()))?;

    Ok(data
        .iter()
        .filter_map(|m| {
            let id = m.get("id").and_then(|v| v.as_str())?.to_string();
            let label = m.get("display_name").and_then(|v| v.as_str()).map(|s| s.to_string());
            Some(crate::ModelSummary { id, label })
        })
        .collect())
}

fn content_block_to_json(block: &ContentBlock) -> serde_json::Value {
    match block {
        ContentBlock::Text { text } => json!({ "type": "text", "text": text }),
        ContentBlock::ToolUse { id, name, input, .. } => {
            json!({ "type": "tool_use", "id": id, "name": name, "input": input })
        }
        ContentBlock::ToolResult { tool_use_id, content, is_error } => {
            json!({ "type": "tool_result", "tool_use_id": tool_use_id, "content": content, "is_error": is_error })
        }
        // Replaying a thinking block into a later turn (within the same tool loop) requires its
        // original signature verbatim, or the API rejects the request — `signature` is only
        // absent if something upstream went wrong, in which case letting Anthropic's own
        // validation reject it is more honest than silently omitting the field.
        ContentBlock::Thinking { text, signature } => {
            let mut value = json!({ "type": "thinking", "thinking": text });
            if let Some(signature) = signature {
                value["signature"] = json!(signature);
            }
            value
        }
        ContentBlock::Media { media_type, data, name } => match crate::media::MediaKind::of(media_type) {
            Some(crate::media::MediaKind::Image) => {
                json!({ "type": "image", "source": { "type": "base64", "media_type": media_type, "data": data } })
            }
            Some(crate::media::MediaKind::Pdf) => {
                json!({ "type": "document", "source": { "type": "base64", "media_type": "application/pdf", "data": data } })
            }
            _ => json!({ "type": "text", "text": crate::media::unreadable_note(name, media_type) }),
        },
    }
}

#[async_trait]
impl LlmProvider for AnthropicProvider {
    async fn complete_stream(&self, request: LlmRequest) -> Result<LlmEventStream, LlmError> {
        let body = self.build_body(&request, true);

        // A model that refuses a budget sets its own thinking and thinks on every step, at its own
        // default effort (high on Sonnet 5.5) unless told: once known, every step of the run is
        // sent the chat's level, the plain ones too, so a small edit isn't thought through at high.
        let ways: &[Way] = &[as_it_is, adaptive_at(request.reasoning_effort)];
        let url = format!("{}/v1/messages", self.base_url);
        let response = first_understood(&format!("{url} {}", self.model), ways, body, |body| {
            self.client
                .post(&url)
                .header("x-api-key", &self.api_key)
                .header("anthropic-version", "2023-06-01")
                .header("content-type", "application/json")
                .json(&body)
                .send()
        })
        .await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(LlmError::ProviderError(format!("anthropic returned {status}: {text}")));
        }

        let mut events = response.bytes_stream().eventsource();

        let stream = try_stream! {
            let mut input_tokens: u32 = 0;
            let mut cached_input_tokens: u32 = 0;

            loop {
                let event = match events.next().await {
                    Some(event) => event.map_err(|e| LlmError::ParseError(format!("sse stream error: {e}")))?,
                    None => Err(LlmError::ParseError("stream ended without a Done event".to_string()))?,
                };

                match event.event.as_str() {
                    "message_start" => {
                        let data: serde_json::Value = serde_json::from_str(&event.data)
                            .map_err(|e| LlmError::ParseError(format!("invalid message_start json: {e}")))?;
                        let usage = data.get("message").and_then(|m| m.get("usage"));
                        let count = |key: &str| usage.and_then(|u| u.get(key)).and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                        // `input_tokens` leaves out what was written to or read from the cache.
                        cached_input_tokens = count("cache_read_input_tokens");
                        input_tokens = count("input_tokens") + count("cache_creation_input_tokens") + cached_input_tokens;
                    }
                    "content_block_start" => {
                        let data: serde_json::Value = serde_json::from_str(&event.data)
                            .map_err(|e| LlmError::ParseError(format!("invalid content_block_start json: {e}")))?;
                        let index = data.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                        let block = data
                            .get("content_block")
                            .ok_or_else(|| LlmError::ParseError("missing content_block".to_string()))?;
                        let partial = match block.get("type").and_then(|t| t.as_str()) {
                            Some("text") => PartialBlock::Text,
                            Some("thinking") => PartialBlock::Thinking,
                            Some("tool_use") => PartialBlock::ToolUse {
                                id: block.get("id").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
                                name: block.get("name").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
                                thought_signature: None,
                            },
                            other => Err(LlmError::ParseError(format!("unknown content_block type: {other:?}")))?,
                        };
                        yield StreamEvent::ContentBlockStart { index, block: partial };
                    }
                    "content_block_delta" => {
                        let data: serde_json::Value = serde_json::from_str(&event.data)
                            .map_err(|e| LlmError::ParseError(format!("invalid content_block_delta json: {e}")))?;
                        let index = data.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                        let delta = data
                            .get("delta")
                            .ok_or_else(|| LlmError::ParseError("missing delta".to_string()))?;
                        match delta.get("type").and_then(|t| t.as_str()) {
                            Some("text_delta") => {
                                let text = delta.get("text").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                                yield StreamEvent::TextDelta { index, text };
                            }
                            Some("thinking_delta") => {
                                let text = delta.get("thinking").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                                yield StreamEvent::ThinkingDelta { index, text };
                            }
                            Some("signature_delta") => {
                                let signature = delta.get("signature").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                                yield StreamEvent::ThinkingSignature { index, signature };
                            }
                            Some("input_json_delta") => {
                                let partial_json =
                                    delta.get("partial_json").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                                yield StreamEvent::ToolInputDelta { index, partial_json };
                            }
                            _ => {}
                        }
                    }
                    "content_block_stop" => {
                        let data: serde_json::Value = serde_json::from_str(&event.data)
                            .map_err(|e| LlmError::ParseError(format!("invalid content_block_stop json: {e}")))?;
                        let index = data.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                        yield StreamEvent::ContentBlockDone { index };
                    }
                    "message_delta" => {
                        let data: serde_json::Value = serde_json::from_str(&event.data)
                            .map_err(|e| LlmError::ParseError(format!("invalid message_delta json: {e}")))?;
                        let stop_reason = match data.get("delta").and_then(|d| d.get("stop_reason")).and_then(|s| s.as_str()) {
                            Some("end_turn") => StopReason::EndTurn,
                            Some("tool_use") => StopReason::ToolUse,
                            Some("max_tokens") => StopReason::MaxTokens,
                            Some(other) => StopReason::Other(other.to_string()),
                            None => StopReason::Other("unknown".to_string()),
                        };
                        let output_tokens =
                            data.get("usage").and_then(|u| u.get("output_tokens")).and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                        if cached_input_tokens > 0 {
                            yield StreamEvent::CacheUsage { cached_input_tokens };
                        }
                        yield StreamEvent::Done { stop_reason, input_tokens, output_tokens };
                        return;
                    }
                    "error" => {
                        let data: serde_json::Value =
                            serde_json::from_str(&event.data).unwrap_or(serde_json::Value::Null);
                        Err(LlmError::ProviderError(format!("anthropic stream error: {data}")))?;
                    }
                    _ => {}
                }
            }
        };

        Ok(Box::pin(stream))
    }
}

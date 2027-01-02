use async_stream::try_stream;
use async_trait::async_trait;
use eventsource_stream::{Event, EventStreamError, Eventsource};
use futures_util::{Stream, StreamExt};
use serde_json::json;
use std::collections::{BTreeMap, HashSet};
use std::pin::Pin;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use super::types::{ContentBlock, LlmError, LlmEventStream, LlmRequest, LlmRole, PartialBlock, StopReason, StreamEvent};
use super::LlmProvider;
use crate::thinking_words::{as_it_is, first_understood, Answer, Way};

const SAY_NOTHING: &[Way] = &[as_it_is];
const WORDS_FOR_NO_THINKING: &[Way] = &[|body| body["reasoning_effort"] = json!("off"), |body| body["reasoning_effort"] = json!("none"), as_it_is];

/// Kimi K3 thinks whatever it's told, and refuses any level but low, high and max.
const WORDS_FOR_LITTLE_THINKING: &[Way] = &[|body| body["reasoning_effort"] = json!("low"), as_it_is];

/// Services that refused the room for unrequested thinking as more than their model can write.
static WITHOUT_ROOM: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);

fn without_room() -> MutexGuard<'static, HashSet<String>> {
    WITHOUT_ROOM.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A key with a spending cap is charged up front for the longest reply a request allows. When it
/// can't cover that, a shorter one may still fit; below this a reply is too short to work with.
const SHORTEST_USEFUL_REPLY: u64 = 4_096;

fn shorter_reply(body: &serde_json::Value) -> Option<(&'static str, u64)> {
    let name = ["max_tokens", "max_completion_tokens"].into_iter().find(|name| body.get(name).is_some())?;
    let now = body[name].as_u64()?;
    (now > SHORTEST_USEFUL_REPLY).then(|| (name, (now / 2).max(SHORTEST_USEFUL_REPLY)))
}

fn refuses_the_limit(status: reqwest::StatusCode, text: &str) -> bool {
    matches!(status.as_u16(), 400 | 422) && ["max_tokens", "max_completion_tokens"].iter().any(|name| text.contains(name))
}

pub struct OpenAiProvider {
    client: reqwest::Client,
    api_key: String,
    model: String,
    base_url: String,
    /// "/v1" for OpenAI itself; empty for OpenAI-compatible endpoints, whose base URL already
    /// carries their version (https://…/v1).
    path_prefix: &'static str,
    extra_headers: Vec<(String, String)>,
    /// How errors name the provider ("openai returned 401: …").
    error_name: &'static str,
}

impl OpenAiProvider {
    pub fn new(client: reqwest::Client, api_key: String, model: String, base_url: String) -> Self {
        Self { client, api_key, model, base_url, path_prefix: "/v1", extra_headers: Vec::new(), error_name: "openai" }
    }

    /// Any endpoint that speaks OpenAI's chat API at `base_url` (a gateway, a host, a custom
    /// provider), with its own extra headers. A blank key sends no Authorization header.
    pub fn compatible(client: reqwest::Client, api_key: String, model: String, base_url: String, extra_headers: Vec<(String, String)>) -> Self {
        Self { client, api_key, model, base_url, path_prefix: "", extra_headers, error_name: "provider" }
    }

    #[cfg(test)]
    pub(crate) fn body_for_test(&self, request: &LlmRequest) -> serde_json::Value {
        self.build_body(request, false)
    }

    fn ways_to_ask(&self, request: &LlmRequest) -> &'static [Way] {
        match self.may_think_unasked(request) {
            true if self.model.to_lowercase().contains("kimi-k3") => WORDS_FOR_LITTLE_THINKING,
            true => WORDS_FOR_NO_THINKING,
            false => SAY_NOTHING,
        }
    }

    /// Many models behind other services think even when asked not to, and that counts against the
    /// same limit as the answer, so without room for it the answer can come back empty.
    fn may_think_unasked(&self, request: &LlmRequest) -> bool {
        self.path_prefix.is_empty() && !request.enable_reasoning && !is_reasoning_model(&self.model)
    }

    pub fn default_base_url() -> String {
        "https://api.openai.com".to_string()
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
            let mut thoughts = Vec::new();

            for block in &m.content {
                match block {
                    ContentBlock::Text { text } => text_parts.push(text.clone()),
                    // Chat Completions has no "thinking" message part; only Kimi wants it back.
                    ContentBlock::Thinking { text, .. } => thoughts.push(text.as_str()),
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
                if is_kimi(&self.model) && m.role == LlmRole::Assistant {
                    let thought = thoughts.concat();
                    if !thought.is_empty() {
                        msg["reasoning_content"] = json!(thought);
                    } else if msg.get("tool_calls").is_some() {
                        msg["reasoning_content"] = json!(NO_THOUGHT_KEPT);
                    }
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

        let mut body = json!({
            "model": self.model,
            "messages": messages,
        });
        // OpenAI's reasoning models reject `max_tokens`; they take `max_completion_tokens`, which
        // covers their thinking as well as the reply. They always think, so thinking gets its own
        // budget on top of the reply's room.
        if is_reasoning_model(&self.model) {
            let thinking = if request.enable_reasoning { request.reasoning_effort.budget_tokens() } else { crate::types::UNREQUESTED_THINKING_ALLOWANCE };
            body["max_completion_tokens"] = json!(request.max_tokens + thinking);
        } else {
            body["max_tokens"] = json!(request.max_tokens);
        }
        if !tools.is_empty() {
            body["tools"] = json!(tools);
        }
        if is_reasoning_model(&self.model) {
            // Not asked to reason: think as little as the model allows.
            // OpenAI's own scale tops out at "high"; Max asks for that and the larger budget above.
            let effort = match request.reasoning_effort {
                crate::types::ReasoningEffort::Max => "high",
                other => other.as_str(),
            };
            body["reasoning_effort"] = json!(if request.enable_reasoning { effort } else { "low" });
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

/// Kimi refuses a tool step that comes back without the thinking that led to it. Steps from an
/// earlier run or another model have none, so they say so with a blank.
const NO_THOUGHT_KEPT: &str = " ";

fn is_kimi(model_id: &str) -> bool {
    model_id.to_lowercase().contains("kimi-")
}

type Events = Pin<Box<dyn Stream<Item = Result<Event, EventStreamError<reqwest::Error>>> + Send>>;

/// A reply read up to its first words, so a refusal is known before anything is passed on.
enum Opened {
    Refused { status: reqwest::StatusCode, text: String },
    /// `refused`: a gateway answered 200 and then put the refusal inside.
    Speaking { events: Events, refused: Option<(reqwest::StatusCode, String)> },
}

impl Opened {
    async fn read(response: reqwest::Response) -> Self {
        let status = response.status();
        if !status.is_success() {
            return Self::Refused { status, text: response.text().await.unwrap_or_default() };
        }
        let mut events = response.bytes_stream().eventsource();
        let mut heard = Vec::new();
        let mut refused = None;
        while let Some(event) = events.next().await {
            let chunk = event.as_ref().ok().and_then(|event| serde_json::from_str::<serde_json::Value>(&event.data).ok());
            let says_nothing = chunk.as_ref().is_some_and(says_nothing_yet);
            refused = chunk.and_then(|chunk| LlmError::status_inside_a_reply(&chunk).map(|status| (status, chunk["error"].to_string())));
            heard.push(event);
            if !says_nothing {
                break;
            }
        }
        Self::Speaking { events: Box::pin(futures_util::stream::iter(heard).chain(events)), refused }
    }

    fn refusal(&self) -> Option<(reqwest::StatusCode, &str)> {
        match self {
            Self::Refused { status, text } => Some((*status, text)),
            Self::Speaking { refused, .. } => refused.as_ref().map(|(status, text)| (*status, text.as_str())),
        }
    }
}

impl Answer for Opened {
    fn status(&self) -> reqwest::StatusCode {
        self.refusal().map_or(reqwest::StatusCode::OK, |(status, _)| status)
    }
}

/// A chunk that only opens the reply: who speaks, and no words, thinking, tools or end yet.
fn says_nothing_yet(chunk: &serde_json::Value) -> bool {
    let Some(choice) = chunk.pointer("/choices/0") else { return false };
    let empty = |name: &str| choice["delta"].get(name).is_none_or(|value| value.is_null() || value == "" || value.as_array().is_some_and(Vec::is_empty));
    chunk.get("error").is_none_or(|error| error.is_null()) && choice["finish_reason"].is_null() && ["content", "reasoning", "reasoning_content", "tool_calls"].into_iter().all(empty)
}

fn is_reasoning_model(model_id: &str) -> bool {
    let id = model_id.to_lowercase();
    id.starts_with("o1") || id.starts_with("o3") || id.starts_with("o4") || id.contains("gpt-5")
}

/// The key (when there is one) and any extra headers on a request to an OpenAI-style endpoint.
fn authorize(request: reqwest::RequestBuilder, api_key: &str, extra_headers: &[(String, String)]) -> reqwest::RequestBuilder {
    let request = if api_key.is_empty() { request } else { request.bearer_auth(api_key) };
    extra_headers.iter().fold(request, |request, (name, value)| request.header(name, value))
}

pub async fn list_models(client: &reqwest::Client, api_key: &str, base_url: &str) -> Result<Vec<crate::ModelSummary>, LlmError> {
    fetch_model_list(client, &format!("{base_url}/v1/models"), api_key, &[], "openai").await
}

/// An OpenAI-compatible endpoint's models, at `{base_url}/models`.
pub async fn list_compatible_models(client: &reqwest::Client, api_key: &str, base_url: &str, extra_headers: &[(String, String)]) -> Result<Vec<crate::ModelSummary>, LlmError> {
    fetch_model_list(client, &format!("{base_url}/models"), api_key, extra_headers, "provider").await
}

async fn fetch_model_list(client: &reqwest::Client, url: &str, api_key: &str, extra_headers: &[(String, String)], error_name: &str) -> Result<Vec<crate::ModelSummary>, LlmError> {
    let response = authorize(client.get(url), api_key, extra_headers).send().await?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(LlmError::ProviderError(format!("{error_name} returned {status}: {text}")));
    }

    let body: serde_json::Value = response.json().await.map_err(|e| LlmError::ParseError(e.to_string()))?;
    let data = body.get("data").and_then(|d| d.as_array()).ok_or_else(|| LlmError::ParseError("missing data".to_string()))?;

    Ok(data
        .iter()
        .filter_map(|m| m.get("id").and_then(|v| v.as_str()))
        .map(|id| crate::ModelSummary { id: id.to_string(), label: None })
        .collect())
}

#[async_trait]
impl LlmProvider for OpenAiProvider {
    async fn complete_stream(&self, request: LlmRequest) -> Result<LlmEventStream, LlmError> {
        let mut body = self.build_body(&request, true);

        let url = format!("{}{}/chat/completions", self.base_url, self.path_prefix);
        let service = format!("{url} {}", self.model);
        let mut has_room = self.may_think_unasked(&request) && !without_room().contains(&service);
        let mut events = loop {
            let mut asked = body.clone();
            if has_room {
                asked["max_tokens"] = json!(request.max_tokens + crate::types::UNREQUESTED_THINKING_ALLOWANCE);
            }
            let opened = first_understood(&service, self.ways_to_ask(&request), asked, |body| {
                let asking = authorize(self.client.post(&url), &self.api_key, &self.extra_headers).json(&body).send();
                async { Ok(Opened::read(asking.await?).await) }
            })
            .await?;
            if let Some((status, text)) = opened.refusal() {
                if has_room && refuses_the_limit(status, text) {
                    has_room = false;
                    without_room().insert(service.clone());
                    continue;
                }
                if status == reqwest::StatusCode::PAYMENT_REQUIRED {
                    if has_room {
                        has_room = false;
                        continue;
                    }
                    if let Some((name, shorter)) = shorter_reply(&body) {
                        tracing::info!(model = %self.model, max_tokens = shorter, "the key can't cover this request: asking for a shorter reply");
                        body[name] = json!(shorter);
                        continue;
                    }
                }
            }
            match opened {
                Opened::Speaking { events, .. } => break events,
                Opened::Refused { status, text } => return Err(LlmError::ProviderError(format!("{} returned {status}: {text}", self.error_name))),
            }
        };

        let error_name = self.error_name;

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
                if let Some(error) = LlmError::inside_a_reply(error_name, &data) {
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

                if let Some(text) = choice
                    .get("delta")
                    .and_then(|d| ["reasoning", "reasoning_content"].into_iter().find_map(|name| d.get(name)?.as_str()))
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

                if let Some(text) = choice.get("delta").and_then(|d| d.get("content")).and_then(|c| c.as_str()) {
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

                if let Some(tool_calls) = choice.get("delta").and_then(|d| d.get("tool_calls")).and_then(|t| t.as_array()) {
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

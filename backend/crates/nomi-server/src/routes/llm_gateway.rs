//! The LLM gateway for the team's own internal tools (Nomi Desk's content agent). A tool calls
//! `POST /api/support/v1/llm/turn` with a support key and gets one model turn back, with its own
//! tools, on the model configured in Nomi Admin for the admin who created the key (their chat
//! model, else the admin default). The provider key never leaves the backend, and the call is
//! metered like every other one.
//!
//! The tool runs its own agent loop: it sends the conversation so far, runs any tool calls the
//! reply asks for, and sends the next turn with their results.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use nomi_llm::{ContentBlock, LlmMessage, LlmRequest, LlmRole, ReasoningEffort, StopReason, ToolDefinition};

use crate::app::AppState;

type ApiError = (StatusCode, String);

const MAX_MESSAGES: usize = 200;
const MAX_TOOLS: usize = 64;
const MAX_TOKENS: u32 = 16_000;
/// The whole conversation, serialized: enough for a long agent run, small enough to keep a
/// misbehaving client from sending megabytes per turn.
const MAX_REQUEST_BYTES: usize = 600_000;

/// One block of a message, in the gateway's own wire format (independent of the crate's types,
/// so the internal representation can change without breaking callers).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum WireBlock {
    Text {
        text: String,
    },
    ToolUse {
        id: String,
        name: String,
        input: Value,
        /// Gemini's signature for the call; echo it back unchanged with the history.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thought_signature: Option<String>,
    },
    ToolResult {
        tool_use_id: String,
        content: String,
        #[serde(default)]
        is_error: bool,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireMessage {
    /// "user" or "assistant".
    pub role: String,
    pub content: Vec<WireBlock>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireTool {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub input_schema: Value,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnRequest {
    #[serde(default)]
    pub system: Option<String>,
    pub messages: Vec<WireMessage>,
    #[serde(default)]
    pub tools: Vec<WireTool>,
    #[serde(default)]
    pub max_tokens: Option<u32>,
    #[serde(default)]
    pub admin_model_id: Option<uuid::Uuid>,
}

#[derive(Debug, Serialize)]
pub struct GatewayModelOption {
    pub id: uuid::Uuid,
    pub label: String,
    pub provider: String,
    pub model_id: String,
    pub is_default: bool,
}

#[derive(Debug, Serialize)]
pub struct ModelsResponse {
    pub default_model: ModelInfo,
    pub models: Vec<GatewayModelOption>,
}

#[derive(Debug, Serialize)]
pub struct Usage {
    pub input_tokens: u32,
    pub output_tokens: u32,
}

#[derive(Debug, Serialize)]
pub struct ModelInfo {
    pub provider: String,
    pub model_id: String,
}

#[derive(Debug, Serialize)]
pub struct TurnResponse {
    pub content: Vec<WireBlock>,
    /// "end_turn", "tool_use", "max_tokens" or "other".
    pub stop_reason: &'static str,
    pub usage: Usage,
    pub model: ModelInfo,
}

fn bad(message: impl Into<String>) -> ApiError {
    (StatusCode::BAD_REQUEST, message.into())
}

/// The caller's blocks as the crate's, refusing anything a provider couldn't take.
pub fn to_block(block: WireBlock) -> ContentBlock {
    match block {
        WireBlock::Text { text } => ContentBlock::Text { text },
        WireBlock::ToolUse { id, name, input, thought_signature } => ContentBlock::ToolUse { id, name, input, thought_signature },
        WireBlock::ToolResult { tool_use_id, content, is_error } => ContentBlock::ToolResult { tool_use_id, content, is_error },
    }
}

/// The reply's blocks for the caller. Thinking traces stay in the backend.
pub fn from_block(block: ContentBlock) -> Option<WireBlock> {
    match block {
        ContentBlock::Text { text } => Some(WireBlock::Text { text }),
        ContentBlock::ToolUse { id, name, input, thought_signature } => Some(WireBlock::ToolUse { id, name, input, thought_signature }),
        ContentBlock::ToolResult { tool_use_id, content, is_error } => Some(WireBlock::ToolResult { tool_use_id, content, is_error }),
        _ => None,
    }
}

pub fn stop_reason_name(reason: &StopReason) -> &'static str {
    match reason {
        StopReason::EndTurn => "end_turn",
        StopReason::ToolUse => "tool_use",
        StopReason::MaxTokens => "max_tokens",
        _ => "other",
    }
}

/// Checks the request and turns it into the crate's request.
pub fn build_request(req: TurnRequest) -> Result<LlmRequest, ApiError> {
    if req.messages.is_empty() {
        return Err(bad("send at least one message"));
    }
    if req.messages.len() > MAX_MESSAGES {
        return Err(bad(format!("at most {MAX_MESSAGES} messages per turn")));
    }
    if req.tools.len() > MAX_TOOLS {
        return Err(bad(format!("at most {MAX_TOOLS} tools")));
    }
    let mut messages = Vec::with_capacity(req.messages.len());
    for (i, m) in req.messages.into_iter().enumerate() {
        let role = match m.role.as_str() {
            "user" => LlmRole::User,
            "assistant" => LlmRole::Assistant,
            other => return Err(bad(format!("message {i}: role must be user or assistant, not {other}"))),
        };
        if m.content.is_empty() {
            return Err(bad(format!("message {i} has no content")));
        }
        messages.push(LlmMessage { role, content: m.content.into_iter().map(to_block).collect() });
    }
    if messages.first().map(|m| &m.role) != Some(&LlmRole::User) || messages.last().map(|m| &m.role) != Some(&LlmRole::User) {
        return Err(bad("the conversation must start and end with a user message"));
    }
    let mut tools = Vec::with_capacity(req.tools.len());
    for t in req.tools {
        let name_ok = !t.name.is_empty() && t.name.len() <= 64 && t.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !name_ok {
            return Err(bad(format!("tool name {:?} must be 1-64 letters, digits, _ or -", t.name)));
        }
        if !t.input_schema.is_object() {
            return Err(bad(format!("tool {}: input_schema must be a JSON object", t.name)));
        }
        tools.push(ToolDefinition { name: t.name, description: t.description, input_schema: t.input_schema });
    }
    Ok(LlmRequest {
        system: req.system.filter(|s| !s.trim().is_empty()),
        messages,
        tools,
        max_tokens: req.max_tokens.unwrap_or(4_000).clamp(1, MAX_TOKENS),
        enable_reasoning: false,
        reasoning_effort: ReasoningEffort::Medium,
    })
}

/// `GET /api/support/v1/llm/models` (support key in `Authorization: Bearer nsk_...`).
pub async fn models(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<ModelsResponse>, ApiError> {
    let (_key_id, _product, owner) = crate::routes::support::key_from_headers(&state.pool, &headers).await?;
    let default_cfg = crate::bootstrap::resolve_llm_model_config_for(&state.pool, owner, &state.settings_key, crate::bootstrap::ModelPurpose::Chat).await;
    let rows = nomi_settings::llm_models::list_admin_llm_models(&state.pool).await.map_err(|e| {
        tracing::warn!(error = %e, "failed to list admin llm models for gateway");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load configured models".to_string())
    })?;
    let models = rows
        .into_iter()
        .filter(|m| m.enabled)
        .map(|m| GatewayModelOption {
            id: m.id,
            label: m.label,
            provider: m.provider,
            model_id: m.model_id,
            is_default: m.is_default,
        })
        .collect();
    Ok(Json(ModelsResponse {
        default_model: ModelInfo { provider: default_cfg.provider.as_str().to_string(), model_id: default_cfg.model_id },
        models,
    }))
}

/// `POST /api/support/v1/llm/turn` (support key in `Authorization: Bearer nsk_...`).
pub async fn turn(State(state): State<AppState>, headers: HeaderMap, body: axum::body::Bytes) -> Result<Json<TurnResponse>, ApiError> {
    // The key first: nothing about the request is looked at for an unknown caller.
    let (_key_id, _product, owner) = crate::routes::support::key_from_headers(&state.pool, &headers).await?;
    if body.len() > MAX_REQUEST_BYTES {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, format!("a turn is at most {MAX_REQUEST_BYTES} bytes")));
    }
    let req: TurnRequest = serde_json::from_slice(&body).map_err(|e| bad(format!("invalid request: {e}")))?;
    let override_model_id = req.admin_model_id;
    let request = build_request(req)?;

    let (model, provider) = if let Some(admin_model_id) = override_model_id {
        let Some((config, provider)) =
            crate::bootstrap::build_llm_provider_for_admin_model(&state.pool, owner, &state.settings_key, state.http_client.clone(), admin_model_id).await
        else {
            return Err(bad("selected admin_model_id is not available or disabled"));
        };
        (ModelInfo { provider: config.provider.as_str().to_string(), model_id: config.model_id }, provider)
    } else {
        let config = crate::bootstrap::resolve_llm_model_config_for(&state.pool, owner, &state.settings_key, crate::bootstrap::ModelPurpose::Chat).await;
        let model = ModelInfo { provider: config.provider.as_str().to_string(), model_id: config.model_id.clone() };
        let provider = crate::bootstrap::build_llm_provider_for(&state.pool, owner, &state.settings_key, state.http_client.clone(), crate::bootstrap::ModelPurpose::Chat).await;
        (model, provider)
    };

    let response = nomi_llm::complete(provider.as_ref(), request).await.map_err(|e| {
        tracing::warn!(error = %e, "llm gateway turn failed");
        (StatusCode::BAD_GATEWAY, "the model couldn't answer right now; try again shortly".to_string())
    })?;
    Ok(Json(TurnResponse {
        stop_reason: stop_reason_name(&response.stop_reason),
        usage: Usage { input_tokens: response.input_tokens, output_tokens: response.output_tokens },
        content: response.content.into_iter().filter_map(from_block).collect(),
        model,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn req(v: Value) -> TurnRequest {
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn blocks_round_trip_without_thinking() {
        let tool = WireBlock::ToolUse { id: "t1".into(), name: "get_overview".into(), input: json!({}), thought_signature: Some("sig".into()) };
        assert_eq!(from_block(to_block(tool.clone())), Some(tool));
        assert_eq!(from_block(ContentBlock::Thinking { text: "hm".into(), signature: None }), None);
        let result = WireBlock::ToolResult { tool_use_id: "t1".into(), content: "{}".into(), is_error: true };
        assert_eq!(from_block(to_block(result.clone())), Some(result));
    }

    #[test]
    fn requests_are_checked() {
        let ok = build_request(req(json!({ "messages": [{ "role": "user", "content": [{ "type": "text", "text": "hi" }] }], "max_tokens": 99_999 }))).unwrap();
        assert_eq!(ok.max_tokens, MAX_TOKENS);
        assert!(!ok.enable_reasoning);
        assert!(ok.system.is_none());

        let err = |v: Value| build_request(req(v)).unwrap_err().0;
        assert_eq!(err(json!({ "messages": [{ "role": "system", "content": [{ "type": "text", "text": "x" }] }] })), StatusCode::BAD_REQUEST);
        assert_eq!(err(json!({ "messages": [{ "role": "user", "content": [] }] })), StatusCode::BAD_REQUEST);
        assert_eq!(
            err(json!({ "messages": [{ "role": "user", "content": [{ "type": "text", "text": "x" }] }], "tools": [{ "name": "bad name", "input_schema": {} }] })),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            err(json!({ "messages": [{ "role": "user", "content": [{ "type": "text", "text": "x" }] }], "tools": [{ "name": "ok", "input_schema": "nope" }] })),
            StatusCode::BAD_REQUEST
        );
        assert!(serde_json::from_value::<TurnRequest>(json!({ "messages": [{ "role": "user", "content": [{ "type": "image", "x": 1 }] }] })).is_err());
    }

    #[test]
    fn stop_reasons_have_stable_names() {
        assert_eq!(stop_reason_name(&StopReason::EndTurn), "end_turn");
        assert_eq!(stop_reason_name(&StopReason::ToolUse), "tool_use");
        assert_eq!(stop_reason_name(&StopReason::MaxTokens), "max_tokens");
    }
}

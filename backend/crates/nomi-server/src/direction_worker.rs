use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use futures_util::StreamExt;
use nomi_agent_core::ToolMedia;
use nomi_agent_design::directions_engine::{DirectionWorker, SharedDirectionWorker, TextSoFar};
use nomi_llm::{ContentBlock, LlmError, LlmMessage, LlmRequest, LlmResponse, LlmRole, ReasoningEffort, StopReason, StreamEvent};
use sqlx::PgPool;
use uuid::Uuid;

use crate::bootstrap::{build_llm_provider_in_session, ModelPurpose};

const WORKER_MAX_TOKENS: u32 = 16_384;
const LOOK_EVERY: Duration = Duration::from_millis(400);
const MOST_PIECES: usize = 3;
const SAME_START: usize = 16;
const SHORTEST_REPEAT: usize = 8;
const LONGEST_REPEAT: usize = 400;
const GO_ON: &str = "Your reply was cut off there. Go on from the exact character where it stopped, so the two parts joined are one complete JSON object. Repeat nothing, explain nothing, and add no code fence.";

pub struct ServerDirectionWorker {
    pool: PgPool,
    settings_key: [u8; 32],
    http_client: reqwest::Client,
}

impl ServerDirectionWorker {
    pub fn shared(pool: PgPool, settings_key: [u8; 32], http_client: reqwest::Client) -> SharedDirectionWorker {
        Arc::new(Self { pool, settings_key, http_client })
    }
}

fn design_request(system_prompt: String, user_prompt: String, picture: Option<ToolMedia>) -> LlmRequest {
    let picture = picture.map(|ToolMedia { media_type, data, name }| ContentBlock::Media { media_type, data, name });
    LlmRequest {
        system: Some(system_prompt),
        messages: vec![LlmMessage {
            role: LlmRole::User,
            content: std::iter::once(ContentBlock::Text { text: user_prompt }).chain(picture).collect(),
        }],
        tools: Vec::new(),
        max_tokens: WORKER_MAX_TOKENS,
        enable_reasoning: false,
        reasoning_effort: ReasoningEffort::Low,
    }
}

impl ServerDirectionWorker {
    async fn ask(&self, session_id: Uuid, user_id: Uuid, request: LlmRequest, so_far: &TextSoFar<'_>) -> Result<String, String> {
        let provider = build_llm_provider_in_session(
            &self.pool,
            user_id,
            session_id,
            &self.settings_key,
            self.http_client.clone(),
            ModelPurpose::Design,
        )
        .await;
        let failed = |e: LlmError| format!("direction worker LLM call failed: {e}");
        let mut request = request;
        let mut written = String::new();
        for _ in 0..MOST_PIECES {
            let stream = nomi_llm::asked_by(nomi_agent_core::crew::DESIGN_AGENT_TYPE, provider.complete_stream(request.clone())).await.map_err(failed)?;
            let mut piece = String::new();
            let mut last_look: Option<Instant> = None;
            let watched = stream.inspect(|event| {
                let Ok(StreamEvent::TextDelta { text, .. }) = event else { return };
                piece.push_str(text);
                if last_look.is_none_or(|at| at.elapsed() >= LOOK_EVERY) {
                    so_far(&joined(&written, &piece));
                    last_look = Some(Instant::now());
                }
            });
            let reply = nomi_llm::collect_stream(watched).await.map_err(failed)?;
            written = joined(&written, &text_of(&reply));
            if reply.stop_reason != StopReason::MaxTokens {
                return if written.trim().is_empty() { Err("direction worker returned empty content".to_string()) } else { Ok(written) };
            }
            if written.trim().is_empty() {
                break;
            }
            request.messages.truncate(1);
            request.messages.extend([(LlmRole::Assistant, written.as_str()), (LlmRole::User, GO_ON)].map(|(role, text)| LlmMessage { role, content: vec![ContentBlock::Text { text: text.to_string() }] }));
        }
        Err("the reply was cut off before it finished".to_string())
    }
}

fn joined(written: &str, piece: &str) -> String {
    if written.is_empty() {
        return piece.to_string();
    }
    let piece = piece.trim_start().strip_prefix("```").map_or(piece, |fenced| fenced.split_once('\n').map_or("", |(_, rest)| rest));
    let start: String = written.chars().take(SAME_START).collect();
    if start.chars().count() == SAME_START && piece.trim_start().starts_with(&start) {
        return piece.to_string();
    }
    let repeated = (SHORTEST_REPEAT..=LONGEST_REPEAT.min(piece.len())).rev().find(|&length| piece.is_char_boundary(length) && written.ends_with(&piece[..length])).unwrap_or(0);
    let rest = &piece[repeated..];
    format!("{written}{}", rest.trim_end().strip_suffix("```").map_or(rest, str::trim_end))
}

#[async_trait]
impl DirectionWorker for ServerDirectionWorker {
    async fn generate_artboard(
        &self,
        session_id: Uuid,
        user_id: Uuid,
        system_prompt: String,
        user_prompt: String,
        so_far: &TextSoFar,
    ) -> Result<String, String> {
        self.ask(session_id, user_id, design_request(system_prompt, user_prompt, None), so_far).await
    }

    fn can_look(&self) -> bool {
        true
    }

    async fn look_at_artboard(
        &self,
        session_id: Uuid,
        user_id: Uuid,
        system_prompt: String,
        user_prompt: String,
        picture: ToolMedia,
    ) -> Result<String, String> {
        self.ask(session_id, user_id, design_request(system_prompt, user_prompt, Some(picture)), &|_| {}).await
    }
}

fn text_of(reply: &LlmResponse) -> String {
    let texts = reply.content.iter().filter_map(|block| if let ContentBlock::Text { text } = block { Some(text.as_str()) } else { None });
    texts.collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looking_at_a_design_sends_its_picture_to_the_model() {
        let picture = ToolMedia { media_type: "image/png".into(), data: "aGFpbw==".into(), name: "preview.png".into() };
        let request = design_request("Look".into(), "What is off?".into(), Some(picture));
        assert_eq!(
            request.messages[0].content,
            vec![
                ContentBlock::Text { text: "What is off?".into() },
                ContentBlock::Media { media_type: "image/png".into(), data: "aGFpbw==".into(), name: "preview.png".into() },
            ]
        );
        assert_eq!(design_request("Draw".into(), "A home page".into(), None).messages[0].content.len(), 1);
    }
}

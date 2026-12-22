use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use futures_util::StreamExt;
use nomi_agent_design::directions_engine::{DirectionWorker, SharedDirectionWorker, TextSoFar};
use nomi_llm::{ContentBlock, LlmError, LlmMessage, LlmRequest, LlmResponse, LlmRole, ReasoningEffort, StopReason, StreamEvent};
use sqlx::PgPool;
use uuid::Uuid;

use crate::bootstrap::{build_llm_provider_in_session, ModelPurpose};

const WORKER_MAX_TOKENS: u32 = 16_384;
const LOOK_EVERY: Duration = Duration::from_millis(400);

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
        let provider = build_llm_provider_in_session(
            &self.pool,
            user_id,
            session_id,
            &self.settings_key,
            self.http_client.clone(),
            ModelPurpose::Design,
        )
        .await;
        let request = LlmRequest {
            system: Some(system_prompt),
            messages: vec![LlmMessage {
                role: LlmRole::User,
                content: vec![ContentBlock::Text { text: user_prompt }],
            }],
            tools: Vec::new(),
            max_tokens: WORKER_MAX_TOKENS,
            enable_reasoning: false,
            reasoning_effort: ReasoningEffort::Low,
        };
        let failed = |e: LlmError| format!("direction worker LLM call failed: {e}");
        let stream = provider.complete_stream(request).await.map_err(failed)?;
        let mut text = String::new();
        let mut last_look: Option<Instant> = None;
        let watched = stream.inspect(|event| {
            let Ok(StreamEvent::TextDelta { text: piece, .. }) = event else { return };
            text.push_str(piece);
            if last_look.is_none_or(|at| at.elapsed() >= LOOK_EVERY) {
                so_far(&text);
                last_look = Some(Instant::now());
            }
        });
        artboard_reply(nomi_llm::collect_stream(watched).await.map_err(failed)?)
    }
}

fn artboard_reply(response: LlmResponse) -> Result<String, String> {
    if response.stop_reason == StopReason::MaxTokens {
        return Err("the reply was cut off before it finished".to_string());
    }
    let text: String = response
        .content
        .into_iter()
        .filter_map(|block| match block {
            ContentBlock::Text { text } => Some(text),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    if text.trim().is_empty() {
        return Err("direction worker returned empty content".to_string());
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(text: &str, stop_reason: StopReason) -> LlmResponse {
        LlmResponse { content: vec![ContentBlock::Text { text: text.to_string() }], stop_reason, input_tokens: 1, output_tokens: 1 }
    }

    #[test]
    fn a_finished_reply_is_the_artboard() {
        assert_eq!(artboard_reply(reply("{}", StopReason::EndTurn)), Ok("{}".to_string()));
    }

    #[test]
    fn a_reply_cut_off_at_the_limit_is_an_error_that_says_so() {
        let why = artboard_reply(reply("{\"version\":", StopReason::MaxTokens)).unwrap_err();
        assert!(why.contains("cut off"), "{why}");
    }
}

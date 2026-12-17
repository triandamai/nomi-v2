//! Server-side implementation of `nomi_agent_design::directions_engine::DirectionWorker`.
//! Resolves the session's configured LLM provider (with `ReasoningEffort::Low` for fast parallel
//! `.pen` artboard synthesis) so Sora's `generate_visual_directions` runs 3 workers concurrently.

use std::sync::Arc;

use async_trait::async_trait;
use nomi_agent_design::directions_engine::{DirectionWorker, SharedDirectionWorker};
use nomi_llm::{ContentBlock, LlmMessage, LlmRequest, LlmRole, ReasoningEffort};
use sqlx::PgPool;
use uuid::Uuid;

use crate::bootstrap::{build_llm_provider_in_session, ModelPurpose};

const WORKER_MAX_TOKENS: u32 = 16_384;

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
    ) -> Result<String, String> {
        let provider = build_llm_provider_in_session(
            &self.pool,
            user_id,
            session_id,
            &self.settings_key,
            self.http_client.clone(),
            ModelPurpose::Chat,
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
        let response = nomi_llm::complete(provider.as_ref(), request)
            .await
            .map_err(|e| format!("direction worker LLM call failed: {e}"))?;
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
}

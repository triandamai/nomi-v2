//! The Files agent: every message carrying attachments (documents, spreadsheets, slides, PDFs,
//! images, audio, video, voice notes) comes here first (see nomi-turn's routing). It reads them,
//! works out what the user wants (from their words, or from the files alone when they sent
//! nothing else) and either answers itself or hands the work, files included, to the specialist
//! that owns it.

use std::borrow::Cow;

use async_trait::async_trait;
use serde_json::Value;
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::attachments::FILES_AGENT_TYPE;
use nomi_agent_core::SubAgent;
use nomi_llm::ToolDefinition;

pub struct FilesAgent;

#[async_trait]
impl SubAgent for FilesAgent {
    /// Remembers durable facts the user mentions here and recalls them in later turns.
    fn uses_memory(&self) -> bool {
        true
    }

    fn default_reasoning_effort(&self) -> Option<nomi_llm::ReasoningEffort> {
        Some(nomi_llm::ReasoningEffort::Low)
    }

    fn thinks_on_every_step(&self) -> bool {
        false
    }

    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed(FILES_AGENT_TYPE)
    }

    fn display_name(&self) -> Cow<'static, str> {
        Cow::Borrowed("Maya")
    }

    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Owned(nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::FILES))
    }

    fn tools(&self) -> Vec<ToolDefinition> {
        Vec::new()
    }

    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        name: &str,
        _input: Value,
    ) -> Result<nomi_agent_core::ToolOutcome, String> {
        Err(format!("unknown tool: {name}"))
    }

    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed(FILES_AGENT_TYPE)
    }

    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("the user shared files (documents, images, audio, video) or a voice note and wants Nomi to deal with them")
    }

    fn can_delegate(&self) -> bool {
        true
    }

    // Files arrive with the user's own message; nobody hands work to the Files agent.
    fn is_delegation_target(&self) -> bool {
        false
    }

    fn supports_todos(&self) -> bool {
        true
    }

    fn uses_personality(&self) -> bool {
        true
    }
}

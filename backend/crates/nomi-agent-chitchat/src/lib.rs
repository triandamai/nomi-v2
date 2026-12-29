use std::borrow::Cow;

use async_trait::async_trait;
use serde_json::Value;
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::SubAgent;
use nomi_llm::ToolDefinition;

pub const CHITCHAT_AGENT_TYPE: &str = "chitchat";

pub struct ChitchatAgent;

#[async_trait]
impl SubAgent for ChitchatAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed(CHITCHAT_AGENT_TYPE)
    }

    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Owned(nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::CHITCHAT))
    }

    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }

    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        _name: &str,
        _input: Value,
    ) -> Result<nomi_agent_core::ToolOutcome, String> {
        // Unreachable: tools() returns an empty list, so the engine never calls this for
        // chitchat (the only tool it could ever see is complete_task, which the engine
        // handles itself before reaching an agent's execute_tool).
        Err("chitchat has no tools".to_string())
    }

    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed(CHITCHAT_AGENT_TYPE)
    }

    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("General conversation, questions, or anything not covered by another agent")
    }

    fn display_name(&self) -> Cow<'static, str> {
        Cow::Borrowed("Nomi")
    }

    fn is_default(&self) -> bool {
        true
    }

    fn uses_memory(&self) -> bool {
        true
    }

    fn default_reasoning_effort(&self) -> Option<nomi_llm::ReasoningEffort> {
        Some(nomi_llm::ReasoningEffort::Low)
    }

    fn thinks_on_every_step(&self) -> bool {
        false
    }

    fn uses_personality(&self) -> bool {
        true
    }

    fn can_delegate(&self) -> bool {
        true
    }

    fn supports_reminders(&self) -> bool {
        true
    }

    fn creates_crew_members(&self) -> bool {
        true
    }
}

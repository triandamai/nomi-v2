//! The health agent. Its tools, and the client they run through, live in `nomi-tools-health`,
//! re-exported here.

use std::borrow::Cow;
use std::ops::Deref;

use async_trait::async_trait;
use serde_json::Value;
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::content_block::ToolOutcome;
use nomi_agent_core::SubAgent;
use nomi_llm::ToolDefinition;

pub use nomi_tools_health::*;

/// The crew member, running every tool through its `HealthClient`.
#[derive(Clone)]
pub struct HealthAgent {
    client: HealthClient,
}

impl HealthAgent {
    pub fn new(http: reqwest::Client, key: [u8; 32]) -> Self {
        Self::from_client(HealthClient::new(http, key))
    }

    pub fn with_hevy_base_url(self, base_url: impl Into<String>) -> Self {
        Self::from_client(self.client.with_hevy_base_url(base_url))
    }

    pub fn from_client(client: HealthClient) -> Self {
        Self { client }
    }

    pub fn from_env() -> Self {
        Self::from_client(HealthClient::from_env())
    }

    pub fn client(&self) -> &HealthClient {
        &self.client
    }
}

impl Deref for HealthAgent {
    type Target = HealthClient;
    fn deref(&self) -> &HealthClient {
        &self.client
    }
}

/// Every health tool, run through `agent`'s client, for the catalog.
pub fn catalog_tools(agent: &HealthAgent) -> Vec<Box<dyn nomi_agent_core::Tool>> {
    nomi_tools_health::tools(&agent.client)
}

#[async_trait]
impl SubAgent for HealthAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed(HEALTH_AGENT_TYPE)
    }

    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Owned(nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::HEALTH))
    }

    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("health")
    }

    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("health, fitness and training: logging or reviewing workouts, gym sessions and exercises, building or changing workout routines, progress on a lift, body weight and measurements, the person's Hevy account")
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

    fn wants_current_time(&self) -> bool {
        true
    }

    fn max_tool_turns(&self) -> u32 {
        16
    }

    /// Everything here is the person's own training log in their own Hevy account: nothing
    /// reaches anyone else, so nothing waits for an OK.
    fn tool_needs_approval(&self, _tool_name: &str) -> bool {
        false
    }

    fn tools(&self) -> Vec<ToolDefinition> {
        tool_definitions()
    }

    async fn execute_tool(
        &self,
        conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        user_id: Uuid,
        name: &str,
        input: Value,
    ) -> Result<ToolOutcome, String> {
        self.run(conn, user_id, name, input).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Any 32 bytes: nothing here decrypts a key.
    const KEY: [u8; 32] = [7; 32];

    #[test]
    fn the_agent_runs_every_tool_through_its_one_client() {
        let agent = HealthAgent::new(reqwest::Client::new(), KEY);
        let through_deref: &HealthClient = &agent;
        assert!(std::ptr::eq(agent.client(), through_deref));
        let catalog: Vec<String> = catalog_tools(&agent).iter().map(|t| t.definition().name).collect();
        let own: Vec<String> = agent.tools().into_iter().map(|t| t.name).collect();
        assert_eq!(catalog, own, "custom agents are granted the same tools the health agent runs");
        assert_eq!(agent.default_reasoning_effort(), Some(nomi_llm::ReasoningEffort::Low));
        assert!(!agent.thinks_on_every_step());
    }
}

use std::borrow::Cow;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_llm::ToolDefinition;

use crate::content_block::ToolOutcome;
use crate::subagent::SubAgent;
use crate::tool_catalog::ToolCatalog;

#[derive(Debug, Clone, PartialEq)]
pub struct DynamicAgentRow {
    pub id: Uuid,
    pub name: String,
    pub system_prompt: String,
    pub intent_label: String,
    pub intent_description: String,
    pub granted_tools: Vec<String>,
    pub supports_todos: bool,
    pub supports_plans: bool,
    pub can_delegate: bool,
    /// When set, this custom agent remixes a built-in agent: at runtime it inherits the live
    /// System Soul from `nomi-soul` and layers its own Individual Soul (`system_prompt`) on top.
    pub base_agent_type: Option<String>,
}

type DynamicAgentSqlRow = (Uuid, String, String, String, String, Vec<String>, bool, bool, bool, Option<String>);

fn row_from_sql(row: DynamicAgentSqlRow) -> DynamicAgentRow {
    let (id, name, system_prompt, intent_label, intent_description, granted_tools, supports_todos, supports_plans, can_delegate, base_agent_type) = row;
    DynamicAgentRow { id, name, system_prompt, intent_label, intent_description, granted_tools, supports_todos, supports_plans, can_delegate, base_agent_type }
}

const DYNAMIC_AGENT_COLUMNS: &str =
    "id, name, system_prompt, intent_label, intent_description, granted_tools, supports_todos, supports_plans, can_delegate, base_agent_type";

/// Every active admin-made dynamic agent (everyone's) — fetched fresh on every call, no cache.
/// Routing for a person uses `fetch_crew_dynamic_agents`, which adds their own members.
pub async fn fetch_active_dynamic_agents(conn: &mut PoolConnection<Postgres>) -> Result<Vec<DynamicAgentRow>, sqlx::Error> {
    let rows: Vec<DynamicAgentSqlRow> = sqlx::query_as(&format!(
        "SELECT {DYNAMIC_AGENT_COLUMNS} FROM dynamic_agents WHERE is_active = true AND owner_user_id IS NULL"
    ))
    .fetch_all(&mut **conn)
    .await?;
    Ok(rows.into_iter().map(row_from_sql).collect())
}

/// The dynamic agents `user_id` sees in their crew: the admins' ones for everyone plus their own,
/// active, switched off or not.
pub async fn fetch_visible_dynamic_agents(conn: &mut PoolConnection<Postgres>, user_id: Uuid) -> Result<Vec<DynamicAgentRow>, sqlx::Error> {
    let rows: Vec<DynamicAgentSqlRow> = sqlx::query_as(&format!(
        "SELECT {DYNAMIC_AGENT_COLUMNS} FROM dynamic_agents WHERE is_active = true AND (owner_user_id IS NULL OR owner_user_id = $1)"
    ))
    .bind(user_id)
    .fetch_all(&mut **conn)
    .await?;
    Ok(rows.into_iter().map(row_from_sql).collect())
}

/// The dynamic agents `user_id` can be routed to: `fetch_visible_dynamic_agents` without the
/// ones they switched off.
pub async fn fetch_crew_dynamic_agents(conn: &mut PoolConnection<Postgres>, user_id: Uuid) -> Result<Vec<DynamicAgentRow>, sqlx::Error> {
    let off = crate::personal_crew::disabled_agent_types(conn, user_id).await;
    let rows = fetch_visible_dynamic_agents(conn, user_id).await?;
    Ok(rows.into_iter().filter(|r| !off.contains(&r.id.to_string())).collect())
}

/// Looks up a dynamic agent by id regardless of `is_active` — used to resume a turn already
/// mid-conversation with a dynamic agent even if it was soft-disabled since the turn started
/// (soft-disable only excludes an agent from *future* classification, not turns already
/// underway; see the design spec's Error Handling section).
pub async fn find_dynamic_agent_by_id(conn: &mut PoolConnection<Postgres>, id: Uuid) -> Result<Option<DynamicAgentRow>, sqlx::Error> {
    let row: Option<DynamicAgentSqlRow> = sqlx::query_as(&format!(
        "SELECT {DYNAMIC_AGENT_COLUMNS} FROM dynamic_agents WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(&mut **conn)
    .await?;
    Ok(row.map(row_from_sql))
}

/// An admin-authored agent, built fresh from a `dynamic_agents` row — never cached, never held
/// in `AgentRegistry`. `agent_type()` is the row's id (stringified), which is how
/// `nomi_turn::lib::resolve_agent` recognizes and re-fetches a dynamic agent when resuming a
/// turn or continuing an active `agent_sessions` row.
pub struct DynamicAgent {
    id: Uuid,
    name: String,
    system_prompt: String,
    intent_label: String,
    intent_description: String,
    granted_tools: Vec<String>,
    supports_todos_flag: bool,
    supports_plans_flag: bool,
    can_delegate_flag: bool,
    base_agent_type: Option<String>,
    catalog: Arc<ToolCatalog>,
}

impl DynamicAgent {
    pub fn from_row(row: DynamicAgentRow, catalog: Arc<ToolCatalog>) -> Self {
        Self {
            id: row.id,
            name: row.name,
            system_prompt: row.system_prompt,
            intent_label: row.intent_label,
            intent_description: row.intent_description,
            granted_tools: row.granted_tools,
            supports_todos_flag: row.supports_todos,
            supports_plans_flag: row.supports_plans,
            can_delegate_flag: row.can_delegate,
            base_agent_type: row.base_agent_type,
            catalog,
        }
    }
}

#[async_trait]
impl SubAgent for DynamicAgent {
    fn own_tools_switchable(&self) -> bool {
        true
    }

    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Owned(self.id.to_string())
    }

    fn system_prompt(&self) -> Cow<'static, str> {
        if let Some(base) = self.base_agent_type.as_deref() {
            return Cow::Owned(nomi_soul::compose_layered_soul(
                base,
                &self.name,
                &self.system_prompt,
            ));
        }
        Cow::Owned(self.system_prompt.clone())
    }

    /// The granted area tools. Granted generic tools (reminders, …) are offered by the engine
    /// alongside the ones every agent gets, so each tool is offered once.
    fn tools(&self) -> Vec<ToolDefinition> {
        let area: Vec<String> = self
            .granted_tools
            .iter()
            .filter(|name| self.catalog.get(name).map_or(true, |t| t.auto_offer() == nomi_tool::AutoOffer::GrantOnly))
            .cloned()
            .collect();
        self.catalog.definitions_for(&area)
    }

    fn granted_tools(&self) -> Vec<String> {
        self.granted_tools.clone()
    }

    async fn execute_tool(
        &self,
        conn: &mut PoolConnection<Postgres>,
        session_id: Uuid,
        agent_session_id: Uuid,
        user_id: Uuid,
        name: &str,
        input: Value,
    ) -> Result<ToolOutcome, String> {
        // Belt-and-suspenders beyond the offer: the catalog itself doesn't know which agent is
        // calling, so a tool this agent is neither granted nor given automatically (hallucinated,
        // or left over from a stale tool list) is rejected here too.
        let offered = self.catalog.get(name).is_some_and(|t| crate::engine::offered_to(t, self));
        if !offered {
            return Err(format!("tool '{name}' is not granted to this agent"));
        }
        let agent_type = self.id.to_string();
        let ctx = crate::ToolContext::new(session_id, agent_session_id, user_id, &agent_type, &self.name);
        self.catalog.execute(name, conn, &ctx, input).await
    }

    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Owned(self.intent_label.clone())
    }

    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Owned(self.intent_description.clone())
    }

    fn display_name(&self) -> Cow<'static, str> {
        Cow::Owned(self.name.clone())
    }

    // Memory is the user's, not the agent's: every agent that talks to the user saves and
    // recalls it, admin-authored ones included.
    fn uses_memory(&self) -> bool {
        true
    }

    fn uses_records(&self) -> bool {
        true
    }

    // Personality assumes a prompt shape tuned per built-in agent; admin-authored agents keep
    // the voice their author wrote.
    fn uses_personality(&self) -> bool {
        false
    }

    fn can_delegate(&self) -> bool {
        self.can_delegate_flag
    }

    // Matches the built-in specialist agents (planning, coding) that do substantial background
    // work — a dynamic agent's tool calls are worth surfacing to the user by default.
    fn surfaces_activity(&self) -> bool {
        true
    }

    fn supports_todos(&self) -> bool {
        self.supports_todos_flag
    }

    fn supports_plans(&self) -> bool {
        self.supports_plans_flag
    }

    fn is_default(&self) -> bool {
        false
    }
}

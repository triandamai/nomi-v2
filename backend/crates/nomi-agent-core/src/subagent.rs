use std::borrow::Cow;

use async_trait::async_trait;
use serde_json::Value;
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_llm::ToolDefinition;

use crate::content_block::ToolOutcome;
use crate::{Db, ToolContext};

#[async_trait]
pub trait SubAgent: Send + Sync {
    fn agent_type(&self) -> Cow<'static, str>;
    fn system_prompt(&self) -> Cow<'static, str>;
    fn tools(&self) -> Vec<ToolDefinition>;
    async fn execute_tool(
        &self,
        conn: &mut PoolConnection<Postgres>,
        session_id: Uuid,
        agent_session_id: Uuid,
        user_id: Uuid,
        name: &str,
        input: Value,
    ) -> Result<ToolOutcome, String>;

    async fn execute_tool_live(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, name: &str, input: Value) -> Result<ToolOutcome, String> {
        self.execute_tool(conn, ctx.session_id, ctx.agent_session_id, ctx.user_id, name, input).await
    }

    async fn execute_long_tool(&self, _db: &mut Db, _ctx: &ToolContext<'_>, _name: &str, _input: &Value) -> Option<Result<ToolOutcome, String>> {
        None
    }

    /// Whether this call may be made together with the ones like it that follow it in the same
    /// response (`execute_together`).
    fn goes_together(&self, _name: &str, _input: &Value) -> bool {
        false
    }

    /// Makes several calls that `goes_together` at once, with one outcome for each, in order.
    /// `None` has them made one by one.
    async fn execute_together(&self, _db: &mut Db, _ctx: &ToolContext<'_>, _calls: &[(&str, &Value)]) -> Option<Vec<Result<ToolOutcome, String>>> {
        None
    }

    /// Fed verbatim into the intent classifier's prompt. Never called for the agent that
    /// returns `true` from `is_default()` — that agent is the fallback, not something the
    /// classifier picks between.
    fn intent_label(&self) -> Cow<'static, str>;
    fn intent_description(&self) -> Cow<'static, str>;

    /// Human-readable name shown on this agent's chat bubbles (e.g. "Dana" for the money
    /// agent, stored on `messages.agent_display_name` at insert time): the crew name from
    /// `crate::crew`, else Title Case of `agent_type()`. Overridden by `DynamicAgent`, which
    /// uses its own admin-configured name instead of its type (a stringified UUID).
    fn display_name(&self) -> Cow<'static, str> {
        match crate::crew::crew_name(self.agent_type().as_ref()) {
            Some(name) => Cow::Borrowed(name),
            None => Cow::Owned(crate::crew::display_name_for(self.agent_type().as_ref())),
        }
    }

    /// Exactly one registered agent must return `true`. See `AgentRegistry::new`.
    fn is_default(&self) -> bool {
        false
    }

    /// When `true`, `run_agent_turn` retrieves relevant memories before the first LLM call
    /// (folded into the system prompt) and extracts+stores new memories after a `Reply`
    /// outcome (never after `Completed` — a completed task summary isn't a conversational
    /// reply worth remembering facts from).
    fn uses_memory(&self) -> bool {
        false
    }

    /// When `true`, `run_agent_turn` retrieves verified design RAG lessons (`design_memory_lessons`)
    /// before the first LLM call and injects a `<= 300`-token `## Learned Design Memory` block.
    fn uses_design_memory(&self) -> bool {
        false
    }

    /// What the agent is told after its response hit the output limit and was dropped: how to
    /// carry on in smaller pieces with its own tools. Koda's advice unless an agent has its own.
    fn cut_off_hint(&self) -> &'static str {
        crate::prompts::CUT_OFF_RETRY
    }

    /// When `true`, `run_agent_turn` folds the user's currently stored personality (if any)
    /// into the system prompt for this turn. See `nomi_agent_core::personality`.
    fn uses_personality(&self) -> bool {
        false
    }

    /// When true, run_agent_turn gives this agent an extra `delegate_to_agent` tool that hands
    /// a request to another registered specialist (see `works_in_background`).
    fn can_delegate(&self) -> bool {
        false
    }

    /// The only members this agent may hand work to, when it may not reach the whole crew: Iris
    /// hands a fix to Koda and no one else. `None` (the default) limits nothing.
    fn delegates_only_to(&self) -> Option<&'static [&'static str]> {
        None
    }

    /// Whether `delegates_only_to` lets this agent hand work to `target`.
    fn may_delegate_to(&self, target: &str) -> bool {
        self.delegates_only_to().is_none_or(|only| only.contains(&target))
    }

    /// When true, a delegation to this agent runs in the background (the delegation worker)
    /// and it reports back when done: for long jobs like building a project. Otherwise the
    /// agent takes the conversation over in the same turn and answers the user itself.
    fn works_in_background(&self) -> bool {
        false
    }

    /// How many rounds of tool calls one run may take before it's stopped. Most agents finish
    /// in a few; one building a project (write, install, build, fix) needs many more.
    fn max_tool_turns(&self) -> u32 {
        10
    }

    /// Optional override for the per-response output token budget. Agents that emit large
    /// structured artifacts (like Sora's `.pen` scene graphs) can request more headroom so
    /// responses don't hit `MaxTokens`, get discarded, and retry. `None` uses the turn default.
    fn max_output_tokens(&self) -> Option<u32> {
        None
    }

    /// Optional default reasoning effort when the chat's thinking level is the standard `medium`.
    /// Explicit user selections (`low`, `high`, `max`) still take precedence.
    fn default_reasoning_effort(&self) -> Option<nomi_llm::ReasoningEffort> {
        None
    }

    /// When true, a reply that reads as a plan is always saved as a plan draft (`write_plan`)
    /// rather than posted as plain markdown, even if the model forgot to call the tool.
    fn keeps_plans_in_drafts(&self) -> bool {
        false
    }

    /// When false, this agent is never offered as a delegation target — used by the supervisor
    /// agent, which delivers/reports on delegated work rather than being delegated to itself.
    fn is_delegation_target(&self) -> bool {
        true
    }

    /// Stops a run once the same tool call has failed the same way this many times (the agent
    /// isn't getting anywhere, and more rounds only burn time): `TurnError::RepeatedFailure`.
    /// `None` (the default) never stops early; the run is bounded by `max_tool_turns` alone.
    fn repeated_failure_limit(&self) -> Option<u32> {
        None
    }

    fn working_room_chars(&self) -> usize {
        crate::context::TURN_BUDGET_CHARS
    }

    fn when_only_looking(&self) -> Option<crate::only_looking::OnlyLooking> {
        None
    }

    fn thinks_on_every_step(&self) -> bool {
        true
    }

    fn tool_output_is_failure(&self, _tool_name: &str, _output: &str) -> bool {
        false
    }

    /// When true, run_agent_turn posts a chat message for every tool call this agent makes
    /// (and for any text it writes alongside one, treated as its "thinking out loud") — so the
    /// user watching a long-running build sees each step as it happens, not just a final
    /// summary. Off by default: most agents' tool calls are internal bookkeeping the user
    /// never needs to see.
    fn surfaces_activity(&self) -> bool {
        false
    }

    /// Whether Admin → Tools switches apply to this agent's own `tools()`. A built-in agent's
    /// tools are part of how it works and stay on; a custom agent's tools are granted from the
    /// catalog, where an admin can switch them off.
    fn own_tools_switchable(&self) -> bool {
        false
    }

    /// When true, run_agent_turn gives this agent the engine-level `update_todos` tool for
    /// maintaining a live multi-step task checklist. Off by default — most agents don't run
    /// long enough multi-step builds to need one.
    fn supports_todos(&self) -> bool {
        false
    }

    /// The skills compiled into this member (SKILL.md, like Sora's library). A person's own skills
    /// for it come on top, from Settings › Crew; `read_skill` reads both.
    fn builtin_skills(&self) -> &'static [nomi_skills::BuiltinSkill] {
        &[]
    }

    /// When true, run_agent_turn gives this agent the engine-level `write_plan` tool for writing
    /// a durable, versioned plan before or during a multi-step task — see
    /// docs/superpowers/specs/2026-09-17-agent-plan-artifacts-design.md. Off by default, same
    /// reasoning as supports_todos(): most agents don't do work substantial enough to plan first.
    fn supports_plans(&self) -> bool {
        false
    }

    /// When true (the default: every crew member checks before acting on a request that's
    /// missing something), run_agent_turn gives this agent `ask_user`: a card of questions with options
    /// to tap, after which the turn pauses until the person answers. The next question, if any,
    /// comes after that answer, so a conversation goes one step at a time.
    fn asks_questions(&self) -> bool {
        true
    }

    /// Extra instructions for this chat and request only, added right after the agent's own
    /// prompt: e.g. Rena's app-building playbook, which only an app request (or a project chat)
    /// needs, or Koda's brief for the project he's building. `messages` is the conversation the
    /// turn starts from; anything read for `user_id` must be theirs to see. `None` (the default)
    /// adds nothing, so an agent's prompt stays as it was.
    async fn domain_context(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _s3: Option<&nomi_storage::S3Config>,
        _session_id: Uuid,
        _user_id: Uuid,
        _messages: &[nomi_llm::LlmMessage],
    ) -> Option<String> {
        None
    }

    /// Tools this agent has only in this chat, on top of `tools()`: e.g. Koda's Relay tools for a
    /// project whose backend is Relay. Looked up at the start of each turn; anything read for
    /// `user_id` must be theirs to see. They count as the agent's own tools. Empty by default.
    async fn chat_tools(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _user_id: Uuid,
        _messages: &[nomi_llm::LlmMessage],
    ) -> Vec<ToolDefinition> {
        Vec::new()
    }

    /// When true, run_agent_turn gives this agent `read_plan`: the latest plan drafted in this
    /// chat (by any agent), with its version, so it builds what was agreed.
    fn reads_plans(&self) -> bool {
        false
    }

    /// When true, run_agent_turn gives this agent the engine-level `create_reminder`,
    /// `list_reminders`, and `cancel_reminder` tools for scheduling deferred/recurring tasks —
    /// see docs/superpowers/specs/2026-09-20-scheduled-reminders-design.md. Off by default, same
    /// reasoning as supports_plans(): only the conversational front door needs this.
    fn supports_reminders(&self) -> bool {
        false
    }

    /// When true, run_agent_turn gives this agent `create_agent`: adding a member to the person's
    /// own crew, with tools from the catalog. Only Nomi and the supervisor make members.
    fn creates_crew_members(&self) -> bool {
        false
    }

    /// Catalog tools granted to this agent on top of what it gets automatically: a custom
    /// agent's `granted_tools`. A granted generic tool (e.g. `create_reminder`) is offered even
    /// where its own rule wouldn't offer it. Built-in agents have none.
    fn granted_tools(&self) -> Vec<String> {
        Vec::new()
    }

    /// Gives the agent private record storage (save/list/update/delete_record; see
    /// `crate::records`): for agents without tables of their own. Every dynamic agent has it.
    fn uses_records(&self) -> bool {
        false
    }

    /// Adds the current date and time (in the user's timezone) to the system prompt. Agents
    /// that schedule things want it; `supports_reminders` agents always get it.
    fn wants_current_time(&self) -> bool {
        false
    }

    /// Whether a call to one of this agent's own tools needs the user's OK (subject to their
    /// permission rules). Agents whose tools only touch the user's own records in the agent's
    /// own tables can say no for those.
    fn tool_needs_approval(&self, _tool_name: &str) -> bool {
        true
    }

    /// Input-aware version of `tool_needs_approval`: defaults to `tool_needs_approval(tool_name)`.
    /// Lets an agent skip the approval card for read-only built-in calls (e.g. Sora querying
    /// the built-in public `internet-aesthetics` MCP) while still prompting for user servers.
    fn tool_call_needs_approval(&self, tool_name: &str, _input: &Value) -> bool {
        self.tool_needs_approval(tool_name)
    }

    /// What the approval card says this call will do ("Send an email to …"), in the person's
    /// language. `None` falls back to the engine's generic wording.
    fn describe_action(&self, _tool_name: &str, _input: &Value, _locale: crate::Locale) -> Option<String> {
        None
    }

    /// Called on the delegation *target* before `delegate_to_agent` creates anything, with the
    /// exact task string the delegating agent wrote. Return `Err(reason)` to reject the
    /// delegation outright — no delegation row is created, and `reason` is fed straight back to
    /// the delegating agent as a tool error, giving it a chance to self-correct in the same turn
    /// (e.g. actually create a project before delegating to the coding agent) instead of a
    /// malformed delegation reaching a target agent that has no way to act on it. Default
    /// accepts anything: only targets with a real structural precondition on the task string
    /// need to override this.
    fn validate_delegation_task(&self, _task: &str) -> Result<(), String> {
        Ok(())
    }
}

use std::collections::HashSet;

use nomi_llm::{ContentBlock, LlmMessage, ToolDefinition};
use serde_json::Value;
use sqlx::types::Json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::build::Mode;
use crate::crew::{CODING_AGENT_TYPE, PLANNING_AGENT_TYPE};
use crate::engine::{ASK_USER_TOOL_NAME, COMPLETE_TASK_TOOL_NAME, DELEGATE_TOOL_NAME, READ_PLAN_TOOL_NAME, UPDATE_TODOS_TOOL_NAME, WRITE_PLAN_TOOL_NAME};
use crate::plan_parts;
use crate::project_ops::PUBLISH_TOOL_NAME;
use crate::prompts::{BUILDER_WRITES_NO_PLAN, PLAN_MODE_CHANGES_NOTHING, PLAN_MODE_NOTHING_DONE, PLAN_MODE_NO_PLAN, PLAN_MODE_NOW, PLAN_MODE_WHAT_KODA_DID};
use crate::tool_catalog::ToolCatalog;
use crate::tools::ToolSwitches;

const READS_THE_PROJECT: [&str; 4] = ["list_files", "list_project_media", "read_file", "search_files"];

const PLAN_TOOLS: [&str; 9] = [
    COMPLETE_TASK_TOOL_NAME,
    ASK_USER_TOOL_NAME,
    WRITE_PLAN_TOOL_NAME,
    READ_PLAN_TOOL_NAME,
    nomi_tools_web::WEB_SEARCH_TOOL_NAME,
    nomi_tools_web::READ_WEB_PAGE_TOOL_NAME,
    nomi_tools_attachments::READ_ATTACHMENT_TOOL_NAME,
    crate::chat_episodes::READ_CHAT_HISTORY_TOOL_NAME,
    nomi_tools_skills::READ_SKILL_TOOL_NAME,
];

const LAST_STEPS: i64 = 40;
const MOST_NOTES: usize = 25;
const LONGEST_NOTE: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Builder,
    Planner,
    Onlooker,
    Outside,
}

pub async fn part(conn: &mut PgConnection, session_id: Uuid, agent_type: &str, turn_job_id: Option<Uuid>) -> Part {
    let mode: Result<Option<Mode>, sqlx::Error> = sqlx::query_scalar(
        "SELECT COALESCE((SELECT j.mode FROM turn_jobs j WHERE j.id = $2), p.chat_mode) FROM projects p \
         WHERE p.session_id = $1 AND p.build_order = 'build_first' AND p.kind = 'web' ORDER BY p.created_at DESC LIMIT 1",
    )
    .bind(session_id)
    .bind(turn_job_id)
    .fetch_optional(conn)
    .await;
    match (mode, agent_type) {
        (Ok(None), _) | (Err(_), _) => Part::Outside,
        (Ok(Some(_)), PLANNING_AGENT_TYPE) => Part::Planner,
        (Ok(Some(Mode::Build)), CODING_AGENT_TYPE) => Part::Builder,
        (Ok(Some(Mode::Plan)), CODING_AGENT_TYPE) => Part::Planner,
        (Ok(Some(Mode::Plan)), _) => Part::Onlooker,
        (Ok(Some(Mode::Build)), _) => Part::Outside,
    }
}

pub(crate) fn reads_the_project(tool: &str) -> bool {
    READS_THE_PROJECT.contains(&tool)
}

impl Part {
    pub fn allows(self, tool: &str) -> bool {
        match self {
            Part::Planner => reads_the_project(tool) || PLAN_TOOLS.contains(&tool),
            Part::Onlooker => tool != DELEGATE_TOOL_NAME && tool != PUBLISH_TOOL_NAME,
            Part::Builder => tool != WRITE_PLAN_TOOL_NAME,
            Part::Outside => true,
        }
    }

    pub(crate) fn refusal(self) -> &'static str {
        match self {
            Part::Builder => BUILDER_WRITES_NO_PLAN,
            _ => PLAN_MODE_CHANGES_NOTHING,
        }
    }

    pub(crate) fn shape(self, tools: Vec<ToolDefinition>, catalog: Option<&ToolCatalog>, switches: &ToolSwitches, has_plan: bool) -> Vec<ToolDefinition> {
        let mut kept: Vec<ToolDefinition> = tools
            .into_iter()
            .filter(|tool| self.allows(&tool.name))
            .map(|tool| match (self, tool.name.as_str()) {
                (Part::Builder, ASK_USER_TOOL_NAME) => crate::questions::ask_along_tool_definition(tool),
                (Part::Builder, UPDATE_TODOS_TOOL_NAME) if has_plan => plan_parts::with_pages(plan_parts::with_addresses(tool)),
                (Part::Builder, UPDATE_TODOS_TOOL_NAME) => plan_parts::with_addresses(tool),
                (Part::Planner, ASK_USER_TOOL_NAME) => crate::questions::ask_before_a_plan_tool_definition(tool),
                (Part::Planner, WRITE_PLAN_TOOL_NAME) => plan_parts::write_plan_tool_definition(),
                _ => tool,
            })
            .collect();
        if self == Part::Planner {
            let offered: HashSet<String> = kept.iter().map(|tool| tool.name.clone()).collect();
            let reading = READS_THE_PROJECT.iter().filter(|name| !offered.contains(**name) && switches.allows(name));
            kept.extend(reading.filter_map(|name| Some(catalog?.get(name)?.definition())));
            if !offered.contains(READ_PLAN_TOOL_NAME) {
                kept.push(crate::engine::read_plan_tool_definition());
            }
        }
        kept
    }
}

pub(crate) async fn context(conn: &mut PgConnection, session_id: Uuid) -> Result<String, sqlx::Error> {
    let plan = plan_parts::current(conn, session_id).await?;
    let plan = plan.map_or_else(|| PLAN_MODE_NO_PLAN.to_string(), |plan| format!("{PLAN_MODE_NOW}\n{}", plan.as_json()));
    let notes = what_koda_did(conn, session_id).await?;
    let done = if notes.is_empty() { PLAN_MODE_NOTHING_DONE.to_string() } else { format!("{PLAN_MODE_WHAT_KODA_DID}\n{}", notes.join("\n")) };
    Ok(format!("{plan}\n\n{done}"))
}

async fn what_koda_did(conn: &mut PgConnection, session_id: Uuid) -> Result<Vec<String>, sqlx::Error> {
    let steps: Vec<Json<Vec<LlmMessage>>> = sqlx::query_scalar(
        "SELECT s.messages FROM agent_steps s JOIN projects p ON p.builder_agent_session_id = s.agent_session_id \
         WHERE p.session_id = $1 ORDER BY s.seq DESC LIMIT $2",
    )
    .bind(session_id)
    .bind(LAST_STEPS)
    .fetch_all(conn)
    .await?;
    let mut seen = HashSet::new();
    let calls = steps.iter().flat_map(|step| step.0.iter().rev()).flat_map(|message| message.content.iter().rev());
    let mut notes: Vec<String> = calls
        .filter_map(|block| match block {
            ContentBlock::ToolUse { name, input, .. } if !reads_the_project(name) => note(name, input),
            _ => None,
        })
        .filter(|note| seen.insert(note.clone()))
        .take(MOST_NOTES)
        .collect();
    notes.reverse();
    Ok(notes)
}

fn note(tool: &str, input: &Value) -> Option<String> {
    let said = |value: &Value, field: &str| value.get(field).and_then(Value::as_str).map(str::to_string);
    let files = input.get("files").and_then(Value::as_array).into_iter().flatten().filter_map(|file| said(file, "path"));
    let about: Vec<String> = files.chain(["path", "command", "name"].iter().filter_map(|field| said(input, field))).collect();
    let about: String = about.join(", ").chars().take(LONGEST_NOTE).collect();
    (!about.is_empty()).then(|| format!("- {tool}: {about}"))
}

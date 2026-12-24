use nomi_llm::{ContentBlock as LlmBlock, LlmMessage, LlmRole, ToolDefinition};
use serde_json::{json, Value};
use sqlx::PgConnection;
use uuid::Uuid;
use std::collections::HashSet;

use crate::content_block::{ContentBlock, Question};
use crate::prompts::{ASKED_ALONG, ASK_BEFORE_A_PLAN, ASK_BEFORE_A_PLAN_AGAIN, ASK_ALONG, ASK_ALONG_AGAIN, ASK_ALONG_NEEDS_A_PICK, ANSWERS_NOTE};

pub const MOST_ALONG: usize = 3;
const CHOSEN: &str = "✓";

pub(crate) fn ask_along_tool_definition(tool: ToolDefinition) -> ToolDefinition {
    short_card(tool, ASK_ALONG)
}

pub(crate) fn ask_before_a_plan_tool_definition(tool: ToolDefinition) -> ToolDefinition {
    short_card(tool, ASK_BEFORE_A_PLAN)
}

fn short_card(mut tool: ToolDefinition, description: &str) -> ToolDefinition {
    tool.description = description.to_string();
    tool.input_schema["properties"]["questions"]["maxItems"] = json!(MOST_ALONG);
    tool
}

pub(crate) fn as_text(intro: Option<&str>, questions: &[Question], blocking: bool) -> String {
    let mut text = intro.map(|line| format!("{line}\n\n")).unwrap_or_default();
    let numbered = questions.len() > 1;
    for (index, q) in questions.iter().enumerate() {
        if numbered {
            text.push_str(&format!("{}. ", index + 1));
        }
        text.push_str(&format!("{}\n", q.question.trim()));
        for option in &q.options {
            match &option.detail {
                Some(detail) => text.push_str(&format!("   - {}: {}\n", option.label, detail)),
                None => text.push_str(&format!("   - {}\n", option.label)),
            }
        }
        if !blocking {
            text.push_str(&format!("   {CHOSEN} {}\n", chosen(q).join(", ")));
        }
    }
    text.trim_end().to_string()
}

pub fn picks(question: &Question) -> Vec<String> {
    question.options.iter().filter(|option| option.recommended).map(|option| option.label.clone()).collect()
}

pub fn chosen(question: &Question) -> Vec<String> {
    question.answer.clone().unwrap_or_else(|| picks(question))
}

pub fn card_text(block: &ContentBlock) -> Option<String> {
    match block {
        ContentBlock::Questions { intro, questions, blocking } => Some(as_text(intro.as_deref(), questions, *blocking)),
        _ => None,
    }
}

pub(crate) fn along(input: &Value, conversation: &[LlmMessage], batch: &[LlmBlock], results: &[LlmBlock]) -> Result<(ContentBlock, String), String> {
    if asked_before(conversation, batch, results) {
        return Err(ASK_ALONG_AGAIN.to_string());
    }
    let (intro, questions) = with_picks(input)?;
    Ok((ContentBlock::Questions { intro, questions, blocking: false }, ASKED_ALONG.to_string()))
}

fn with_picks(input: &Value) -> Result<(Option<String>, Vec<Question>), String> {
    let (block, _) = crate::engine::parse_questions(input)?;
    let ContentBlock::Questions { intro, questions, .. } = block else { return Err("ask a question".to_string()) };
    if questions.len() > MOST_ALONG {
        return Err(format!("ask at most {MOST_ALONG} questions in one card: the ones that matter most"));
    }
    if questions.iter().any(|q| picks(q).is_empty()) {
        return Err(ASK_ALONG_NEEDS_A_PICK.to_string());
    }
    Ok((intro, questions))
}

pub(crate) async fn before_a_plan(conn: &mut PgConnection, session_id: Uuid, asked_by: &str, input: &Value) -> Result<(ContentBlock, String), String> {
    let asked: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM messages m WHERE m.session_id = $1 AND m.agent_display_name = $2 AND m.content_blocks->0->>'kind' = 'questions' \
           AND m.created_at > COALESCE((SELECT max(created_at) FROM agent_plans WHERE session_id = $1 AND parts IS NOT NULL), '-infinity') \
           AND m.created_at > COALESCE((SELECT max(created_at) FROM turn_jobs WHERE session_id = $1 AND mode = 'build' AND origin = 'person'), '-infinity'))",
    )
    .bind(session_id)
    .bind(asked_by)
    .fetch_one(conn)
    .await
    .map_err(|e| e.to_string())?;
    if asked {
        return Err(ASK_BEFORE_A_PLAN_AGAIN.to_string());
    }
    let (intro, questions) = with_picks(input)?;
    let text = as_text(intro.as_deref(), &questions, true);
    Ok((ContentBlock::Questions { intro, questions, blocking: true }, text))
}

fn asked_before(conversation: &[LlmMessage], batch: &[LlmBlock], results: &[LlmBlock]) -> bool {
    let asked: HashSet<&str> = conversation
        .iter()
        .filter(|m| m.role == LlmRole::Assistant)
        .flat_map(|m| &m.content)
        .chain(batch)
        .filter_map(|block| match block {
            LlmBlock::ToolUse { id, name, .. } if name == crate::engine::ASK_USER_TOOL_NAME => Some(id.as_str()),
            _ => None,
        })
        .collect();
    conversation
        .iter()
        .flat_map(|m| &m.content)
        .chain(results)
        .any(|block| matches!(block, LlmBlock::ToolResult { tool_use_id, is_error: false, .. } if asked.contains(tool_use_id.as_str())))
}

pub fn answers_note(questions: &[Question]) -> String {
    let lines = questions.iter().filter(|q| q.answer.is_some()).map(|q| {
        let (answer, pick) = (chosen(q).join(", "), picks(q).join(", "));
        match answer == pick {
            true => format!("- {} {answer}, as you picked", q.question.trim()),
            false => format!("- {} {answer} (you picked {pick})", q.question.trim()),
        }
    });
    format!("{ANSWERS_NOTE}\n{}", lines.collect::<Vec<_>>().join("\n"))
}

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRequest, LlmRole};

use crate::context::{conversation_chars, shorten_input};
use crate::prompts::WORK_NOTES_SO_FAR;
use crate::worklog::close_open_tools;

const ROOM_FOR_STEPS_CHARS: i64 = (crate::context::TURN_BUDGET_CHARS as i64) * 6 / 10;
const STEPS_KEPT: i64 = 10;
const STEPS_WORTH_A_NOTE: i64 = 4;
const ACTIVE_WITHIN_MINS: i32 = 20;
const MOST_ROWS: i64 = 400;
const RESULT_SHOWN: usize = 400;
const INPUT_SHOWN: usize = 60_000;
const NOTE_MAX_TOKENS: u32 = 1_500;
const PARTS: [&str; 4] = ["DECIDED:", "FILES:", "OPEN:", "DISLIKES:"];

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct LongWork {
    pub agent_session_id: Uuid,
    pub session_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Debug, Clone)]
pub struct Run {
    pub reply: Option<Uuid>,
    pub asked_at: Option<DateTime<Utc>>,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub messages: Vec<LlmMessage>,
}

#[derive(Debug, Clone, Default)]
pub struct EarlierWork {
    pub note: Option<String>,
    pub runs: Vec<Run>,
}

impl EarlierWork {
    pub fn since(&self) -> Option<DateTime<Utc>> {
        self.runs.iter().map(|run| run.asked_at.unwrap_or(run.started_at).min(run.started_at)).min()
    }
}

#[derive(sqlx::FromRow)]
struct Step {
    turn_job_id: Uuid,
    messages: Json<Vec<LlmMessage>>,
    created_at: DateTime<Utc>,
    reply: Option<Uuid>,
    asked_at: Option<DateTime<Utc>>,
}

pub async fn earlier(conn: &mut PgConnection, session_id: Uuid, agent_session_id: Uuid) -> Result<Option<EarlierWork>, sqlx::Error> {
    let builds_here: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM projects WHERE session_id = $1 AND builder_agent_session_id = $2 AND build_order = 'build_first')")
        .bind(session_id)
        .bind(agent_session_id)
        .fetch_one(&mut *conn)
        .await?;
    if !builds_here {
        return Ok(None);
    }
    let (through, note) = note_so_far(conn, agent_session_id).await?;
    let mut steps: Vec<Step> = sqlx::query_as(
        "SELECT s.turn_job_id, s.messages, s.created_at, j.reply_message_id AS reply, ask.created_at AS asked_at \
         FROM agent_steps s LEFT JOIN turn_jobs j ON j.id = s.turn_job_id LEFT JOIN messages ask ON ask.id = j.message_id \
         WHERE s.agent_session_id = $1 AND s.seq > $2 AND ask.summarized_by IS NULL \
           AND NOT EXISTS (SELECT 1 FROM agent_steps open WHERE open.turn_job_id = s.turn_job_id AND open.agent_session_id = $1 AND open.starts_run) \
         ORDER BY s.seq DESC LIMIT $3",
    )
    .bind(agent_session_id)
    .bind(through)
    .bind(MOST_ROWS)
    .fetch_all(conn)
    .await?;
    steps.reverse();
    Ok(Some(EarlierWork { note, runs: runs(steps) }))
}

fn runs(steps: Vec<Step>) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let mut place: HashMap<Uuid, usize> = HashMap::new();
    for step in steps {
        let at = *place.entry(step.turn_job_id).or_insert_with(|| {
            runs.push(Run { reply: step.reply, asked_at: step.asked_at, started_at: step.created_at, ended_at: step.created_at, messages: Vec::new() });
            runs.len() - 1
        });
        runs[at].ended_at = step.created_at;
        runs[at].messages.extend(step.messages.0);
    }
    for run in &mut runs {
        run.messages = close_open_tools(for_any_model(std::mem::take(&mut run.messages)));
    }
    runs.retain(|run| !run.messages.is_empty());
    runs
}

fn for_any_model(messages: Vec<LlmMessage>) -> Vec<LlmMessage> {
    let plain = |block| match block {
        ContentBlock::Thinking { .. } => None,
        ContentBlock::ToolUse { id, name, input, .. } => Some(ContentBlock::ToolUse { id, name, input, thought_signature: None }),
        ContentBlock::Media { name, .. } => Some(ContentBlock::Text { text: format!("[Seen earlier: {name}]") }),
        other => Some(other),
    };
    messages.into_iter().map(|m| LlmMessage { role: m.role, content: m.content.into_iter().filter_map(plain).collect() }).filter(|m| !m.content.is_empty()).collect()
}

async fn note_so_far(conn: &mut PgConnection, agent_session_id: Uuid) -> Result<(i64, Option<String>), sqlx::Error> {
    let kept: Option<(i64, String)> =
        sqlx::query_as("SELECT through_seq, note FROM agent_work_notes WHERE agent_session_id = $1").bind(agent_session_id).fetch_optional(conn).await?;
    Ok(kept.map_or((0, None), |(through, note)| (through, Some(note))))
}

pub async fn grown_long(pool: &PgPool, limit: i64) -> Result<Vec<LongWork>, sqlx::Error> {
    sqlx::query_as(
        "SELECT p.builder_agent_session_id AS agent_session_id, p.session_id, p.user_id \
         FROM projects p LEFT JOIN agent_work_notes n ON n.agent_session_id = p.builder_agent_session_id \
         CROSS JOIN LATERAL (SELECT sum(s.chars) AS chars, count(*) FILTER (WHERE s.calls_tools) AS steps FROM agent_steps s \
             WHERE s.agent_session_id = p.builder_agent_session_id AND NOT s.starts_run AND s.seq > COALESCE(n.through_seq, 0)) work \
         WHERE p.build_order = 'build_first' \
           AND p.builder_agent_session_id IN (SELECT agent_session_id FROM agent_steps WHERE created_at > now() - make_interval(mins => $1)) \
           AND NOT EXISTS (SELECT 1 FROM turn_jobs j WHERE j.session_id = p.session_id AND j.status = 'processing') \
           AND work.chars > $2 AND work.steps >= $3 \
         LIMIT $4",
    )
    .bind(ACTIVE_WITHIN_MINS)
    .bind(ROOM_FOR_STEPS_CHARS)
    .bind(STEPS_KEPT + STEPS_WORTH_A_NOTE)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn shorten(pool: &PgPool, provider: &dyn LlmProvider, work: &LongWork) -> Result<bool, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    let (through, note) = note_so_far(&mut conn, work.agent_session_id).await?;
    let first_kept: Option<i64> = sqlx::query_scalar(
        "SELECT seq FROM agent_steps WHERE agent_session_id = $1 AND NOT starts_run AND calls_tools AND seq > $2 ORDER BY seq DESC OFFSET $3 LIMIT 1",
    )
    .bind(work.agent_session_id)
    .bind(through)
    .bind(STEPS_KEPT - 1)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(first_kept) = first_kept else { return Ok(false) };
    let older: Vec<(i64, Uuid, Option<String>, Json<Vec<LlmMessage>>)> = sqlx::query_as(
        "SELECT s.seq, s.turn_job_id, j.text, s.messages FROM agent_steps s LEFT JOIN turn_jobs j ON j.id = s.turn_job_id \
         WHERE s.agent_session_id = $1 AND NOT s.starts_run AND s.seq > $2 AND s.seq < $3 ORDER BY s.seq DESC LIMIT $4",
    )
    .bind(work.agent_session_id)
    .bind(through)
    .bind(first_kept)
    .bind(MOST_ROWS)
    .fetch_all(&mut *conn)
    .await?;
    drop(conn);
    let Some(new_through) = older.first().map(|(seq, ..)| *seq) else { return Ok(false) };
    let request = LlmRequest {
        system: Some(nomi_soul::body(nomi_soul::ids::WORK_NOTES)),
        messages: vec![LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: what_happened(note.as_deref(), older) }] }],
        tools: vec![],
        max_tokens: NOTE_MAX_TOKENS,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    };
    let written = match nomi_llm::complete(provider, request).await {
        Ok(reply) => reply.content.into_iter().find_map(|block| if let ContentBlock::Text { text } = block { readable(&text) } else { None }),
        Err(e) => {
            tracing::warn!(error = %e, session_id = %work.session_id, "work notes: the model call failed");
            None
        }
    };
    let Some(written) = written else { return Ok(false) };
    sqlx::query(
        "INSERT INTO agent_work_notes (agent_session_id, session_id, through_seq, note) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (agent_session_id) DO UPDATE SET through_seq = EXCLUDED.through_seq, note = EXCLUDED.note, updated_at = now() \
         WHERE agent_work_notes.through_seq < EXCLUDED.through_seq",
    )
    .bind(work.agent_session_id)
    .bind(work.session_id)
    .bind(new_through)
    .bind(written)
    .execute(pool)
    .await?;
    Ok(true)
}

fn readable(reply: &str) -> Option<String> {
    let reply = reply.trim();
    PARTS.iter().all(|part| reply.contains(part)).then(|| reply.to_string())
}

fn what_happened(note: Option<&str>, newest_first: Vec<(i64, Uuid, Option<String>, Json<Vec<LlmMessage>>)>) -> String {
    let mut lines = Vec::new();
    let mut room = INPUT_SHOWN;
    let mut steps = newest_first.into_iter().peekable();
    while let Some((_, run, asked, messages)) = steps.next() {
        let mut told: Vec<String> = messages.0.into_iter().flat_map(told).collect();
        if steps.peek().is_none_or(|(_, before, ..)| *before != run) {
            told.insert(0, format!("\nThe person asked: {}", asked.as_deref().map_or("(no longer in the chat)", |text| text)));
        }
        let told = told.join("\n");
        if told.len() > room {
            break;
        }
        room -= told.len();
        lines.push(told);
    }
    lines.push(note.map_or_else(String::new, |note| format!("{WORK_NOTES_SO_FAR}\n{note}")));
    lines.reverse();
    lines.join("\n").trim().to_string()
}

fn told(message: LlmMessage) -> Vec<String> {
    let by_person = message.role == LlmRole::User;
    let one = |block| match block {
        ContentBlock::Text { text } if by_person => Some(format!("The person said: {text}")),
        ContentBlock::Text { text } => Some(format!("The builder said: {text}")),
        ContentBlock::ToolUse { name, mut input, .. } => {
            shorten_input(&mut input);
            Some(format!("- {name} {input}"))
        }
        ContentBlock::ToolResult { content, is_error, .. } => {
            let shown: String = content.chars().take(RESULT_SHOWN).collect();
            Some(format!("  {}: {shown}", if is_error { "failed" } else { "result" }))
        }
        ContentBlock::Thinking { .. } | ContentBlock::Media { .. } => None,
    };
    message.content.into_iter().filter_map(one).collect()
}

pub(crate) fn size_of(messages: &[LlmMessage]) -> (i32, bool) {
    let calls = messages.iter().flat_map(|m| &m.content).any(|block| matches!(block, ContentBlock::ToolUse { .. }));
    (i32::try_from(conversation_chars(messages)).unwrap_or(i32::MAX), calls)
}

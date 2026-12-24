use chrono::{DateTime, Utc};
use nomi_llm::{ContentBlock, LlmMessage, LlmRole};
use sqlx::types::Json;
use sqlx::PgConnection;
use uuid::Uuid;

pub const INTERRUPTED: &str = "Interrupted: the server restarted. Check whether this already happened before doing it again.";

pub(crate) struct Worklog {
    turn_job_id: Uuid,
    session_id: Uuid,
    agent_session_id: Uuid,
    agent_type: String,
    written: usize,
}

pub(crate) struct Unfinished {
    pub messages: Vec<LlmMessage>,
    pub started_at: DateTime<Utc>,
}

impl Worklog {
    pub fn new(turn_job_id: Uuid, session_id: Uuid, agent_session_id: Uuid, agent_type: &str) -> Self {
        Self { turn_job_id, session_id, agent_session_id, agent_type: agent_type.to_string(), written: 0 }
    }

    pub fn written(&self) -> usize {
        self.written
    }

    pub async fn unfinished(&mut self, conn: &mut PgConnection) -> Result<Option<Unfinished>, sqlx::Error> {
        let steps: Vec<(Json<Vec<LlmMessage>>, DateTime<Utc>)> = sqlx::query_as(
            "SELECT messages, created_at FROM agent_steps WHERE turn_job_id = $1 AND agent_session_id = $2 \
             AND seq >= (SELECT max(seq) FROM agent_steps WHERE turn_job_id = $1 AND agent_session_id = $2 AND starts_run) ORDER BY seq",
        )
        .bind(self.turn_job_id)
        .bind(self.agent_session_id)
        .fetch_all(conn)
        .await?;
        let Some(started_at) = steps.first().map(|(_, at)| *at) else { return Ok(None) };
        let messages: Vec<LlmMessage> = steps.into_iter().flat_map(|(messages, _)| messages.0).collect();
        self.written = messages.len();
        Ok(Some(Unfinished { messages: close_open_tools(messages), started_at }))
    }

    pub async fn write(&mut self, conn: &mut PgConnection, messages: &[LlmMessage]) -> Result<(), sqlx::Error> {
        let Some(new) = messages.get(self.written..).filter(|new| !new.is_empty()) else { return Ok(()) };
        sqlx::query("INSERT INTO agent_steps (session_id, agent_session_id, agent_type, turn_job_id, starts_run, messages) VALUES ($1, $2, $3, $4, $5, $6)")
            .bind(self.session_id)
            .bind(self.agent_session_id)
            .bind(&self.agent_type)
            .bind(self.turn_job_id)
            .bind(self.written == 0)
            .bind(Json(new))
            .execute(conn)
            .await?;
        self.written = messages.len();
        Ok(())
    }

    pub async fn finish(&self, conn: &mut PgConnection) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM agent_steps WHERE turn_job_id = $1 AND agent_session_id = $2 AND starts_run")
            .bind(self.turn_job_id)
            .bind(self.agent_session_id)
            .execute(conn)
            .await?;
        Ok(())
    }
}

pub struct OpenRun {
    pub agent_session_id: Uuid,
    pub agent_type: String,
}

pub async fn open_run(conn: &mut PgConnection, turn_job_id: Uuid) -> Result<Option<OpenRun>, sqlx::Error> {
    let run: Option<(Uuid, String)> = sqlx::query_as("SELECT agent_session_id, agent_type FROM agent_steps WHERE turn_job_id = $1 AND starts_run ORDER BY seq DESC LIMIT 1")
        .bind(turn_job_id)
        .fetch_optional(conn)
        .await?;
    Ok(run.map(|(agent_session_id, agent_type)| OpenRun { agent_session_id, agent_type }))
}

fn close_open_tools(mut messages: Vec<LlmMessage>) -> Vec<LlmMessage> {
    let interrupted: Vec<ContentBlock> = match messages.last() {
        Some(last) if last.role == LlmRole::Assistant => last
            .content
            .iter()
            .filter_map(|block| match block {
                ContentBlock::ToolUse { id, .. } => Some(ContentBlock::ToolResult { tool_use_id: id.clone(), content: INTERRUPTED.to_string(), is_error: true }),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    if !interrupted.is_empty() {
        messages.push(LlmMessage { role: LlmRole::User, content: interrupted });
    }
    messages
}

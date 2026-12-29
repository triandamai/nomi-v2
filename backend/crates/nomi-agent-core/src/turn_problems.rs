//! Why a turn went badly although it ended normally: the crew apologised instead of answering, a
//! hand-off didn't go through, or the model had to be asked again. The chat only shows the
//! apology; Admin → Observability shows these.

use nomi_llm::{redact::redacted, StopReason};
use sqlx::PgConnection;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The model ended its turn without an answer, also when asked for it again.
    NoAnswer,
    /// The model ran out of room before it answered.
    CutOff,
    /// Work couldn't be passed to another crew member.
    HandOff,
    /// The model failed, then answered: only a note, the person got their reply.
    Retried,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::NoAnswer => "no_answer",
            Kind::CutOff => "cut_off",
            Kind::HandOff => "hand_off",
            Kind::Retried => "retried",
        }
    }
}

pub struct Problem<'a> {
    pub session_id: Uuid,
    pub turn_job_id: Option<Uuid>,
    pub agent_type: &'a str,
    pub model: Option<String>,
    pub kind: Kind,
    pub detail: String,
}

/// How a response without an answer ended, for whoever looks into it.
pub fn ending(stop_reason: &StopReason, output_tokens: u32, thought: bool) -> String {
    let stop = match stop_reason {
        StopReason::EndTurn => "end_turn",
        StopReason::ToolUse => "tool_use",
        StopReason::MaxTokens => "max_tokens",
        StopReason::Other(other) => other,
    };
    let wrote = if thought { "only thinking" } else { "nothing" };
    format!("The model wrote {wrote} and stopped with {stop} after {output_tokens} output tokens.")
}

/// Best effort: a reason that couldn't be kept never changes the turn.
pub async fn record(conn: &mut PgConnection, problem: Problem<'_>) {
    let Problem { session_id, turn_job_id, agent_type, model, kind, detail } = problem;
    let detail = redacted(detail);
    tracing::warn!(%session_id, ?turn_job_id, agent = %agent_type, ?model, kind = kind.as_str(), %detail, "a turn had a problem");
    let kept = sqlx::query(
        "INSERT INTO turn_problems (session_id, turn_job_id, agent_type, model, kind, detail) VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(session_id)
    .bind(turn_job_id)
    .bind(agent_type)
    .bind(model)
    .bind(kind.as_str())
    .bind(detail)
    .execute(conn)
    .await;
    if let Err(error) = kept {
        tracing::error!(%session_id, %error, "couldn't keep why a turn went badly");
    }
}

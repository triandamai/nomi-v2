use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::prompts::{EARLIER_STEPS, STOPPED_BEFORE_AN_ANSWER, WORK_NOTES};
use nomi_agent_core::steer::already_heard;
use nomi_agent_core::work_notes::{self, EarlierWork, Run};
use nomi_agent_core::working_memory::recent_window;
use nomi_agent_core::TurnError;
use nomi_llm::{ContentBlock, LlmMessage, LlmRole};

use crate::{clipped, first_within, merge_turns, said_in_chat, HistoryRow, Lengths};

pub(crate) async fn for_agent(conn: &mut PoolConnection<Postgres>, session_id: Uuid, agent_session_id: Uuid, turn_job_id: Option<Uuid>) -> Result<Vec<LlmMessage>, TurnError> {
    let Some(work) = work_notes::earlier(conn, session_id, agent_session_id).await? else {
        return crate::fetch_recent_messages(conn, session_id, turn_job_id).await;
    };
    let rows = said_in_chat(conn, session_id, turn_job_id, recent_window(true), work.since()).await?;
    Ok(with_steps(rows, work))
}

fn with_steps(rows: Vec<HistoryRow>, work: EarlierWork) -> Vec<LlmMessage> {
    let answered: Vec<bool> = work.runs.iter().map(|run| rows.iter().any(|row| Some(row.id) == run.reply)).collect();
    let places: Vec<usize> = work.runs.iter().map(|run| place_of(run, &rows)).collect();
    let heard_then: Vec<bool> = rows.iter().map(|row| !row.asked_now && work.runs.iter().any(|run| heard_during(run, row))).collect();
    let said = clipped(rows, Lengths::PROJECT);
    let from = first_within(&said, Lengths::PROJECT.budget);

    let mut runs: Vec<(usize, Vec<LlmMessage>)> = Vec::new();
    for ((run, place), answered) in work.runs.into_iter().zip(places).zip(answered) {
        let mut steps = run.messages;
        if !answered {
            steps.push(text(LlmRole::Assistant, STOPPED_BEFORE_AN_ANSWER.to_string()));
        }
        runs.push((place, steps));
    }
    let last = said.len();
    let mut messages: Vec<LlmMessage> = work.note.map(|note| text(LlmRole::User, format!("{WORK_NOTES}\n{note}"))).into_iter().collect();
    for (at, one) in said.into_iter().map(Some).chain([None]).enumerate() {
        for (_, steps) in runs.iter_mut().filter(|(place, _)| *place == at) {
            messages.append(steps);
        }
        if let Some((from_person, said)) = one.filter(|_| at < last && at >= from && !heard_then[at]) {
            messages.push(text(if from_person { LlmRole::User } else { LlmRole::Assistant }, said));
        }
    }
    if messages.first().is_some_and(|first| first.role == LlmRole::Assistant) {
        messages.insert(0, text(LlmRole::User, EARLIER_STEPS.to_string()));
    }
    merge_turns(messages)
}

fn place_of(run: &Run, rows: &[HistoryRow]) -> usize {
    if let Some(reply) = rows.iter().position(|row| Some(row.id) == run.reply) {
        return reply;
    }
    let after_what_came_before = rows.iter().rposition(|row| !row.asked_now && row.created_at < run.started_at).map_or(0, |at| at + 1);
    let newest_ask = rows.last().filter(|row| row.from_person).map_or(rows.len(), |_| rows.len() - 1);
    after_what_came_before.min(newest_ask)
}

fn heard_during(run: &Run, row: &HistoryRow) -> bool {
    row.from_person && row.created_at >= run.started_at && row.created_at <= run.ended_at && already_heard(&run.messages, &row.content)
}

fn text(role: LlmRole, text: String) -> LlmMessage {
    LlmMessage { role, content: vec![ContentBlock::Text { text }] }
}

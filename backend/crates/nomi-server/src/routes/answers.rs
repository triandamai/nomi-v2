use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use sqlx::types::Json as Stored;
use uuid::Uuid;

use nomi_agent_core::build::{Delivery, Mode, Origin};
use nomi_agent_core::content_block::{ContentBlock, Question};
use nomi_agent_core::questions;
use nomi_auth::extractor::AuthClaims;
use nomi_turn::queue::{enqueue_ask, Ask};

use super::sessions::{authorize_session_access, get_message, refuse_project_viewer, MessageItem};
use crate::app::AppState;

const LONGEST_ANSWER: usize = 500;
const MOST_VALUES: usize = 8;

type Refusal = (StatusCode, &'static str);

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Answer {
    pub question_id: String,
    pub values: Vec<String>,
}

#[derive(Deserialize)]
pub struct AnswerRequest {
    pub answers: Vec<Answer>,
}

fn failed(e: impl std::fmt::Display) -> Refusal {
    tracing::error!(error = %e, "couldn't save an answer");
    (StatusCode::INTERNAL_SERVER_ERROR, "failed to save the answer")
}

fn put_on_the_card(card: &mut [Question], answers: Vec<Answer>) -> Result<bool, Refusal> {
    let mut different = false;
    for answer in answers {
        let question = card.iter_mut().find(|q| q.id.as_deref() == Some(answer.question_id.as_str())).ok_or((StatusCode::BAD_REQUEST, "that question isn't on this card"))?;
        let values: Vec<String> = answer.values.iter().map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect();
        let most = if question.multiple { MOST_VALUES } else { 1 };
        if values.is_empty() || values.len() > most || values.iter().any(|v| v.chars().count() > LONGEST_ANSWER) {
            return Err((StatusCode::BAD_REQUEST, "that isn't an answer to this question"));
        }
        different |= questions::chosen(question) != values;
        question.answer = Some(values);
    }
    Ok(different)
}

pub async fn answer(
    state: State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, message_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AnswerRequest>,
) -> Result<Json<MessageItem>, Refusal> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    refuse_project_viewer(&state.pool, claims.sub, session_id).await?;
    let sender = nomi_turn::bootstrap::ensure_web_channel_identity(&state.pool, claims.sub).await.map_err(failed)?;

    let mut tx = state.pool.begin().await.map_err(failed)?;
    let card: Option<Stored<Vec<ContentBlock>>> =
        sqlx::query_scalar("SELECT content_blocks FROM messages WHERE id = $1 AND session_id = $2 AND content_blocks->0->>'kind' = 'questions' FOR UPDATE")
            .bind(message_id)
            .bind(session_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(failed)?;
    let Stored(mut blocks) = card.ok_or((StatusCode::NOT_FOUND, "question not found"))?;
    let Some(ContentBlock::Questions { blocking: false, questions: card, .. }) = blocks.first_mut() else {
        return Err((StatusCode::CONFLICT, "this question is answered in the chat"));
    };
    let different = put_on_the_card(card, request.answers)?;
    let note = questions::answers_note(card);
    let text = questions::card_text(&blocks[0]).unwrap_or_default();
    sqlx::query("UPDATE messages SET content_blocks = $2, content = $3 WHERE id = $1")
        .bind(message_id)
        .bind(Stored(&blocks))
        .bind(text)
        .execute(&mut *tx)
        .await
        .map_err(failed)?;
    if different {
        let waiting = sqlx::query("UPDATE turn_jobs SET text = $2 WHERE message_id = $1 AND origin = 'answer' AND status = 'pending'")
            .bind(message_id)
            .bind(&note)
            .execute(&mut *tx)
            .await
            .map_err(failed)?;
        if waiting.rows_affected() == 0 {
            let ask = Ask { mode: Some(Mode::Build), delivery: Delivery::Next, origin: Origin::Answer, message_id: Some(message_id) };
            enqueue_ask(&mut tx, session_id, sender, &note, Some(claims.active_org_id), ask).await.map_err(failed)?;
        }
    }
    tx.commit().await.map_err(failed)?;
    crate::chat_events::message_updated(claims.sub, session_id, message_id);
    get_message(state, AuthClaims(claims), Path((session_id, message_id))).await
}

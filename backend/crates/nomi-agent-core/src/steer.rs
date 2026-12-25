use sqlx::pool::PoolConnection;
use sqlx::{Connection, PgConnection, Postgres};
use uuid::Uuid;

use nomi_llm::{ContentBlock, LlmMessage, LlmRole};

use crate::background::parse_wakeup_marker;
use crate::build::Origin;
use crate::crew::{crew_name, CODING_AGENT_TYPE};
use crate::mention::mentioned_names;
use crate::prompts::STEER_NOTE;
use crate::worklog::Worklog;

const FILES_FROM: &str = "<attachment";

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Steer {
    pub job_id: Uuid,
    pub user_id: Uuid,
    pub who: Option<String>,
    pub text: String,
    pub origin: Origin,
}

impl Steer {
    fn said(&self) -> String {
        match (parse_wakeup_marker(&self.text), &self.who) {
            (Some(wakeup), _) => wakeup.prompt_note(),
            (None, Some(who)) => format!("{who}: {}", self.text),
            (None, None) => self.text.clone(),
        }
    }
}

pub fn is_for_the_builder(text: &str) -> bool {
    let builder = crew_name(CODING_AGENT_TYPE).unwrap_or_default();
    mentioned_names(text).iter().all(|name| name.eq_ignore_ascii_case(builder))
}

pub async fn take(conn: &mut PgConnection, session_id: Uuid, running_job_id: Option<Uuid>) -> Result<Vec<Steer>, sqlx::Error> {
    let waiting = waiting(conn, session_id, running_job_id).await?;
    let taken = mark_taken(conn, &waiting).await?;
    Ok(waiting.into_iter().filter(|one| taken.contains(&one.job_id)).collect())
}

async fn waiting(conn: &mut PgConnection, session_id: Uuid, running_job_id: Option<Uuid>) -> Result<Vec<Steer>, sqlx::Error> {
    let all: Vec<Steer> = sqlx::query_as(
        "SELECT j.id AS job_id, c.user_id, j.text, j.origin, \
                CASE WHEN j.origin = 'person' AND EXISTS ( \
                         SELECT 1 FROM messages m JOIN channel_identities o ON o.id = m.sender_channel_identity_id \
                         WHERE m.session_id = $1 AND o.user_id <> c.user_id) \
                     THEN NULLIF(COALESCE(NULLIF(up.display_name, ''), split_part(COALESCE(w.email, g.email, ''), '@', 1)), '') END AS who \
         FROM turn_jobs j \
         JOIN channel_identities c ON c.id = j.sender_channel_identity_id \
         LEFT JOIN user_profiles up ON up.user_id = c.user_id \
         LEFT JOIN web_credentials w ON w.user_id = c.user_id \
         LEFT JOIN google_identities g ON g.user_id = c.user_id \
         WHERE j.session_id = $1 AND j.status = 'pending' AND j.delivery = 'next' AND j.mode = 'build' AND j.id IS DISTINCT FROM $2 \
         ORDER BY j.priority DESC, j.created_at",
    )
    .bind(session_id)
    .bind(running_job_id)
    .fetch_all(conn)
    .await?;
    Ok(all.into_iter().filter(|one| one.origin != Origin::Person || is_for_the_builder(&one.text)).collect())
}

async fn mark_taken(conn: &mut PgConnection, waiting: &[Steer]) -> Result<Vec<Uuid>, sqlx::Error> {
    if waiting.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_scalar("UPDATE turn_jobs SET status = 'completed', claimed_at = now(), completed_at = now() WHERE id = ANY($1) AND status = 'pending' RETURNING id")
        .bind(waiting.iter().map(|one| one.job_id).collect::<Vec<_>>())
        .fetch_all(conn)
        .await
}

pub fn already_heard(messages: &[LlmMessage], text: &str) -> bool {
    let own_words = text.split(FILES_FROM).next().unwrap_or_default().trim();
    !own_words.is_empty()
        && messages
            .iter()
            .filter(|m| m.role == LlmRole::User)
            .flat_map(|m| &m.content)
            .any(|block| matches!(block, ContentBlock::Text { text } if text.contains(own_words)))
}

pub(crate) struct Run {
    pub session_id: Uuid,
    pub job_id: Option<Uuid>,
    pub first_step: bool,
}

pub(crate) async fn into_this_step(
    conn: &mut PoolConnection<Postgres>,
    run: &Run,
    messages: &mut Vec<LlmMessage>,
    worklog: Option<&mut Worklog>,
) -> Result<bool, sqlx::Error> {
    let waiting = waiting(conn, run.session_id, run.job_id).await?;
    if waiting.is_empty() {
        return Ok(false);
    }
    let mut heard = Vec::new();
    for one in &waiting {
        let mut message = [LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: one.said() }] }];
        if !run.first_step || !already_heard(messages, &one.text) {
            crate::attachments::expand_messages(conn, one.user_id, &mut message).await;
            let [message] = message;
            heard.push((one.job_id, message.content));
        }
    }
    let mut tx = conn.begin().await?;
    let taken = mark_taken(&mut tx, &waiting).await?;
    if waiting.iter().any(|one| one.origin != Origin::SelfFix && taken.contains(&one.job_id)) {
        nomi_usage::charge_from_here();
    }
    let new: Vec<ContentBlock> = heard.into_iter().filter(|(job, _)| taken.contains(job)).flat_map(|(_, content)| content).collect();
    if !new.is_empty() {
        let content = std::iter::once(ContentBlock::Text { text: STEER_NOTE.to_string() }).chain(new);
        let not_logged_yet = worklog.as_ref().is_none_or(|log| log.written() < messages.len());
        match messages.last_mut() {
            Some(last) if last.role == LlmRole::User && not_logged_yet => last.content.extend(content),
            _ => messages.push(LlmMessage { role: LlmRole::User, content: content.collect() }),
        }
    }
    if let Some(worklog) = worklog {
        worklog.write(&mut tx, messages).await?;
    }
    tx.commit().await?;
    Ok(!taken.is_empty())
}

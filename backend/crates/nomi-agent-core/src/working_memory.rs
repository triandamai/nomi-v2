//! Working memory, kept tidy in the background by the memory worker:
//!
//! - **Chat summaries.** Only a chat's latest [`RECENT_MESSAGES`] are sent to the model in full.
//!   Once [`SWEEP_EVERY`] older messages have piled up behind them, they're folded into parts
//!   (chat_episodes), each summarised once, which every agent sees in place of them.
//! - **Consolidation.** About once a day per person: near-identical memories are merged into the
//!   stronger one, memories nobody has used in a month slowly fade, and faint, long-unused ones
//!   are archived (kept, but out of recall).

use sqlx::PgPool;
use uuid::Uuid;

use nomi_llm::LlmProvider;

/// How many of a chat's latest messages agents see in full.
pub const RECENT_MESSAGES: i64 = 20;
/// The same for a project's chat: its agents read the plan, the files and the crew's notes from
/// their brief, so a long build's back-and-forth would mostly repeat what they already have.
pub const PROJECT_RECENT_MESSAGES: i64 = 10;
/// How many older messages have to pile up before they're folded into the summary.
pub const SWEEP_EVERY: i64 = 20;
/// The most messages folded in one go (a long chat catches up over a few sweeps). A part that
/// runs past this is cut there and the rest becomes the next part.
const FOLD_LIMIT: i64 = 60;

/// What was actually said: shown thinking (🧠), progress notes (💭) and reasoning steps are a
/// window into the work, and failure notices are Nomi's, not the crew's: none of them are part of
/// the conversation (a notice fed back as an earlier reply gets copied into every later one).
pub const SAID_IN_CHAT: &str = "NOT is_notice AND NOT (sender_channel_identity_id IS NULL AND (content LIKE '🧠%' OR content LIKE '💭%' \
     OR COALESCE(content_blocks->0->>'kind', '') = 'reasoning'))";

/// Whether a chat is a project's chat.
pub async fn is_project_chat<'c, E: sqlx::PgExecutor<'c>>(executor: E, session_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT chat_project($1) IS NOT NULL").bind(session_id).fetch_one(executor).await
}

/// How many of the chat's latest messages its agents see in full.
pub fn recent_window(project_chat: bool) -> i64 {
    if project_chat {
        PROJECT_RECENT_MESSAGES
    } else {
        RECENT_MESSAGES
    }
}

/// Chats with enough unsummarized older messages to fold, and whose they are. Only chats active
/// in the past week are looked at.
pub async fn sessions_to_summarize(pool: &PgPool, limit: i64) -> Result<Vec<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(&format!(
        "SELECT s.id, s.user_id FROM sessions s \
         WHERE s.user_id IS NOT NULL \
           AND EXISTS (SELECT 1 FROM messages r WHERE r.session_id = s.id AND r.created_at > now() - interval '7 days') \
           AND (SELECT count(*) FROM ( \
                    SELECT created_at, row_number() OVER (ORDER BY created_at DESC, id DESC) AS newest_first FROM messages \
                    WHERE session_id = s.id AND {SAID_IN_CHAT} \
                ) older WHERE older.newest_first > (CASE WHEN EXISTS (SELECT 1 FROM projects p WHERE p.session_id = s.id) THEN $4 ELSE $1 END) \
                  AND older.created_at > COALESCE(s.summary_through, '-infinity'::timestamptz)) >= $2 \
         LIMIT $3"
    ))
    .bind(RECENT_MESSAGES)
    .bind(SWEEP_EVERY)
    .bind(limit)
    .bind(PROJECT_RECENT_MESSAGES)
    .fetch_all(pool)
    .await
}

/// Folds a chat's older, not yet folded messages into parts (chat_episodes), each summarised
/// once. Returns whether anything was folded. A failed model call leaves the rest for a later sweep.
pub async fn summarize_session(pool: &PgPool, provider: &dyn LlmProvider, session_id: Uuid) -> Result<bool, sqlx::Error> {
    let through: Option<chrono::DateTime<chrono::Utc>> =
        sqlx::query_scalar("SELECT summary_through FROM sessions WHERE id = $1").bind(session_id).fetch_one(pool).await?;
    let window = recent_window(is_project_chat(pool, session_id).await?);
    let older: Vec<(Option<Uuid>, Option<String>, String, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(&format!(
        "SELECT sender_channel_identity_id, agent_display_name, content, created_at FROM ( \
             SELECT sender_channel_identity_id, agent_display_name, content, created_at, id FROM messages \
             WHERE session_id = $1 AND {SAID_IN_CHAT} \
             ORDER BY created_at DESC, id DESC OFFSET $2 \
         ) older WHERE created_at > COALESCE($3, '-infinity'::timestamptz) \
         ORDER BY created_at ASC, id ASC LIMIT $4"
    ))
    .bind(session_id)
    .bind(window)
    .bind(through)
    .bind(FOLD_LIMIT)
    .fetch_all(pool)
    .await?;
    let older: Vec<crate::chat_episodes::Said> = older
        .into_iter()
        .map(|(sender, agent, content, created_at)| crate::chat_episodes::Said { from_person: sender.is_some(), agent, content, created_at })
        .collect();
    Ok(crate::chat_episodes::fold(pool, provider, session_id, &older).await? > 0)
}

/// Memories not used (nor confirmed) for this long start to fade...
const FADE_AFTER_DAYS: i32 = 30;
/// ...by this much per consolidation (about daily).
const FADE_FACTOR: f64 = 0.95;
/// Faint memories unused for this long are archived.
const ARCHIVE_AFTER_DAYS: i32 = 60;
const ARCHIVE_BELOW_WEIGHT: f64 = 0.15;
/// Memories this close (cosine distance) say the same thing and are merged.
const MERGE_DISTANCE: f64 = 0.12;
/// How often each person's memories are tidied.
const CONSOLIDATE_EVERY_HOURS: i32 = 20;

/// What one consolidation did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tidied {
    pub merged: u64,
    pub faded: u64,
    pub archived: u64,
}

/// People with live memories whose last tidy-up was long enough ago.
pub async fn people_to_consolidate(pool: &PgPool, limit: i64) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT DISTINCT m.user_id FROM memory_items m LEFT JOIN memory_upkeep u ON u.user_id = m.user_id \
         WHERE m.archived_at IS NULL AND (u.consolidated_at IS NULL OR u.consolidated_at < now() - make_interval(hours => $1)) \
         LIMIT $2",
    )
    .bind(CONSOLIDATE_EVERY_HOURS)
    .bind(limit)
    .fetch_all(pool)
    .await
}

/// Tidies one person's memories: merges near-identical ones, fades unused ones, archives faint
/// ones. No model call, so it costs nothing.
pub async fn consolidate(pool: &PgPool, user_id: Uuid) -> Result<Tidied, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let mut tidied = Tidied::default();

    // Merge: each pair, stronger (then older) memory first; the weaker one is retired into it.
    let pairs: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT a.id, b.id FROM memory_items a JOIN memory_items b \
           ON b.user_id = a.user_id AND b.id <> a.id \
          AND b.embedding_provider = a.embedding_provider AND b.embedding_model = a.embedding_model \
         WHERE a.user_id = $1 AND a.archived_at IS NULL AND b.archived_at IS NULL \
           AND (a.embedding <=> b.embedding) < $2 \
           AND (a.weight, b.created_at, b.id) > (b.weight, a.created_at, a.id) \
         ORDER BY a.weight DESC, a.created_at ASC",
    )
    .bind(user_id)
    .bind(MERGE_DISTANCE)
    .fetch_all(&mut *tx)
    .await?;
    let mut retired = std::collections::HashSet::new();
    for (keep, drop) in pairs {
        if retired.contains(&keep) || retired.contains(&drop) {
            continue;
        }
        sqlx::query(
            "UPDATE memory_items k SET weight = LEAST(GREATEST(k.weight, d.weight) * 1.1, 5.0), \
                 last_used_at = GREATEST(k.last_used_at, d.last_used_at), updated_at = now() \
             FROM memory_items d WHERE k.id = $1 AND d.id = $2",
        )
        .bind(keep)
        .bind(drop)
        .execute(&mut *tx)
        .await?;
        sqlx::query("UPDATE memory_items SET archived_at = now(), superseded_by = $2, updated_at = now() WHERE id = $1")
            .bind(drop)
            .bind(keep)
            .execute(&mut *tx)
            .await?;
        retired.insert(drop);
        tidied.merged += 1;
    }

    tidied.faded = sqlx::query(
        "UPDATE memory_items SET weight = GREATEST(weight * $2, 0.1) \
         WHERE user_id = $1 AND archived_at IS NULL \
           AND COALESCE(last_used_at, confirmed_at, created_at) < now() - make_interval(days => $3)",
    )
    .bind(user_id)
    .bind(FADE_FACTOR)
    .bind(FADE_AFTER_DAYS)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    tidied.archived = sqlx::query(
        "UPDATE memory_items SET archived_at = now() \
         WHERE user_id = $1 AND archived_at IS NULL AND weight <= $2 \
           AND COALESCE(last_used_at, confirmed_at, created_at) < now() - make_interval(days => $3)",
    )
    .bind(user_id)
    .bind(ARCHIVE_BELOW_WEIGHT)
    .bind(ARCHIVE_AFTER_DAYS)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    sqlx::query(
        "INSERT INTO memory_upkeep (user_id, consolidated_at) VALUES ($1, now()) \
         ON CONFLICT (user_id) DO UPDATE SET consolidated_at = now()",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(tidied)
}

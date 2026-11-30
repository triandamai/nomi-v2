//! A long chat's earlier parts. Agents see only a chat's latest messages in full
//! (working_memory); the memory worker folds the older ones into parts ("episodes"), one task
//! each: usually a person message (often with files), the crew's work and its answer. Each part is
//! summarised once and never rewritten, so the start of a long chat stays as clear as its middle,
//! where the old single running summary (`sessions.summary`) was rewritten from itself on every
//! fold and lost detail each time. A chat summarised that way keeps its summary as part 0.
//!
//! Every agent sees the parts, the newest in full and the oldest by title, and can read a part's
//! messages again with `read_chat_history`.

use std::ops::Range;

use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRequest, LlmRole, ToolDefinition};

use crate::working_memory::SAID_IN_CHAT;

pub const READ_CHAT_HISTORY_TOOL_NAME: &str = "read_chat_history";
/// A person message with files starts a new part once the current one has this many messages.
pub const EPISODE_MIN_MESSAGES: usize = 2;
/// Past this many messages, the next person message starts a new part whatever it carries.
pub const EPISODE_MAX_MESSAGES: usize = 20;
/// A run of crew messages this long is cut even without a person message.
const EPISODE_HARD_MAX_MESSAGES: usize = 40;
/// How much of the parts every agent's system prompt carries: the newest in full, the rest by title.
pub const EARLIER_BUDGET_CHARS: usize = 8000;
/// Each message's share of a part's summariser input, and the most it reads of one part.
const MESSAGE_CHARS: usize = 2000;
const EPISODE_INPUT_CHARS: usize = 40_000;
const EPISODE_MAX_TOKENS: u32 = 700;
const TITLE_KEEP: usize = 120;
const SUMMARY_KEEP: usize = 1500;
/// One read_chat_history call's worth of text.
const READ_CHUNK_CHARS: usize = 20_000;
/// Each message's share of a part read in full.
const READ_MESSAGE_CHARS: usize = 8000;
/// The most the outline holds before its oldest parts are given by title only.
const OUTLINE_MAX_CHARS: usize = 30_000;

/// A message as the chat said it, oldest first.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    pub from_person: bool,
    pub agent: Option<String>,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

impl Said {
    fn carries_files(&self) -> bool {
        self.from_person && !nomi_attachments::parse_references(&self.content).is_empty()
    }

    fn who(&self) -> String {
        match (self.from_person, &self.agent) {
            (true, _) => "Person".to_string(),
            (false, Some(agent)) => agent.clone(),
            (false, None) => "Assistant".to_string(),
        }
    }
}

/// `messages` cut into parts: a new part starts at a person message that carries files (once the
/// part has EPISODE_MIN_MESSAGES), at any person message once it has EPISODE_MAX_MESSAGES, and
/// anywhere once it has EPISODE_HARD_MAX_MESSAGES.
pub fn split_episodes(messages: &[Said]) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (i, m) in messages.iter().enumerate() {
        let len = i - start;
        let cut = len >= EPISODE_HARD_MAX_MESSAGES
            || (m.from_person && ((m.carries_files() && len >= EPISODE_MIN_MESSAGES) || len >= EPISODE_MAX_MESSAGES));
        if cut && len > 0 {
            parts.push(start..i);
            start = i;
        }
    }
    if start < messages.len() {
        parts.push(start..messages.len());
    }
    parts
}

fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text.to_string(),
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A message's text with its files as `[name · id …]`, so a reader can open them again.
fn with_file_ids(text: &str) -> String {
    nomi_attachments::reference::replace_references(text, |r| format!("[{} · id {}]", r.name, r.id))
}

/// The summariser's input for one part.
pub fn episode_input(messages: &[Said]) -> String {
    let mut input = String::from("Messages in this part:\n");
    for m in messages {
        let line = format!("{}: {}\n", m.who(), clip(&nomi_attachments::reference::readable(&m.content), MESSAGE_CHARS));
        if input.chars().count() + line.chars().count() > EPISODE_INPUT_CHARS {
            input.push_str("(the rest of this part is too long to read here)\n");
            break;
        }
        input.push_str(&line);
    }
    input
}

/// Reads the model's reply: the title and the summary. None when either is missing.
pub fn parse_episode(reply: &str) -> Option<(String, String)> {
    let mut title = String::new();
    let mut summary: Vec<String> = Vec::new();
    let mut in_summary = false;
    for line in reply.lines() {
        let trimmed = line.trim();
        let bare = trimmed.trim_start_matches(['*', '-', '#', ' ']).trim();
        let labelled = bare.split_once(':').map(|(label, rest)| (label.trim().trim_matches('*').trim().to_uppercase(), rest.trim().trim_start_matches('*').trim()));
        match labelled {
            Some((label, rest)) if label == "TITLE" && title.is_empty() => {
                title = rest.to_string();
                in_summary = false;
            }
            Some((label, rest)) if label == "SUMMARY" => {
                in_summary = true;
                if !rest.is_empty() {
                    summary.push(rest.to_string());
                }
            }
            _ if in_summary && !trimmed.is_empty() => summary.push(trimmed.to_string()),
            _ => {}
        }
    }
    let title = one_line(&title);
    let summary = summary.join("\n");
    if title.is_empty() || summary.trim().is_empty() {
        return None;
    }
    Some((clip(&title, TITLE_KEEP), clip(summary.trim(), SUMMARY_KEEP)))
}

/// Folds `older` (the chat's messages behind its latest, not yet folded, oldest first) into parts,
/// one model call each, and moves `sessions.summary_through` past each part saved. A failed call
/// stops there; the rest is folded on a later sweep. Returns how many parts were saved.
pub async fn fold(pool: &PgPool, provider: &dyn LlmProvider, session_id: Uuid, older: &[Said]) -> Result<usize, sqlx::Error> {
    let mut saved = 0;
    for range in split_episodes(older) {
        let part = &older[range];
        let (Some(first), Some(last)) = (part.first(), part.last()) else { continue };
        let request = LlmRequest {
            system: Some(crate::prompts::CHAT_EPISODE_SYSTEM_PROMPT.to_string()),
            messages: vec![LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: episode_input(part) }] }],
            tools: vec![],
            max_tokens: EPISODE_MAX_TOKENS,
            enable_reasoning: false,
            reasoning_effort: Default::default(),
        };
        let reply = match nomi_llm::complete(provider, request).await {
            Ok(r) => r.content.into_iter().find_map(|block| match block {
                ContentBlock::Text { text } => Some(text),
                _ => None,
            }),
            Err(e) => {
                tracing::warn!(error = %e, %session_id, "working memory: keeping a part of the chat failed");
                break;
            }
        };
        let Some((title, summary)) = reply.as_deref().and_then(parse_episode) else {
            tracing::warn!(%session_id, "working memory: a part's summary couldn't be read");
            break;
        };
        let mut tx = pool.begin().await?;
        sqlx::query(
            "INSERT INTO chat_episodes (session_id, position, starts_at, ends_at, message_count, title, summary) \
             VALUES ($1, (SELECT COALESCE(max(position), 0) + 1 FROM chat_episodes WHERE session_id = $1), $2, $3, $4, $5, $6)",
        )
        .bind(session_id)
        .bind(first.created_at)
        .bind(last.created_at)
        .bind(part.len() as i32)
        .bind(&title)
        .bind(&summary)
        .execute(&mut *tx)
        .await?;
        sqlx::query("UPDATE sessions SET summary_through = $2 WHERE id = $1").bind(session_id).bind(last.created_at).execute(&mut *tx).await?;
        tx.commit().await?;
        saved += 1;
    }
    Ok(saved)
}

/// A message as read back: who sent it (the person's identity, or an agent's name), what, when.
type SaidRow = (Option<Uuid>, Option<String>, String, DateTime<Utc>);

/// One kept part.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Episode {
    pub position: i32,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub message_count: i32,
    pub title: String,
    pub summary: String,
}

/// A chat's parts, oldest first.
pub async fn episodes(conn: &mut PgConnection, session_id: Uuid) -> Result<Vec<Episode>, sqlx::Error> {
    sqlx::query_as("SELECT position, starts_at, ends_at, message_count, title, summary FROM chat_episodes WHERE session_id = $1 ORDER BY position")
        .bind(session_id)
        .fetch_all(conn)
        .await
}

/// The summary a chat had before parts were kept (`sessions.summary`), if any.
async fn summary_before_parts(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<String>, sqlx::Error> {
    let summary: Option<Option<String>> = sqlx::query_scalar("SELECT summary FROM sessions WHERE id = $1").bind(session_id).fetch_optional(conn).await?;
    Ok(summary.flatten().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
}

fn heading_line(e: &Episode) -> String {
    let from = e.starts_at.format("%-d %b %Y");
    let to = e.ends_at.format("%-d %b %Y").to_string();
    let when = if from.to_string() == to { to } else { format!("{from} – {to}") };
    format!("Part {} · {when} · {} message{} — {}", e.position, e.message_count, if e.message_count == 1 { "" } else { "s" }, one_line(&e.title))
}

fn full(e: &Episode) -> String {
    format!("{}\n{}\n", heading_line(e), e.summary.trim())
}

/// The parts as `budget` allows: the newest in full, the oldest by title only.
pub(crate) fn parts_within(episodes: &[Episode], budget: usize) -> String {
    let mut room = budget;
    let mut shown: Vec<String> = Vec::with_capacity(episodes.len());
    let mut titles_only = false;
    for e in episodes.iter().rev() {
        let whole = full(e);
        if !titles_only && whole.chars().count() <= room {
            room -= whole.chars().count();
            shown.push(whole);
        } else {
            titles_only = true;
            shown.push(format!("{}\n", heading_line(e)));
        }
    }
    shown.reverse();
    shown.concat()
}

/// What every agent's system prompt says of the chat's earlier messages, or None when nothing is
/// behind its latest messages yet.
pub fn render_earlier(before: Option<&str>, episodes: &[Episode], budget: usize) -> Option<String> {
    match (before, episodes.is_empty()) {
        (None, true) => None,
        // A chat summarised before parts were kept, with no parts since.
        (Some(summary), true) => Some(format!("Earlier in this chat (summary):\n{summary}")),
        (before, false) => {
            let mut out = format!("{}\n", crate::prompts::CHAT_EPISODES_HEADING);
            if let Some(summary) = before {
                out.push_str(&format!("Part 0 · before the parts were kept\n{}\n", clip(summary, 2000)));
            }
            out.push_str(&parts_within(episodes, budget));
            Some(out.trim_end().to_string())
        }
    }
}

/// [`render_earlier`] for a chat, from the database.
pub async fn earlier_in_chat(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<String>, sqlx::Error> {
    let before = summary_before_parts(&mut *conn, session_id).await?;
    let episodes = episodes(&mut *conn, session_id).await?;
    Ok(render_earlier(before.as_deref(), &episodes, EARLIER_BUDGET_CHARS))
}

pub fn read_chat_history_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: READ_CHAT_HISTORY_TOOL_NAME.to_string(),
        description: crate::prompts::READ_CHAT_HISTORY_TOOL_DESCRIPTION.to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "part": { "type": "integer", "minimum": 0, "description": "The part to read in full (its number from the outline). Leave it out for the outline." },
                "offset": { "type": "integer", "minimum": 0, "description": "Character to start from when reading on in a long part (0 for the beginning)." }
            }
        }),
    }
}

/// `read_chat_history`: the outline of the chat's earlier parts (and its files), or one part's
/// messages in full from `offset`.
pub async fn read_chat_history(conn: &mut PgConnection, session_id: Uuid, input: &Value) -> Result<String, String> {
    let db = |e: sqlx::Error| {
        tracing::warn!(error = %e, %session_id, "read_chat_history failed");
        "couldn't read the chat's history".to_string()
    };
    let before = summary_before_parts(&mut *conn, session_id).await.map_err(db)?;
    let episodes = episodes(&mut *conn, session_id).await.map_err(db)?;
    let part = match input.get("part") {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_u64().ok_or("part must be a part's number from the outline")? as i32),
    };
    let Some(part) = part else {
        return outline(&mut *conn, session_id, before.as_deref(), &episodes).await.map_err(db);
    };
    let offset = input.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;

    // Part 0 is what came before the first kept part, when the chat had a summary before them.
    let (from, to): (Option<DateTime<Utc>>, Option<DateTime<Utc>>) = if part == 0 {
        if before.is_none() {
            return Err("This chat has no part 0. Call read_chat_history without a part for the outline.".to_string());
        }
        let until: Option<DateTime<Utc>> = match episodes.first() {
            Some(first) => Some(first.starts_at - chrono::Duration::microseconds(1)),
            None => sqlx::query_scalar("SELECT summary_through FROM sessions WHERE id = $1").bind(session_id).fetch_one(&mut *conn).await.map_err(db)?,
        };
        (None, until)
    } else {
        let e = episodes.iter().find(|e| e.position == part).ok_or_else(|| format!("This chat has no part {part}. Call read_chat_history without a part for the outline."))?;
        (Some(e.starts_at), Some(e.ends_at))
    };
    let rows: Vec<SaidRow> = sqlx::query_as(&format!(
        "SELECT sender_channel_identity_id, agent_display_name, content, created_at FROM messages \
         WHERE session_id = $1 AND {SAID_IN_CHAT} \
           AND created_at >= COALESCE($2, '-infinity'::timestamptz) AND created_at <= COALESCE($3, 'infinity'::timestamptz) \
         ORDER BY created_at, id"
    ))
    .bind(session_id)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await
    .map_err(db)?;
    if rows.is_empty() {
        return Ok(format!("Part {part} has no messages left to read."));
    }
    let mut text = String::new();
    for (sender, agent, content, at) in rows {
        let said = Said { from_person: sender.is_some(), agent, content, created_at: at };
        text.push_str(&format!("{} · {}: {}\n\n", said.who(), at.format("%-d %b %Y %H:%M UTC"), clip(&with_file_ids(&said.content), READ_MESSAGE_CHARS)));
    }
    let total = text.chars().count();
    if offset >= total {
        return Ok(format!("Part {part} has {total} characters; there's nothing after offset {offset}."));
    }
    let chunk: String = text.chars().skip(offset).take(READ_CHUNK_CHARS).collect();
    let end = offset + chunk.chars().count();
    let more = if end < total { format!("\n… ({} more characters; read on with part {part} and offset {end})", total - end) } else { String::new() };
    Ok(format!("Part {part}, characters {offset} to {end} of {total}:\n\n{}{more}", chunk.trim_end()))
}

async fn outline(conn: &mut PgConnection, session_id: Uuid, before: Option<&str>, episodes: &[Episode]) -> Result<String, sqlx::Error> {
    let files = crate::chat_files::ledger(&mut *conn, session_id).await?;
    if before.is_none() && episodes.is_empty() {
        return Ok(match files {
            Some(files) => format!("This chat has no earlier parts: all of it is in the messages you see.\n\n{files}"),
            None => "This chat has no earlier parts: all of it is in the messages you see.".to_string(),
        });
    }
    let mut out = String::from("The chat's earlier parts, oldest first. Read one in full with its number. What came after the last part is in the messages you see.\n\n");
    if let Some(summary) = before {
        out.push_str(&format!("Part 0 · before the parts were kept\n{summary}\n\n"));
    }
    out.push_str(&parts_within(episodes, OUTLINE_MAX_CHARS));
    if let Some(files) = files {
        out.push('\n');
        out.push_str(&files);
    }
    Ok(out.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minute: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_795_000_000 + minute * 60, 0).unwrap()
    }

    fn said(n: i64, from_person: bool, content: &str) -> Said {
        Said { from_person, agent: (!from_person).then(|| "Dana".to_string()), content: content.to_string(), created_at: at(n) }
    }

    fn file_message(n: i64) -> Said {
        said(n, true, &format!("<attachment id=\"00000000-0000-0000-0000-00000000000{n}\" name=\"f{n}.pdf\" kind=\"pdf\" mime=\"application/pdf\" size=\"1\"/> do this"))
    }

    #[test]
    fn a_new_upload_starts_a_new_part() {
        let chat = vec![file_message(0), said(1, false, "done"), said(2, true, "thanks"), said(3, false, "ok"), file_message(4), said(5, false, "done too")];
        assert_eq!(split_episodes(&chat), vec![0..4, 4..6]);
    }

    #[test]
    fn an_upload_right_after_another_stays_in_the_same_part() {
        let chat = vec![file_message(0), file_message(1), said(2, false, "both done")];
        assert_eq!(split_episodes(&chat), vec![0..3]);
    }

    #[test]
    fn a_long_talk_is_cut_at_a_person_message() {
        let chat: Vec<Said> = (0..45).map(|n| said(n, n % 2 == 0, "hi")).collect();
        assert_eq!(split_episodes(&chat), vec![0..20, 20..40, 40..45]);
    }

    #[test]
    fn a_long_run_of_crew_messages_is_cut_anyway() {
        let chat: Vec<Said> = (0..50).map(|n| said(n, n == 0, "step")).collect();
        assert_eq!(split_episodes(&chat), vec![0..40, 40..50]);
        assert!(split_episodes(&[]).is_empty());
    }

    #[test]
    fn the_summariser_reads_file_names_not_tags() {
        let input = episode_input(&[file_message(1), said(2, false, "Total Rp 12.450.000")]);
        assert!(input.contains("Person: [f1.pdf] do this"), "{input}");
        assert!(input.contains("Dana: Total Rp 12.450.000"), "{input}");
    }

    #[test]
    fn reads_a_part() {
        let (title, summary) = parse_episode("**TITLE:** Kategori BCA September\nSUMMARY: Budi kirim rekening koran.\n- Total Rp 12.450.000\n").unwrap();
        assert_eq!(title, "Kategori BCA September");
        assert_eq!(summary, "Budi kirim rekening koran.\n- Total Rp 12.450.000");
        assert_eq!(parse_episode("TITLE: only a title"), None);
        assert_eq!(parse_episode("Sorry, I can't."), None);
    }

    fn episode(position: i32, summary: &str) -> Episode {
        Episode { position, starts_at: at(position as i64 * 100), ends_at: at(position as i64 * 100 + 30), message_count: 12, title: format!("Task {position}"), summary: summary.to_string() }
    }

    #[test]
    fn nothing_earlier_says_nothing() {
        assert_eq!(render_earlier(None, &[], 8000), None);
    }

    #[test]
    fn an_old_summary_alone_reads_as_before() {
        assert_eq!(render_earlier(Some("Bali in May."), &[], 8000).unwrap(), "Earlier in this chat (summary):\nBali in May.");
    }

    #[test]
    fn the_newest_parts_are_shown_whole_and_the_oldest_by_title() {
        let parts = vec![episode(1, &"a".repeat(300)), episode(2, &"b".repeat(300)), episode(3, "Third part.")];
        let text = render_earlier(Some("Before."), &parts, 500).unwrap();
        assert!(text.starts_with(crate::prompts::CHAT_EPISODES_HEADING), "{text}");
        assert!(text.contains("Part 0 · before the parts were kept\nBefore."), "{text}");
        assert!(text.contains("Part 1 · ") && text.contains("12 messages — Task 1\nPart 2"), "part 1 by title: {text}");
        assert!(!text.contains(&"a".repeat(300)), "{text}");
        assert!(text.contains(&"b".repeat(300)) && text.contains("Task 3\nThird part."), "{text}");
        let all = render_earlier(None, &parts, 8000).unwrap();
        assert!(all.contains(&"a".repeat(300)) && !all.contains("Part 0"), "{all}");
    }
}

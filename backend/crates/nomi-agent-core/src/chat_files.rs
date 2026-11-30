//! The chat's file ledger. Agents only see a chat's latest messages in full (working_memory), and
//! the older ones fold into a short running summary, so in a long chat where the person attaches
//! file after file, the early files and what came of them fade out. The ledger keeps one note
//! per file (`chat_file_notes`): what it is, what the person asked for with it, and what the crew
//! did or found. Every agent is shown the chat's files with their notes and ids, so it can answer
//! "summarise everything from the start" and open any of them again with `read_attachment`.
//!
//! The memory worker writes the notes once the crew has answered the message that carried the
//! files: one model call per message, shared by its files.

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRequest, LlmRole};

use crate::working_memory::SAID_IN_CHAT;

/// The most files the ledger lists (the newest); older ones are counted, not listed.
pub const LEDGER_MAX_FILES: i64 = 40;
/// Times a note is tried before its files are listed without one.
pub const NOTE_MAX_ATTEMPTS: i32 = 3;
/// How long a chat stays quiet before a reply with no person message after it counts as finished.
pub const SETTLED_AFTER: &str = "2 minutes";
/// Only messages from the past week are noted, like the running summary.
const NOTE_WITHIN: &str = "7 days";
/// The person's message, each crew reply, and the start of each file, as given to the note writer.
const ASK_CHARS: usize = 2000;
const REPLY_CHARS: usize = 3000;
const REPLIES_CHARS: usize = 8000;
const FILE_EXCERPT_CHARS: usize = 1200;
const MAX_REPLIES: i64 = 12;
const NOTE_MAX_TOKENS: u32 = 600;
/// What is kept of each field of a note.
const ABOUT_KEEP: usize = 200;
const ASK_KEEP: usize = 300;
const OUTCOME_KEEP: usize = 800;

/// A file in the ledger: one the person attached, or one the crew made.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct LedgerFile {
    pub id: Uuid,
    pub name: String,
    pub kind: String,
    pub created_at: DateTime<Utc>,
    /// The agent that made it (null for an upload), and the line it was made with.
    pub made_by: Option<String>,
    pub made_summary: Option<String>,
    pub about: Option<String>,
    pub ask: Option<String>,
    pub outcome: Option<String>,
}

/// A ledger file and how many files the chat has in all.
#[derive(sqlx::FromRow)]
struct LedgerRow {
    #[sqlx(flatten)]
    file: LedgerFile,
    total: i64,
}

/// The chat's files for an agent's system prompt, or None when it has none.
pub async fn ledger<'c, E: sqlx::PgExecutor<'c>>(
    executor: E,
    session_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    // The newest LEDGER_MAX_FILES, plus how many there are in all (on every row).
    let rows: Vec<LedgerRow> = sqlx::query_as(
        "SELECT a.id, a.name, a.kind, a.created_at, a.made_by, a.made_summary, n.about, n.ask, n.outcome, count(*) OVER () AS total \
         FROM attachments a LEFT JOIN chat_file_notes n ON n.attachment_id = a.id \
         WHERE a.session_id = $1 AND a.deleted_at IS NULL \
           AND (a.message_id IS NOT NULL OR a.made_by IS NOT NULL) \
           AND NOT EXISTS (SELECT 1 FROM attachments newer WHERE newer.replaces_attachment_id = a.id) \
         ORDER BY a.created_at DESC, a.id DESC LIMIT $2",
    )
    .bind(session_id)
    .bind(LEDGER_MAX_FILES)
    .fetch_all(executor)
    .await?;
    let total = rows.first().map(|r| r.total).unwrap_or(0);
    let files: Vec<LedgerFile> = rows.into_iter().rev().map(|r| r.file).collect();
    let left_out = total - files.len() as i64;
    Ok(render(&files, left_out))
}

/// The ledger as the system prompt shows it (files oldest first).
pub fn render(files: &[LedgerFile], left_out: i64) -> Option<String> {
    if files.is_empty() {
        return None;
    }
    let mut out = format!("{}\n", crate::prompts::CHAT_FILES_HEADING);
    if left_out > 0 {
        out.push_str(&format!(
            "({left_out} earlier file{} not listed.)\n",
            if left_out == 1 { " is" } else { "s are" }
        ));
    }
    for (n, file) in files.iter().enumerate() {
        let date = file.created_at.format("%-d %b %Y");
        let how = match &file.made_by {
            Some(agent) => format!("made by {agent} {date}"),
            None => format!("attached {date}"),
        };
        out.push_str(&format!(
            "{}. {} · {} · {how} · id {}\n",
            n + 1,
            one_line(&file.name),
            file.kind,
            file.id
        ));
        let field = |out: &mut String, label: &str, value: &Option<String>| {
            if let Some(value) = value.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
                out.push_str(&format!("   {label}: {}\n", one_line(value)));
            }
        };
        field(&mut out, "What it is", &file.about);
        field(&mut out, "Made as", &file.made_summary);
        field(&mut out, "Asked", &file.ask);
        field(&mut out, "Result", &file.outcome);
        if file.made_by.is_none() && file.ask.is_none() && file.outcome.is_none() {
            out.push_str("   (not noted yet: it is recent, or read it to see)\n");
        }
    }
    Some(out.trim_end().to_string())
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text.to_string(),
    }
}

/// Messages whose attached files want a note: the crew has answered (and either the person wrote
/// again or the chat has been quiet a little while), the files are read, and no note exists yet
/// or an earlier try failed fewer than NOTE_MAX_ATTEMPTS times. Oldest first, with whose chat it is.
pub async fn messages_to_note(pool: &PgPool, limit: i64) -> Result<Vec<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(&format!(
        "SELECT m.id, s.user_id FROM messages m \
         JOIN sessions s ON s.id = m.session_id \
         JOIN attachments a ON a.message_id = m.id AND a.session_id = m.session_id \
         LEFT JOIN chat_file_notes n ON n.attachment_id = a.id \
         WHERE s.user_id IS NOT NULL AND m.sender_channel_identity_id IS NOT NULL \
           AND m.created_at > now() - interval '{NOTE_WITHIN}' \
           AND a.made_by IS NULL AND a.deleted_at IS NULL AND a.status IN ('ready', 'failed') \
           AND (n.attachment_id IS NULL OR (n.outcome IS NULL AND n.attempts < $2)) \
           AND EXISTS (SELECT 1 FROM messages r WHERE r.session_id = m.session_id AND r.created_at > m.created_at \
                       AND r.sender_channel_identity_id IS NULL AND {SAID_IN_CHAT}) \
           AND (EXISTS (SELECT 1 FROM messages p WHERE p.session_id = m.session_id AND p.created_at > m.created_at \
                        AND p.sender_channel_identity_id IS NOT NULL AND {SAID_IN_CHAT}) \
                OR NOT EXISTS (SELECT 1 FROM messages q WHERE q.session_id = m.session_id \
                               AND q.created_at > now() - interval '{SETTLED_AFTER}')) \
         GROUP BY m.id, s.user_id, m.created_at \
         ORDER BY m.created_at ASC LIMIT $1"
    ))
    .bind(limit)
    .bind(NOTE_MAX_ATTEMPTS)
    .fetch_all(pool)
    .await
}

/// A note as the model wrote it: the ask, the result, and a line per file (in the order given).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Note {
    pub ask: String,
    pub outcome: String,
    pub files: Vec<Option<String>>,
}

/// Reads the model's reply. None when it lacks the ask or the result.
pub fn parse_note(reply: &str, file_count: usize) -> Option<Note> {
    #[derive(Clone, Copy)]
    enum Field {
        Ask,
        Outcome,
        File(usize),
        Ignored,
    }
    let mut ask = String::new();
    let mut outcome = String::new();
    let mut files: Vec<String> = vec![String::new(); file_count];
    let mut current: Option<Field> = None;
    for line in reply.lines() {
        let trimmed = line.trim().trim_start_matches(['*', '-', ' ']).trim();
        if trimmed.is_empty() {
            continue;
        }
        let labelled = trimmed.split_once(':').and_then(|(label, rest)| {
            let label = label.trim().trim_matches('*').trim().to_uppercase();
            let rest = rest.trim().trim_start_matches('*').trim().to_string();
            let field = match label.as_str() {
                "ASK" => Field::Ask,
                "RESULT" => Field::Outcome,
                other => match other
                    .strip_prefix("FILE")
                    .map(|n| n.trim().parse::<usize>())
                {
                    Some(Ok(n)) if n >= 1 && n <= file_count => Field::File(n - 1),
                    Some(Ok(_)) => Field::Ignored,
                    _ => return None,
                },
            };
            Some((field, rest))
        });
        let (field, text) = match labelled {
            Some((field, rest)) => {
                current = Some(field);
                (field, rest)
            }
            // A line that carries on the field above it.
            None => match current {
                Some(field) => (field, trimmed.to_string()),
                None => continue,
            },
        };
        let target = match field {
            Field::Ask => &mut ask,
            Field::Outcome => &mut outcome,
            Field::File(i) => &mut files[i],
            Field::Ignored => continue,
        };
        if !target.is_empty() && !text.is_empty() {
            target.push(' ');
        }
        target.push_str(&text);
    }
    if ask.trim().is_empty() || outcome.trim().is_empty() {
        return None;
    }
    Some(Note {
        ask: clip(ask.trim(), ASK_KEEP),
        outcome: clip(outcome.trim(), OUTCOME_KEEP),
        files: files
            .into_iter()
            .map(|t| Some(clip(t.trim(), ABOUT_KEEP)).filter(|t| !t.is_empty()))
            .collect(),
    })
}

/// Writes the note for the files `message_id` carried. Returns whether a note was saved; a failed
/// model call (or a reply that can't be read) counts an attempt and saves nothing else.
pub async fn note_message(
    pool: &PgPool,
    provider: &dyn LlmProvider,
    message_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let Some((session_id, content, at)): Option<(Uuid, String, DateTime<Utc>)> =
        sqlx::query_as("SELECT session_id, content, created_at FROM messages WHERE id = $1")
            .bind(message_id)
            .fetch_optional(pool)
            .await?
    else {
        return Ok(false);
    };
    let files: Vec<(Uuid, String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, name, kind, left(extracted_text, $2) FROM attachments \
         WHERE message_id = $1 AND made_by IS NULL AND deleted_at IS NULL ORDER BY created_at, id",
    )
    .bind(message_id)
    .bind(FILE_EXCERPT_CHARS as i32)
    .fetch_all(pool)
    .await?;
    if files.is_empty() {
        return Ok(false);
    }
    // The crew's replies up to the person's next message.
    let next: Option<DateTime<Utc>> = sqlx::query_scalar(&format!(
        "SELECT min(created_at) FROM messages WHERE session_id = $1 AND created_at > $2 \
           AND sender_channel_identity_id IS NOT NULL AND {SAID_IN_CHAT}"
    ))
    .bind(session_id)
    .bind(at)
    .fetch_one(pool)
    .await?;
    let replies: Vec<(Option<String>, String)> = sqlx::query_as(&format!(
        "SELECT agent_display_name, content FROM messages WHERE session_id = $1 AND created_at > $2 \
           AND created_at < COALESCE($3, 'infinity'::timestamptz) AND sender_channel_identity_id IS NULL AND {SAID_IN_CHAT} \
         ORDER BY created_at, id LIMIT $4"
    ))
    .bind(session_id)
    .bind(at)
    .bind(next)
    .bind(MAX_REPLIES)
    .fetch_all(pool)
    .await?;

    let mut input = format!(
        "Person: {}\n\nFiles:\n",
        clip(&nomi_attachments::reference::readable(&content), ASK_CHARS)
    );
    for (n, (_, name, kind, excerpt)) in files.iter().enumerate() {
        input.push_str(&format!("FILE {}: {name} ({kind})\n", n + 1));
        if let Some(text) = excerpt.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
            input.push_str(&format!("Start of its text:\n{text}\n"));
        }
    }
    input.push_str("\nCrew replies:\n");
    let mut room = REPLIES_CHARS;
    for (agent, reply) in &replies {
        if room == 0 {
            break;
        }
        let text = clip(
            &nomi_attachments::reference::readable(reply),
            REPLY_CHARS.min(room),
        );
        room = room.saturating_sub(text.chars().count());
        input.push_str(&format!(
            "{}: {text}\n",
            agent.as_deref().unwrap_or("Assistant")
        ));
    }

    let request = LlmRequest {
        system: Some(crate::prompts::CHAT_FILE_NOTE_SYSTEM_PROMPT.to_string()),
        messages: vec![LlmMessage {
            role: LlmRole::User,
            content: vec![ContentBlock::Text { text: input }],
        }],
        tools: vec![],
        max_tokens: NOTE_MAX_TOKENS,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    };
    let note = match nomi_llm::complete(provider, request).await {
        Ok(response) => response
            .content
            .into_iter()
            .find_map(|block| match block {
                ContentBlock::Text { text } => Some(text),
                _ => None,
            })
            .and_then(|text| parse_note(&text, files.len())),
        Err(e) => {
            tracing::warn!(error = %e, %message_id, "file ledger: noting a message's files failed");
            None
        }
    };

    let mut tx = pool.begin().await?;
    for (n, (attachment_id, ..)) in files.iter().enumerate() {
        match &note {
            Some(note) => {
                sqlx::query(
                    "INSERT INTO chat_file_notes (attachment_id, session_id, message_id, about, ask, outcome, attempts) \
                     VALUES ($1, $2, $3, $4, $5, $6, 1) \
                     ON CONFLICT (attachment_id) DO UPDATE SET about = $4, ask = $5, outcome = $6, \
                       attempts = chat_file_notes.attempts + 1, updated_at = now()",
                )
                .bind(attachment_id)
                .bind(session_id)
                .bind(message_id)
                .bind(note.files.get(n).cloned().flatten())
                .bind(&note.ask)
                .bind(&note.outcome)
                .execute(&mut *tx)
                .await?;
            }
            None => {
                sqlx::query(
                    "INSERT INTO chat_file_notes (attachment_id, session_id, message_id, attempts) VALUES ($1, $2, $3, 1) \
                     ON CONFLICT (attachment_id) DO UPDATE SET attempts = chat_file_notes.attempts + 1, updated_at = now()",
                )
                .bind(attachment_id)
                .bind(session_id)
                .bind(message_id)
                .execute(&mut *tx)
                .await?;
            }
        }
    }
    tx.commit().await?;
    Ok(note.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, made_by: Option<&str>, ask: Option<&str>) -> LedgerFile {
        LedgerFile {
            id: Uuid::nil(),
            name: name.into(),
            kind: "pdf".into(),
            created_at: "2026-11-26T10:00:00Z".parse().unwrap(),
            made_by: made_by.map(str::to_string),
            made_summary: made_by.map(|_| "Pengeluaran per kategori".to_string()),
            about: ask.map(|_| "BCA account statement, Sep 2026, 12 pages".to_string()),
            ask: ask.map(str::to_string),
            outcome: ask.map(|_| "Total Rp 12.450.000;\n3 transactions flagged".to_string()),
        }
    }

    #[test]
    fn no_files_no_ledger() {
        assert_eq!(render(&[], 0), None);
    }

    #[test]
    fn lists_files_with_their_notes_and_ids() {
        let text = render(
            &[
                file("bca-sep-2026.pdf", None, Some("categorise expenses")),
                file("kategori.xlsx", Some("Maya"), None),
                file("struk.jpg", None, None),
            ],
            2,
        )
        .unwrap();
        assert!(
            text.starts_with(crate::prompts::CHAT_FILES_HEADING),
            "{text}"
        );
        assert!(text.contains("(2 earlier files are not listed.)"), "{text}");
        assert!(text.contains("1. bca-sep-2026.pdf · pdf · attached 26 Nov 2026 · id 00000000-0000-0000-0000-000000000000"), "{text}");
        assert!(text.contains("   What it is: BCA account statement, Sep 2026, 12 pages\n   Asked: categorise expenses\n   Result: Total Rp 12.450.000; 3 transactions flagged"), "{text}");
        assert!(
            text.contains("2. kategori.xlsx · pdf · made by Maya 26 Nov 2026"),
            "{text}"
        );
        assert!(
            text.contains("   Made as: Pengeluaran per kategori"),
            "{text}"
        );
        assert!(text.contains("3. struk.jpg · pdf · attached 26 Nov 2026 · id 00000000-0000-0000-0000-000000000000\n   (not noted yet"), "{text}");
    }

    #[test]
    fn reads_a_note() {
        let reply = "ASK: Kategorikan pengeluaran bulan September\nRESULT: Total Rp 12.450.000. Makan terbesar,\nRp 3.200.000. 3 transaksi ditandai.\nFILE 1: Rekening koran BCA, Sep 2026\nFILE 2: Struk Indomaret 12 Sep";
        let note = parse_note(reply, 2).unwrap();
        assert_eq!(note.ask, "Kategorikan pengeluaran bulan September");
        assert_eq!(
            note.outcome,
            "Total Rp 12.450.000. Makan terbesar, Rp 3.200.000. 3 transaksi ditandai."
        );
        assert_eq!(
            note.files,
            vec![
                Some("Rekening koran BCA, Sep 2026".to_string()),
                Some("Struk Indomaret 12 Sep".to_string())
            ]
        );
    }

    #[test]
    fn reads_a_note_in_markdown_and_skips_unknown_files() {
        let reply =
            "**ASK:** Find duplicates\n**RESULT:** 2 duplicates removed\n- FILE 3: not there";
        let note = parse_note(reply, 1).unwrap();
        assert_eq!(note.ask, "Find duplicates");
        assert_eq!(note.outcome, "2 duplicates removed");
        assert_eq!(note.files, vec![None]);
    }

    #[test]
    fn a_note_without_a_result_is_not_a_note() {
        assert_eq!(parse_note("ASK: something\nFILE 1: a pdf", 1), None);
        assert_eq!(parse_note("I can't help with that.", 1), None);
    }
}

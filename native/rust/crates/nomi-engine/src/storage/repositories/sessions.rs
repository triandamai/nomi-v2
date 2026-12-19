use rusqlite::{params, Connection, OptionalExtension, Row};

use super::clamp_limit;
use crate::error::NomiError;
use crate::storage::database::{Table, Tx};
use crate::storage::models::{Session, SessionFilter};

const COLUMNS: &str = "id, title, last_message_preview, updated_at, unread, project_id";
const LIKE_ESCAPE: char = '\\';

fn from_row(row: &Row<'_>) -> rusqlite::Result<Session> {
    Ok(Session {
        id: row.get(0)?,
        title: row.get(1)?,
        last_message_preview: row.get(2)?,
        updated_at: row.get(3)?,
        unread: row.get(4)?,
        project_id: row.get(5)?,
    })
}

pub(crate) fn upsert(tx: &mut Tx<'_>, sessions: &[Session]) -> Result<(), NomiError> {
    let connection = tx.writes(Table::Sessions);
    let mut statement = connection.prepare_cached(&format!(
        "INSERT INTO sessions ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (id) DO UPDATE SET title = excluded.title,
             last_message_preview = excluded.last_message_preview,
             updated_at = excluded.updated_at, unread = excluded.unread,
             project_id = excluded.project_id"
    ))?;
    for session in sessions {
        statement.execute(params![
            session.id,
            session.title,
            session.last_message_preview,
            session.updated_at,
            session.unread,
            session.project_id
        ])?;
    }
    Ok(())
}

/// Stores the server's view of `sessions`. The unread flag is the device's own (the server has
/// none): an existing row keeps it, a new one starts read.
pub(crate) fn merge_from_server(tx: &mut Tx<'_>, sessions: &[Session]) -> Result<(), NomiError> {
    let connection = tx.writes(Table::Sessions);
    let mut statement = connection.prepare_cached(&format!(
        "INSERT INTO sessions ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, 0, ?5)
         ON CONFLICT (id) DO UPDATE SET title = excluded.title,
             last_message_preview = excluded.last_message_preview,
             updated_at = excluded.updated_at, project_id = excluded.project_id"
    ))?;
    for session in sessions {
        statement.execute(params![
            session.id,
            session.title,
            session.last_message_preview,
            session.updated_at,
            session.project_id
        ])?;
    }
    Ok(())
}

/// Something new happened in the chat: moves it to the top with `preview`, creating the row if
/// needed. `unread` (when given) replaces the flag.
pub(crate) fn touch(
    tx: &mut Tx<'_>,
    id: &str,
    preview: Option<&str>,
    updated_at: i64,
    unread: Option<bool>,
) -> Result<(), NomiError> {
    tx.writes(Table::Sessions).execute(
        &format!(
            "INSERT INTO sessions ({COLUMNS}) VALUES (?1, '', COALESCE(?2, ''), ?3, COALESCE(?4, 0), NULL)
             ON CONFLICT (id) DO UPDATE SET
                 last_message_preview = COALESCE(?2, last_message_preview),
                 updated_at = MAX(updated_at, ?3),
                 unread = COALESCE(?4, unread)"
        ),
        params![id, preview, updated_at, unread],
    )?;
    Ok(())
}

/// Renames the chat if it is stored; a chat not stored yet gets its name with the next refresh.
pub(crate) fn rename(tx: &mut Tx<'_>, id: &str, title: &str) -> Result<(), NomiError> {
    tx.writes(Table::Sessions).execute(
        "UPDATE sessions SET title = ?2 WHERE id = ?1 AND title != ?2",
        params![id, title],
    )?;
    Ok(())
}

pub(crate) fn ids(connection: &Connection) -> Result<Vec<String>, NomiError> {
    let mut statement = connection.prepare_cached("SELECT id FROM sessions")?;
    let rows = statement.query_map([], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub(crate) fn get(connection: &Connection, id: &str) -> Result<Option<Session>, NomiError> {
    Ok(connection
        .prepare_cached(&format!("SELECT {COLUMNS} FROM sessions WHERE id = ?1"))?
        .query_row([id], from_row)
        .optional()?)
}

pub(crate) fn list(
    connection: &Connection,
    filter: &SessionFilter,
) -> Result<Vec<Session>, NomiError> {
    let pattern = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty())
        .map(|search| format!("%{}%", escape_like(search)));
    let mut statement = connection.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM sessions
         WHERE (?1 IS NULL OR title LIKE ?1 ESCAPE '{LIKE_ESCAPE}' OR last_message_preview LIKE ?1 ESCAPE '{LIKE_ESCAPE}')
           AND (?2 = 0 OR unread = 1)
         ORDER BY updated_at DESC, id
         LIMIT ?3"
    ))?;
    let rows = statement.query_map(
        params![pattern, filter.unread_only, clamp_limit(filter.limit)],
        from_row,
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub(crate) fn mark_read(tx: &mut Tx<'_>, id: &str) -> Result<(), NomiError> {
    tx.writes(Table::Sessions).execute(
        "UPDATE sessions SET unread = 0 WHERE id = ?1 AND unread = 1",
        [id],
    )?;
    Ok(())
}

/// Removes the chat and everything stored for it.
pub(crate) fn delete(tx: &mut Tx<'_>, id: &str) -> Result<(), NomiError> {
    tx.writes(Table::Messages)
        .execute("DELETE FROM messages WHERE session_id = ?1", [id])?;
    tx.writes(Table::Drafts)
        .execute("DELETE FROM streaming_drafts WHERE session_id = ?1", [id])?;
    tx.writes(Table::Activity)
        .execute("DELETE FROM agent_activity WHERE session_id = ?1", [id])?;
    tx.writes(Table::Sessions)
        .execute("DELETE FROM sessions WHERE id = ?1", [id])?;
    Ok(())
}

/// Recomputes `last_message_preview` from the latest remaining message in `session_id`.
pub(crate) fn recompute_preview(tx: &mut Tx<'_>, session_id: &str) -> Result<(), NomiError> {
    let preview: String = tx
        .raw()
        .query_row(
            "SELECT content FROM messages WHERE session_id = ?1 ORDER BY created_at DESC, id DESC LIMIT 1",
            [session_id],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or_default();
    tx.writes(Table::Sessions).execute(
        "UPDATE sessions SET last_message_preview = ?2 WHERE id = ?1",
        params![session_id, preview],
    )?;
    Ok(())
}

pub(crate) fn set_pinned(tx: &mut Tx<'_>, id: &str, pinned: bool) -> Result<(), NomiError> {
    tx.writes(Table::Sessions).execute(
        "UPDATE sessions SET pinned = ?2 WHERE id = ?1",
        params![id, pinned],
    )?;
    Ok(())
}

pub(crate) fn set_project(
    tx: &mut Tx<'_>,
    id: &str,
    project_id: Option<&str>,
) -> Result<(), NomiError> {
    tx.writes(Table::Sessions).execute(
        "UPDATE sessions SET project_id = ?2 WHERE id = ?1",
        params![id, project_id],
    )?;
    Ok(())
}

pub(crate) fn list_pinned_ids(connection: &Connection) -> Result<Vec<String>, NomiError> {
    let mut stmt = connection.prepare_cached("SELECT id FROM sessions WHERE pinned = 1")?;
    let rows = stmt.query_map([], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn escape_like(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(character, '%' | '_' | LIKE_ESCAPE) {
            escaped.push(LIKE_ESCAPE);
        }
        escaped.push(character);
    }
    escaped
}

use rusqlite::{params, Connection, OptionalExtension, Row};

use nomi_core::{format_bytes, CoreError, StagedAttachment, StagedAttachmentState};

use crate::error::NomiError;
use crate::storage::database::{Table, Tx};

pub(crate) fn upsert(
    tx: &mut Tx<'_>,
    item: &StagedAttachment,
    now_ms: i64,
) -> Result<(), NomiError> {
    let state_str = match item.state {
        StagedAttachmentState::Uploading => "uploading",
        StagedAttachmentState::Ready => "ready",
        StagedAttachmentState::Failed => "failed",
    };
    let error_json = item
        .error
        .as_ref()
        .and_then(|e| serde_json::to_string(e).ok());
    tx.writes(Table::Attachments).execute(
        "INSERT INTO draft_attachments
         (local_id, scope, filename, mime_type, byte_len, state, server_id, error_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)
         ON CONFLICT (local_id) DO UPDATE SET
             state = excluded.state,
             server_id = excluded.server_id,
             error_json = excluded.error_json,
             updated_at = excluded.updated_at",
        params![
            item.local_id,
            item.scope,
            item.filename,
            item.mime_type,
            item.byte_len as i64,
            state_str,
            item.server_id,
            error_json,
            now_ms,
        ],
    )?;
    Ok(())
}

pub(crate) fn get(
    connection: &Connection,
    local_id: &str,
) -> Result<Option<StagedAttachment>, NomiError> {
    Ok(connection
        .prepare_cached(
            "SELECT local_id, scope, filename, mime_type, byte_len, state, server_id, error_json
             FROM draft_attachments WHERE local_id = ?1",
        )?
        .query_row([local_id], from_row)
        .optional()?)
}

pub(crate) fn list_for_scope(
    connection: &Connection,
    scope: &str,
) -> Result<Vec<StagedAttachment>, NomiError> {
    let mut stmt = connection.prepare_cached(
        "SELECT local_id, scope, filename, mime_type, byte_len, state, server_id, error_json
         FROM draft_attachments WHERE scope = ?1 ORDER BY created_at ASC, local_id ASC",
    )?;
    let rows = stmt.query_map([scope], from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub(crate) fn remove(
    tx: &mut Tx<'_>,
    local_id: &str,
) -> Result<Option<StagedAttachment>, NomiError> {
    let existing = get(tx.raw(), local_id)?;
    if existing.is_some() {
        tx.writes(Table::Attachments).execute(
            "DELETE FROM draft_attachments WHERE local_id = ?1",
            [local_id],
        )?;
    }
    Ok(existing)
}

pub(crate) fn clear_scope(
    tx: &mut Tx<'_>,
    scope: &str,
) -> Result<Vec<StagedAttachment>, NomiError> {
    let existing = list_for_scope(tx.raw(), scope)?;
    if !existing.is_empty() {
        tx.writes(Table::Attachments)
            .execute("DELETE FROM draft_attachments WHERE scope = ?1", [scope])?;
    }
    Ok(existing)
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<StagedAttachment> {
    let byte_len = row.get::<_, i64>(4)?.max(0) as u64;
    let state_str: String = row.get(5)?;
    let state = match state_str.as_str() {
        "ready" => StagedAttachmentState::Ready,
        "failed" => StagedAttachmentState::Failed,
        _ => StagedAttachmentState::Uploading,
    };
    let error_json: Option<String> = row.get(7)?;
    let error = error_json
        .as_deref()
        .and_then(|s| serde_json::from_str::<CoreError>(s).ok());
    Ok(StagedAttachment {
        local_id: row.get(0)?,
        scope: row.get(1)?,
        filename: row.get(2)?,
        mime_type: row.get(3)?,
        byte_len,
        size_label: format_bytes(byte_len),
        state,
        server_id: row.get(6)?,
        error,
    })
}

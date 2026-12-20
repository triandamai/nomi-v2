use rusqlite::{params, Connection, OptionalExtension, Row};

use nomi_core::{DomainEvent, DomainEventEnvelope, DomainEventType};

use crate::error::NomiError;
use crate::storage::database::{Table, Tx};

const MAX_JOURNAL_ROWS: i64 = 10_000;

#[allow(clippy::too_many_arguments)]
pub(crate) fn append(
    tx: &mut Tx<'_>,
    event_id: &str,
    timestamp_ms: u64,
    event_type: DomainEventType,
    account_id: Option<&str>,
    org_id: Option<&str>,
    correlation_command_id: Option<&str>,
    payload: &DomainEvent,
) -> Result<DomainEventEnvelope, NomiError> {
    let type_json = serde_json::to_string(&event_type).map_err(|e| NomiError::Internal {
        reason: format!("serialize event type: {e}"),
    })?;
    let event_type_str = type_json.trim_matches('"');
    let payload_json = serde_json::to_string(payload).map_err(|e| NomiError::Internal {
        reason: format!("serialize event payload: {e}"),
    })?;
    let conn = tx.writes(Table::Events);
    conn.execute(
        "INSERT INTO domain_events
         (event_id, timestamp_ms, event_type, account_id, org_id, correlation_command_id, payload_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            event_id,
            timestamp_ms as i64,
            event_type_str,
            account_id,
            org_id,
            correlation_command_id,
            payload_json
        ],
    )?;
    let seq = conn.last_insert_rowid() as u64;
    let _ = prune(tx)?;
    Ok(DomainEventEnvelope {
        event_id: event_id.to_owned(),
        seq,
        timestamp_ms,
        event_type,
        account_id: account_id.map(str::to_owned),
        org_id: org_id.map(str::to_owned),
        correlation_command_id: correlation_command_id.map(str::to_owned),
        payload: payload.clone(),
    })
}

pub(crate) fn latest_seq(connection: &Connection) -> Result<u64, NomiError> {
    let seq: Option<i64> = connection
        .prepare_cached("SELECT MAX(seq) FROM domain_events")?
        .query_row([], |row| row.get(0))
        .optional()?
        .flatten();
    Ok(seq.unwrap_or(0).max(0) as u64)
}

pub(crate) fn earliest_seq(connection: &Connection) -> Result<Option<u64>, NomiError> {
    let seq: Option<i64> = connection
        .prepare_cached("SELECT MIN(seq) FROM domain_events")?
        .query_row([], |row| row.get(0))
        .optional()?
        .flatten();
    Ok(seq.map(|v| v.max(0) as u64))
}

pub(crate) fn list_after(
    connection: &Connection,
    after_seq: u64,
    limit: u32,
) -> Result<Vec<DomainEventEnvelope>, NomiError> {
    let mut stmt = connection.prepare_cached(
        "SELECT seq, event_id, timestamp_ms, event_type, account_id, org_id, correlation_command_id, payload_json
         FROM domain_events
         WHERE seq > ?1
         ORDER BY seq ASC
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![after_seq as i64, limit.clamp(1, 500)], from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub(crate) fn prune(tx: &mut Tx<'_>) -> Result<usize, NomiError> {
    let conn = tx.writes(Table::Events);
    let max_seq: Option<i64> = conn
        .query_row("SELECT MAX(seq) FROM domain_events", [], |row| row.get(0))
        .optional()?
        .flatten();
    let Some(max) = max_seq else {
        return Ok(0);
    };
    let keep_after = max - MAX_JOURNAL_ROWS;
    if keep_after <= 0 {
        return Ok(0);
    }
    Ok(conn.execute("DELETE FROM domain_events WHERE seq <= ?1", [keep_after])?)
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<DomainEventEnvelope> {
    let seq: i64 = row.get(0)?;
    let event_id: String = row.get(1)?;
    let timestamp_ms: i64 = row.get(2)?;
    let event_type_str: String = row.get(3)?;
    let account_id: Option<String> = row.get(4)?;
    let org_id: Option<String> = row.get(5)?;
    let correlation_command_id: Option<String> = row.get(6)?;
    let payload_json: String = row.get(7)?;
    let event_type: DomainEventType = serde_json::from_str(&format!("\"{event_type_str}\""))
        .map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(3, rusqlite::types::Type::Text, Box::new(e))
        })?;
    let payload: DomainEvent = serde_json::from_str(&payload_json).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(7, rusqlite::types::Type::Text, Box::new(e))
    })?;
    Ok(DomainEventEnvelope {
        event_id,
        seq: seq.max(0) as u64,
        timestamp_ms: timestamp_ms.max(0) as u64,
        event_type,
        account_id,
        org_id,
        correlation_command_id,
        payload,
    })
}

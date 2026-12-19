use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;

use crate::error::NomiError;
use crate::storage::database::{Table, Tx};

pub(crate) fn put(
    tx: &mut Tx<'_>,
    key: &str,
    payload: &Value,
    updated_at_ms: u64,
) -> Result<(), NomiError> {
    let json = serde_json::to_string(payload).map_err(|e| NomiError::Internal {
        reason: format!("serialize cached snapshot `{key}`: {e}"),
    })?;
    tx.writes(Table::Snapshots).execute(
        "INSERT INTO cached_snapshots (cache_key, payload_json, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT (cache_key) DO UPDATE SET payload_json = excluded.payload_json, updated_at = excluded.updated_at",
        params![key, json, updated_at_ms as i64],
    )?;
    Ok(())
}

pub(crate) fn get(connection: &Connection, key: &str) -> Result<Option<(Value, u64)>, NomiError> {
    let row: Option<(String, i64)> = connection
        .prepare_cached(
            "SELECT payload_json, updated_at FROM cached_snapshots WHERE cache_key = ?1",
        )?
        .query_row([key], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    Ok(row.and_then(|(json, updated)| {
        serde_json::from_str::<Value>(&json)
            .ok()
            .map(|v| (v, updated.max(0) as u64))
    }))
}

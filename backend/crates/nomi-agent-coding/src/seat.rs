use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_agent_core::relay_ops::{APPLY_MIGRATIONS_TOOL_NAME, DEPLOY_FUNCTIONS_TOOL_NAME};

use crate::{CODING_AGENT_TYPE, RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME};

const CHANGES_THE_PROJECT: &[&str] = &[
    "write_files",
    "write_file",
    "add_attachment",
    "edit_file",
    "delete_file",
    "run_command",
    RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME,
    APPLY_MIGRATIONS_TOOL_NAME,
    DEPLOY_FUNCTIONS_TOOL_NAME,
];

const NOT_FROM_HERE: &str = "Only Koda changes this project, and he does it in its own chat. Tell the person to open the project and ask there; don't try again from here.";

pub struct Writer<'a> {
    pub session_id: Uuid,
    pub agent_session_id: Uuid,
    pub agent_type: &'a str,
}

pub async fn may_use(conn: &mut PgConnection, writer: &Writer<'_>, tool: &str, input: &Value) -> Result<(), String> {
    if !CHANGES_THE_PROJECT.contains(&tool) {
        return Ok(());
    }
    let Some(project_id) = input.get("project_id").and_then(Value::as_str).and_then(|id| id.trim().parse::<Uuid>().ok()) else {
        return Ok(());
    };
    let allowed: Option<bool> = sqlx::query_scalar(
        "SELECT build_order <> 'build_first' OR builder_agent_session_id IS NOT DISTINCT FROM $2 \
             OR ($3 = $4 AND session_id <> $5 AND chat_project($5) IS NOT DISTINCT FROM id) \
         FROM projects WHERE id = $1",
    )
    .bind(project_id)
    .bind(writer.agent_session_id)
    .bind(writer.agent_type)
    .bind(CODING_AGENT_TYPE)
    .bind(writer.session_id)
    .fetch_optional(conn)
    .await
    .map_err(|e| e.to_string())?;
    if allowed == Some(false) {
        return Err(NOT_FROM_HERE.to_string());
    }
    Ok(())
}

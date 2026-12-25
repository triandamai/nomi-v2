use serde_json::{json, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_llm::ToolDefinition;

pub const RENAME_PROJECT_TOOL_NAME: &str = "rename_project";

pub const NEEDS_DATABASE: &str = "needs_database";

pub fn rename_project_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: RENAME_PROJECT_TOOL_NAME.to_string(),
        description: "Rename the current project or change its title and description. Call this when the user wants to rename or change the title of their company, app, or project.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "The new project or company name"},
                "description": {"type": "string", "description": "Optional updated one-sentence description of what it does"}
            },
            "required": ["name"]
        }),
    }
}

pub fn name_new_app_tool_definition() -> ToolDefinition {
    let mut tool = rename_project_tool_definition();
    tool.description = "Name the app you are building, and say whether it needs a database. Call it before you write the first file, and again with needs_database when an app without one starts to save things.".to_string();
    tool.input_schema["properties"][NEEDS_DATABASE] = json!({
        "type": "boolean",
        "description": "true when the app has to remember what people enter or change (orders, bookings, a menu the owner edits, accounts); false when it only shows things"
    });
    tool
}

pub fn wanted_name(input: &Value) -> Result<&str, String> {
    input.get("name").and_then(Value::as_str).map(str::trim).filter(|name| !name.is_empty()).ok_or_else(|| "name is required".to_string())
}

pub async fn rename(conn: &mut PgConnection, session_id: Uuid, user_id: Uuid, input: &Value) -> Result<Option<String>, String> {
    let name = wanted_name(input)?;
    let description = input.get("description").and_then(Value::as_str).map(str::trim);
    let renamed: Option<Uuid> = sqlx::query_scalar(
        "UPDATE projects SET name = $1, description = CASE WHEN $2::text IS NULL THEN description ELSE NULLIF($2, '') END, updated_at = now() \
         WHERE id = chat_project($3) AND can_open_project(id, $4) RETURNING id",
    )
    .bind(name)
    .bind(description)
    .bind(session_id)
    .bind(user_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, %session_id, "failed to rename a project");
        "database error".to_string()
    })?;
    let Some(project_id) = renamed else { return Ok(None) };
    let _ = crate::chat_title::rename(conn, session_id, name).await;
    Ok(Some(format!("Project renamed to '{name}' (id {project_id}).")))
}

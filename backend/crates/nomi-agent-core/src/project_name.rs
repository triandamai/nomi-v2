use serde_json::{json, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_llm::ToolDefinition;

use crate::design_library::{SCREENS, SUBJECTS};

pub const RENAME_PROJECT_TOOL_NAME: &str = "rename_project";

pub const NEEDS_DATABASE: &str = "needs_database";
pub const MAIN_SCREEN: &str = "main_screen";
pub const OTHER_SCREENS: &str = "other_screens";
pub const SUBJECT: &str = "subject";
pub const IN_ENGLISH: &str = "in_english";
pub const MOST_OTHER_SCREENS: usize = 2;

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
    tool.description = "Name the app you are building, say whether it needs a database, and what people do in it. Nomi answers with designs to learn from. Call it before you write the first file, and again with needs_database when an app without one starts to save things.".to_string();
    let explained = |words: &[(&str, &str)]| words.iter().map(|(word, about)| format!("{word}: {about}")).collect::<Vec<_>>().join("; ");
    let screens = SCREENS.map(|(screen, _)| screen);
    tool.input_schema["properties"][NEEDS_DATABASE] = json!({
        "type": "boolean",
        "description": "true when the app has to remember what people enter or change (orders, bookings, a menu the owner edits, accounts); false when it only shows things"
    });
    tool.input_schema["properties"][MAIN_SCREEN] = json!({
        "type": "string",
        "enum": screens,
        "description": format!("What people do on the screen they use most, as one of these words. {}", explained(&SCREENS))
    });
    tool.input_schema["properties"][OTHER_SCREENS] = json!({
        "type": "array",
        "items": { "type": "string", "enum": screens },
        "maxItems": MOST_OTHER_SCREENS,
        "description": "What people do on the next most used screens, when that is something else"
    });
    tool.input_schema["properties"][SUBJECT] = json!({
        "type": "string",
        "enum": SUBJECTS.map(|(subject, _)| subject),
        "description": format!("The kind of business or life the app is for, as one of these words. {}", explained(&SUBJECTS))
    });
    tool.input_schema["properties"][IN_ENGLISH] = json!({
        "type": "string",
        "description": "What it is in two to five plain English words, whatever language they write in: coffee shop till, wedding invitation, staff attendance"
    });
    tool.input_schema["required"] = json!(["name", MAIN_SCREEN, SUBJECT, IN_ENGLISH]);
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

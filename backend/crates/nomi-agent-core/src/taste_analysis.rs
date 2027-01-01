use nomi_llm::ToolDefinition;
use serde_json::{json, Value};
use sqlx::PgConnection;
use uuid::Uuid;

pub const SAVE_TASTE_ANALYSIS_TOOL_NAME: &str = "save_taste_analysis";
pub const TASTE_ANALYSIS_FILE: &str = "TASTE-ANALYSIS.md";
const MAX_CONTENT_CHARS: usize = 8_000;

pub fn save_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: SAVE_TASTE_ANALYSIS_TOOL_NAME.to_string(),
        description: "Save TASTE-ANALYSIS.md for this user session after studying references on sora-refs. Record only extracted design principles (proportion, contrast, hierarchy, pacing, and mood) in your own words; never include external reference names, brands, URLs, or moodboard IDs.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "content": {
                    "type": "string",
                    "description": "Markdown notes for TASTE-ANALYSIS.md covering proportion, contrast, hierarchy, pacing, and mood."
                }
            },
            "required": ["content"]
        }),
    }
}

pub fn validate_content(input: &Value) -> Result<String, String> {
    let raw = input.get("content").and_then(Value::as_str).map(str::trim).unwrap_or_default();
    if raw.is_empty() {
        return Err("content is required for TASTE-ANALYSIS.md".to_string());
    }
    if raw.chars().count() > MAX_CONTENT_CHARS {
        return Err(format!("keep TASTE-ANALYSIS.md under {MAX_CONTENT_CHARS} characters"));
    }
    Ok(raw.to_string())
}

pub async fn save(conn: &mut PgConnection, session_id: Uuid, agent_type: &str, input: &Value) -> Result<String, String> {
    let content = validate_content(input)?;
    sqlx::query(
        "INSERT INTO session_taste_analyses (session_id, agent_type, content, updated_at) \
         VALUES ($1, $2, $3, now()) \
         ON CONFLICT (session_id) DO UPDATE SET agent_type = EXCLUDED.agent_type, content = EXCLUDED.content, updated_at = now()",
    )
    .bind(session_id)
    .bind(agent_type)
    .bind(&content)
    .execute(conn)
    .await
    .map_err(|e| e.to_string())?;
    Ok(format!("Saved {TASTE_ANALYSIS_FILE} for this session."))
}

pub async fn load(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT content FROM session_taste_analyses WHERE session_id = $1")
        .bind(session_id)
        .fetch_optional(conn)
        .await
}

pub fn format_for_prompt(content: &str) -> String {
    format!("## {TASTE_ANALYSIS_FILE} (saved for this session)\n{}", content.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_or_oversized_content() {
        assert!(validate_content(&json!({})).is_err());
        assert!(validate_content(&json!({"content": "   "})).is_err());
        let huge = "a".repeat(MAX_CONTENT_CHARS + 1);
        assert!(validate_content(&json!({"content": huge})).is_err());
        assert_eq!(validate_content(&json!({"content": "  # Taste\n- Calm pacing  "})).unwrap(), "# Taste\n- Calm pacing");
    }

    #[test]
    fn formats_prompt_section_with_exact_filename() {
        let formatted = format_for_prompt("Proportion: airy header");
        assert!(formatted.starts_with("## TASTE-ANALYSIS.md (saved for this session)\n"));
        assert!(formatted.contains("Proportion: airy header"));
    }
}

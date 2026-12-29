use nomi_llm::ToolDefinition;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::types::Json;
use sqlx::PgConnection;
use uuid::Uuid;

pub const SAVE_DESIGN_SYSTEM_TOOL_NAME: &str = "save_design_system";
pub const DESIGN_SYSTEM_FILE: &str = "DESIGN-SYSTEM.md";
const MAX_CONTENT_CHARS: usize = 8_000;
const MAX_SWATCHES: usize = 8;
const MAX_FONTS: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionDesignSystem {
    pub swatches: Vec<String>,
    pub fonts: Vec<String>,
    pub content: String,
}

pub fn save_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: SAVE_DESIGN_SYSTEM_TOOL_NAME.to_string(),
        description: "Save DESIGN-SYSTEM.md for this user session in Stage 1 (Creating brand direction) so Sora, Koda, and the Design Critic share the exact locked semantic palette swatches, font pair, radii, and bits-ui/shadcn-svelte/cnblocks section choices.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "swatches": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "4 to 6 primary brand hex colors (e.g. [\"#141414\", \"#D8F999\", \"#FFFFFF\", \"#D4D4D4\"])."
                },
                "fonts": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "1 to 2 Google Font family names (heading, body)."
                },
                "content": {
                    "type": "string",
                    "description": "Markdown specification for DESIGN-SYSTEM.md: semantic token values, typography scale, radius, and planned shadcn-svelte/cnblocks sections."
                }
            },
            "required": ["swatches", "content"]
        }),
    }
}

fn clean_hex(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix('#')?;
    let valid_len = hex.len() == 3 || hex.len() == 6;
    if valid_len && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(format!("#{}", hex.to_ascii_uppercase()))
    } else {
        None
    }
}

pub fn validate(input: &Value) -> Result<SessionDesignSystem, String> {
    let content = input.get("content").and_then(Value::as_str).map(str::trim).unwrap_or_default();
    if content.is_empty() {
        return Err("content is required for DESIGN-SYSTEM.md".to_string());
    }
    if content.chars().count() > MAX_CONTENT_CHARS {
        return Err(format!("keep DESIGN-SYSTEM.md under {MAX_CONTENT_CHARS} characters"));
    }
    let swatches: Vec<String> = input
        .get("swatches")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(clean_hex)
        .take(MAX_SWATCHES)
        .collect();
    if swatches.is_empty() {
        return Err("at least one valid hex swatch (e.g. #141414) is required".to_string());
    }
    let fonts: Vec<String> = input
        .get("fonts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .map(str::to_string)
        .take(MAX_FONTS)
        .collect();
    Ok(SessionDesignSystem {
        swatches,
        fonts,
        content: content.to_string(),
    })
}

pub async fn save(conn: &mut PgConnection, session_id: Uuid, agent_type: &str, input: &Value) -> Result<String, String> {
    let ds = validate(input)?;
    sqlx::query(
        "INSERT INTO session_design_systems (session_id, agent_type, swatches, fonts, content, updated_at) \
         VALUES ($1, $2, $3, $4, $5, now()) \
         ON CONFLICT (session_id) DO UPDATE SET agent_type = EXCLUDED.agent_type, swatches = EXCLUDED.swatches, fonts = EXCLUDED.fonts, content = EXCLUDED.content, updated_at = now()",
    )
    .bind(session_id)
    .bind(agent_type)
    .bind(Json(&ds.swatches))
    .bind(Json(&ds.fonts))
    .bind(&ds.content)
    .execute(conn)
    .await
    .map_err(|e| e.to_string())?;
    Ok(format!("Saved {DESIGN_SYSTEM_FILE} for this session ({}).", ds.swatches.join(", ")))
}

pub async fn load(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<SessionDesignSystem>, sqlx::Error> {
    let row: Option<(Json<Vec<String>>, Json<Vec<String>>, String)> =
        sqlx::query_as("SELECT swatches, fonts, content FROM session_design_systems WHERE session_id = $1")
            .bind(session_id)
            .fetch_optional(conn)
            .await?;
    Ok(row.map(|(swatches, fonts, content)| SessionDesignSystem {
        swatches: swatches.0,
        fonts: fonts.0,
        content,
    }))
}

pub fn format_for_prompt(ds: &SessionDesignSystem) -> String {
    let mut header = format!("## {DESIGN_SYSTEM_FILE} (locked for this session)\nSwatches: {}", ds.swatches.join(", "));
    if !ds.fonts.is_empty() {
        header.push_str(&format!("\nFonts: {}", ds.fonts.join(", ")));
    }
    format!("{header}\n\n{}", ds.content.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_swatches_fonts_and_content() {
        assert!(validate(&json!({"swatches": [], "content": "ok"})).is_err());
        assert!(validate(&json!({"swatches": ["not-a-color"], "content": "ok"})).is_err());
        assert!(validate(&json!({"swatches": ["#141414"], "content": "  "})).is_err());
        let ds = validate(&json!({
            "swatches": ["#141414", "#d8f999", "bad", "#fff"],
            "fonts": ["Plus Jakarta Sans", "Inter"],
            "content": "  # Brand Tokens\n- Primary: #D8F999  "
        }))
        .unwrap();
        assert_eq!(ds.swatches, vec!["#141414", "#D8F999", "#FFF"]);
        assert_eq!(ds.fonts, vec!["Plus Jakarta Sans", "Inter"]);
        assert_eq!(ds.content, "# Brand Tokens\n- Primary: #D8F999");
    }

    #[test]
    fn formats_prompt_with_swatches_and_fonts() {
        let ds = SessionDesignSystem {
            swatches: vec!["#141414".into(), "#D8F999".into()],
            fonts: vec!["Inter".into()],
            content: "Primary button uses #D8F999".into(),
        };
        let formatted = format_for_prompt(&ds);
        assert!(formatted.starts_with("## DESIGN-SYSTEM.md (locked for this session)\nSwatches: #141414, #D8F999\nFonts: Inter"));
        assert!(formatted.contains("Primary button uses #D8F999"));
    }
}

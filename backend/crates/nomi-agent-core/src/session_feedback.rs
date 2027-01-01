use nomi_llm::ToolDefinition;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::types::Json;
use sqlx::PgConnection;
use uuid::Uuid;

pub const SAVE_DESIGN_FEEDBACK_TOOL_NAME: &str = "save_design_feedback";
pub const DESIGN_FEEDBACK_FILE: &str = "DESIGN-FEEDBACK.md";
const MAX_LOCKED: usize = 12;
const MAX_ENTRIES: usize = 12;
const MAX_FIELD_CHARS: usize = 280;
const MAX_TOTAL_CHARS: usize = 2_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeScope {
    Surgical,
    Sectional,
    Pivot,
}

impl ChangeScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Surgical => "surgical",
            Self::Sectional => "sectional",
            Self::Pivot => "pivot",
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "surgical" => Some(Self::Surgical),
            "sectional" => Some(Self::Sectional),
            "pivot" => Some(Self::Pivot),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryStatus {
    Open,
    Resolved,
}

impl EntryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Resolved => "resolved",
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "open" => Some(Self::Open),
            "resolved" => Some(Self::Resolved),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedbackEntry {
    pub quote: String,
    pub diagnosis: String,
    pub scope: ChangeScope,
    pub fix: String,
    pub status: EntryStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionDesignFeedback {
    pub locked: Vec<String>,
    pub entries: Vec<FeedbackEntry>,
}

pub fn save_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: SAVE_DESIGN_FEEDBACK_TOOL_NAME.to_string(),
        description: "Save DESIGN-FEEDBACK.md for this user session whenever the user gives design critique or praises elements to keep. Locks praised elements and logs verbatim user feedback with root visual diagnosis, change scope (surgical/sectional/pivot), and fix status so Sora, Koda, and the Design Critic stay aligned.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "locked": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Concrete praised or approved elements to preserve untouched (e.g. 'Hero layout and forest green palette')."
                },
                "entries": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "quote": { "type": "string", "description": "User critique verbatim." },
                            "diagnosis": { "type": "string", "description": "Root visual or UX cause." },
                            "scope": { "type": "string", "enum": ["surgical", "sectional", "pivot"] },
                            "fix": { "type": "string", "description": "Concrete fix applied or planned." },
                            "status": { "type": "string", "enum": ["open", "resolved"] }
                        },
                        "required": ["quote", "diagnosis", "scope", "fix"]
                    }
                }
            },
            "required": ["entries"]
        }),
    }
}

fn clean_text(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_FIELD_CHARS).collect()
}

pub fn validate(input: &Value) -> Result<SessionDesignFeedback, String> {
    let locked: Vec<String> = input
        .get("locked")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(clean_text)
        .filter(|s| !s.is_empty())
        .take(MAX_LOCKED)
        .collect();

    let raw_entries = input
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| "entries list is required for DESIGN-FEEDBACK.md".to_string())?;

    let mut entries = Vec::new();
    for item in raw_entries.iter().take(MAX_ENTRIES) {
        let quote = item.get("quote").and_then(Value::as_str).map(clean_text).unwrap_or_default();
        let diagnosis = item.get("diagnosis").and_then(Value::as_str).map(clean_text).unwrap_or_default();
        let fix = item.get("fix").and_then(Value::as_str).map(clean_text).unwrap_or_default();
        if quote.is_empty() || diagnosis.is_empty() || fix.is_empty() {
            return Err("each feedback entry requires quote, diagnosis, and fix".to_string());
        }
        let scope = item
            .get("scope")
            .and_then(Value::as_str)
            .and_then(ChangeScope::parse)
            .ok_or_else(|| "scope must be surgical, sectional, or pivot".to_string())?;
        let status = item
            .get("status")
            .and_then(Value::as_str)
            .and_then(EntryStatus::parse)
            .unwrap_or(EntryStatus::Open);
        entries.push(FeedbackEntry {
            quote,
            diagnosis,
            scope,
            fix,
            status,
        });
    }

    if locked.is_empty() && entries.is_empty() {
        return Err("at least one locked item or feedback entry is required".to_string());
    }

    let fb = SessionDesignFeedback { locked, entries };
    if format_for_prompt(&fb).chars().count() > MAX_TOTAL_CHARS {
        return Err(format!("keep {DESIGN_FEEDBACK_FILE} under {MAX_TOTAL_CHARS} characters"));
    }
    Ok(fb)
}

pub async fn save(conn: &mut PgConnection, session_id: Uuid, agent_type: &str, input: &Value) -> Result<String, String> {
    let fb = validate(input)?;
    sqlx::query(
        "INSERT INTO session_design_feedback (session_id, agent_type, locked, entries, updated_at) \
         VALUES ($1, $2, $3, $4, now()) \
         ON CONFLICT (session_id) DO UPDATE SET agent_type = EXCLUDED.agent_type, locked = EXCLUDED.locked, entries = EXCLUDED.entries, updated_at = now()",
    )
    .bind(session_id)
    .bind(agent_type)
    .bind(Json(&fb.locked))
    .bind(Json(&fb.entries))
    .execute(conn)
    .await
    .map_err(|e| e.to_string())?;
    Ok(format!(
        "Saved {DESIGN_FEEDBACK_FILE} ({} locked, {} feedback items).",
        fb.locked.len(),
        fb.entries.len()
    ))
}

pub async fn load(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<SessionDesignFeedback>, sqlx::Error> {
    let row: Option<(Json<Vec<String>>, Json<Vec<FeedbackEntry>>)> =
        sqlx::query_as("SELECT locked, entries FROM session_design_feedback WHERE session_id = $1")
            .bind(session_id)
            .fetch_optional(conn)
            .await?;
    Ok(row.map(|(locked, entries)| SessionDesignFeedback {
        locked: locked.0,
        entries: entries.0,
    }))
}

pub fn format_for_prompt(fb: &SessionDesignFeedback) -> String {
    let mut out = format!("## {DESIGN_FEEDBACK_FILE} (user critique for this session)");
    if !fb.locked.is_empty() {
        out.push_str("\nLOCKED (do not regress):");
        for item in &fb.locked {
            out.push_str(&format!("\n- {item}"));
        }
    }
    if !fb.entries.is_empty() {
        out.push_str("\nCRITIQUE LOG:");
        for entry in &fb.entries {
            out.push_str(&format!(
                "\n- [{} | {}] \"{}\" -> cause: {} -> fix: {}",
                entry.status.as_str(),
                entry.scope.as_str(),
                entry.quote,
                entry.diagnosis,
                entry.fix
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_locked_items_and_feedback_entries() {
        assert!(validate(&json!({})).is_err());
        assert!(validate(&json!({"entries": []})).is_err());
        assert!(validate(&json!({"entries": [{"quote": "too cramped", "diagnosis": "dense", "scope": "wild", "fix": "space"}]})).is_err());
        let fb = validate(&json!({
            "locked": ["  Header and green CTA  ", ""],
            "entries": [{
                "quote": "font-nya gak cocok",
                "diagnosis": "chunky display grotesque clashes with calm payroll brand",
                "scope": "surgical",
                "fix": "switch headings and body to single Plus Jakarta Sans",
                "status": "resolved"
            }]
        }))
        .unwrap();
        assert_eq!(fb.locked, vec!["Header and green CTA"]);
        assert_eq!(fb.entries.len(), 1);
        assert_eq!(fb.entries[0].scope, ChangeScope::Surgical);
        assert_eq!(fb.entries[0].status, EntryStatus::Resolved);
    }

    #[test]
    fn formats_locked_and_critique_log_for_prompt_and_critic() {
        let fb = SessionDesignFeedback {
            locked: vec!["Hero photography".into()],
            entries: vec![FeedbackEntry {
                quote: "bawahnya masih rame".into(),
                diagnosis: "too many bordered cards".into(),
                scope: ChangeScope::Sectional,
                fix: "let repeating items sit directly on ground".into(),
                status: EntryStatus::Open,
            }],
        };
        let formatted = format_for_prompt(&fb);
        assert!(formatted.starts_with("## DESIGN-FEEDBACK.md (user critique for this session)"));
        assert!(formatted.contains("LOCKED (do not regress):\n- Hero photography"));
        assert!(formatted.contains("[open | sectional] \"bawahnya masih rame\""));
    }
}

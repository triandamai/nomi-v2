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
const FIRST_SCREEN: [&str; 4] = ["largest", "words", "can_do", "learns"];
const PART: [&str; 3] = ["answers", "shows", "stands"];
const SETTLE_THE_LAYOUT: &str = "Settle this before anything is built, in short lines. Surprise with the arrangement and with how much can be seen or tried at once, \
never with a metaphor, a costume or a trick: a stranger understands each part at a glance and it works the way they expect.";
const THREE_FIRST_SCREENS: &str = "Three first screens that differ in what is largest, not in which side the words are on. Number one is the screen everybody would make \
for this. The other two start from the thing itself (the table, list, form, photo or result this product is really about) at the size it deserves, and the words find \
their place around it. A landing page still reads as one: it says what this is and for whom, shows the product to a visitor and gives one clear way to start.";
const WHAT_COMES_BELOW: &str = "Everything below the first screen. Each part answers one doubt the first screen left open and shows the real thing doing it. No part that \
repeats, closes or fills. Prices and questions only from facts the person gave.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionDesignSystem {
    pub swatches: Vec<String>,
    pub fonts: Vec<String>,
    pub content: String,
}

pub fn save_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: SAVE_DESIGN_SYSTEM_TOOL_NAME.to_string(),
        description: "Save DESIGN-SYSTEM.md for this user session in Stage 1 (Creating brand direction) so Sora, Koda, and the Design Critic share the exact locked semantic palette swatches, font pair, radii, layout, and bits-ui/shadcn-svelte/cnblocks components.".to_string(),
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
                    "description": "Markdown specification for DESIGN-SYSTEM.md: semantic token values, typography scale, radius, and the shadcn-svelte/cnblocks components to use."
                },
                "layout": layout_schema()
            },
            "required": ["swatches", "content", "layout"]
        }),
    }
}

fn layout_schema() -> Value {
    let line = |description: &str| json!({"type": "string", "description": description});
    json!({
        "type": "object",
        "description": SETTLE_THE_LAYOUT,
        "required": ["doubts", "first_screens", "chosen", "parts", "phone"],
        "properties": {
            "doubts": {
                "type": "array",
                "items": {"type": "string"},
                "description": "3 to 5 things this person wonders before they say yes, or needs while they work, in the order they come up. Their own plain questions, no section names."
            },
            "first_screens": {
                "type": "array",
                "description": THREE_FIRST_SCREENS,
                "items": {
                    "type": "object",
                    "required": ["largest", "words", "can_do", "learns"],
                    "properties": {
                        "largest": line("The largest thing, and the share of a 1440 x 900 screen it takes."),
                        "words": line("Where the headline, line and button stand, and how large."),
                        "can_do": line("What the person can do right there, and what changes on the screen when they do."),
                        "learns": line("What they know after ten seconds that another company's page would not have shown them.")
                    }
                }
            },
            "chosen": line("The number that shows this product best and why, in one line. When two are equally clear, take the one where the thing itself is largest. Number one needs a strong reason. For a landing page, drop any screen a visitor would take for the app itself."),
            "parts": {
                "type": "array",
                "description": WHAT_COMES_BELOW,
                "items": {
                    "type": "object",
                    "required": ["answers", "shows", "stands"],
                    "properties": {
                        "answers": line("Which doubt."),
                        "shows": line("The real thing shown or used."),
                        "stands": line("Its width, height and place on the page. Scale and arrangement differ clearly from the part before.")
                    }
                }
            },
            "phone": line("What comes first at 390 px and how the largest thing stays readable and usable.")
        }
    })
}

fn text(value: &Value) -> String {
    value.as_str().map(str::trim).unwrap_or_default().to_string()
}

fn fields(value: &Value, names: &[&str]) -> String {
    names.iter().map(|name| text(&value[*name])).filter(|line| !line.is_empty()).collect::<Vec<_>>().join(" | ")
}

fn as_lines(layout: &Value) -> String {
    let chosen = text(&layout["chosen"]);
    let list = |name: &str| layout[name].as_array().cloned().unwrap_or_default();
    let mut lines = vec![];
    let doubts: Vec<String> = list("doubts").iter().map(text).collect();
    if !doubts.is_empty() {
        lines.push(format!("This person wonders: {}", doubts.join(" ")));
    }
    for (at, screen) in list("first_screens").iter().enumerate() {
        lines.push(format!("First screen {}: {}", at + 1, fields(screen, &FIRST_SCREEN)));
    }
    if !chosen.is_empty() {
        lines.push(format!("Build: {chosen}"));
    }
    for part in list("parts") {
        lines.push(format!("Below: {}", fields(&part, &PART)));
    }
    let phone = text(&layout["phone"]);
    if !phone.is_empty() {
        lines.push(format!("Phone: {phone}"));
    }
    if lines.is_empty() { text(layout) } else { lines.join("\n") }
}

fn what_to_build_now(layout: &Value) -> Option<String> {
    let chosen: usize = layout["chosen"].as_str()?.trim_start().chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()?;
    let screen = fields(layout["first_screens"].as_array()?.get(chosen.checked_sub(1)?)?, &FIRST_SCREEN);
    let parts: Vec<String> = layout["parts"].as_array().into_iter().flatten().enumerate().map(|(at, part)| format!("{}. {}", at + 1, fields(part, &PART))).collect();
    Some(format!(
        "Now build this layout as you settled it, at these sizes.\nFirst screen: {screen}\nBelow it come only these {} parts, in this order, and then the footer:\n{}",
        parts.len(),
        parts.join("\n")
    ))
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
    let layout = input.get("layout").map(as_lines).unwrap_or_default();
    let content = if layout.is_empty() { content.to_string() } else { format!("{content}\n\n## Layout\n{layout}") };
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
        content,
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
    let saved = format!("Saved {DESIGN_SYSTEM_FILE} for this session ({}).", ds.swatches.join(", "));
    Ok(match what_to_build_now(&input["layout"]) {
        Some(next) => format!("{saved}\n\n{next}"),
        None => saved,
    })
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
    fn the_layout_is_settled_before_building_and_stays_in_the_document() {
        let tool = save_tool_definition();
        let required = tool.input_schema["required"].as_array().unwrap();
        assert!(required.contains(&json!("layout")), "{required:?}");
        let asked = tool.input_schema["properties"]["layout"].to_string();
        for part in ["in the order they come up", "differ in what is largest", "never with a metaphor", "where the thing itself is largest", "Prices and questions only from facts", "A landing page still reads as one", "would take for the app itself"] {
            assert!(asked.contains(part), "{part} is missing: {asked}");
        }
        let layout = json!({
            "doubts": ["Is overtime counted?"],
            "first_screens": [{"largest": "Headline", "words": "Centre", "can_do": "Scroll", "learns": "Little"}, {"largest": "The month table, 70%", "words": "One row above it", "can_do": "Change a day", "learns": "Pay follows hours"}],
            "chosen": "2, the table is the product",
            "parts": [{"answers": "Is overtime counted?", "shows": "One payslip", "stands": "Narrow, right"}],
            "phone": "One employee at a time"
        });
        let ds = validate(&json!({"swatches": ["#141414"], "content": "- Radius: 12px", "layout": layout})).unwrap();
        assert_eq!(
            ds.content,
            "- Radius: 12px\n\n## Layout\nThis person wonders: Is overtime counted?\nFirst screen 1: Headline | Centre | Scroll | Little\nFirst screen 2: The month table, 70% | One row above it | Change a day | Pay follows hours\nBuild: 2, the table is the product\nBelow: Is overtime counted? | One payslip | Narrow, right\nPhone: One employee at a time"
        );
        let plain = validate(&json!({"swatches": ["#141414"], "content": "ok", "layout": " Payslip left. "})).unwrap();
        assert_eq!(plain.content, "ok\n\n## Layout\nPayslip left.", "a layout sent as plain text is kept too");
        let long = validate(&json!({"swatches": ["#141414"], "content": "ok", "layout": "x".repeat(MAX_CONTENT_CHARS)}));
        assert!(long.is_err(), "the document stays within its size with the layout in it");
    }

    #[test]
    fn saving_hands_back_what_to_build_right_before_the_page_is_written() {
        let layout = json!({
            "first_screens": [{"largest": "Headline", "words": "Centre"}, {"largest": "The month table, 70%", "words": "One row above it"}],
            "chosen": "2 - the table is the product",
            "parts": [{"answers": "Is overtime counted?", "shows": "One payslip", "stands": "Narrow, right"}, {"shows": "The sign-up form", "stands": "Full width"}]
        });
        let said = what_to_build_now(&layout).unwrap();
        assert!(said.contains("The month table, 70% | One row above it") && !said.contains("Headline | Centre"), "{said}");
        assert!(said.contains("only these 2 parts") && said.contains("1. Is overtime counted? | One payslip | Narrow, right\n2. The sign-up form | Full width"), "{said}");
        assert!(what_to_build_now(&json!("Payslip left.")).is_none());
        assert!(what_to_build_now(&json!({"chosen": "the calm one", "first_screens": [{"largest": "A"}]})).is_none());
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

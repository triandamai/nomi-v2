use std::collections::{HashMap, HashSet};

use nomi_agent_core::design_directions::Direction;
use nomi_agent_core::mcp_ops::{named_design, McpOps, SORA_REFS};
use serde_json::{json, Value};
use sqlx::PgConnection;
use uuid::Uuid;

const SEARCH: &str = "search_refs";
const OPEN: &str = "open_ref";
const SEARCHES_FIRST: usize = 3;
const MOST_PER_DIRECTION: usize = 6;
const USEFUL_NOTES: &[&str] = &["Type: ", "Style: ", "Detail: ", "Way to build: ", "Character: ", "Take: ", "Skip: ", "Colours: "];

pub type Seen = HashMap<String, String>;

#[derive(sqlx::FromRow)]
struct Look {
    tool: String,
    answer: String,
    failed: bool,
}

pub fn schema() -> Value {
    json!({
        "type": "array",
        "maxItems": MOST_PER_DIRECTION,
        "description": "The designs from sora-refs this direction is drawn from. Two directions never share one.",
        "items": {
            "type": "object",
            "properties": {
                "id": {"type": "string", "description": "The id from search_refs"},
                "take": {"type": "string", "description": "The one principle you use from it"}
            },
            "required": ["id", "take"]
        }
    })
}

pub async fn seen_before_directions(conn: &mut PgConnection, session_id: Uuid, mcp: &dyn McpOps) -> Result<Seen, String> {
    if !mcp.has_references() {
        return Ok(Seen::new());
    }
    let looks = match looks_in(conn, session_id).await {
        Ok(looks) => looks,
        Err(e) => {
            tracing::warn!(%session_id, error = %e, "references: couldn't read what Sora looked at; letting the directions go ahead");
            return Ok(Seen::new());
        }
    };
    let searches = looks.iter().filter(|look| look.tool == SEARCH).count();
    if searches < SEARCHES_FIRST {
        return Err(format!(
            "look at references first: call {SEARCH} on {SORA_REFS} with use_connected_tool at least {SEARCHES_FIRST} times, each for a different look \
             ({searches} so far in this chat), then propose directions drawn from what you found"
        ));
    }
    Ok(notes_in(&looks))
}

async fn looks_in(conn: &mut PgConnection, session_id: Uuid) -> Result<Vec<Look>, sqlx::Error> {
    sqlx::query_as(
        "SELECT lower(trim(payload->'input'->>'tool')) AS tool, COALESCE(payload->>'result', '') AS answer, \
                COALESCE((payload->>'is_error')::boolean, false) AS failed \
         FROM agent_events \
         WHERE session_id = $1 AND event_type = 'ToolCalled' AND payload->>'tool_name' = 'use_connected_tool' \
           AND lower(trim(payload->'input'->>'server')) = $2 AND lower(trim(payload->'input'->>'tool')) IN ($3, $4) \
         ORDER BY created_at",
    )
    .bind(session_id)
    .bind(SORA_REFS)
    .bind(SEARCH)
    .bind(OPEN)
    .fetch_all(conn)
    .await
}

fn notes_in(looks: &[Look]) -> Seen {
    let answered = |tool: &'static str| looks.iter().filter(move |look| !look.failed && look.tool == tool);
    let found = answered(SEARCH).flat_map(|look| look.answer.split("\n\n"));
    let opened = answered(OPEN).map(|look| look.answer.as_str());
    found.chain(opened).filter_map(design_notes).collect()
}

fn design_notes(block: &str) -> Option<(String, String)> {
    let mut lines = block.trim().lines();
    let id = named_design(lines.next()?)?;
    let useful: Vec<&str> = lines.map(str::trim).filter(|line| USEFUL_NOTES.iter().any(|label| line.starts_with(label))).collect();
    Some((id.to_string(), useful.join("\n  ")))
}

pub fn moodboards(input: &Value, directions: &[Direction], seen: &Seen) -> Result<Vec<String>, String> {
    if seen.len() < directions.len() {
        return Ok(Vec::new());
    }
    let mut used = HashSet::new();
    directions
        .iter()
        .enumerate()
        .map(|(slot, direction)| moodboard(&input["directions"][slot]["references"], direction, seen, &mut used))
        .collect()
}

fn moodboard(picks: &Value, direction: &Direction, seen: &Seen, used: &mut HashSet<String>) -> Result<String, String> {
    let name = &direction.id;
    let picks = picks.as_array().filter(|picks| !picks.is_empty()).ok_or_else(|| format!("{name}: name the references it is drawn from, each with its id and what you take"))?;
    if picks.len() > MOST_PER_DIRECTION {
        return Err(format!("{name}: choose at most {MOST_PER_DIRECTION} references"));
    }
    let mut lines = Vec::with_capacity(picks.len());
    for pick in picks {
        let text = |field: &str| pick[field].as_str().map(str::trim).filter(|value| !value.is_empty());
        let id = text("id").ok_or_else(|| format!("{name}: a reference needs its id"))?;
        let take = text("take").ok_or_else(|| format!("{name}: say in take what you use from {id}"))?;
        let notes = seen.get(id).ok_or_else(|| format!("{name}: you haven't seen a design with the id {id} in this chat; use an id {SEARCH} gave you"))?;
        if !used.insert(id.to_string()) {
            return Err(format!("{name}: {id} is already used; every direction needs its own references"));
        }
        lines.push(format!("- Use: {take}\n  {notes}"));
    }
    tracing::info!(direction = %name, references = ?picks.iter().filter_map(|pick| pick["id"].as_str()).collect::<Vec<_>>(), "visual directions: drawn from references");
    Ok(format!("\n## References for this direction\nTake the principle, never the design: no copied layout, picture, logo or wording.\n{}\n", lines.join("\n")))
}

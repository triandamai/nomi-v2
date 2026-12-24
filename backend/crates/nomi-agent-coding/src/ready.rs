use serde_json::{json, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_agent_core::build::BuiltPage;
use nomi_agent_core::journey::{self, Moment};
use nomi_agent_core::sandbox_ops::SandboxOps;
use nomi_agent_core::{ContentBlock, ToolOutcome};
use nomi_llm::ToolDefinition;

use crate::runtime::tail;

pub const BUILD_READY_TOOL_NAME: &str = "build_ready";
const MOST_PAGES: usize = 24;
const MOST_LINES: usize = 12;
const CHECK_OUTPUT: usize = 1_500;

const APP_DOWN: &str = "Not yet: the app isn't running, so the person has nothing to open. Look at it with get_preview_url and ensure_dev_mode, fix what stops it, then call build_ready again. If you can't get it running, say what is broken in problems.";
const CHECK_FAILED: &str = "Not yet: the last check of these files failed. Fix it, then call build_ready again. If you can't fix it, say what is broken in problems.";

pub fn build_ready_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: BUILD_READY_TOOL_NAME.to_string(),
        description: "Show the person what they can open now. Call it once at the end of a build that made or added pages, when the app runs. Not for a small change to a page that was already there.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "pages": {
                    "type": "array",
                    "description": "Every page they can open, the most used first",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": { "type": "string", "description": "What the page is called in the app, in the person's language" },
                            "path": { "type": "string", "description": "Its address in the app, like /laporan" }
                        },
                        "required": ["name", "path"]
                    }
                },
                "left_out": { "type": "array", "items": { "type": "string" }, "description": "What they asked for that isn't in it yet, one short line each, in their language" },
                "problems": { "type": "array", "items": { "type": "string" }, "description": "What is in it but doesn't work yet, one short line each, in their language. Empty when everything works" }
            },
            "required": ["pages"]
        }),
    }
}

fn lines(input: &Value, field: &str) -> Vec<String> {
    let all = input.get(field).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::trim);
    all.filter(|line| !line.is_empty()).take(MOST_LINES).map(str::to_string).collect()
}

fn pages(input: &Value) -> Result<Vec<BuiltPage>, String> {
    let text = |page: &Value, field: &str| page.get(field).and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty()).map(str::to_string);
    let named = input.get("pages").and_then(Value::as_array).into_iter().flatten().filter_map(|page| {
        let path = text(page, "path")?;
        let path = if path.starts_with('/') { path } else { format!("/{path}") };
        Some(BuiltPage { name: text(page, "name")?, path })
    });
    let pages: Vec<BuiltPage> = named.take(MOST_PAGES).collect();
    if pages.is_empty() {
        return Err("pages needs at least one page the person can open, with its name and path".to_string());
    }
    Ok(pages)
}

#[derive(sqlx::FromRow)]
struct Standing {
    id: Uuid,
    version: i64,
    check_failed: bool,
    check_output: Option<String>,
    preview_up: bool,
    first: bool,
}

pub async fn build_ready(conn: &mut PgConnection, sandbox: &dyn SandboxOps, session_id: Uuid, user_id: Uuid, input: &Value) -> Result<ToolOutcome, String> {
    let pages = pages(input)?;
    let (left_out, problems) = (lines(input, "left_out"), lines(input, "problems"));
    let standing: Option<Standing> = sqlx::query_as(
        "SELECT p.id, p.version, (p.checked_version = p.files_version AND p.check_ok IS FALSE) IS TRUE AS check_failed, p.check_output, \
                EXISTS (SELECT 1 FROM project_sandboxes s WHERE s.project_id = p.id AND s.state = 'running' AND s.preview_url IS NOT NULL) AS preview_up, \
                NOT EXISTS (SELECT 1 FROM messages m WHERE m.session_id = p.session_id AND m.content_blocks @> '[{\"kind\": \"build_ready\"}]') AS first \
         FROM projects p WHERE p.session_id = $1 AND p.build_order = 'build_first' ORDER BY p.created_at DESC LIMIT 1",
    )
    .bind(session_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    let standing = standing.ok_or("this chat has no project to show")?;
    if problems.is_empty() {
        if sandbox.uses_sandbox(standing.id).await && !standing.preview_up {
            return Err(APP_DOWN.to_string());
        }
        if standing.check_failed {
            return Err(format!("{CHECK_FAILED}\n{}", tail(standing.check_output.as_deref().unwrap_or_default().trim_end(), CHECK_OUTPUT)));
        }
        sqlx::query("UPDATE projects SET status = 'ready' WHERE id = $1 AND status IN ('planning', 'building')").bind(standing.id).execute(&mut *conn).await.map_err(|e| e.to_string())?;
        journey::mark(conn, standing.id, Moment::FirstVersion).await;
    }
    let locale = nomi_agent_core::user_locale(conn, user_id).await;
    let names = pages.iter().map(|page| page.name.as_str()).collect::<Vec<_>>().join(", ");
    let display_text = locale.tf(if problems.is_empty() { "build.ready" } else { "build.ready_except" }, &[("pages", &names), ("problems", &problems.join(", "))]);
    let block = ContentBlock::BuildReady { version: standing.version, first: standing.first, pages, left_out, problems };
    Ok(ToolOutcome { display_text, block: Some(block), media: Vec::new() })
}

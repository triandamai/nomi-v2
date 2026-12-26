use std::time::Duration;

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_agent_core::app_check::{PageCheck, PageProblem, Viewport};
use nomi_agent_core::code_interactor::{AgentCodeInteractor, CodeContext};
use nomi_agent_core::journey::{self, page_address, Moment};
use nomi_agent_core::page_list::{self, WrittenPage};
use nomi_agent_core::prompts::{KODA_FIRST_LOOK, KODA_FIRST_LOOK_FINE, KODA_FIRST_LOOK_WRONG};
use nomi_agent_core::{Db, ToolContext, ToolOutcome};

use crate::files::parse_project_id;
use crate::ready::{LookedBy, Rounds};

const WRITES: [&str; 3] = ["write_file", "write_files", "edit_file"];
const MOST_LOOKS: i64 = 6;
const LONGEST_LOOK: Duration = Duration::from_secs(40);
const STILL_BEING_WRITTEN: [&str; 3] = ["Failed to resolve import", "Cannot find module", "Failed to load url"];

pub(crate) fn found_something_wrong(tool_name: &str, output: &str) -> bool {
    WRITES.contains(&tool_name) && output.contains(KODA_FIRST_LOOK_WRONG)
}

pub(crate) async fn after_write(interactor: &dyn AgentCodeInteractor, db: &mut Db, ctx: &ToolContext<'_>, name: &str, input: &Value, outcome: ToolOutcome) -> ToolOutcome {
    let Some(project_id) = WRITES.contains(&name).then(|| parse_project_id(input).ok()).flatten() else { return outcome };
    if let Err(why) = list_pages(db, ctx, project_id, input).await {
        tracing::warn!(%project_id, %why, "couldn't list the pages for the person");
    }
    match look(interactor, db, ctx, project_id).await {
        Ok(Some(seen)) => ToolOutcome { display_text: format!("{}\n\n{}", outcome.display_text, seen.display_text), media: seen.media, ..outcome },
        Ok(None) => outcome,
        Err(why) => {
            tracing::info!(%project_id, %why, "the first page wasn't opened early");
            outcome
        }
    }
}

async fn list_pages(db: &mut Db, ctx: &ToolContext<'_>, project_id: Uuid, input: &Value) -> Result<(), String> {
    let several = input.get("files").and_then(Value::as_array).into_iter().flatten();
    let text = |file: &Value, field: &str| file.get(field).and_then(Value::as_str).map(str::to_string);
    let pages = std::iter::once(input).chain(several).filter_map(|file| Some(WrittenPage { address: page_address(&text(file, "path")?)?, content: text(file, "content")? }));
    page_list::written(db.conn().await.map_err(|e| e.to_string())?, ctx, project_id, pages.collect()).await
}

async fn look(interactor: &dyn AgentCodeInteractor, db: &mut Db, ctx: &ToolContext<'_>, project_id: Uuid) -> Result<Option<ToolOutcome>, String> {
    let Some(path) = page_to_open(&mut **db.conn().await.map_err(|e| e.to_string())?, project_id).await.map_err(|e| e.to_string())? else { return Ok(None) };
    db.rest();
    let app = CodeContext::new(project_id, ctx.user_id);
    let both = async { tokio::try_join!(interactor.open_page(app, &path, Viewport::Phone), interactor.open_page(app, &path, Viewport::Desktop)) };
    let (phone, desktop) = tokio::time::timeout(LONGEST_LOOK, both).await.map_err(|_| "it took too long".to_string())??;
    if is_still_being_written(&phone) {
        return Ok(None);
    }
    let mut wrong: Vec<String> = Vec::new();
    for problem in phone.problems.iter().chain(&desktop.problems).map(|problem| problem.for_builder(&path)) {
        if !wrong.contains(&problem) {
            wrong.push(problem);
        }
    }
    let turn_job_id = db.turn_job_id();
    let conn = &mut **db.conn().await.map_err(|e| e.to_string())?;
    Rounds::of(conn, project_id, turn_job_id).await.map_err(|e| e.to_string())?.note(conn, LookedBy::Browser, &wrong, false).await.map_err(|e| e.to_string())?;
    if !phone.does_not_open() {
        journey::mark(conn, project_id, Moment::FirstSeen).await;
    }
    let said = if wrong.is_empty() { KODA_FIRST_LOOK_FINE.to_string() } else { format!("{KODA_FIRST_LOOK_WRONG}\n{}", wrong.iter().map(|problem| format!("- {problem}")).collect::<Vec<_>>().join("\n")) };
    let pictures = [(phone, Viewport::Phone), (desktop, Viewport::Desktop)].into_iter().filter_map(|(page, on)| page.as_media().map(|picture| nomi_agent_core::ToolMedia { name: format!("{path} {}", on.named()), ..picture }));
    Ok(Some(ToolOutcome::text(format!("{}\n{said}", KODA_FIRST_LOOK.replace("{path}", &path))).with_media(pictures.collect())))
}

fn is_still_being_written(page: &PageCheck) -> bool {
    page.problems.iter().any(|problem| matches!(problem, PageProblem::DoesNotOpen { why } if STILL_BEING_WRITTEN.iter().any(|words| why.contains(words))))
}

async fn page_to_open(conn: &mut PgConnection, project_id: Uuid) -> Result<Option<String>, sqlx::Error> {
    let written: Vec<String> = sqlx::query_scalar(
        "SELECT f.path FROM project_files f JOIN build_journeys j ON j.project_id = f.project_id \
         WHERE f.project_id = $1 AND j.first_page_at IS NOT NULL AND j.first_seen_at IS NULL AND j.first_version_at IS NULL \
           AND (SELECT count(*) FROM app_checks c WHERE c.project_id = f.project_id) < $2 \
         ORDER BY f.updated_at DESC, f.path",
    )
    .bind(project_id)
    .bind(MOST_LOOKS)
    .fetch_all(conn)
    .await?;
    Ok(written.iter().find_map(|file| journey::page_address(file)))
}

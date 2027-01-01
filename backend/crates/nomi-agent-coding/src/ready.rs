use std::time::Duration;

use serde_json::{json, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_agent_core::app_check::{page_path, AppCheck, PageProblem};
use nomi_agent_core::build::BuiltPage;
use nomi_agent_core::code_interactor::{AgentCodeInteractor, CodeContext};
use nomi_agent_core::crew::INSPECTOR_AGENT_TYPE;
use nomi_agent_core::design_library::DesignLibrary;
use nomi_agent_core::journey::{self, Moment};
use nomi_agent_core::page_list;
use nomi_agent_core::locale::Locale;
use nomi_agent_core::personal_crew;
use nomi_agent_core::sandbox_ops::SandboxOps;
use nomi_agent_core::{ContentBlock, Db, ToolContext, ToolOutcome};
use nomi_llm::ToolDefinition;
use nomi_storage::ProjectStore;

use crate::change_size::{latest_change, ChangeSize};
use crate::designs;
use crate::runtime::tail;
use crate::{pictures, scaffolds};
use crate::second_look::{self, Shown};
use crate::wide_parts;

pub const BUILD_READY_TOOL_NAME: &str = "build_ready";
const MOST_PAGES: usize = 24;
const MOST_LINES: usize = 12;
const CHECK_OUTPUT: usize = 1_500;
const MOST_ROUNDS: usize = 3;
const MOST_LOOKS_AT_A_FIRST_VERSION: usize = 2;

const APP_DOWN: &str = "Not yet: the app isn't running, so the person has nothing to open. Look at it with get_preview_url and ensure_dev_mode, fix what stops it, then call build_ready again. If you can't get it running, say what is broken in problems.";
const CHECK_FAILED: &str = "Not yet: the last check of these files failed. Fix it, then call build_ready again. If you can't fix it, say what is broken in problems.";
const LONGEST_WAIT_FOR_PICTURES: Duration = Duration::from_secs(60);
const EMPTY_FRONT_PAGE: &str = "Not yet: the app opens on /, and that is still the empty starter page, so that is all the person would see. Put the page they use most there, or send them on to it from there, then call build_ready again.";
const PAGES_NOT_RIGHT: &str = "Not yet: every page was opened on a phone and on a computer screen, its buttons were tried to the end without saving anything, the code was read, and this isn't right. Fix the cause of each with small edits, then call build_ready again. What doesn't work and you can't fix goes into problems, in the person's language.";
const PRODUCTS_WITHOUT_PICTURE: &str = "people choose products here and none of them shows a picture: {names}. Ask for them now with make_pictures, one of exactly each product, put each on its own tile, and keep the example list as long as there are pictures";
const PRODUCTS_LEFT_WITHOUT_PICTURE: &str = "{count} products show a picture and these don't: {names}. Take the ones you made up yourself out of the example list, also where it is already saved. For one the person named, ask for its picture with make_pictures. When none are left, its tile gets a large icon of what it is, never letters";
const IRIS_SAW: &str = "Not yet: the pages open, but Iris looked at them the way the person will and saw this. Fix what they really asked for, then call build_ready again. What you leave for later goes into left_out. Where she is wrong, go on as it is.";

pub fn build_ready_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: BUILD_READY_TOOL_NAME.to_string(),
        description: "Show the person what they can open now. Call it once at the end of a build that made or added pages, when the app runs. It opens every page on a phone and a computer screen first and tells you what is broken or badly placed. Not for a small change to a page that was already there.".to_string(),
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
                            "path": { "type": "string", "description": "Its address in the app, like /laporan" },
                            "private": { "type": "boolean", "description": "True when only someone signed in may see it, like a report or the list of orders. Before publishing, Nomi opens these without signing in and stops when it can see what is in them" }
                        },
                        "required": ["name", "path"]
                    }
                },
                "left_out": { "type": "array", "items": { "type": "string" }, "description": "What they asked for that isn't in it yet, one short line each, in their language" },
                "problems": { "type": "array", "items": { "type": "string" }, "description": "What is in it but doesn't work yet, one short line each, in their language. Empty when everything works" },
                "learned_from": { "type": "string", "description": "The letter of the design the look was built from, when Nomi gave you designs. The person never sees it" }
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
        Some(BuiltPage { name: text(page, "name")?, path: page_path(&path), private: page.get("private").and_then(Value::as_bool).unwrap_or(false) })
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

pub struct Gate<'a> {
    pub sandbox: &'a dyn SandboxOps,
    pub interactor: Option<&'a dyn AgentCodeInteractor>,
    pub storage: &'a ProjectStore,
    pub library: &'a dyn DesignLibrary,
}

async fn standing(conn: &mut PgConnection, session_id: Uuid) -> Result<Standing, String> {
    let standing: Option<Standing> = sqlx::query_as(
        "SELECT p.id, p.version, (p.checked_version = p.files_version AND p.check_ok IS FALSE) IS TRUE AS check_failed, p.check_output, \
                EXISTS (SELECT 1 FROM project_sandboxes s WHERE s.project_id = p.id AND s.state = 'running' AND s.preview_url IS NOT NULL) AS preview_up, \
                NOT EXISTS (SELECT 1 FROM messages m WHERE m.session_id = p.session_id AND m.content_blocks @> '[{\"kind\": \"build_ready\"}]') AS first \
         FROM projects p WHERE p.session_id = $1 AND p.build_order = 'build_first' ORDER BY p.created_at DESC LIMIT 1",
    )
    .bind(session_id)
    .fetch_optional(conn)
    .await
    .map_err(|e| e.to_string())?;
    standing.ok_or_else(|| "this chat has no project to show".to_string())
}

pub async fn build_ready(gate: &Gate<'_>, db: &mut Db, ctx: &ToolContext<'_>, input: &Value) -> Result<ToolOutcome, String> {
    let pages = pages(input)?;
    let (left_out, mut problems) = (lines(input, "left_out"), lines(input, "problems"));
    let conn = &mut **db.conn().await.map_err(|e| e.to_string())?;
    let standing = standing(conn, ctx.session_id).await?;
    if let Some(letter) = input.get("learned_from").and_then(Value::as_str) {
        designs::built_from(conn, standing.id, letter).await.map_err(|e| e.to_string())?;
    }
    if problems.is_empty() {
        if gate.sandbox.uses_sandbox(standing.id).await && !standing.preview_up {
            return Err(APP_DOWN.to_string());
        }
        if standing.check_failed {
            return Err(format!("{CHECK_FAILED}\n{}", tail(standing.check_output.as_deref().unwrap_or_default().trim_end(), CHECK_OUTPUT)));
        }
        if scaffolds::opens_on_the_starter(conn, gate.storage, standing.id).await? {
            return Err(EMPTY_FRONT_PAGE.to_string());
        }
        pictures::wait_for(db, standing.id, LONGEST_WAIT_FOR_PICTURES).await;
        problems = gate.look_over(db, ctx, &standing, &pages, &left_out).await?;
    }
    let conn = &mut **db.conn().await.map_err(|e| e.to_string())?;
    if problems.is_empty() {
        sqlx::query("UPDATE projects SET status = 'ready' WHERE id = $1 AND status IN ('planning', 'building')").bind(standing.id).execute(&mut *conn).await.map_err(|e| e.to_string())?;
        journey::mark(conn, standing.id, Moment::FirstVersion).await;
    }
    if let Err(why) = page_list::finished(conn, ctx, pages.iter().map(|page| (page.path.as_str(), page.name.as_str()))).await {
        tracing::warn!(project_id = %standing.id, %why, "couldn't tick the pages in the person's list");
    }
    let locale = nomi_agent_core::chat_locale(conn, ctx.user_id, ctx.session_id).await;
    let names = pages.iter().map(|page| page.name.as_str()).collect::<Vec<_>>().join(", ");
    let display_text = locale.tf(if problems.is_empty() { "build.ready" } else { "build.ready_except" }, &[("pages", &names), ("problems", &problems.join(", "))]);
    let block = ContentBlock::BuildReady { version: standing.version, first: standing.first, pages, left_out, problems };
    Ok(ToolOutcome { display_text, block: Some(block), media: Vec::new() })
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum LookedBy {
    Browser,
    Inspector,
}

impl LookedBy {
    fn name(self) -> &'static str {
        match self {
            LookedBy::Browser => "browser",
            LookedBy::Inspector => INSPECTOR_AGENT_TYPE,
        }
    }
}

fn same_problem(one: &str, other: &str) -> bool {
    let without_numbers = |problem: &str| problem.replace(|letter: char| letter.is_ascii_digit(), "");
    without_numbers(one) == without_numbers(other)
}

pub(crate) struct Rounds {
    project_id: Uuid,
    turn_job_id: Option<Uuid>,
    repairs_asked: usize,
    already_said: Vec<String>,
    inspector_looks: Vec<Vec<String>>,
}

impl Rounds {
    pub(crate) async fn of(conn: &mut PgConnection, project_id: Uuid, turn_job_id: Option<Uuid>) -> Result<Self, sqlx::Error> {
        let looks: Vec<(String, Vec<String>, bool)> =
            sqlx::query_as("SELECT looked_by, problems, sent_back FROM app_checks WHERE project_id = $1 AND turn_job_id IS NOT DISTINCT FROM $2 ORDER BY created_at").bind(project_id).bind(turn_job_id).fetch_all(conn).await?;
        let (by_the_inspector, by_the_browser): (Vec<_>, Vec<_>) = looks.into_iter().partition(|(looked_by, _, _)| looked_by == LookedBy::Inspector.name());
        let repairs: Vec<Vec<String>> = by_the_browser.into_iter().filter(|(_, _, sent_back)| *sent_back).map(|(_, problems, _)| problems).collect();
        Ok(Self { project_id, turn_job_id, repairs_asked: repairs.len(), already_said: repairs.concat(), inspector_looks: by_the_inspector.into_iter().map(|(_, problems, _)| problems).collect() })
    }

    fn sends_back(&self, found: &[String], works: bool) -> bool {
        self.repairs_asked < MOST_ROUNDS && found.iter().any(|problem| !works || !self.already_said.iter().any(|said| same_problem(said, problem)))
    }

    fn inspector_may_look(&self, first_version: bool) -> bool {
        match self.inspector_looks.last() {
            None => true,
            Some(said) => first_version && !said.is_empty() && self.inspector_looks.len() < MOST_LOOKS_AT_A_FIRST_VERSION,
        }
    }

    pub(crate) async fn note(&self, conn: &mut PgConnection, looked_by: LookedBy, problems: &[String], sent_back: bool) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO app_checks (project_id, turn_job_id, looked_by, problems, sent_back) VALUES ($1, $2, $3, $4, $5)")
            .bind(self.project_id)
            .bind(self.turn_job_id)
            .bind(looked_by.name())
            .bind(problems)
            .bind(sent_back)
            .execute(conn)
            .await
            .map(|_| ())
    }
}

fn listed(intro: &str, problems: &[String]) -> String {
    format!("{intro}\n{}", problems.iter().map(|problem| format!("- {problem}")).collect::<Vec<_>>().join("\n"))
}

fn each_once<'a>(problems: Vec<(&'a str, &'a PageProblem)>) -> Vec<(&'a str, &'a PageProblem)> {
    let mut said: Vec<&PageProblem> = Vec::new();
    problems
        .into_iter()
        .filter(|(_, problem)| {
            let new = !said.contains(problem);
            said.push(problem);
            new
        })
        .collect()
}

fn named_for_the_person(app: &AppCheck, pages: &[BuiltPage], locale: Locale) -> Vec<String> {
    let mut named: Vec<String> = Vec::new();
    for page in &app.pages {
        let called = pages.iter().find(|built| built.path == page.path).map(|built| built.name.as_str()).or(Some(page.title.as_str()).filter(|title| !title.is_empty())).unwrap_or(&page.path);
        for problem in page.problems.iter().filter_map(|problem| problem.for_person(called, locale)) {
            if !named.contains(&problem) {
                named.push(problem);
            }
        }
    }
    named.truncate(MOST_LINES);
    named
}

async fn products_without_picture(conn: &mut PgConnection, ctx: &ToolContext<'_>, standing: &Standing, app: &AppCheck) -> Result<Option<String>, sqlx::Error> {
    let Some(page) = app.pages.iter().find(|page| standing.first && !page.products_without_picture.is_empty()) else { return Ok(None) };
    let names = page.products_without_picture.join(", ");
    if page.products_with_picture > 0 {
        let said = PRODUCTS_LEFT_WITHOUT_PICTURE.replace("{count}", &page.products_with_picture.to_string()).replace("{names}", &names);
        return Ok(Some(format!("{}: {said}", page.path)));
    }
    let may_be_asked_for = pictures::could_still_be_asked_for(conn, standing.id, ctx.session_id, ctx.user_id).await?;
    Ok(may_be_asked_for.then(|| format!("{}: {}", page.path, PRODUCTS_WITHOUT_PICTURE.replace("{names}", &names))))
}

impl Gate<'_> {
    async fn look_over(&self, db: &mut Db, ctx: &ToolContext<'_>, standing: &Standing, pages: &[BuiltPage], left_out: &[String]) -> Result<Vec<String>, String> {
        let Some(interactor) = self.interactor else { return Ok(Vec::new()) };
        db.rest();
        let paths: Vec<String> = pages.iter().map(|page| page.path.clone()).collect();
        let app = match interactor.check_app(CodeContext::new(standing.id, ctx.user_id), &paths).await {
            Ok(app) => app,
            Err(why) => {
                tracing::info!(project_id = %standing.id, %why, "an app's pages weren't checked");
                return Ok(Vec::new());
            }
        };
        let turn_job_id = db.turn_job_id();
        let conn = &mut **db.conn().await.map_err(|e| e.to_string())?;
        let rounds = Rounds::of(conn, standing.id, turn_job_id).await.map_err(|e| e.to_string())?;
        let (layout, broken): (Vec<_>, Vec<_>) = app.problems().partition(|(_, problem)| problem.is_layout());
        let works = broken.is_empty();
        let once_in_use = wide_parts::in_app(conn, self.storage, standing.id).await.map_err(|e| e.to_string())?;
        let without_picture = products_without_picture(conn, ctx, standing, &app).await.map_err(|e| e.to_string())?;
        let in_the_code = app.code_mistakes.iter().take(MOST_LINES).map(|mistake| format!("In the code, {mistake}"));
        let on_the_pages = |problems: Vec<(&str, &PageProblem)>| problems.into_iter().map(|(path, problem)| problem.for_builder(path)).take(MOST_LINES).collect::<Vec<_>>();
        let found: Vec<String> = on_the_pages(broken).into_iter().chain(without_picture).chain(in_the_code).chain(on_the_pages(each_once(layout))).chain(once_in_use.into_iter().take(MOST_LINES)).collect();
        let sent_back = rounds.sends_back(&found, works);
        rounds.note(conn, LookedBy::Browser, &found, sent_back).await.map_err(|e| e.to_string())?;
        if sent_back {
            return Err(listed(PAGES_NOT_RIGHT, &found));
        }
        if !works {
            return Ok(named_for_the_person(&app, pages, nomi_agent_core::chat_locale(conn, ctx.user_id, ctx.session_id).await));
        }
        let seen = self.iris_looks(db, ctx, standing, &rounds, left_out, &app).await.map_err(|e| e.to_string())?;
        if seen.is_empty() { Ok(Vec::new()) } else { Err(listed(IRIS_SAW, &seen)) }
    }

    async fn iris_looks(&self, db: &mut Db, ctx: &ToolContext<'_>, standing: &Standing, rounds: &Rounds, left_out: &[String], app: &AppCheck) -> Result<Vec<String>, sqlx::Error> {
        let Some(provider) = ctx.provider.filter(|_| rounds.inspector_may_look(standing.first)) else { return Ok(Vec::new()) };
        let conn = &mut **db.conn().await?;
        let worth_a_look = standing.first || latest_change(conn, self.storage, standing.id).await? == ChangeSize::Large;
        if !worth_a_look || !personal_crew::is_enabled(conn, ctx.user_id, INSPECTOR_AGENT_TYPE).await {
            return Ok(Vec::new());
        }
        let asked = nomi_agent_core::what_was_asked::what_was_asked(conn, ctx.session_id).await?;
        let design_system = nomi_agent_core::design_system::load(conn, ctx.session_id)
            .await
            .ok()
            .flatten()
            .map(|ds| nomi_agent_core::design_system::format_for_prompt(&ds));
        let taste_analysis = nomi_agent_core::taste_analysis::load(conn, ctx.session_id)
            .await
            .ok()
            .flatten()
            .map(|t| nomi_agent_core::taste_analysis::format_for_prompt(&t));
        let design_feedback = nomi_agent_core::session_feedback::load(conn, ctx.session_id)
            .await
            .ok()
            .flatten()
            .map(|fb| nomi_agent_core::session_feedback::format_for_prompt(&fb));
        let has_approved_design = nomi_agent_core::design_handoff::for_builder(conn, ctx.session_id, ctx.user_id).await.is_some();
        let style = nomi_agent_core::what_was_asked::named_style(conn, ctx.session_id).await;
        let round = (rounds.inspector_looks.len() + 1) as u32;
        db.rest();
        let said_before = rounds.inspector_looks.last().map(Vec::as_slice).unwrap_or_default();
        let result = second_look::look_detailed(
            provider,
            &Shown {
                asked: &asked,
                left_out,
                said_before,
                app,
                design_system: design_system.as_deref(),
                taste_analysis: taste_analysis.as_deref(),
                design_feedback: design_feedback.as_deref(),
                has_approved_design,
                style,
                round,
            },
        )
        .await;
        let conn = &mut **db.conn().await?;
        if let Some(verdict) = &result.verdict {
            if let Err(why) = nomi_agent_core::design_critic::save_review(conn, ctx.session_id, Some(standing.id), crate::CODING_AGENT_TYPE, verdict).await {
                tracing::warn!(project_id = %standing.id, %why, "couldn't save design critic review");
            }
        }
        rounds.note(conn, LookedBy::Inspector, &result.findings, !result.findings.is_empty()).await?;
        Ok(result.findings)
    }
}

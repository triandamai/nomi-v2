use std::collections::HashSet;

use serde_json::{json, Value};
use sqlx::types::Json;
use sqlx::{Acquire, PgConnection};
use uuid::Uuid;

use crate::locale::Locale;
use nomi_llm::ToolDefinition;
use nomi_realtime::{MqttPublisher, StreamEnvelope};

use crate::build::{PageStatus, PlanExisting, PlanLook, PlanPage, PlanParts};
use crate::content_block::ContentBlock;
use crate::prompts::WRITE_PLAN_IN_PARTS;

pub const PLAN_FILE: &str = "nomi/plan.md";
const MOST_PAGES: usize = 20;
const MOST_LINES: usize = 20;
const MOST_COLORS: usize = 6;
const LONGEST_NAME: usize = 80;
const LONGEST_LINE: usize = 300;
const LONGEST_TEXT: usize = 1500;

pub fn write_plan_tool_definition() -> ToolDefinition {
    let text = |description: &str| json!({ "type": "string", "description": description });
    let lines = |description: &str| json!({ "type": "array", "items": { "type": "string" }, "description": description });
    ToolDefinition {
        name: crate::engine::WRITE_PLAN_TOOL_NAME.to_string(),
        description: WRITE_PLAN_IN_PARTS.to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "title": text("The app's name, as you suggest it"),
                "parts": {
                    "type": "object",
                    "properties": {
                        "purpose": text("One sentence: what it is for, and for whom"),
                        "pages": {
                            "type": "array",
                            "maxItems": MOST_PAGES,
                            "items": {
                                "type": "object",
                                "properties": {
                                    "id": text("The page's id from the current plan, for a page that stays; leave out for a new one"),
                                    "name": text("What the page is called"),
                                    "detail": text("One short line, only when the name doesn't say it")
                                },
                                "required": ["name"]
                            }
                        },
                        "data": text("What is saved, and who can see it"),
                        "look": {
                            "type": "object",
                            "properties": {
                                "summary": text("The feeling, in a few words"),
                                "colors": lines("Two or three colours as hex, the main one first"),
                                "font": text("One Google font")
                            },
                            "required": ["summary"]
                        },
                        "not_included": lines("What they might expect and won't get yet"),
                        "assumed": lines("What you chose for them"),
                        "technical": text("One or two lines for people who want to know how it is made"),
                        "existing": {
                            "type": "object",
                            "description": "Only for an app that already exists",
                            "properties": {
                                "changes": lines("What becomes different"),
                                "stays": lines("What stays as it is"),
                                "data": text("What happens to the data already saved")
                            }
                        }
                    },
                    "required": ["purpose", "pages", "data", "assumed"]
                }
            },
            "required": ["title", "parts"]
        }),
    }
}

fn line(text: &str, most: usize, what: &str) -> Result<String, String> {
    let text = text.trim();
    match text.chars().count() > most {
        true => Err(format!("{what} is too long: at most {most} characters")),
        false => Ok(text.to_string()),
    }
}

fn lines(list: Vec<String>, what: &str) -> Result<Vec<String>, String> {
    let kept = list.iter().map(|one| line(one, LONGEST_LINE, what)).collect::<Result<Vec<_>, _>>()?;
    let kept: Vec<String> = kept.into_iter().filter(|one| !one.is_empty()).collect();
    match kept.len() > MOST_LINES {
        true => Err(format!("{what} has too many lines: at most {MOST_LINES}")),
        false => Ok(kept),
    }
}

fn some_line(text: Option<String>, most: usize, what: &str) -> Result<Option<String>, String> {
    line(&text.unwrap_or_default(), most, what).map(|text| Some(text).filter(|text| !text.is_empty()))
}

fn is_a_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|hex| matches!(hex.len(), 3 | 6) && hex.chars().all(|c| c.is_ascii_hexdigit()))
}

fn settle_look(look: PlanLook) -> Result<Option<PlanLook>, String> {
    let colors = look.colors.iter().map(|c| c.trim().to_string()).filter(|c| is_a_color(c)).take(MOST_COLORS).collect();
    let look = PlanLook { summary: line(&look.summary, LONGEST_LINE, "look.summary")?, colors, font: some_line(look.font, LONGEST_NAME, "look.font")? };
    Ok(Some(look).filter(|look| *look != PlanLook::default()))
}

fn settle_existing(existing: PlanExisting) -> Result<Option<PlanExisting>, String> {
    let existing = PlanExisting {
        changes: lines(existing.changes, "existing.changes")?,
        stays: lines(existing.stays, "existing.stays")?,
        data: line(&existing.data, LONGEST_TEXT, "existing.data")?,
    };
    Ok(Some(existing).filter(|existing| *existing != PlanExisting::default()))
}

fn settle_pages(pages: Vec<PlanPage>, before: &[PlanPage]) -> Result<Vec<PlanPage>, String> {
    let mut wanted = Vec::new();
    for page in pages {
        let name = line(&page.name, LONGEST_NAME, "a page's name")?;
        if !name.is_empty() {
            wanted.push((page.id.trim().to_string(), name, some_line(page.detail, LONGEST_LINE, "a page's detail")?));
        }
    }
    if wanted.len() > MOST_PAGES {
        return Err(format!("a plan has at most {MOST_PAGES} pages"));
    }
    let mut taken: HashSet<&str> = HashSet::new();
    let mut known: Vec<Option<&PlanPage>> = wanted.iter().map(|(id, _, _)| before.iter().find(|old| old.id == *id).filter(|old| taken.insert(old.id.as_str()))).collect();
    for (index, (_, name, _)) in wanted.iter().enumerate() {
        if known[index].is_none() {
            known[index] = before.iter().find(|old| old.name.eq_ignore_ascii_case(name) && !taken.contains(old.id.as_str())).filter(|old| taken.insert(old.id.as_str()));
        }
    }
    let number = |page: &PlanPage| page.id.strip_prefix('p').and_then(|n| n.parse::<usize>().ok());
    let mut newest = before.iter().filter_map(number).max().unwrap_or(0);
    Ok(wanted
        .into_iter()
        .zip(known)
        .map(|((_, name, detail), old)| match old {
            Some(old) if old.name == name && old.detail == detail => old.clone(),
            Some(old) => PlanPage { id: old.id.clone(), name, detail, ..PlanPage::default() },
            None => {
                newest += 1;
                PlanPage { id: format!("p{newest}"), name, detail, ..PlanPage::default() }
            }
        })
        .collect())
}

pub fn settle(wanted: PlanParts, before: Option<&PlanParts>) -> Result<PlanParts, String> {
    let settled = PlanParts {
        purpose: line(&wanted.purpose, LONGEST_LINE, "purpose")?,
        pages: settle_pages(wanted.pages, before.map_or(&[], |parts| &parts.pages))?,
        data: line(&wanted.data, LONGEST_TEXT, "data")?,
        look: wanted.look.map(settle_look).transpose()?.flatten(),
        not_included: lines(wanted.not_included, "not_included")?,
        assumed: lines(wanted.assumed, "assumed")?,
        technical: line(&wanted.technical, LONGEST_TEXT, "technical")?,
        existing: wanted.existing.map(settle_existing).transpose()?.flatten(),
    };
    let changes_something = settled.existing.as_ref().is_some_and(|existing| !existing.changes.is_empty());
    match settled.pages.is_empty() && !changes_something {
        true => Err("a plan needs at least one page, or what changes in the app".to_string()),
        false => Ok(settled),
    }
}

fn settle_title(title: &str) -> Result<String, String> {
    let title = line(title, LONGEST_NAME, "title")?;
    match title.is_empty() {
        true => Err("title is required".to_string()),
        false => Ok(title),
    }
}

fn page_line(page: &PlanPage, locale: Locale) -> String {
    let said = match &page.detail {
        Some(detail) => format!("{}: {detail}", page.name),
        None => page.name.clone(),
    };
    match page.status {
        PageStatus::Done => format!("- [x] {said}"),
        PageStatus::LeftOut => format!("- {}", locale.tf("plan.left_out", &[("page", &page.name), ("why", page.why.as_deref().unwrap_or_default())])),
        PageStatus::Todo | PageStatus::Building => format!("- [ ] {said}"),
    }
}

pub fn as_text(title: &str, parts: &PlanParts, locale: Locale) -> String {
    let list = |lines: &[String]| lines.iter().map(|one| format!("- {one}")).collect::<Vec<_>>().join("\n");
    let look = parts.look.as_ref().map(|look| {
        let colors = look.colors.join(", ");
        [look.summary.as_str(), colors.as_str(), look.font.as_deref().unwrap_or_default()].into_iter().filter(|one| !one.is_empty()).map(|one| format!("- {one}")).collect::<Vec<_>>().join("\n")
    });
    let existing = parts.existing.clone().unwrap_or_default();
    let sections = [
        ("plan.changes", list(&existing.changes)),
        ("plan.stays", list(&existing.stays)),
        ("plan.existing_data", existing.data),
        ("plan.pages", parts.pages.iter().map(|page| page_line(page, locale)).collect::<Vec<_>>().join("\n")),
        ("plan.data", parts.data.clone()),
        ("plan.look", look.unwrap_or_default()),
        ("plan.not_included", list(&parts.not_included)),
        ("plan.assumed", list(&parts.assumed)),
        ("plan.technical", parts.technical.clone()),
    ];
    let mut text = format!("# {title}\n");
    if !parts.purpose.is_empty() {
        text.push_str(&format!("\n{}\n", parts.purpose));
    }
    for (heading, body) in sections.into_iter().filter(|(_, body)| !body.is_empty()) {
        text.push_str(&format!("\n## {}\n\n{body}\n", locale.t(heading)));
    }
    text
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct CurrentPlan {
    pub id: Uuid,
    pub agent_session_id: Uuid,
    pub title: String,
    pub version: i32,
    #[sqlx(json)]
    pub parts: PlanParts,
    pub build_job_id: Option<Uuid>,
}

impl CurrentPlan {
    fn card(&self) -> ContentBlock {
        let started = self.build_job_id.is_some();
        ContentBlock::Plan { plan_id: self.id, agent_session_id: self.agent_session_id, title: self.title.clone(), version: self.version, parts: Some(self.parts.clone()), started }
    }

    pub fn as_json(&self) -> String {
        json!({ "title": self.title, "version": self.version, "parts": self.parts }).to_string()
    }
}

fn message_text(title: &str, content: &str) -> String {
    format!("📋 {title}\n\n{content}")
}

pub async fn current(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<CurrentPlan>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, agent_session_id, title, version, parts, build_job_id FROM agent_plans \
         WHERE session_id = $1 AND parts IS NOT NULL ORDER BY created_at DESC, version DESC LIMIT 1",
    )
    .bind(session_id)
    .fetch_optional(conn)
    .await
}

pub async fn hold(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<CurrentPlan>, sqlx::Error> {
    sqlx::query("SELECT 1 FROM sessions WHERE id = $1 FOR NO KEY UPDATE").bind(session_id).execute(&mut *conn).await?;
    current(conn, session_id).await
}

struct NewVersion {
    session_id: Uuid,
    agent_session_id: Uuid,
    user_id: Uuid,
    title: String,
    parts: PlanParts,
}

async fn add_version(conn: &mut PgConnection, new: NewVersion, locale: Locale) -> Result<(CurrentPlan, String), sqlx::Error> {
    let content = as_text(&new.title, &new.parts, locale);
    let plan = sqlx::query_as(
        "INSERT INTO agent_plans (session_id, agent_session_id, user_id, title, content, parts, version, created_at) \
         SELECT $1, $2, $3, $4, $5, $6, COALESCE(max(version), 0) + 1, clock_timestamp() FROM agent_plans \
         WHERE agent_session_id = $2 OR (session_id = $1 AND parts IS NOT NULL) \
         RETURNING id, agent_session_id, title, version, parts, build_job_id",
    )
    .bind(new.session_id)
    .bind(new.agent_session_id)
    .bind(new.user_id)
    .bind(&new.title)
    .bind(&content)
    .bind(Json(&new.parts))
    .fetch_one(conn)
    .await?;
    Ok((plan, content))
}

pub(crate) struct Author<'a> {
    pub session_id: Uuid,
    pub agent_session_id: Uuid,
    pub user_id: Uuid,
    pub name: &'a str,
    pub locale: Locale,
}

fn wanted_plan(input: &Value) -> Result<(String, PlanParts), String> {
    let title = settle_title(input.get("title").and_then(Value::as_str).unwrap_or_default())?;
    let parts = input.get("parts").filter(|parts| parts.is_object()).ok_or("the plan goes in `parts`: purpose, pages, data, look, not_included, assumed, technical")?;
    let parts: PlanParts = serde_json::from_value(parts.clone()).map_err(|e| format!("`parts` can't be read: {e}"))?;
    match parts.purpose.trim().is_empty() {
        true => Err("`parts` needs its purpose: one sentence on what the app is for".to_string()),
        false => Ok((title, parts)),
    }
}

pub(crate) async fn write(conn: &mut PgConnection, mqtt: Option<&MqttPublisher>, author: &Author<'_>, input: &Value) -> Result<String, String> {
    let (title, parts) = wanted_plan(input)?;
    let failed = |e: sqlx::Error| e.to_string();
    let mut tx = conn.begin().await.map_err(failed)?;
    let before = hold(&mut tx, author.session_id).await.map_err(failed)?;
    let parts = settle(parts, before.as_ref().map(|plan| &plan.parts))?;
    let new = NewVersion { session_id: author.session_id, agent_session_id: author.agent_session_id, user_id: author.user_id, title, parts };
    let (plan, content) = add_version(&mut tx, new, author.locale).await.map_err(failed)?;
    let message_id: Uuid = sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, content, content_blocks, agent_display_name) VALUES ($1, NULL, $2, $3, $4) RETURNING id",
    )
    .bind(author.session_id)
    .bind(message_text(&plan.title, &content))
    .bind(Json([plan.card()]))
    .bind(author.name)
    .fetch_one(&mut *tx)
    .await
    .map_err(failed)?;
    tx.commit().await.map_err(failed)?;
    if let Some(publisher) = mqtt {
        let _ = publisher.publish(author.session_id, &StreamEnvelope::MessageCreated { message_id }).await;
    }
    Ok(format!("plan v{} saved", plan.version))
}

#[derive(Debug)]
pub enum Refused {
    NoPlan,
    OldVersion,
    NotAPlan(String),
    Failed(sqlx::Error),
}

impl From<sqlx::Error> for Refused {
    fn from(e: sqlx::Error) -> Self {
        Self::Failed(e)
    }
}

pub async fn hold_version(conn: &mut PgConnection, session_id: Uuid, version: i32) -> Result<CurrentPlan, Refused> {
    let plan = hold(conn, session_id).await?.ok_or(Refused::NoPlan)?;
    match plan.version == version {
        true => Ok(plan),
        false => Err(Refused::OldVersion),
    }
}

pub struct Edit {
    pub session_id: Uuid,
    pub user_id: Uuid,
    pub version: i32,
    pub title: String,
    pub parts: PlanParts,
    pub locale: Locale,
}

pub async fn edit(conn: &mut PgConnection, edit: Edit) -> Result<Option<Uuid>, Refused> {
    let title = settle_title(&edit.title).map_err(Refused::NotAPlan)?;
    let mut tx = conn.begin().await?;
    let before = hold_version(&mut tx, edit.session_id, edit.version).await?;
    let parts = settle(edit.parts, Some(&before.parts)).map_err(Refused::NotAPlan)?;
    let new = NewVersion { session_id: edit.session_id, agent_session_id: before.agent_session_id, user_id: edit.user_id, title, parts };
    let (plan, content) = add_version(&mut tx, new, edit.locale).await?;
    let message_id = redraw(&mut tx, edit.session_id, before.id, &plan, &content).await?;
    tx.commit().await?;
    Ok(message_id)
}

async fn redraw(conn: &mut PgConnection, session_id: Uuid, shown: Uuid, plan: &CurrentPlan, content: &str) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE messages SET content = $3, content_blocks = $4 \
         WHERE session_id = $1 AND content_blocks->0->>'kind' = 'plan' AND content_blocks->0->>'plan_id' = $2 RETURNING id",
    )
    .bind(session_id)
    .bind(shown.to_string())
    .bind(message_text(&plan.title, content))
    .bind(Json([plan.card()]))
    .fetch_optional(conn)
    .await
}

pub async fn started_by(conn: &mut PgConnection, session_id: Uuid, mut plan: CurrentPlan, job_id: Option<Uuid>) -> Result<Option<Uuid>, sqlx::Error> {
    plan.build_job_id = job_id;
    sqlx::query("UPDATE agent_plans SET build_job_id = $2 WHERE id = $1").bind(plan.id).bind(job_id).execute(&mut *conn).await?;
    sqlx::query_scalar(
        "UPDATE messages SET content_blocks = $3 \
         WHERE session_id = $1 AND content_blocks->0->>'kind' = 'plan' AND content_blocks->0->>'plan_id' = $2 RETURNING id",
    )
    .bind(session_id)
    .bind(plan.id.to_string())
    .bind(Json([plan.card()]))
    .fetch_optional(conn)
    .await
}

pub async fn yes_taken_back(conn: &mut PgConnection, session_id: Uuid, job_id: Uuid) -> Result<Option<Uuid>, sqlx::Error> {
    match hold(conn, session_id).await? {
        Some(plan) if plan.build_job_id == Some(job_id) => started_by(conn, session_id, plan, None).await,
        _ => Ok(None),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub page_id: String,
    pub status: PageStatus,
    pub why: Option<String>,
}

pub(crate) fn with_addresses(mut tool: ToolDefinition) -> ToolDefinition {
    tool.input_schema["properties"]["items"]["items"]["properties"]["path"] =
        json!({ "type": "string", "description": "When the step is a page of the app: its address in it, such as /menu. The person opens the page from the list" });
    tool
}

pub(crate) fn with_pages(mut tool: ToolDefinition) -> ToolDefinition {
    tool.input_schema["properties"]["items"]["items"]["properties"]["page_id"] =
        json!({ "type": "string", "description": "The plan page this step builds, by its id (p1). The page is ticked in the plan with it" });
    tool.input_schema["properties"]["left_out"] = json!({
        "type": "array",
        "description": "Pages of the plan you won't build now, each with the reason in plain words for the person",
        "items": {
            "type": "object",
            "properties": { "page_id": { "type": "string" }, "why": { "type": "string" } },
            "required": ["page_id", "why"]
        }
    });
    tool
}

pub(crate) fn marks(input: &Value) -> Result<Vec<Mark>, String> {
    let said = |value: &Value, field: &str| value.get(field).and_then(Value::as_str).map(str::trim).unwrap_or_default().to_string();
    let mut marks: Vec<Mark> = Vec::new();
    for item in input.get("items").and_then(Value::as_array).into_iter().flatten() {
        let page_id = said(item, "page_id");
        if page_id.is_empty() {
            continue;
        }
        let status = match said(item, "status").as_str() {
            "in_progress" => PageStatus::Building,
            "done" => PageStatus::Done,
            _ => PageStatus::Todo,
        };
        match marks.iter_mut().find(|mark| mark.page_id == page_id) {
            Some(mark) if mark.status != status => mark.status = PageStatus::Building,
            Some(_) => {}
            None => marks.push(Mark { page_id, status, why: None }),
        }
    }
    marks.retain(|mark| mark.status != PageStatus::Todo);
    for page in input.get("left_out").and_then(Value::as_array).into_iter().flatten() {
        let (page_id, why) = (said(page, "page_id"), line(&said(page, "why"), LONGEST_LINE, "why")?);
        if why.is_empty() {
            return Err(format!("say why you leave {page_id} out: `why` is what the person reads next to it"));
        }
        marks.retain(|mark| mark.page_id != page_id);
        marks.push(Mark { page_id, status: PageStatus::LeftOut, why: Some(why) });
    }
    Ok(marks)
}

pub async fn mark_pages(conn: &mut PgConnection, mqtt: Option<&MqttPublisher>, session_id: Uuid, marks: &[Mark], locale: Locale) -> Result<(), String> {
    if marks.is_empty() {
        return Ok(());
    }
    let failed = |e: sqlx::Error| e.to_string();
    let mut tx = conn.begin().await.map_err(failed)?;
    let Some(mut plan) = hold(&mut tx, session_id).await.map_err(failed)? else { return Ok(()) };
    let before = plan.parts.clone();
    for mark in marks {
        let Some(page) = plan.parts.pages.iter_mut().find(|page| page.id == mark.page_id) else {
            let ids: Vec<String> = before.pages.iter().map(|page| format!("{} ({})", page.id, page.name)).collect();
            return Err(format!("the plan has no page {}. Its pages: {}", mark.page_id, ids.join(", ")));
        };
        (page.status, page.why) = (mark.status, mark.why.clone());
    }
    if plan.parts == before {
        return Ok(());
    }
    let content = as_text(&plan.title, &plan.parts, locale);
    sqlx::query("UPDATE agent_plans SET parts = $2, content = $3 WHERE id = $1").bind(plan.id).bind(Json(&plan.parts)).bind(&content).execute(&mut *tx).await.map_err(failed)?;
    let message_id = redraw(&mut tx, session_id, plan.id, &plan, &content).await.map_err(failed)?;
    tx.commit().await.map_err(failed)?;
    if let (Some(publisher), Some(message_id)) = (mqtt, message_id) {
        let _ = publisher.publish(session_id, &StreamEnvelope::MessageUpdated { message_id }).await;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(id: &str, name: &str) -> PlanPage {
        PlanPage { id: id.into(), name: name.into(), ..PlanPage::default() }
    }

    fn with(pages: Vec<PlanPage>) -> PlanParts {
        PlanParts { purpose: "Mencatat pesanan".into(), pages, ..PlanParts::default() }
    }

    #[test]
    fn a_page_keeps_its_id_and_its_tick_until_its_words_change() {
        let done = PlanPage { status: PageStatus::Done, ..page("p1", "Menu") };
        let left_out = PlanPage { status: PageStatus::LeftOut, why: Some("Butuh data".into()), ..page("p2", "Stok") };
        let before = with(vec![done.clone(), left_out]);
        let after = settle(with(vec![page("p2", "Stok bahan"), page("", " Laporan "), page("p1", "Menu"), page("", "")]), Some(&before)).unwrap();
        assert_eq!(after.pages, vec![page("p2", "Stok bahan"), page("p3", "Laporan"), done]);
    }

    #[test]
    fn two_pages_never_share_an_id() {
        let before = with(vec![page("p1", "Menu")]);
        let after = settle(with(vec![page("p1", "Menu"), page("p1", "Menu"), page("p9", "Laporan")]), Some(&before)).unwrap();
        let ids: Vec<&str> = after.pages.iter().map(|page| page.id.as_str()).collect();
        assert_eq!(ids, ["p1", "p2", "p3"]);
    }

    #[test]
    fn a_plan_is_checked_before_it_is_kept() {
        assert!(settle(with(vec![]), None).unwrap_err().contains("at least one page"));
        assert!(settle(with(vec![page("", &"x".repeat(LONGEST_NAME + 1))]), None).unwrap_err().contains("too long"));
        let existing = PlanExisting { changes: vec!["Tombol lebih besar".into()], ..PlanExisting::default() };
        assert!(settle(PlanParts { existing: Some(existing), ..PlanParts::default() }, None).is_ok(), "a change needs no new page");
        let look = PlanLook { summary: "Hangat".into(), colors: vec!["#6B4226".into(), "url(x)".into(), "#fff".into()], font: Some(" ".into()) };
        let kept = settle(PlanParts { look: Some(look), ..with(vec![page("", "Menu")]) }, None).unwrap().look.unwrap();
        assert_eq!((kept.colors, kept.font), (vec!["#6B4226".to_string(), "#fff".to_string()], None));
    }

    #[test]
    fn a_page_is_done_once_every_step_for_it_is() {
        let input = json!({ "items": [
            { "id": "1", "text": "Tabel", "status": "done", "page_id": "p1" }, { "id": "2", "text": "Form", "status": "pending", "page_id": "p1" },
            { "id": "3", "text": "Menu", "status": "done", "page_id": "p2" }, { "id": "4", "text": "Uji", "status": "in_progress" },
            { "id": "5", "text": "Laporan", "status": "pending", "page_id": "p3" }
        ], "left_out": [{ "page_id": "p4", "why": "Butuh data dulu" }] });
        let marked: Vec<(String, PageStatus)> = marks(&input).unwrap().into_iter().map(|mark| (mark.page_id, mark.status)).collect();
        assert_eq!(marked, [("p1".into(), PageStatus::Building), ("p2".into(), PageStatus::Done), ("p4".into(), PageStatus::LeftOut)]);
    }
}

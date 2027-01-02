//! Koda's brief: what he'd otherwise spend his first rounds looking up (read_plan, list_files,
//! read_guide), put in front of him once at the start of a build.

use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::build::{PageStatus, PlanPage};
use nomi_agent_core::plan_parts::CurrentPlan;
use nomi_agent_core::plans::{latest_plan_by, open_checklist_items};
use nomi_llm::{ContentBlock, LlmMessage, LlmRole};

use crate::guides;
use nomi_agent_core::prompts::{
    KODA_BRIEF_DESIGN_COMPONENTS, KODA_BRIEF_DESIGN_INTRO, KODA_BRIEF_DESIGN_LEFT_OUT, KODA_BRIEF_DONE_PLAN_BUILT, KODA_BRIEF_DONE_RUNNING, KODA_BRIEF_GUIDE_LEFT_OUT,
    KODA_BRIEF_BUILD_FIRST, KODA_BRIEF_INTRO, KODA_BRIEF_NO_FILES, KODA_BRIEF_NO_PLAN, KODA_BRIEF_PLAN_AGREED, KODA_BRIEF_PLAN_DONE, KODA_BRIEF_PLAN_UNREADABLE, KODA_BRIEF_RELAY_INTRO, KODA_BRIEF_RELAY_NO_TABLES,
    KODA_BRIEF_RELAY_PACKAGES, KODA_BRIEF_RELAY_STARTING, KODA_BRIEF_RELAY_UNREADABLE, KODA_BRIEF_SECRETS, KODA_BRIEF_STARTER_PARTS,
};
use nomi_agent_core::code_interactor::AgentCodeInteractor;
use nomi_agent_core::sandbox_ops::SandboxOps;
use nomi_agent_core::relay_ops::{RelayEnv, RelayOps, RelayPackages, DEFAULT_SDK_PACKAGE, DEFAULT_SDK_VERSION};

/// More files than this are summarised as a count: list_files shows them all.
const MAX_LISTED_FILES: usize = 150;
const MAX_CHECK_OUTPUT: usize = 3000;
/// The most characters of the approved preview's files put in the brief; a file that doesn't
/// fit is named instead of cut.
const MAX_DESIGN_FILE_CHARS: usize = 60_000;
const PAGE_SUFFIX: &str = ".html";

pub(crate) fn asked_by_name(messages: &[LlmMessage], name: &str) -> bool {
    messages
        .iter()
        .filter(|m| m.role == LlmRole::User)
        .flat_map(|m| m.content.iter())
        .filter_map(|block| match block {
            ContentBlock::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .flat_map(nomi_agent_core::mention::mentioned_names)
        .any(|mentioned| mentioned.eq_ignore_ascii_case(name))
}

/// The project named by the newest "Project <uuid>:" in what the person (or the agent handing
/// the task over) said, else the newest project in this chat — `None` when there's neither, or
/// the person can't open it.
pub(crate) async fn project_for(conn: &mut PoolConnection<Postgres>, session_id: Uuid, user_id: Uuid, messages: &[LlmMessage]) -> Option<Uuid> {
    let named = messages
        .iter()
        .filter(|m| m.role == LlmRole::User)
        .flat_map(|m| m.content.iter())
        .filter_map(|block| match block {
            ContentBlock::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .flat_map(|text| text.match_indices("Project ").map(move |(at, _)| &text[at + "Project ".len()..]))
        .filter_map(|rest| rest.split_once(':').and_then(|(id, _)| id.trim().parse::<Uuid>().ok()))
        .last();
    let project_id = match named {
        Some(id) => id,
        None => sqlx::query_scalar("SELECT id FROM projects WHERE id = chat_project($1)")
            .bind(session_id)
            .fetch_optional(&mut **conn)
            .await
            .ok()
            .flatten()?,
    };
    let can_open: bool = sqlx::query_scalar("SELECT can_open_project($1, $2)")
        .bind(project_id)
        .bind(user_id)
        .fetch_one(&mut **conn)
        .await
        .unwrap_or(false);
    can_open.then_some(project_id)
}

/// "The last publish to production failed at build › build_image: <message>", from Shipyard's
/// failure when it said where, else from the publish's error.
fn failed_publish_line(environment: &str, failure: Option<&serde_json::Value>, error: Option<&str>) -> String {
    let field = |name: &str| failure.and_then(|f| f.get(name)).and_then(serde_json::Value::as_str).filter(|v| !v.is_empty());
    let message = field("message").or(error).unwrap_or("no reason given");
    match (field("phase"), field("step")) {
        (Some(phase), Some(step)) => format!("The last publish to {environment} failed at {phase} › {step}: {message}"),
        _ => format!("The last publish to {environment} failed: {message}"),
    }
}

/// What a Relay project's backend has: its dev tables with their columns, from Relay itself.
async fn relay_section(relay: &dyn RelayOps, user_id: Uuid, project_id: Uuid) -> String {
    let mut section = format!("## Backend: Nomi Relay\n{KODA_BRIEF_RELAY_INTRO}\n");
    if relay.backend_starting(project_id).await {
        section.push_str(&format!("{KODA_BRIEF_RELAY_STARTING}\n\n"));
        return section;
    }
    match relay.describe_backend(user_id, project_id, RelayEnv::Dev).await {
        Ok(described) => {
            let tables: Vec<String> = serde_json::from_str::<serde_json::Value>(&described)
                .ok()
                .and_then(|schema| schema.get("tables").and_then(serde_json::Value::as_array).cloned())
                .unwrap_or_default()
                .iter()
                .map(|table| {
                    let name = table.get("name").and_then(serde_json::Value::as_str).unwrap_or("?");
                    let columns: Vec<&str> = table.get("columns").and_then(serde_json::Value::as_array).into_iter().flatten().filter_map(|c| c.get("name").and_then(serde_json::Value::as_str)).collect();
                    format!("- {name} ({})", columns.join(", "))
                })
                .collect();
            if tables.is_empty() {
                section.push_str(&format!("{KODA_BRIEF_RELAY_NO_TABLES}\n\n"));
            } else {
                section.push_str(&format!("Tables in dev now:\n{}\n\n", tables.join("\n")));
            }
        }
        Err(e) => section.push_str(&format!("(Couldn't read the dev backend: {e}. {KODA_BRIEF_RELAY_UNREADABLE})\n\n")),
    }
    section
}

/// The relay guide names the default packages; this Nomi's admin may publish them under other
/// names or ranges, so the brief says the ones to use.
fn with_packages(guide: &str, packages: &RelayPackages) -> String {
    let pinned = format!("\"{}\": \"{}\"", DEFAULT_SDK_PACKAGE, DEFAULT_SDK_VERSION);
    let guide = guide.replace(&pinned, &format!("\"{}\": \"{}\"", packages.sdk, packages.sdk_version));
    let guide = if packages.sdk == DEFAULT_SDK_PACKAGE { guide } else { guide.replace(DEFAULT_SDK_PACKAGE, &packages.sdk) };
    let note = KODA_BRIEF_RELAY_PACKAGES
        .replace("{sdk_version}", &packages.sdk_version)
        .replace("{sdk}", &packages.sdk)
        .replace("{cli_version}", &packages.cli_version)
        .replace("{cli}", &packages.cli);
    format!("{guide}\n\n{note}")
}

const SVELTEKIT_GUIDE: &str = "sveltekit";
const SECTION_MARK: &str = "## ";
const FENCE: &str = "```";
/// The starter files, which only a project with no files yet needs.
const STARTER_SECTION: &str = "Files to start with";
/// The Drizzle notes, which a Relay project must not follow.
const DRIZZLE_SECTION: &str = "Database";
/// What the preview guide, always beside it in the brief, already says.
const PREVIEW_REPEATS: &[&str] = &["How we work in Nomi", "Before you finish"];

/// A guide as the brief carries it: the SvelteKit guide without the sections this project
/// doesn't need, named at its end so Koda can read them with read_guide. Other guides go in whole.
fn brief_guide(topic: &str, content: &str, has_files: bool, on_relay: bool) -> String {
    if topic != SVELTEKIT_GUIDE {
        return content.to_string();
    }
    let left_out = |heading: &str| {
        PREVIEW_REPEATS.contains(&heading) || (has_files && heading == STARTER_SECTION) || (on_relay && heading == DRIZZLE_SECTION)
    };
    let mut kept = String::new();
    let mut dropped: Vec<&str> = Vec::new();
    let mut skipping = false;
    let mut in_fence = false;
    for line in content.split_inclusive('\n') {
        if line.trim_start().starts_with(FENCE) {
            in_fence = !in_fence;
        } else if !in_fence {
            if let Some(heading) = line.strip_prefix(SECTION_MARK) {
                let heading = heading.trim_end();
                skipping = left_out(heading);
                if skipping {
                    dropped.push(heading);
                }
            }
        }
        if !skipping {
            kept.push_str(line);
        }
    }
    if dropped.is_empty() {
        return kept;
    }
    let note = KODA_BRIEF_GUIDE_LEFT_OUT.replace("{topic}", topic).replace("{sections}", &dropped.join(", "));
    format!("{}\n\n{note}", kept.trim_end())
}

fn clip(text: &str, max: usize) -> &str {
    match text.char_indices().nth(max) {
        Some((at, _)) => &text[..at],
        None => text,
    }
}

/// The approved design as Koda starts from it: Sora's handoff, then the approved preview's own
/// files (pages first) for the exact markup and styles.
fn design_section(handoff: &str, artifact_version: i32, files: &[nomi_agent_core::design_artifact::ArtifactFile], stack_guide: &str) -> String {
    let components = if stack_guide == "sveltekit" { format!(" {KODA_BRIEF_DESIGN_COMPONENTS}") } else { String::new() };
    let mut section = format!(
        "## The approved design\n{KODA_BRIEF_DESIGN_INTRO}{components}\n\n{}\n\n### The approved preview's files (version {artifact_version})\n",
        handoff.trim()
    );
    let mut ordered: Vec<&nomi_agent_core::design_artifact::ArtifactFile> = files.iter().collect();
    ordered.sort_by_key(|file| !file.path.ends_with(PAGE_SUFFIX));
    let mut room = MAX_DESIGN_FILE_CHARS;
    let mut left_out: Vec<&str> = Vec::new();
    for file in ordered {
        let length = file.content.chars().count();
        if length > room {
            left_out.push(&file.path);
            continue;
        }
        room -= length;
        section.push_str(&format!("#### {}\n{}\n", file.path, file.content.trim_end()));
    }
    if !left_out.is_empty() {
        section.push_str(&format!("Left out for length: {}. {KODA_BRIEF_DESIGN_LEFT_OUT}\n", left_out.join(", ")));
    }
    section.push('\n');
    section
}

/// The guides put in front of Koda, in order: the stack's, then how the preview runs (and, when
/// the project's commands run in a sandbox, how that differs: the preview guide stays, as a sandbox
/// project can go back to the browser), then Relay's on a Relay project.
pub(crate) fn guide_topics(stack_guide: &'static str, on_relay: bool, in_sandbox: bool) -> Vec<&'static str> {
    let mut topics = vec![stack_guide, "preview"];
    if in_sandbox {
        topics.push("sandbox");
    }
    if on_relay {
        topics.push("relay");
    }
    topics
}

async fn starter_parts(conn: &mut PoolConnection<Postgres>, template: &str, files: &[(String, i32)]) -> String {
    let Ok(Some(starter)) = crate::scaffolds::load_scaffold(conn, template).await else { return String::new() };
    crate::starter_parts::list(&starter.files, &files.iter().map(|(path, size)| (path.as_str(), *size)).collect())
}

pub async fn task_brief(
    conn: &mut PoolConnection<Postgres>,
    s3: Option<&nomi_storage::S3Config>,
    session_id: Uuid,
    user_id: Uuid,
    messages: &[LlmMessage],
    relay: &dyn RelayOps,
    sandbox: &dyn SandboxOps,
) -> Option<String> {
    task_brief_with_interactor(conn, s3, session_id, user_id, messages, relay, sandbox, None).await
}

pub async fn task_brief_with_interactor(
    conn: &mut PoolConnection<Postgres>,
    s3: Option<&nomi_storage::S3Config>,
    session_id: Uuid,
    user_id: Uuid,
    messages: &[LlmMessage],
    relay: &dyn RelayOps,
    sandbox: &dyn SandboxOps,
    interactor: Option<&dyn AgentCodeInteractor>,
) -> Option<String> {
    let project_id = project_for(conn, session_id, user_id, messages).await?;
    let (name, stack, template, include_admin, files_version, checked_version, check_ok, check_output): (String, String, Option<String>, bool, i64, Option<i64>, Option<bool>, Option<String>) =
        sqlx::query_as("SELECT name, stack, template, include_admin, files_version, checked_version, check_ok, check_output FROM projects WHERE id = $1")
            .bind(project_id)
            .fetch_optional(&mut **conn)
            .await
            .ok()
            .flatten()?;
    let files: Vec<(String, i32)> = sqlx::query_as("SELECT path, size_bytes FROM project_files WHERE project_id = $1 ORDER BY path")
        .bind(project_id)
        .fetch_all(&mut **conn)
        .await
        .unwrap_or_default();

    let mut brief = format!("# Your brief\n\nProject {project_id} \"{name}\", stack: {stack}. {KODA_BRIEF_INTRO}\n\n");
    if let Some(tpl) = template.as_deref().filter(|t| !t.trim().is_empty()) {
        brief.push_str(&format!(
            "## Starter scaffold\nThis project is already pre-scaffolded from Nomi's `{tpl}` template (including `package.json`, `src/lib/utils.ts` (`cn`), build/adapter config, and Tailwind v4). Focus directly on building the UI, pages, and features — do not rewrite boilerplate config files unless adding a dependency.\n"
        ));
        if tpl == crate::scaffolds::SVELTEKIT_RELAY_STACK {
            brief.push_str(
                "- Nomi Relay client is already wired at `src/lib/nomi.ts` (with `src/lib/nomi.types.ts`, `src/env.ts`, and `nomi/backend.json`). Focus on `nomi/migrations/`, `nomi/backend.json`, and `nomi/functions/`.\n",
            );
        }
        let parts = starter_parts(conn, tpl, &files).await;
        if !parts.is_empty() {
            brief.push_str(&format!("\n### The starter's parts\n{KODA_BRIEF_STARTER_PARTS}\n{parts}\n"));
        }
        if include_admin {
            brief.push_str(
                "The opt-in **Admin dashboard** module is enabled: `/admin` (`src/routes/admin/+layout.svelte`, `+layout.server.ts`, `login/`, `+page.svelte`, `src/lib/components/admin/StatCard.svelte`, `DataTable.svelte`) is already pre-scaffolded with PIN auth (`ADMIN_PIN` in `src/env.ts`, unlocked in dev when unset). Wire your domain data, KPIs, and management views directly into `/admin` instead of rebuilding admin chrome from scratch.\n",
            );
        }
        brief.push('\n');
    }

    let seo_row: Option<(Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, String)> =
        sqlx::query_as(
            "SELECT seo_title, seo_description, og_title, og_description, og_image_url, twitter_card \
             FROM projects WHERE id = $1",
        )
        .bind(project_id)
        .fetch_optional(&mut **conn)
        .await
        .ok()
        .flatten();
    if let Some((seo_title, seo_desc, og_title, og_desc, og_image, twitter_card)) = seo_row {
        if let Some(section) = format_seo_section(
            seo_title.as_deref(),
            seo_desc.as_deref(),
            og_title.as_deref(),
            og_desc.as_deref(),
            og_image.as_deref(),
            &twitter_card,
        ) {
            brief.push_str(&section);
        }
    }

    if files.is_empty() {
        brief.push_str(&format!("## Files\n{KODA_BRIEF_NO_FILES}\n\n"));
    } else {
        brief.push_str(&format!("## Files ({})\n", files.len()));
        for (path, size) in files.iter().take(MAX_LISTED_FILES) {
            brief.push_str(&format!("{path} ({size} B)\n"));
        }
        if files.len() > MAX_LISTED_FILES {
            brief.push_str(&format!("…and {} more (list_files shows them all)\n", files.len() - MAX_LISTED_FILES));
        }
        brief.push('\n');
    }

    let request_text_for_media = request_context_text(messages, "");
    let chat_project_id = nomi_agent_core::chat_project::of_chat(&mut **conn, session_id, user_id).await.map(|(id, _)| id);
    if chat_project_id != Some(project_id) {
        let media = nomi_agent_core::project_media::load_for_project(&mut **conn, project_id, None, None, 100).await;
        if let Some(media_section) = nomi_agent_core::project_media::format_prompt_section(&media, &request_text_for_media, 40) {
            brief.push_str(&format!("{media_section}\n\n"));
        }
    }

    if let Some(section) = crate::hand_edits::brief_section(conn, project_id).await {
        brief.push_str(&section);
    }

    // Names only: the values stay with Shipyard.
    let secrets: Vec<String> = sqlx::query_scalar("SELECT name FROM project_secrets WHERE project_id = $1 ORDER BY name")
        .bind(project_id)
        .fetch_all(&mut **conn)
        .await
        .unwrap_or_default();
    if !secrets.is_empty() {
        brief.push_str(&format!("## Secrets\n{}\n\n", KODA_BRIEF_SECRETS.replace("{names}", &secrets.join(", "))));
    }

    // A publish that failed, until a later one to that environment worked: it's the first thing
    // to know when the person asks for a fix (Nomi also posted it in the chat).
    let latest_publishes: Vec<(String, String, Option<serde_json::Value>, Option<String>)> = sqlx::query_as(
        "SELECT DISTINCT ON (environment) environment, status, failure, error FROM project_publishes \
         WHERE project_id = $1 AND status <> 'running' ORDER BY environment, created_at DESC",
    )
    .bind(project_id)
    .fetch_all(&mut **conn)
    .await
    .unwrap_or_default();
    for (environment, status, failure, error) in latest_publishes {
        if status == "failed" {
            brief.push_str(&format!("## {}\n\n", failed_publish_line(&environment, failure.as_ref(), error.as_deref())));
        }
    }

    // Only a check of the files as they are now says anything about them.
    if check_ok == Some(false) && checked_version == Some(files_version) {
        if let Some(output) = check_output.filter(|o| !o.trim().is_empty()) {
            brief.push_str(&format!("## The last check of these files failed\n{}\n\n", clip(output.trim(), MAX_CHECK_OUTPUT)));
        }
    }

    let agreed = nomi_agent_core::plan_parts::current(&mut **conn, session_id).await.ok().flatten();
    let mut plan_hint = String::new();
    match latest_plan_by(conn, s3, session_id, "planning").await.filter(|_| agreed.is_none()) {
        Some(plan) => match plan.content {
            Some(content) => {
                plan_hint.push_str(&plan.title);
                plan_hint.push('\n');
                plan_hint.push_str(content.trim());
                brief.push_str(&format!(
                    "## The plan Rena agreed with the person: \"{}\" (version {})\n{}\n\n",
                    plan.title,
                    plan.version,
                    content.trim()
                ));
                let open = open_checklist_items(&content);
                brief.push_str("## Done when\n");
                for item in &open {
                    brief.push_str(&format!("- {item}\n"));
                }
                if open.is_empty() {
                    brief.push_str(&format!("- {KODA_BRIEF_DONE_PLAN_BUILT}\n"));
                }
                brief.push_str(&format!("- {KODA_BRIEF_DONE_RUNNING}\n\n"));
            }
            None => brief.push_str(&format!(
                "## Plan\n\"{}\" (version {}) {KODA_BRIEF_PLAN_UNREADABLE}\n\n",
                plan.title, plan.version
            )),
        },
        None if agreed.is_some() => {
            if let Some(plan) = agreed.as_ref() {
                plan_hint.push_str(&plan.as_json());
                brief.push_str(&agreed_plan_section(plan));
            }
        }
        None => {
            let build_first = nomi_agent_core::build_flow::build_first_project(&mut **conn, session_id).await == Some(project_id);
            brief.push_str(&format!("## Plan\n{}\n\n", if build_first { KODA_BRIEF_BUILD_FIRST } else { KODA_BRIEF_NO_PLAN }));
        }
    }

    let stack_guide = guides::guide_for_stack(&stack).unwrap_or("sveltekit");
    // Only while Sora is on and handed a design over: without
    // one the brief is what it always was.
    let has_handoff = if let Some((version, package)) = nomi_agent_core::design_handoff::for_builder(&mut **conn, session_id, user_id).await {
        let files = nomi_agent_core::design_artifact::files(&mut **conn, session_id, package.artifact_version).await.unwrap_or_default();
        brief.push_str(&design_section(&package.to_markdown(version), package.artifact_version, &files, stack_guide));
        true
    } else {
        false
    };
    if !has_handoff {
        if let Ok(Some(Some(org_id))) = sqlx::query_scalar::<_, Option<Uuid>>("SELECT org_id FROM projects WHERE id = $1")
            .bind(project_id)
            .fetch_optional(&mut **conn)
            .await
        {
            let kit = nomi_agent_core::brand_kit::default_for_org(&mut **conn, org_id).await.ok().flatten();
            maybe_append_brand_kit(&mut brief, has_handoff, kit.as_ref());
        }
    }

    let on_relay = crate::relay::backend_of(conn, project_id).await.as_deref() == Some(crate::relay::BACKEND_RELAY);
    if on_relay {
        brief.push_str(&relay_section(relay, user_id, project_id).await);
    }
    let packages = relay.packages().await;

    let in_sandbox = match interactor {
        Some(ic) => ic.environment_kind(project_id).await.is_remote_sandbox(),
        None => sandbox.uses_sandbox(project_id).await,
    };
    if let Some(ic) = interactor {
        if let Some(note) = ic.agent_guide_note(project_id).await {
            if !note.trim().is_empty() {
                brief.push_str(&format!("## Workspace runtime\n{}\n\n", note.trim()));
            }
        }
    }
    for topic in guide_topics(stack_guide, on_relay, in_sandbox) {
        if let Some((_, _, content)) = guides::GUIDES.iter().find(|(name, _, _)| *name == topic) {
            let content = if topic == "relay" { with_packages(content, &packages) } else { brief_guide(topic, content, !files.is_empty(), on_relay) };
            brief.push_str(&format!("## Guide: {topic} (already read for you)\n{content}\n\n"));
        }
    }
    let page_count = count_pages(&files, agreed.as_ref());
    let request_text = request_context_text(messages, &plan_hint);
    let session_feedback = nomi_agent_core::session_feedback::load(&mut **conn, session_id).await.ok().flatten();
    let is_revision = session_feedback.is_some() || (!files.is_empty() && messages.iter().filter(|m| m.role == LlmRole::User).count() > 1);
    let style = nomi_agent_core::what_was_asked::named_style(&mut **conn, session_id).await;
    brief.push_str(&craft_section(has_handoff, page_count, &request_text, is_revision, style));
    if let Ok(Some(ds)) = nomi_agent_core::design_system::load(&mut **conn, session_id).await {
        brief.push_str(&format!("{}\n\n", nomi_agent_core::design_system::format_for_prompt(&ds)));
    }
    if let Ok(Some(taste)) = nomi_agent_core::taste_analysis::load(&mut **conn, session_id).await {
        brief.push_str(&format!("{}\n\n", nomi_agent_core::taste_analysis::format_for_prompt(&taste)));
    }
    if let Some(fb) = session_feedback {
        brief.push_str(&format!("{}\n\n", nomi_agent_core::session_feedback::format_for_prompt(&fb)));
    }
    Some(brief.trim_end().to_string())
}

fn count_pages(files: &[(String, i32)], agreed: Option<&CurrentPlan>) -> usize {
    let from_plan = agreed.map(|plan| plan.parts.pages.len()).unwrap_or(0);
    let from_files = files.iter().filter(|(path, _)| path.ends_with("+page.svelte") || path.ends_with(".html")).count();
    from_plan.max(from_files).max(1)
}

fn request_context_text(messages: &[LlmMessage], plan_hint: &str) -> String {
    let last_user = messages
        .iter()
        .rev()
        .find(|m| m.role == LlmRole::User)
        .and_then(|m| {
            m.content.iter().find_map(|block| match block {
                ContentBlock::Text { text } => Some(text.as_str()),
                _ => None,
            })
        })
        .unwrap_or_default();
    if plan_hint.is_empty() {
        last_user.to_string()
    } else {
        format!("{last_user}\n{plan_hint}")
    }
}

pub(crate) fn craft_section(has_handoff: bool, page_count: usize, request_text: &str, is_revision: bool, style: Option<nomi_craft_skills::named_style::Style>) -> String {
    let rules = nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::DESIGN_CRAFT_RULES);
    let skills = nomi_craft_skills::render_for_brief(&nomi_craft_skills::CraftContext {
        audience: nomi_craft_skills::Audience::Koda,
        static_canvas: false,
        is_landing_or_media: false,
        has_approved_design: has_handoff,
        is_revision,
        page_count,
        style,
        request_text,
    });
    let pipeline = "## Code-Design Pipeline (5 Founding Designer Stages)\nWork through all five stages internally on every new build—self-answer any unstated brief questions from the user's prompt and brief as sensible assumptions rather than interrupting them:\n1. The brief — establish the real person, before/after feeling, 10-second goal, device/format posture (one thumb, keyboard, or across a room), and in/out limits.\n2. The brand — define what this audience loves vs rolls their eyes at, study the designs you were handed when you named the app, or search `sora-refs` when you got none (`save_taste_analysis`), and lock palette swatches, theme-matched typography, radii, semantic tokens and the layout (three compared, one chosen) with `save_design_system`.\n3. The product — settle what each part of that layout shows, primary journey, density, real content, and all states before styling; generate or attach real photography with `make_pictures`.\n4. The interface — pick the right point on the Style Dial (Functional to Expressive) for this brief, give each material one job, compose in one go on `$lib/components/ui/` (`bits-ui` + `shadcn-svelte`) and locked `DESIGN-SYSTEM.md` tokens, and verify the running preview.\n5. Fresh first-user review — call `build_ready` so a strictly fresh blind Design Critic runs a cold first-glance test on desktop and mobile screenshots (up to 2 rounds until Ready).";
    format!("## Design Craft\n{rules}\n\n{pipeline}\n\n{skills}\n\n")
}

fn agreed_plan_section(plan: &CurrentPlan) -> String {
    let left: Vec<&PlanPage> = plan.parts.pages.iter().filter(|page| !matches!(page.status, PageStatus::Done | PageStatus::LeftOut)).collect();
    let all_there = left.is_empty() && !plan.parts.pages.is_empty();
    let how = if all_there { KODA_BRIEF_PLAN_DONE } else { KODA_BRIEF_PLAN_AGREED };
    let mut section = format!("## The plan the person agreed to (version {})\n{how}\n\n{}\n\n", plan.version, plan.as_json());
    if !all_there {
        section.push_str("## Done when\n");
        for page in left {
            section.push_str(&format!("- {} ({}) works\n", page.name, page.id));
        }
        section.push_str(&format!("- {KODA_BRIEF_DONE_RUNNING}\n\n"));
    }
    section
}

pub(crate) fn maybe_append_brand_kit(
    brief: &mut String,
    has_handoff: bool,
    kit: Option<&nomi_agent_core::brand_kit::BrandKit>,
) {
    if has_handoff {
        return;
    }
    if let Some(kit) = kit {
        brief.push_str(&format!("{}\n\n", nomi_agent_core::brand_kit::format_for_prompt(kit)));
    }
}

fn format_seo_section(
    seo_title: Option<&str>,
    seo_description: Option<&str>,
    og_title: Option<&str>,
    og_description: Option<&str>,
    og_image_url: Option<&str>,
    twitter_card: &str,
) -> Option<String> {
    let fields: Vec<(&str, &str)> = [
        ("Page title (`<title>`)", seo_title),
        ("Meta description", seo_description),
        ("OpenGraph title (`og:title`)", og_title),
        ("OpenGraph description (`og:description`)", og_description),
        ("OpenGraph banner (`og:image`)", og_image_url),
    ]
    .into_iter()
    .filter_map(|(label, val)| val.map(str::trim).filter(|s| !s.is_empty()).map(|s| (label, s)))
    .collect();
    if fields.is_empty() {
        return None;
    }
    let mut out = String::from("## SEO & OpenGraph (configured by the user)\nUse these defaults in `<head>` meta tags so shared links show the right preview:\n");
    for (label, value) in fields {
        out.push_str(&format!("- {label}: {value}\n"));
    }
    if !twitter_card.trim().is_empty() {
        out.push_str(&format!("- Twitter card (`twitter:card`): {}\n", twitter_card.trim()));
    }
    out.push('\n');
    Some(out)
}

#[cfg(test)]
mod package_tests {
    use super::*;

    #[test]
    fn seo_section_omitted_when_empty_and_included_when_configured() {
        assert_eq!(format_seo_section(None, None, None, None, None, "summary_large_image"), None);
        let section = format_seo_section(
            Some("Kopi Nusantara"),
            Some("Fresh Indonesian coffee"),
            None,
            Some("Order single-origin beans"),
            Some("https://example.com/banner.png"),
            "summary_large_image",
        )
        .unwrap();
        assert!(section.contains("Kopi Nusantara"));
        assert!(section.contains("Order single-origin beans"));
        assert!(section.contains("https://example.com/banner.png"));
    }

    #[test]
    fn starter_guides_include_seo_and_analytics_defaults() {
        for topic in ["sveltekit", "react", "vue", "astro"] {
            let content = guides::GUIDES.iter().find(|g| g.0 == topic).unwrap().2;
            assert!(content.contains("og:title"), "{topic} guide missing og:title");
            assert!(content.contains("og:description"), "{topic} guide missing og:description");
            assert!(content.contains("__nomiAnalytics"), "{topic} guide missing __nomiAnalytics");
        }
    }

    fn guide() -> String {
        guides::GUIDES.iter().find(|g| g.0 == "relay").unwrap().2.to_string()
    }

    #[test]
    fn the_default_packages_leave_the_guide_as_it_is() {
        let said = with_packages(&guide(), &RelayPackages::default());
        assert!(said.contains("\"nomi-relay\": \"^0.1.0\"") && said.contains("from 'nomi-relay'"));
        assert!(said.contains("the command line is `nomi-relay-cli`"));
    }

    #[test]
    fn the_admins_packages_replace_the_guides_name_and_version() {
        let packages = RelayPackages { sdk: "@acme/relay".into(), sdk_version: "^2.1.0".into(), cli: "@acme/relay-cli".into(), cli_version: "^2.0.0".into() };
        let said = with_packages(&guide(), &packages);
        assert!(said.contains("\"@acme/relay\": \"^2.1.0\"") && said.contains("from '@acme/relay'"), "{said}");
        assert!(!said.contains("\"nomi-relay\": \"^0.1.0\"") && !said.contains("from 'nomi-relay'"));
        assert!(said.contains("`@acme/relay-cli` (`\"@acme/relay-cli\": \"^2.0.0\"` in devDependencies"));
    }

    struct StartingRelay;

    #[async_trait::async_trait]
    impl RelayOps for StartingRelay {
        async fn is_available(&self) -> bool {
            true
        }
        async fn backend_starting(&self, _: Uuid) -> bool {
            true
        }
        async fn ensure_backend(&self, _: Uuid, id: Uuid) -> Result<Uuid, String> {
            Ok(id)
        }
        async fn apply_migrations(&self, _: Uuid, _: Uuid, _: RelayEnv, _: &[nomi_agent_core::relay_ops::ProjectFile]) -> Result<String, String> {
            unreachable!()
        }
        async fn describe_backend(&self, _: Uuid, _: Uuid, _: RelayEnv) -> Result<String, String> {
            panic!("relay_section should not call describe_backend while the dev backend is starting")
        }
        async fn types(&self, _: Uuid, _: Uuid, _: RelayEnv) -> Result<String, String> {
            unreachable!()
        }
        async fn deploy_functions(
            &self,
            _: Uuid,
            _: Uuid,
            _: RelayEnv,
            _: &[nomi_agent_core::relay_ops::ProjectFile],
            _: &serde_json::Value,
        ) -> Result<String, String> {
            unreachable!()
        }
    }

    #[tokio::test]
    async fn relay_section_does_not_call_describe_backend_while_dev_is_starting() {
        let section = relay_section(&StartingRelay, Uuid::new_v4(), Uuid::new_v4()).await;
        assert!(section.contains("The dev backend is being set up in the background right now"), "{section}");
        assert!(!section.contains("Couldn't read the dev backend"), "{section}");
    }
}

#[cfg(test)]
mod guide_topic_tests {
    use super::*;

    #[test]
    fn a_browser_project_gets_its_stack_and_the_preview_guide() {
        assert_eq!(guide_topics("sveltekit", false, false), vec!["sveltekit", "preview"]);
        assert_eq!(guide_topics("react", true, false), vec!["react", "preview", "relay"]);
    }

    #[test]
    fn a_project_running_in_a_sandbox_also_gets_the_sandbox_guide_after_the_preview_one() {
        // The preview guide stays: a sandbox project can go back to the browser, so its rules still hold.
        assert_eq!(guide_topics("sveltekit", false, true), vec!["sveltekit", "preview", "sandbox"]);
        assert_eq!(guide_topics("vue", true, true), vec!["vue", "preview", "sandbox", "relay"]);
    }
}

#[cfg(test)]
mod design_tests {
    use super::*;
    use nomi_agent_core::design_artifact::ArtifactFile;

    fn file(path: &str, content: &str) -> ArtifactFile {
        ArtifactFile { path: path.to_string(), content: content.to_string() }
    }

    #[test]
    fn the_approved_design_is_put_in_the_brief_with_its_pages_first() {
        let files = [file("app.js", "let a = 1"), file("index.html", "<h1>Hi</h1>"), file("styles.css", "h1 { margin: 0 }")];
        let section = design_section("# Design handoff (version 2)\nApproved preview: version 3", 3, &files, "sveltekit");
        assert!(section.starts_with("## The approved design\nSora handed this over after the person approved it. Build what it describes"), "{section}");
        assert!(section.contains("# Design handoff (version 2)\nApproved preview: version 3\n"));
        assert!(section.contains("### The approved preview's files (version 3)\n#### index.html\n<h1>Hi</h1>\n"), "{section}");
        assert!(section.find("#### index.html").unwrap() < section.find("#### app.js").unwrap(), "pages come first");
        assert!(section.ends_with("\n\n"));
    }

    #[test]
    fn a_design_is_built_from_the_starters_own_parts_where_it_has_them() {
        let section = design_section("# Design handoff (version 1)", 1, &[], "sveltekit");
        let note = section.find("starter parts listed above").unwrap_or_else(|| panic!("{section}"));
        assert!(note < section.find("# Design handoff").unwrap(), "before the handoff it explains: {section}");
        for stack in ["react", "vue", "astro"] {
            assert!(!design_section("# Design handoff (version 1)", 1, &[], stack).contains("starter parts"), "{stack} has none");
        }
    }

    #[test]
    fn files_that_dont_fit_are_named_not_cut() {
        let big = "x".repeat(MAX_DESIGN_FILE_CHARS);
        let files = [file("index.html", "<h1>Hi</h1>"), file("styles.css", &big)];
        let section = design_section("# Design handoff (version 1)", 1, &files, "sveltekit");
        assert!(section.contains("#### index.html\n<h1>Hi</h1>"));
        assert!(!section.contains(&big));
        assert!(section.contains("Left out for length: styles.css"), "{section}");
    }
}

#[cfg(test)]
mod guide_cut_tests {
    use super::*;

    fn guide(topic: &str) -> &'static str {
        guides::GUIDES.iter().find(|(name, _, _)| *name == topic).map(|(_, _, content)| *content).unwrap()
    }

    #[test]
    fn a_new_project_keeps_the_starter_files_and_its_database_notes() {
        let cut = brief_guide("sveltekit", guide("sveltekit"), false, false);
        assert!(cut.contains("## Files to start with") && cut.contains("## Database"), "{cut}");
        assert!(cut.contains("## Pages, loading and forms") && cut.contains("## Svelte 5 (runes only)"));
    }

    #[test]
    fn rules_the_preview_guide_already_gives_are_left_out_and_named() {
        let cut = brief_guide("sveltekit", guide("sveltekit"), false, false);
        assert!(!cut.contains("## How we work in Nomi") && !cut.contains("## Before you finish"), "{cut}");
        assert!(cut.ends_with("read_guide sveltekit returns them): How we work in Nomi, Before you finish."), "{cut}");
        let preview = guide("preview");
        for rule in ["Do NOT run `npm run dev` yourself", "NEVER run `npm run build` during development", "\"check\": \"echo ok\"", "**only** after adding or changing dependencies"] {
            assert!(preview.contains(rule), "the preview guide still says {rule:?}, so the brief loses nothing");
        }
    }

    #[test]
    fn a_relay_project_with_files_drops_the_starter_files_and_drizzle() {
        let whole = guide("sveltekit");
        let cut = brief_guide("sveltekit", whole, true, true);
        assert!(!cut.contains("## Files to start with") && !cut.contains("## Database"), "{cut}");
        assert!(cut.contains("Files to start with, Database, How we work in Nomi, Before you finish."), "{cut}");
        assert!(whole.len() - cut.len() > 3_500, "saves {} bytes", whole.len() - cut.len());
        let kept = brief_guide("sveltekit", whole, true, false);
        assert!(kept.contains("## Database") && !kept.contains("## Files to start with"), "Drizzle stays off Relay");
    }

    #[test]
    fn other_guides_go_in_whole() {
        for topic in ["preview", "relay", "react", "vue", "astro"] {
            assert_eq!(brief_guide(topic, guide(topic), true, true), guide(topic), "{topic}");
        }
    }
}

#[cfg(test)]
mod brand_kit_tests {
    use super::*;
    use chrono::Utc;
    use nomi_agent_core::brand_kit::{BrandKit, BrandKitPalette, BrandKitTypography};

    fn sample_kit() -> BrandKit {
        let now = Utc::now();
        BrandKit {
            id: Uuid::new_v4(),
            org_id: Uuid::new_v4(),
            name: "Studio Atlas".into(),
            is_default: true,
            logo_url: None,
            palette: BrandKitPalette {
                bg: "#FFFFFF".into(),
                surface: "#F4F4F5".into(),
                ink: "#09090B".into(),
                muted: "#52525B".into(),
                accent: "#2563EB".into(),
                border: "#E4E4E7".into(),
                dark: None,
            },
            typography: BrandKitTypography {
                heading: "Inter".into(),
                body: "Inter".into(),
                mono: None,
            },
            radii_px: Some(8),
            tone_notes: "Crisp and direct.".into(),
            dos_and_donts: String::new(),
            source_url: None,
            created_by: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn leaves_brief_byte_for_byte_unchanged_without_brand_kit() {
        let original = String::from("# Your brief\n\n## Plan\nNo plan.\n\n");
        let mut brief = original.clone();
        maybe_append_brand_kit(&mut brief, false, None);
        assert_eq!(brief, original);
    }

    #[test]
    fn skips_brand_kit_when_approved_handoff_exists() {
        let original = String::from("# Your brief\n\n## The approved design\n...\n\n");
        let mut brief = original.clone();
        let kit = sample_kit();
        maybe_append_brand_kit(&mut brief, true, Some(&kit));
        assert_eq!(brief, original);
    }

    #[test]
    fn injects_brand_kit_when_default_present_and_no_handoff() {
        let mut brief = String::from("# Your brief\n\n");
        let kit = sample_kit();
        maybe_append_brand_kit(&mut brief, false, Some(&kit));
        assert!(brief.contains("## Workspace Brand Kit"), "{brief}");
        assert!(brief.contains("Studio Atlas"), "{brief}");
        assert!(brief.ends_with("\n\n"), "{brief}");
    }
}

#[cfg(test)]
mod craft_brief_tests {
    use super::*;

    #[test]
    fn injects_all_seven_core_skills_automatically_without_role_extras_on_simple_app() {
        let section = craft_section(false, 1, "Kasir toko roti", false, None);
        for heading in ["# Layout", "# Typography", "# Colors", "# UI Surfaces & Icons", "# Art Direction & Visual Restraint", "# Design System Standard", "# Writing", "# Accessibility", "# Motion"] {
            assert!(section.contains(heading), "missing {heading}");
        }
        assert!(!section.contains("# Product Showcase"));
        assert!(!section.contains("# Build from Approved Design"));
    }

    #[test]
    fn auto_attaches_role_and_showcase_skills_when_context_matches() {
        let section = craft_section(true, 4, "Landing page profil usaha dengan bento fitur", false, None);
        assert!(section.contains("# Product Showcase"));
        assert!(section.contains("# Build from Approved Design"));
        assert!(section.contains("# Design System Standard"));
    }
}

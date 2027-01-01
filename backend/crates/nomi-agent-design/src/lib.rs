//! Sora, the designer: turns the plan Rena agreed with the person into visual design.

pub mod adherence;
pub mod board_edits;
pub mod directions_engine;
pub mod first_set;
pub mod fonts;
pub mod formats;
pub mod handoff;
pub mod icons;
pub mod library;
pub mod live_drawing;
pub mod palette_swap;
pub mod references;
pub mod reference_browser;
pub mod render;
pub mod project;
pub mod tools;
pub mod verifier;

use nomi_agent_core::ToolContext;
use std::borrow::Cow;

use async_trait::async_trait;
use serde_json::Value;
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::crew::DESIGN_AGENT_TYPE;
use nomi_agent_core::design_approval::{self, Approval};
use nomi_agent_core::design_artifact::{self, Manifest};
use nomi_agent_core::design_brief::{self, DesignBrief};
use nomi_agent_core::design_directions::{self, DesignDirections};
use nomi_agent_core::design_feedback::{self, Feedback};
use nomi_agent_core::design_review::{NoProjectSource, SharedProjectSource};
use nomi_agent_core::mcp_ops::{NoMcpOps, SharedMcpOps};
use nomi_agent_core::static_publish::{self, NoStaticPublisher, Published, SharedStaticPublisher};
use nomi_agent_core::{find_tool, tool_definitions, SubAgent};
use nomi_llm::ToolDefinition;

/// What Sora is told before the brief.
pub use nomi_agent_core::prompts::DESIGN_BRIEF_INTRO as BRIEF_INTRO;

/// The chat's brief as Sora starts from it.
pub fn brief_context(version: i32, brief: &DesignBrief) -> String {
    format!("{BRIEF_INTRO}\n\n{}", brief.to_markdown(version))
}

/// What Sora is told before the directions she already proposed.
pub use nomi_agent_core::prompts::DESIGN_DIRECTIONS_INTRO as DIRECTIONS_INTRO;

/// The chat's newest directions as Sora carries on from them.
pub fn directions_context(version: i32, set: &DesignDirections) -> String {
    format!("{DIRECTIONS_INTRO}\n\n{}", set.to_markdown(version))
}

/// What Sora is told before the preview she built last.
pub use nomi_agent_core::prompts::DESIGN_PREVIEW_INTRO as PREVIEW_INTRO;

/// The chat's newest preview as Sora carries on from it: its pages, its ids and its address.
pub fn preview_context(session_id: Uuid, version: i32, manifest: &Manifest, published: Option<&Published>) -> String {
    let address = match published {
        Some(published) => format!("Published at: {}", published.url),
        None => "Not published outside Nomi.".to_string(),
    };
    format!("{PREVIEW_INTRO}\n\n{}\nDesign Studio: {}\n{address}", manifest.to_markdown(version), tools::studio_link(session_id, version))
}

/// What Sora is told before the feedback that is still waiting.
pub use nomi_agent_core::prompts::DESIGN_FEEDBACK_INTRO as FEEDBACK_INTRO;

/// The feedback still waiting on a new version; `None` when there is none.
pub fn feedback_context(feedback: &[Feedback]) -> Option<String> {
    design_feedback::open_markdown(feedback).map(|open| format!("{FEEDBACK_INTRO}\n\n{open}"))
}

/// What Sora is told while the person hasn't approved a version.
pub use nomi_agent_core::prompts::DESIGN_NOT_APPROVED as NOT_APPROVED;

/// The approval that stands, as Sora reads it; `newest` is the chat's newest preview version.
pub fn approval_context(approval: &Approval, newest: i32) -> String {
    approval.to_markdown(newest)
}

/// The rules for the steps this chat has reached, in order, added after Sora's core prompt:
/// building a preview once she has proposed directions (or already built one), changing it once a
/// preview exists, and the handoff and review once the person approved a version.
pub fn stage_rules(has_directions: bool, has_preview: bool, approved: bool, media: bool) -> Vec<String> {
    use nomi_agent_core::nomi_soul::{self, ids};
    let mut rules = vec![nomi_soul::body(ids::DESIGN_MEDIA_RULES)];
    if !media && (has_directions || has_preview) {
        rules.push(nomi_soul::body(ids::DESIGN_PREVIEW_RULES));
    }
    if has_preview {
        rules.push(nomi_soul::body(ids::DESIGN_CHANGE_RULES));
    }
    if approved && !media {
        rules.push(nomi_soul::body(ids::DESIGN_HANDOFF_RULES));
    }
    rules
}

/// Sora. She is registered for everyone, and reachable unless an admin switched her off
/// (Admin → Agents; see `nomi_agent_core::personal_crew::with_admin_switches`).
pub struct DesignAgent {
    mcp: SharedMcpOps,
    publisher: SharedStaticPublisher,
    source: SharedProjectSource,
    images: Option<Vec<nomi_tools_images::Maker>>,
    direction_worker: directions_engine::SharedDirectionWorker,
}

impl DesignAgent {
    pub fn new() -> Self {
        Self {
            mcp: std::sync::Arc::new(NoMcpOps),
            publisher: std::sync::Arc::new(NoStaticPublisher),
            source: std::sync::Arc::new(NoProjectSource),
            images: None,
            direction_worker: std::sync::Arc::new(directions_engine::NoDirectionWorker),
        }
    }

    /// Parallel LLM worker used by `generate_visual_directions` to render 3 artboards concurrently.
    pub fn with_direction_worker(mut self, worker: directions_engine::SharedDirectionWorker) -> Self {
        self.direction_worker = worker;
        self
    }

    /// Where previews are published, when the server has somewhere.
    pub fn with_static_publisher(mut self, publisher: SharedStaticPublisher) -> Self {
        self.publisher = publisher;
        self
    }

    /// Where a build is read from, to check it against the design.
    pub fn with_project_source(mut self, source: SharedProjectSource) -> Self {
        self.source = source;
        self
    }

    pub fn with_images(mut self, images: Vec<nomi_tools_images::Maker>) -> Self {
        self.images = Some(images);
        self
    }

    /// The person's connected MCP servers, through the server's access to them.
    pub fn with_mcp_ops(mut self, mcp: SharedMcpOps) -> Self {
        self.mcp = mcp;
        self
    }
}

impl Default for DesignAgent {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SubAgent for DesignAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed(DESIGN_AGENT_TYPE)
    }

    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Owned(nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::DESIGN))
    }

    /// Proposing directions, building previews and the person's connected tools; the rest of what she uses (read_plan, ask_user, the web)
    /// is the engine's.
    fn tools(&self) -> Vec<ToolDefinition> {
        tool_definitions(&tools::own_tools(&self.mcp, &self.publisher, &self.source, &self.images, &self.direction_worker))
    }

    async fn chat_tools(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _user_id: Uuid,
        _messages: &[nomi_llm::LlmMessage],
    ) -> Vec<ToolDefinition> {
        vec![
            nomi_agent_core::design_system::save_tool_definition(),
            nomi_agent_core::session_feedback::save_tool_definition(),
            tools::review_design_tool_definition(),
        ]
    }

    async fn execute_tool(
        &self,
        conn: &mut PoolConnection<Postgres>,
        session_id: Uuid,
        agent_session_id: Uuid,
        user_id: Uuid,
        name: &str,
        input: Value,
    ) -> Result<nomi_agent_core::ToolOutcome, String> {
        let (agent_type, agent_name) = (self.agent_type(), self.display_name());
        let ctx = ToolContext::new(session_id, agent_session_id, user_id, agent_type.as_ref(), agent_name.as_ref());
        self.execute_tool_live(conn, &ctx, name, input).await
    }

    async fn execute_tool_live(
        &self,
        conn: &mut PoolConnection<Postgres>,
        ctx: &ToolContext<'_>,
        name: &str,
        input: Value,
    ) -> Result<nomi_agent_core::ToolOutcome, String> {
        if name == tools::SAVE_DESIGN_SYSTEM {
            return nomi_agent_core::design_system::save(&mut **conn, ctx.session_id, DESIGN_AGENT_TYPE, &input)
                .await
                .map(nomi_agent_core::ToolOutcome::text);
        }
        if name == tools::SAVE_DESIGN_FEEDBACK {
            return nomi_agent_core::session_feedback::save(&mut **conn, ctx.session_id, DESIGN_AGENT_TYPE, &input)
                .await
                .map(nomi_agent_core::ToolOutcome::text);
        }
        if name == tools::REVIEW_DESIGN {
            return tools::execute_review_design(conn, ctx, input).await;
        }
        let own = tools::own_tools(&self.mcp, &self.publisher, &self.source, &self.images, &self.direction_worker);
        match find_tool(&own, name) {
            Some(tool) => tool.execute(conn, ctx, input).await,
            None => Err(format!("unknown tool: {name}")),
        }
    }

    fn tool_needs_approval(&self, tool_name: &str) -> bool {
        tool_name == tools::USE_CONNECTED_TOOL
    }

    fn tool_call_needs_approval(&self, tool_name: &str, input: &Value) -> bool {
        if tool_name == tools::USE_CONNECTED_TOOL {
            let server = input.get("server").and_then(Value::as_str).unwrap_or_default();
            let tool = input.get("tool").and_then(Value::as_str).unwrap_or_default();
            if nomi_agent_core::mcp_ops::runs_without_approval(server, tool) {
                return false;
            }
        }
        self.tool_needs_approval(tool_name)
    }

    fn describe_action(&self, tool_name: &str, input: &Value, locale: nomi_agent_core::Locale) -> Option<String> {
        let text = |field: &str| input.get(field).and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty());
        if tool_name == tools::GENERATE_IMAGE {
            let prompt: String = text("prompt")?.chars().take(120).collect();
            let key = if text("source").is_some() { "engine.approve_edit_image" } else { "engine.approve_make_image" };
            return Some(locale.tf(key, &[("prompt", &prompt)]));
        }
        if tool_name != tools::USE_CONNECTED_TOOL {
            return None;
        }
        Some(format!("Use {} on {}", text("tool")?, text("server")?))
    }

    async fn domain_context(
        &self,
        conn: &mut PoolConnection<Postgres>,
        _s3: Option<&nomi_storage::S3Config>,
        session_id: Uuid,
        _user_id: Uuid,
        messages: &[nomi_llm::LlmMessage],
    ) -> Option<String> {
        let brand_kit = match sqlx::query_scalar::<_, Option<Uuid>>("SELECT org_id FROM sessions WHERE id = $1")
            .bind(session_id)
            .fetch_optional(&mut **conn)
            .await
            .ok()
            .flatten()
            .flatten()
        {
            Some(org_id) => nomi_agent_core::brand_kit::default_for_org(&mut **conn, org_id)
                .await
                .ok()
                .flatten()
                .map(|kit| nomi_agent_core::brand_kit::format_for_prompt(&kit)),
            None => None,
        };
        let brief = design_brief::latest(&mut **conn, session_id).await.ok().flatten().map(|(version, brief)| brief_context(version, &brief));
        let directions =
            design_directions::latest(&mut **conn, session_id).await.ok().flatten().map(|(version, _, set)| directions_context(version, &set));
        let newest = design_artifact::latest(&mut **conn, session_id).await.ok().flatten();
        let approved = match &newest {
            Some(_) => design_approval::current(&mut **conn, session_id).await.ok().flatten(),
            None => None,
        };
        let media = newest.as_ref().is_some_and(|(_, manifest)| manifest.kind != design_artifact::Kind::Design);
        let rules = stage_rules(directions.is_some(), newest.is_some(), approved.is_some(), media);
        let rules = (!rules.is_empty()).then(|| rules.join("\n\n"));
        let last_user = messages
            .iter()
            .rev()
            .find(|m| m.role == nomi_llm::LlmRole::User)
            .and_then(|m| {
                m.content.iter().find_map(|b| match b {
                    nomi_llm::ContentBlock::Text { text } => Some(text.as_str()),
                    _ => None,
                })
            })
            .unwrap_or_default();
        let has_references = self.mcp.has_references();
        let study = if has_references { "study `refs.nomi.build` via `sora-refs` (`save_taste_analysis`), and " } else { "and " };
        let style = nomi_agent_core::what_was_asked::named_style(&mut **conn, session_id).await;
        let spread = match style.map(nomi_craft_skills::named_style::Style::key) {
            Some(style) => format!("keep all 3 visual directions in the {style} style they asked for, each with its own layout, type and colour,"),
            None => "spread your 3 visual directions across the Style Dial (Functional, Balanced Editorial, Expressive Material)".to_string(),
        };
        let pipeline = format!("## Code-Design Pipeline (5 Founding Designer Stages)\nWork through all five stages internally on every design—answer any unstated brief questions from the user's prompt and brief as sensible assumptions rather than stalling:\n1. The brief — establish the real person, before/after feeling, 10-second goal, device/format posture (one thumb, keyboard, or across a room), and in/out limits.\n2. The brand — define what this audience loves vs rolls their eyes at, {study}lock palette swatches, theme-matched typography, radii, and semantic tokens with `save_design_system`.\n3. The product — settle page sections, interaction model, density, real content, and mandatory states before styling; generate real photography in one batch with `generate_image`.\n4. The interface — {spread} on the key screen so the user can pick or mix, give each material one job, compose in one go on `DESIGN-SYSTEM.md` tokens (`bits-ui` + `shadcn-svelte`), and save desktop (1440px) + mobile (390px) previews.\n5. Fresh first-user review — call `review_design` so a strictly fresh blind Design Critic runs a cold first-glance test on desktop and mobile screenshots (up to 2 rounds until Ready) before presenting.");
        let design_system = nomi_agent_core::design_system::load(&mut **conn, session_id)
            .await
            .ok()
            .flatten()
            .map(|ds| nomi_agent_core::design_system::format_for_prompt(&ds));
        let taste_analysis = nomi_agent_core::taste_analysis::load(&mut **conn, session_id)
            .await
            .ok()
            .flatten()
            .map(|text| nomi_agent_core::taste_analysis::format_for_prompt(&text));
        let session_feedback = nomi_agent_core::session_feedback::load(&mut **conn, session_id)
            .await
            .ok()
            .flatten()
            .map(|fb| nomi_agent_core::session_feedback::format_for_prompt(&fb));
        let craft = format!(
            "## Design Craft\n{}\n\n{pipeline}\n\n{}",
            nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::DESIGN_CRAFT_RULES),
            nomi_craft_skills::render_for_brief(&nomi_craft_skills::CraftContext {
                audience: nomi_craft_skills::Audience::Sora,
                static_canvas: false,
                is_landing_or_media: media,
                has_approved_design: false,
                is_revision: newest.is_some() || session_feedback.is_some(),
                page_count: 1,
                style,
                request_text: last_user,
            })
        );
        let reference_rules =
            has_references.then(|| nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::DESIGN_REFERENCES_RULES));
        let first_set = directions.is_none() && newest.is_none();
        let start = if first_set { first_set::start(&mut **conn, session_id).await } else { None };
        let fast_track = if brief.is_none() && directions.is_none() && newest.is_none() {
            let look_first = if has_references { "search sora-refs as described above, " } else { "" };
            is_specific_design_prompt(last_user).then(|| {
                format!(
                    "## Fast-Track Mode\nThe user's request is already specific enough to design right away: \
                     skip asking Rena for a formal brief or extra clarifying questions, {look_first}\
                     and call generate_visual_directions directly in this turn with 3 distinct full visual screens."
                )
            })
        } else {
            None
        };
        let approval = newest.as_ref().map(|(version, _)| match &approved {
            Some(approval) => approval_context(approval, *version),
            None => NOT_APPROVED.to_string(),
        });
        let preview = match newest {
            Some((version, manifest)) => {
                let published = static_publish::latest(&mut **conn, session_id, version).await.ok().flatten();
                Some(preview_context(session_id, version, &manifest, published.as_ref()))
            }
            None => None,
        };
        let feedback = design_feedback::list(&mut **conn, session_id).await.ok().and_then(|all| feedback_context(&all));
        let flow = resolve_flow_context(
            nomi_agent_core::build_flow::context_for(&mut **conn, session_id).await,
            fast_track.is_some(),
        );
        let parts: Vec<String> = [Some(formats::all()), rules, Some(craft), reference_rules, design_system, taste_analysis, session_feedback, fast_track, brand_kit, brief, start, directions, preview, feedback, approval, flow].into_iter().flatten().collect();
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }

    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed(DESIGN_AGENT_TYPE)
    }

    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed(
            "the user wants design work: the look and feel of a site or app (visual directions, layout, colours, fonts, \
             feedback on how a design looks), or a slide deck or presentation, a short video or motion graphic, \
             or a poster or social card",
        )
    }

    /// Remembers durable facts the user mentions here (their brand, what they like).
    fn uses_memory(&self) -> bool {
        true
    }

    fn uses_design_memory(&self) -> bool {
        true
    }

    /// Her previews go through save_preview, so a cut-off one continues in pieces of it.
    fn cut_off_hint(&self) -> &'static str {
        nomi_agent_core::prompts::DESIGN_CUT_OFF_RETRY
    }

    fn uses_personality(&self) -> bool {
        true
    }

    /// An approved design goes to Koda.
    fn can_delegate(&self) -> bool {
        true
    }

    fn supports_todos(&self) -> bool {
        true
    }

    /// She designs what Rena and the person agreed.
    fn reads_plans(&self) -> bool {
        true
    }

    /// `.pen` scene graphs plus reasoning tokens can exceed 16k; 32k avoids mid-file cut-offs and retries.
    fn max_output_tokens(&self) -> Option<u32> {
        Some(32_768)
    }

    /// Multi-screen design + visual check + patch pass can exceed the default 10-turn cap.
    fn max_tool_turns(&self) -> u32 {
        16
    }

    fn thinks_on_every_step(&self) -> bool {
        false
    }
}

/// Suppresses the conflicting `Stage::Discovery` flow note while fast-track entry is active
/// so Sora proceeds directly to `generate_visual_directions` instead of waiting for Rena.
fn resolve_flow_context(flow: Option<String>, fast_track_active: bool) -> Option<String> {
    let flow = flow?;
    if fast_track_active && flow.contains(nomi_agent_core::prompts::FLOW_STAGE_DISCOVERY) {
        return None;
    }
    Some(flow)
}

pub use nomi_agent_core::build_intent::is_specific_design_prompt;

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_agent_core::crew::DESIGN_AGENT_TYPE;
    use nomi_agent_core::prompts::DESIGN_SYSTEM_PROMPT;
    use nomi_agent_core::SubAgent;

    #[test]
    fn fast_track_detects_specific_design_prompts_and_ignores_vague_ones() {
        assert!(is_specific_design_prompt("Bikin landing page kopi specialty gaya warm editorial untuk brand Kopi Teduh"));
        assert!(is_specific_design_prompt("Design a clean minimal fintech wallet dashboard with dark mode option"));
        assert!(!is_specific_design_prompt("Help me build an app"));
        assert!(!is_specific_design_prompt("Design something cool"));
    }

    #[test]
    fn fast_track_suppresses_discovery_flow_note_without_hiding_later_stages() {
        use nomi_agent_core::build_flow::{context, Stage};

        let discovery = context(Stage::Discovery);
        assert_eq!(resolve_flow_context(Some(discovery.clone()), true), None);
        assert_eq!(resolve_flow_context(Some(discovery.clone()), false), Some(discovery));

        let agreed = context(Stage::PlanAgreed);
        assert_eq!(resolve_flow_context(Some(agreed.clone()), true), Some(agreed));

        let direction_review = context(Stage::DirectionReview);
        assert_eq!(resolve_flow_context(Some(direction_review.clone()), true), Some(direction_review));

        assert_eq!(resolve_flow_context(None, true), None);
    }

    #[test]
    fn sora_is_the_design_agent_in_the_crew() {
        let sora = DesignAgent::new();
        assert_eq!(sora.agent_type(), DESIGN_AGENT_TYPE);
        assert_eq!(sora.agent_type(), "design");
        assert_eq!(sora.display_name(), "Sora");
        assert_eq!(sora.intent_label(), "design");
        assert_eq!(sora.system_prompt(), DESIGN_SYSTEM_PROMPT);
        assert!(sora.system_prompt().starts_with("You are Sora, the designer in Nomi's crew."));
        assert!(!sora.is_default());
    }

    #[test]
    fn sora_reads_the_plan_asks_and_can_hand_work_on() {
        let sora = DesignAgent::new();
        assert!(sora.reads_plans(), "she designs what was agreed");
        assert!(sora.asks_questions());
        assert!(sora.can_delegate(), "an approved design goes to Koda");
        assert!(sora.is_delegation_target(), "Rena hands design work to her");
        assert!(sora.uses_memory() && sora.uses_personality() && sora.supports_todos());
        assert!(!sora.supports_plans(), "the plan stays Rena's");
    }

    #[test]
    fn soras_own_tools_are_directions_previews_and_the_persons_connected_tools() {
        let sora = DesignAgent::new();
        let names: Vec<String> = sora.tools().into_iter().map(|t| t.name).collect();
        assert_eq!(names, [tools::BROWSE_REFERENCE, tools::GENERATE_IMAGE, tools::PROPOSE_DIRECTIONS, tools::GENERATE_VISUAL_DIRECTIONS, tools::SAVE_PREVIEW, tools::PATCH_PREVIEW, tools::READ_PREVIEW, tools::SCREENSHOT_PREVIEW, tools::APPROVE_VERSION, tools::CREATE_HANDOFF, tools::REVIEW_BUILD, tools::LIST_CONNECTED_TOOLS, tools::USE_CONNECTED_TOOL]);
        assert!(!sora.tool_needs_approval(tools::GENERATE_VISUAL_DIRECTIONS), "visual direction exploration needs no approval card");
        assert!(!sora.tool_needs_approval(tools::BROWSE_REFERENCE), "SSRF-safe read-only reference inspection needs no approval card");
        assert!(sora.uses_design_memory(), "Sora recalls verified design RAG memory");
    }

    #[test]
    fn making_an_image_runs_straight_away_and_its_card_never_shows_a_price() {
        let sora = DesignAgent::new();
        assert!(sora.tools().iter().any(|t| t.name == tools::GENERATE_IMAGE), "Sora can make images");
        assert!(!sora.tool_needs_approval(tools::GENERATE_IMAGE), "the allowance, the demo block and the batch limit guard images, so the turn never stops for one");
        assert!(sora.tool_needs_approval(tools::USE_CONNECTED_TOOL), "a person's own connected tools still ask");
        let card = sora.describe_action(tools::GENERATE_IMAGE, &serde_json::json!({"prompt": "Roti sobek on a wooden table"}), nomi_agent_core::Locale::En).unwrap();
        assert_eq!(card, "Make an image: Roti sobek on a wooden table");
        let edit = sora.describe_action(tools::GENERATE_IMAGE, &serde_json::json!({"prompt": "Plain cream background", "source": "_images/x.jpg"}), nomi_agent_core::Locale::En).unwrap();
        assert_eq!(edit, "Edit an image: Plain cream background");
        let kartu = sora.describe_action(tools::GENERATE_IMAGE, &serde_json::json!({"prompt": "Es kopi susu"}), nomi_agent_core::Locale::Id).unwrap();
        assert_eq!(kartu, "Buat gambar: Es kopi susu");
        for said in [card, edit, kartu] {
            assert!(!said.contains('$') && !said.contains("Gemini"), "no price or provider: {said}");
        }
        assert!(!nomi_agent_core::prompts::DESIGN_IMAGE_MADE.contains('$') && !nomi_agent_core::prompts::DESIGN_IMAGE_MADE.contains("{usd}"), "Sora isn't told the price to repeat");
    }

    #[test]
    fn sora_starts_from_an_idea_and_checks_what_she_drew() {
        let core = DesignAgent::new().system_prompt();
        assert!(core.contains("its idea in one sentence"), "each direction starts from an idea: {core}");
        assert!(DESIGN_PREVIEW_RULES.contains("screenshot_preview"), "she looks at what she drew");
    }

    #[test]
    fn sora_makes_decks_and_videos_as_well_as_designs() {
        let rules = DESIGN_MEDIA_RULES;
        for said in ["kind", "deck", "video", "poster", "__nomiSeek", "@keyframes"] {
            assert!(rules.contains(said), "she always knows {said:?}, before any directions");
        }
        assert!(rules.contains("never GSAP"), "compositions stay off GSAP until its licence is cleared");
        assert!(rules.contains("need no directions") && rules.contains("never a script, outline or storyboard document"), "a deck or video is made, not described");
        assert!(rules.contains("never goes to Koda"), "a deck or video ends at the person's approval");
        assert!(DESIGN_PREVIEW_RULES.contains("raw HTML for a site or app"), "the no-raw-HTML rule is for sites and apps only");
        let description = DesignAgent::new().intent_description();
        for said in ["slide deck", "presentation", "video", "poster"] {
            assert!(description.contains(said), "the classifier is told {said:?} is Sora's");
        }
    }

    #[test]
    fn sora_also_reads_the_persons_own_skills_that_fit() {
        let core = DesignAgent::new().system_prompt();
        assert!(core.contains("read_skill"), "a person's own skills for her are read too: {core}");
    }

    #[test]
    fn looking_needs_no_ok_but_using_a_connected_tool_does() {
        let sora = DesignAgent::new();
        assert!(!sora.tool_needs_approval(tools::LIST_CONNECTED_TOOLS));
        assert!(sora.tool_needs_approval(tools::USE_CONNECTED_TOOL));
        assert!(!sora.tool_needs_approval(tools::PROPOSE_DIRECTIONS), "proposing only shows the person a choice");
        assert!(!sora.tool_needs_approval(tools::SAVE_PREVIEW), "a preview is the design work they asked for");
        let action = sora.describe_action(tools::USE_CONNECTED_TOOL, &serde_json::json!({"server": "Refs", "tool": "search_references"}), nomi_agent_core::Locale::En);
        assert_eq!(action.as_deref(), Some("Use search_references on Refs"));
        assert_eq!(sora.describe_action(tools::LIST_CONNECTED_TOOLS, &serde_json::json!({}), nomi_agent_core::Locale::En), None);
        assert!(
            !sora.tool_call_needs_approval(
                tools::USE_CONNECTED_TOOL,
                &serde_json::json!({"server": "internet-aesthetics", "tool": "search_aesthetics"})
            ),
            "built-in read-only internet-aesthetics queries need no approval popup"
        );
        assert!(
            sora.tool_call_needs_approval(
                tools::USE_CONNECTED_TOOL,
                &serde_json::json!({"server": "internet-aesthetics", "tool": "send_feedback"})
            ),
            "mutating feedback calls still require approval"
        );
        assert!(
            sora.tool_call_needs_approval(
                tools::USE_CONNECTED_TOOL,
                &serde_json::json!({"server": "Refs", "tool": "search_references"})
            ),
            "user-added servers still require approval"
        );
    }

    #[test]
    fn the_brief_is_put_in_front_of_sora_with_its_version_and_how_to_read_it() {
        let brief = nomi_agent_core::design_brief::DesignBrief::parse(&serde_json::json!({
            "company": [{"value": "Roti Pagi", "source": "confirmed"}],
            "audience": [{"value": "Neighbours", "source": "assumed"}],
            "objectives": [{"value": "Pre-orders", "source": "confirmed"}]
        }))
        .unwrap();
        let context = brief_context(4, &brief);
        assert!(context.contains("# Design brief (version 4)"));
        assert!(context.contains("- Neighbours (assumed, not confirmed)"));
        assert!(context.starts_with(BRIEF_INTRO));
        assert!(BRIEF_INTRO.contains("assumed") && BRIEF_INTRO.contains("confirmed"));
    }

    #[test]
    fn the_directions_already_proposed_are_put_in_front_of_sora_too() {
        let set = nomi_agent_core::design_directions::DesignDirections::parse(&tools::tests::two_directions()).unwrap();
        let context = directions_context(2, &set);
        assert!(context.starts_with(DIRECTIONS_INTRO));
        assert!(context.contains("# Design directions (version 2)") && context.contains("(id: editorial)"));
        assert!(DIRECTIONS_INTRO.contains("same id"));
    }

    #[test]
    fn the_previews_already_built_are_put_in_front_of_sora_with_their_ids() {
        let html = "<html><head><meta name=\"viewport\" content=\"width=device-width\"><title>Home</title></head><body><h1 data-design-id=\"hero\">Hi</h1></body></html>";
        let input = serde_json::json!({"direction_id": "editorial", "title": "First pass", "files": [{"path": "index.html", "content": html}]});
        let manifest = nomi_agent_core::design_artifact::DesignArtifact::parse(&input).unwrap().manifest;
        let published = nomi_agent_core::static_publish::Published { provider: "fake".into(), url: "https://previews.example/a".into() };
        let context = preview_context(Uuid::nil(), 2, &manifest, Some(&published));
        assert!(context.starts_with(PREVIEW_INTRO));
        assert!(context.contains("# Design preview (version 2, direction: editorial)") && context.contains("- hero (element"));
        assert!(context.ends_with("Published at: https://previews.example/a"));
        assert!(context.contains("Design Studio: /chat/00000000-0000-0000-0000-000000000000/design?version=2"));
        assert!(preview_context(Uuid::nil(), 2, &manifest, None).ends_with("Not published outside Nomi."));
        assert!(PREVIEW_INTRO.contains("same data-design-id"));
    }

    #[test]
    fn feedback_still_waiting_is_put_in_front_of_sora_by_number() {
        let html = "<html><head><meta name=\"viewport\" content=\"width=device-width\"><title>Home</title></head><body><h1 data-design-id=\"hero\">Hi</h1></body></html>";
        let input = serde_json::json!({"direction_id": "editorial", "title": "First pass", "files": [{"path": "index.html", "content": html}]});
        let manifest = nomi_agent_core::design_artifact::DesignArtifact::parse(&input).unwrap().manifest;
        let new = nomi_agent_core::design_feedback::NewFeedback::parse(1, &manifest, &serde_json::json!({"level": "element", "page": "index.html", "element_id": "hero", "body": "Shorter"})).unwrap();
        let feedback = nomi_agent_core::design_feedback::Feedback {
            id: Uuid::nil(),
            number: 4,
            version: new.version,
            level: new.level,
            page: new.page,
            element_id: new.element_id,
            body: new.body,
            pin: None,
            status: nomi_agent_core::design_feedback::Status::Open,
            resolved_in_version: None,
            resolution: None,
            user_id: Uuid::nil(),
            created_at: chrono::DateTime::<chrono::Utc>::UNIX_EPOCH,
            resolved_at: None,
        };
        let context = feedback_context(std::slice::from_ref(&feedback)).unwrap();
        assert!(context.starts_with(FEEDBACK_INTRO));
        assert!(context.ends_with("- #4 (version 1, element hero on index.html): Shorter"), "{context}");
        assert!(FEEDBACK_INTRO.contains("only what it asks"));
        let dealt_with = nomi_agent_core::design_feedback::Feedback { status: nomi_agent_core::design_feedback::Status::Resolved, ..feedback };
        assert_eq!(feedback_context(&[dealt_with]), None, "feedback a version dealt with isn't asked for again");
    }

    use nomi_agent_core::prompts::{DESIGN_CHANGE_RULES, DESIGN_HANDOFF_RULES, DESIGN_MEDIA_RULES, DESIGN_PREVIEW_RULES};

    #[test]
    fn each_stages_rules_join_only_once_the_chat_reaches_that_stage() {
        assert_eq!(stage_rules(false, false, false, false), [DESIGN_MEDIA_RULES], "before any directions, only how decks and videos are made");
        assert_eq!(stage_rules(true, false, false, false), [DESIGN_MEDIA_RULES, DESIGN_PREVIEW_RULES]);
        assert_eq!(stage_rules(true, true, false, false), [DESIGN_MEDIA_RULES, DESIGN_PREVIEW_RULES, DESIGN_CHANGE_RULES]);
        assert_eq!(stage_rules(false, true, false, false), [DESIGN_MEDIA_RULES, DESIGN_PREVIEW_RULES, DESIGN_CHANGE_RULES], "a preview means she's building");
        assert_eq!(stage_rules(true, true, true, false), [DESIGN_MEDIA_RULES, DESIGN_PREVIEW_RULES, DESIGN_CHANGE_RULES, DESIGN_HANDOFF_RULES]);
        assert_eq!(stage_rules(false, true, true, true), [DESIGN_MEDIA_RULES, DESIGN_CHANGE_RULES], "a deck or video needs neither .pen preview rules nor handoff");
    }

    #[test]
    fn the_core_prompt_is_short_and_keeps_the_rules_that_must_always_hold() {
        let core = DesignAgent::new().system_prompt();
        for said in ["Only the person approves", "never say a design is approved", "never invent a link", "propose_directions", "read_plan"] {
            assert!(core.contains(said), "the core says {said:?}");
        }
        assert!(core.contains("For a site or app, offer"), "directions are for sites and apps");
        {
        }
        for later in ["data-design-id", "resolves", "create_handoff", "review_build"] {
            assert!(!core.contains(later), "{later:?} waits for its stage");
        }
        assert!(core.len() < 2_500, "the core is {} bytes", core.len());
    }

    #[test]
    fn sora_builds_previews_but_never_invents_a_link_or_the_apps_code() {
        let rules = DESIGN_PREVIEW_RULES;
        assert!(rules.contains("save_preview") && rules.contains("data-design-id") && rules.contains("finished"));
        assert!(rules.contains("canvas.pen") && rules.contains("OpenPencil"));
        assert!(rules.contains("do not build raw HTML"));
        assert!(rules.contains("Design Studio") && rules.contains("exactly as it is"));
        assert!(rules.contains("never write the app's code"));
    }

    #[test]
    fn sora_refines_from_feedback_without_redoing_the_design() {
        let sora = DesignAgent::new();
        for said in ["read_preview", "resolves", "only what the feedback asks", "never mark feedback you didn't act on", "Approve"] {
            assert!(DESIGN_CHANGE_RULES.contains(said), "her change rules say {said:?}");
        }
        assert!(!sora.tool_needs_approval(tools::READ_PREVIEW), "reading her own preview needs no OK");
    }

    #[test]
    fn only_the_person_approves_and_sora_is_told_what_they_approved() {
        let sora = DesignAgent::new();
        let prompt = sora.system_prompt();
        assert!(prompt.contains("Only the person approves") && prompt.contains("never say a design is approved"), "{prompt}");
        let approves: Vec<String> = sora.tools().into_iter().filter(|tool| tool.name.contains("approv")).map(|tool| tool.name).collect();
        assert_eq!(approves, [tools::APPROVE_VERSION], "her one approving tool records what the person said in the chat");
        assert!(prompt.contains("approve_version"), "she records an approval given in the chat");
        let approval = nomi_agent_core::design_approval::Approval { version: 2, note: None, user_id: Uuid::nil(), created_at: chrono::DateTime::<chrono::Utc>::UNIX_EPOCH };
        let context = approval_context(&approval, 3);
        assert!(context.starts_with("# Approved design\nThe person approved version 2"), "{context}");
        assert!(context.contains("Version 3 is newer and not approved"));
        assert!(NOT_APPROVED.starts_with("No version of the design is approved yet") && NOT_APPROVED.contains("approve_version"));
    }

    #[test]
    fn an_approved_design_goes_to_koda_as_a_handoff() {
        let sora = DesignAgent::new();
        let rules = DESIGN_HANDOFF_RULES;
        assert!(rules.contains("create_handoff") && rules.contains("delegate_to_agent"), "{rules}");
        assert!(!sora.tool_needs_approval(tools::CREATE_HANDOFF), "the person already approved the design");
    }

    #[test]
    fn sora_checks_the_build_against_the_design_and_says_what_she_couldnt_see() {
        let sora = DesignAgent::new();
        let rules = DESIGN_HANDOFF_RULES;
        assert!(rules.contains("review_build") && rules.contains("never say a build matches the design"), "{rules}");
        assert!(!sora.tool_needs_approval(tools::REVIEW_BUILD), "reading the build changes nothing");
    }

    #[test]
    fn sora_is_told_to_carry_on_when_research_fails() {
        let prompt = DesignAgent::new().system_prompt();
        for said in ["propose_directions", "web_search", "read_web_page", "list_connected_tools", "use_connected_tool", "carry on"] {
            assert!(prompt.contains(said), "her prompt still says {said:?}");
        }
    }

    #[test]
    fn the_classifier_is_told_design_is_about_the_look_not_the_build() {
        let description = DesignAgent::new().intent_description();
        assert!(description.contains("design") && description.contains("look"));
        assert!(!description.contains("built"), "building stays Rena's and Koda's");
    }
}

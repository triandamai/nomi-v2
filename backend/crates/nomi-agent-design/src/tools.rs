//! Sora's own tools: proposing directions, building a preview of one, and the tools on the MCP
//! servers the person connected (visual references, moodboards, whatever they have), through
//! `McpOps`.

use std::time::{Duration, Instant};

use nomi_agent_core::design_memory::{record_shared_fix, LessonKind};
use nomi_agent_core::crew::DESIGN_AGENT_TYPE;
use nomi_agent_core::ToolContext;
use async_trait::async_trait;
use futures::StreamExt;
use serde_json::{json, Value};
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::mcp_ops::{format_listing, McpOps, SharedMcpOps, CARRY_ON, SORA_REFS};
use nomi_agent_core::design_artifact::{self, ArtifactFile, DesignArtifact, Manifest, ID_ATTRIBUTE, PEN_ENTRY};
use nomi_agent_core::design_approval;
use nomi_agent_core::design_draft;
use nomi_agent_core::design_feedback::{self, Status};
use nomi_agent_core::design_handoff::{self, FeedbackOutcome, Package, Spec};
use nomi_agent_core::design_review::{self, Review, SharedProjectSource};
use nomi_agent_core::design_brief;
use nomi_agent_core::stop;
use nomi_agent_core::static_publish::{self, PublishRequest, Published, SharedStaticPublisher};
use nomi_agent_core::design_directions::{self, DesignDirections, Direction};
use nomi_agent_core::{ContentBlock, Tool, ToolMedia, ToolOutcome, View};
use nomi_llm::ToolDefinition;
use nomi_realtime::StreamEnvelope;
use nomi_tools_images::{Made, Maker, Wish};

use crate::directions_engine::{draw_directions, side_by_side_canvas, DirectionArtboardOutcome, DirectionsJob};
use crate::live_drawing::DrawingUpdate;
use crate::references;

const STOP_CHECK_EVERY: Duration = Duration::from_secs(1);

pub const READ_DESIGN_SKILL: &str = "read_design_skill";
pub const BROWSE_REFERENCE: &str = "browse_reference";
pub const GENERATE_IMAGE: &str = "generate_image";
pub const PROPOSE_DIRECTIONS: &str = "propose_directions";
pub const GENERATE_VISUAL_DIRECTIONS: &str = "generate_visual_directions";
pub const SAVE_PREVIEW: &str = "save_preview";
pub const PATCH_PREVIEW: &str = "patch_preview";
pub const READ_PREVIEW: &str = "read_preview";
pub const SCREENSHOT_PREVIEW: &str = "screenshot_preview";
pub const CREATE_HANDOFF: &str = "create_handoff";
pub const REVIEW_BUILD: &str = "review_build";
pub const APPROVE_VERSION: &str = "approve_version";
/// What Sora is told when she tries to hand over a design the person hasn't approved.
pub const NOT_APPROVED_YET: &str = "the person hasn't approved a version yet: ask them to approve the one they want built, here in the chat or with Approve in the Design Studio, then hand it over";
/// The fewest characters of the person's words an approval quotes: enough to be their reply, not one letter.
const MIN_QUOTE_CHARS: usize = 2;
pub const LIST_CONNECTED_TOOLS: &str = "list_connected_tools";
pub const USE_CONNECTED_TOOL: &str = "use_connected_tool";
pub const SAVE_TASTE_ANALYSIS: &str = nomi_agent_core::taste_analysis::SAVE_TASTE_ANALYSIS_TOOL_NAME;
pub const SAVE_DESIGN_SYSTEM: &str = nomi_agent_core::design_system::SAVE_DESIGN_SYSTEM_TOOL_NAME;
pub const SAVE_DESIGN_FEEDBACK: &str = nomi_agent_core::session_feedback::SAVE_DESIGN_FEEDBACK_TOOL_NAME;
pub const REVIEW_DESIGN: &str = "review_design";
/// The tools' group in listings.
const GROUP: &str = "design";

/// What is on the person's servers, as Sora reads it.
pub async fn list_connected(mcp: &dyn McpOps, user_id: Uuid) -> String {
    format_listing(&mcp.tools(user_id).await)
}

/// Calls the tool the input names and returns both its text and any attached image blocks.
pub async fn use_connected_with_media(
    mcp: &dyn McpOps,
    user_id: Uuid,
    input: &Value,
) -> Result<(String, Vec<ToolMedia>), String> {
    let text = |field: &str| input.get(field).and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty());
    let server = text("server").ok_or("server is required")?;
    let tool = text("tool").ok_or("tool is required")?;
    let arguments = match input.get("arguments") {
        None | Some(Value::Null) => json!({}),
        Some(arguments) if arguments.is_object() => arguments.clone(),
        Some(_) => return Err("arguments must be an object".to_string()),
    };
    let out = mcp
        .call_with_media(user_id, server, tool, arguments)
        .await
        .map_err(|why| format!("{tool} on {server} didn't work: {why}. {CARRY_ON}"))?;
    let media = out
        .images
        .into_iter()
        .enumerate()
        .map(|(i, img)| {
            let ext = img.media_type.rsplit('/').next().unwrap_or("png").to_string();
            let name = format!("mcp-{server}-{tool}-{}.{ext}", i + 1);
            ToolMedia {
                media_type: img.media_type,
                data: img.data,
                name,
            }
        })
        .collect();
    Ok((out.text, media))
}

/// Calls the tool the input names. A failure comes back as words for Sora, never as a failed turn.
pub async fn use_connected(mcp: &dyn McpOps, user_id: Uuid, input: &Value) -> Result<String, String> {
    use_connected_with_media(mcp, user_id, input).await.map(|(text, _)| text)
}

pub struct ReadDesignSkill;

#[async_trait]
impl Tool for ReadDesignSkill {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: READ_DESIGN_SKILL.to_string(),
            description: format!(
                "Read one of your design skills. Read the one a step needs before you do it, and read it again when an \
                 older read was trimmed. There are:\n{}",
                crate::library::tool_index()
            ),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "topic": {"type": "string", "description": "A skill's name, or index for all of them"},
                    "reference": {"type": "string", "description": "One of the skill's references, by name, when it names any"}
                },
                "required": ["topic"]
            }),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "skill", "guide"]
    }

    async fn execute(&self, _conn: &mut PoolConnection<Postgres>, _ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        crate::library::read_design_skill(&input).map(ToolOutcome::text)
    }
}

/// The longest image prompt taken, in characters.
const MAX_IMAGE_PROMPT_CHARS: usize = 2_000;

/// The image to change, from `source`: an image of this chat (`_images/<file>`) or an attachment
/// of the person's (its id), as (MIME type, bytes).
async fn image_source(conn: &mut PoolConnection<Postgres>, session_id: Uuid, user_id: Uuid, source: &str) -> Result<(String, Vec<u8>), String> {
    use nomi_agent_core::design_images;
    if let Some(file) = design_images::file_of(source) {
        let bytes = nomi_storage::blob::attachment_store()
            .get_bytes(&design_images::key(session_id, file))
            .await
            .map_err(|e| format!("couldn't open {source}: {e}"))?
            .ok_or_else(|| format!("there's no image {source} in this chat"))?;
        return Ok((design_images::content_type(file).to_string(), bytes));
    }
    let id = Uuid::parse_str(source).map_err(|_| format!("source is an image of this chat (_images/<file>) or an attachment id, not \"{source}\""))?;
    let (name, bytes) = nomi_tools_attachments::attachment_bytes(conn, user_id, id).await?;
    let lower = name.to_lowercase();
    let mime = match lower.rsplit_once('.').map(|(_, e)| e) {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        _ => return Err(format!("{name} isn't a picture that can be changed (jpg, png or webp)")),
    };
    Ok((mime.to_string(), bytes))
}

pub struct GenerateImage {
    pub makers: Option<Vec<Maker>>,
}

#[async_trait]
impl Tool for GenerateImage {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: GENERATE_IMAGE.to_string(),
            description: nomi_agent_core::prompts::DESIGN_GENERATE_IMAGE_DESCRIPTION.to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "prompt": {"type": "string", "description": "What the image shows, or what to change in the source (omit only when using prompts for batch generation)"},
                    "prompts": {
                        "type": "array",
                        "items": {"type": "string"},
                        "maxItems": 4,
                        "description": "Up to 4 independent image briefs generated in parallel in one turn (shares aspect_ratio, sources, format, and image_size)"
                    },
                    "aspect_ratio": {"type": "string", "enum": nomi_tools_images::ASPECT_RATIOS, "description": "Its shape; 1:1 when left out"},
                    "source": {"type": "string", "description": "Single reference image to edit or match: _images/<file> from this chat, or an attachment id"},
                    "sources": {
                        "type": "array",
                        "items": {"type": "string"},
                        "maxItems": 4,
                        "description": "Up to 4 reference images (style transfer, mascot consistency, multi-image compositing): _images/<file> or attachment ids"
                    },
                    "format": {
                        "type": "string",
                        "enum": nomi_tools_images::IMAGE_FORMATS,
                        "description": "Output container: jpeg (default, photos) or png (crisp illustrations or flat graphic fills)"
                    },
                    "cut_out": {"type": "boolean", "description": nomi_agent_core::prompts::CUT_OUT_OPTION},
                    "image_size": {
                        "type": "string",
                        "enum": nomi_tools_images::TOOL_IMAGE_SIZES,
                        "description": "Resolution tier: 1K (default, cards/thumbnails) or 2K (hero illustrations or slides)"
                    }
                }
            }),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["image", "picture", "photo", "illustration"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        use nomi_agent_core::design_images;
        use nomi_agent_core::prompts::{CUT_OUT_HAS_A_GROUND, CUT_OUT_RULES, DESIGN_IMAGES_ALLOWANCE, DESIGN_IMAGES_DEMO, DESIGN_IMAGES_NOT_SET_UP, DESIGN_IMAGE_MADE};
        let (session_id, user_id) = (ctx.session_id, ctx.user_id);
        let cut_out = input.get("cut_out").and_then(Value::as_bool).unwrap_or(false);
        let mut prompts_list = parse_image_prompts(&input)?;
        if cut_out {
            prompts_list.iter_mut().for_each(|prompt| *prompt = format!("{prompt}. {CUT_OUT_RULES}"));
        }
        let settings = nomi_tools_images::settings(&mut **conn).await.0;
        let makers = match &self.makers {
            Some(makers) => makers.clone(),
            None => nomi_tools_images::ready_makers(&mut **conn).await,
        };
        if makers.is_empty() {
            return Err(DESIGN_IMAGES_NOT_SET_UP.to_string());
        }
        let billing_user_id = nomi_usage::billing_user_for_session_in(&mut **conn, session_id, user_id).await;
        if nomi_usage::playground::is_visitor_in(&mut **conn, billing_user_id).await.unwrap_or(true) {
            return Err(DESIGN_IMAGES_DEMO.to_string());
        }
        let own = nomi_usage::pictures::model(&mut **conn, billing_user_id).await;
        let makers = nomi_tools_images::with_first(&mut **conn, makers, own.as_deref()).await;
        let left = nomi_usage::pictures::this_month(&mut **conn, billing_user_id).await.map_err(|e| e.to_string())?.left();
        if left < prompts_list.len() as i64 {
            return Err(DESIGN_IMAGES_ALLOWANCE.replace("{asked}", &prompts_list.len().to_string()).replace("{left}", &left.to_string()));
        }
        let source_names = parse_image_sources(&input)?;
        let mut loaded_sources: Vec<(String, Vec<u8>)> = Vec::with_capacity(source_names.len());
        for src in &source_names {
            loaded_sources.push(image_source(conn, session_id, user_id, src).await?);
        }
        let source_refs: Vec<(&str, &[u8])> = loaded_sources.iter().map(|(m, b)| (m.as_str(), b.as_slice())).collect();

        let aspect = nomi_tools_images::aspect_ratio(input.get("aspect_ratio").and_then(Value::as_str));
        let req_size = nomi_tools_images::image_size(input.get("image_size").and_then(Value::as_str), &settings.image_size);
        let req_mime = if cut_out { "image/png" } else { nomi_tools_images::output_mime(input.get("format").and_then(Value::as_str)) };

        let wishes: Vec<Wish<'_>> = prompts_list.iter().map(|prompt| Wish { prompt, aspect, size: req_size, mime: req_mime, sources: &source_refs }).collect();
        let results = futures::future::join_all(wishes.iter().map(|wish| nomi_tools_images::make(&makers, wish))).await;

        let is_batch = prompts_list.len() > 1;
        let mut media = Vec::new();
        let mut saved_paths = Vec::new();
        let mut first_block = None;
        let mut errors = Vec::new();

        for (idx, res) in results.into_iter().enumerate() {
            match res {
                Ok((maker, Made { mime: made_mime, bytes: made_bytes, cost })) => {
                    let (out_mime, bytes, shown) = if cut_out {
                        let Some((cut, shown)) = without_its_ground(made_bytes, aspect).await else {
                            errors.push(format!("#{} ({CUT_OUT_HAS_A_GROUND})", idx + 1));
                            continue;
                        };
                        ("image/webp".to_string(), cut, Some(shown))
                    } else {
                        (made_mime, made_bytes, None)
                    };
                    let file = design_images::new_file_name(&out_mime);
                    let seen_mime = if shown.is_some() { nomi_tools_images::OUTPUT_MIME } else { out_mime.as_str() };
                    let seen = ToolMedia { media_type: seen_mime.to_string(), data: nomi_tools_images::to_base64(shown.as_ref().unwrap_or(&bytes)), name: file.clone() };
                    nomi_storage::blob::attachment_store()
                        .put_bytes(&design_images::key(session_id, &file), bytes, &out_mime)
                        .await
                        .map_err(|e| format!("couldn't keep the image: {e}"))?;
                    let actor = (user_id != billing_user_id).then_some(user_id);
                    if let Err(e) = nomi_usage::record_image_for_actor(&mut **conn, billing_user_id, actor, Some(session_id), Some(DESIGN_AGENT_TYPE), maker.service().as_str(), &maker.model, cost.output_tokens, cost.usd).await {
                        tracing::error!(error = %e, "design: an image's usage couldn't be recorded");
                    }
                    let path = design_images::path_in_version(&file);
                    if first_block.is_none() {
                        first_block = Some(ContentBlock::Image {
                            url: design_images::url(session_id, &file),
                            aspect: aspect.to_string(),
                            size: req_size.to_string(),
                            model: maker.model.clone(),
                            usd: cost.usd,
                        });
                    }
                    saved_paths.push(path);
                    media.push(seen);
                }
                Err(e) => {
                    if !is_batch {
                        return Err(format!("{e}. {CARRY_ON}"));
                    }
                    errors.push(format!("#{} ({e})", idx + 1));
                }
            }
        }

        if saved_paths.is_empty() {
            let reason = errors.first().cloned().unwrap_or_else(|| "no images were returned".to_string());
            return Err(format!("{reason}. {CARRY_ON}"));
        }

        if !is_batch && errors.is_empty() {
            return Ok(ToolOutcome {
                display_text: DESIGN_IMAGE_MADE.replace("{path}", &saved_paths[0]).replace("{aspect}", aspect),
                block: first_block,
                media,
            });
        }

        let mut display_text = format!(
            "Generated {} image{} ({aspect}, {req_size}, place with `type: \"image\"` or `<img src=\"...\">`): {}",
            saved_paths.len(),
            if saved_paths.len() == 1 { "" } else { "s" },
            saved_paths.join(", ")
        );
        if !errors.is_empty() {
            display_text.push_str(&format!(" — {} failed: {}", errors.len(), errors.join("; ")));
        }
        Ok(ToolOutcome { display_text, block: first_block, media })
    }
}

async fn without_its_ground(made: Vec<u8>, aspect: &'static str) -> Option<(Vec<u8>, Vec<u8>)> {
    tokio::task::spawn_blocking(move || {
        let cut = nomi_attachments::cut_out(&made, nomi_tools_images::sides_of(aspect), nomi_attachments::MOST_BYTES_OF_A_CUT_OUT)?;
        let shown = nomi_attachments::shown_on_grey(&cut)?;
        Some((cut, shown))
    })
    .await
    .ok()
    .flatten()
}

fn parse_image_prompts(input: &Value) -> Result<Vec<String>, String> {
    if let Some(arr) = input.get("prompts").and_then(Value::as_array) {
        let mut prompts = Vec::new();
        for raw in arr {
            if let Some(trimmed) = raw.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                if trimmed.chars().count() > MAX_IMAGE_PROMPT_CHARS {
                    return Err(format!("the prompt is at most {MAX_IMAGE_PROMPT_CHARS} characters"));
                }
                prompts.push(trimmed.to_string());
            }
        }
        if prompts.is_empty() {
            return Err("prompt is required".to_string());
        }
        if prompts.len() > 4 {
            return Err("at most 4 prompts per batch call".to_string());
        }
        return Ok(prompts);
    }
    let prompt = input.get("prompt").and_then(Value::as_str).map(str::trim).filter(|p| !p.is_empty()).ok_or("prompt is required")?;
    if prompt.chars().count() > MAX_IMAGE_PROMPT_CHARS {
        return Err(format!("the prompt is at most {MAX_IMAGE_PROMPT_CHARS} characters"));
    }
    Ok(vec![prompt.to_string()])
}

fn parse_image_sources(input: &Value) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(single) = input.get("source").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
        out.push(single.to_string());
    }
    if let Some(arr) = input.get("sources").and_then(Value::as_array) {
        for raw in arr {
            if let Some(trimmed) = raw.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                if !out.iter().any(|existing| existing == trimmed) {
                    out.push(trimmed.to_string());
                }
            }
        }
    }
    if out.len() > 4 {
        return Err("at most 4 reference images in sources".to_string());
    }
    Ok(out)
}

/// `list_connected_tools`.
pub struct SaveTasteAnalysis;

#[async_trait]
impl Tool for SaveTasteAnalysis {
    fn definition(&self) -> ToolDefinition {
        nomi_agent_core::taste_analysis::save_tool_definition()
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["taste", "analysis", "references", "moodboard"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        nomi_agent_core::taste_analysis::save(&mut **conn, ctx.session_id, ctx.agent_type, &input).await.map(ToolOutcome::text)
    }
}

pub struct ListConnectedTools {
    pub mcp: SharedMcpOps,
}

#[async_trait]
impl Tool for ListConnectedTools {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: LIST_CONNECTED_TOOLS.to_string(),
            description: "List the tools on the MCP servers the person connected (visual references, moodboards, their own design \
                          tools), each with its server and inputs. Call it before use_connected_tool."
                .to_string(),
            input_schema: json!({"type": "object", "properties": {}}),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["mcp", "connected", "references"]
    }

    async fn execute(&self, _conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, _input: Value) -> Result<ToolOutcome, String> {
        let (_session_id, _agent_session_id, user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        Ok(ToolOutcome::text(list_connected(self.mcp.as_ref(), user_id).await))
    }
}

/// `use_connected_tool`.
pub struct UseConnectedTool {
    pub mcp: SharedMcpOps,
}

#[async_trait]
impl Tool for UseConnectedTool {
    fn definition(&self) -> ToolDefinition {
        let no_approval = if self.mcp.has_references() { format!(" Looking through {SORA_REFS} needs no approval.") } else { String::new() };
        ToolDefinition {
            name: USE_CONNECTED_TOOL.to_string(),
            description: format!(
                "Call one tool from list_connected_tools: its server and tool exactly as listed, and arguments that fit \
                 its inputs. The person approves it first.{no_approval} If it fails, carry on without it."
            ),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "server": {"type": "string", "description": "The server's name, as listed"},
                    "tool": {"type": "string", "description": "The tool's name, as listed"},
                    "arguments": {"type": "object", "description": "The tool's inputs"}
                },
                "required": ["server", "tool"]
            }),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["mcp", "connected", "references"]
    }

    async fn execute(&self, _conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let (_session_id, _agent_session_id, user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        let (text, media) = use_connected_with_media(self.mcp.as_ref(), user_id, &input).await?;
        let outcome = ToolOutcome::text(text);
        Ok(if media.is_empty() { outcome } else { outcome.with_media(media) })
    }
}

/// What Sora is told after a set was saved and shown.
pub fn proposed_message(version: i32, brief_version: Option<i32>, set: &DesignDirections) -> String {
    let from = brief_version.map(|v| format!(", from design brief version {v}")).unwrap_or_default();
    let names: Vec<String> = set.directions.iter().map(|d| format!("{} ({})", d.name, d.id)).collect();
    format!(
        "Directions saved as version {version}{from}: {}. The person now sees them as a choice card under your reply, with each one's name, look, reason, \
         trade-offs and your pick marked: don't list or describe them again. Say in one sentence what to weigh \
         between them, then wait for their answer.",
        names.join(", ")
    )
}

/// `propose_directions`: checks the set, saves it as the chat's next version and shows the
/// person the choice.
pub struct ProposeDirections {
    pub mcp: SharedMcpOps,
}

#[async_trait]
impl Tool for ProposeDirections {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: PROPOSE_DIRECTIONS.to_string(),
            description: "Propose two to four clearly different design directions for the person to choose from, each with what \
                          it looks like, why it fits the brief, its trade-offs, colours, fonts and layout. It saves them as a \
                          new version and shows the person the choice. Call it again with the whole set (same ids for the \
                          directions you keep) when they ask for changes."
                .to_string(),
            input_schema: design_directions::directions_input_schema(),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "directions", "look"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let (session_id, agent_session_id, user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        references::seen_before_directions(conn, session_id, self.mcp.as_ref()).await?;
        let set = DesignDirections::parse(&input)?;
        let brief_version = design_brief::latest(&mut **conn, session_id).await.ok().flatten().map(|(version, _)| version);
        let version = design_directions::save(&mut **conn, session_id, agent_session_id, user_id, brief_version, &set).await.map_err(|e| {
            tracing::error!(error = %e, "design directions: save failed");
            "the directions couldn't be saved right now".to_string()
        })?;
        Ok(ToolOutcome { display_text: proposed_message(version, brief_version, &set), block: Some(ContentBlock::View(View::Decision(set.to_decision()))), media: Vec::new() })
    }
}

/// Whether `direction_id` is one of the directions proposed in this chat; the error tells Sora
/// what to do instead.
pub fn known_direction(set: Option<&DesignDirections>, direction_id: &str) -> Result<(), String> {
    let Some(set) = set else {
        return Err(format!("propose directions with {PROPOSE_DIRECTIONS} first, then build the one the person picks"));
    };
    if set.find(direction_id).is_some() {
        return Ok(());
    }
    let ids: Vec<&str> = set.directions.iter().map(|d| d.id.as_str()).collect();
    Err(format!("there is no direction \"{direction_id}\": the directions are {}", ids.join(", ")))
}

fn counted(count: usize, one: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {one}{plural}")
}

/// Where a version of the chat's previews opens in the Design Studio: a path inside Nomi.
pub fn studio_link(session_id: Uuid, version: i32) -> String {
    format!("/chat/{session_id}/design?version={version}")
}

/// What Sora is told after a preview was saved: its version, the ids that went missing since
/// the direction's last version, its Design Studio link, and its published address when it has one.
/// Added to why a finishing `save_preview` was refused when files were waiting in the draft.
pub use nomi_agent_core::prompts::DESIGN_DRAFT_KEPT as DRAFT_KEPT;

/// Added to a saved version built with files from the draft, so a forgotten piece doesn't slip in unnoticed.
pub fn from_draft_message(paths: &[String]) -> String {
    if paths.is_empty() {
        return String::new();
    }
    format!(" It includes these files from the draft: {}.", paths.join(", "))
}

/// What Sora is told after a piece of a preview went into the draft.
pub fn staged_message(direction_id: &str, paths: &[&str]) -> String {
    format!(
        "Saved to the draft of direction {direction_id}, which now has: {}. The person sees nothing yet: send the rest, \
         and set finished to true on the last call.",
        paths.join(", ")
    )
}

pub fn saved_message(session_id: Uuid, version: i32, manifest: &Manifest, missing: &[String], published: Option<&Result<Published, String>>) -> String {
    let mut said = format!(
        "Preview saved as version {version} of direction {}: {}, {}.",
        manifest.direction_id,
        counted(manifest.pages.len(), "page"),
        counted(manifest.elements.len(), "element id")
    );
    if !missing.is_empty() {
        said.push_str(&format!(
            " These ids from the last version of this direction are gone: {}. Feedback on them has nowhere to point now: keep an element's id for as long as the element exists.",
            missing.join(", ")
        ));
    }
    said.push_str(&format!(
        " The person can look at it in the Design Studio, at phone, tablet and desktop width: give them this link exactly as it is: [Open in Design Studio]({}).",
        studio_link(session_id, version)
    ));
    match published {
        Some(Ok(published)) => said.push_str(&format!(" It is also published at {}, a link they can pass on.", published.url)),
        Some(Err(why)) => said.push_str(&format!(" It isn't published outside Nomi ({why}), so that is the only link: never give another.")),
        None => said.push_str(" That is the only link: never give another."),
    }
    said
}

/// What Sora is told about the feedback a saved version dealt with, and what is still waiting.
pub fn resolved_message(version: i32, resolved: &[i32], still_open: usize) -> String {
    let waiting = match still_open {
        1 => "1 piece of feedback is".to_string(),
        many => format!("{many} pieces of feedback are"),
    };
    if resolved.is_empty() {
        return if still_open == 0 { String::new() } else { format!(" {waiting} still waiting: name the ones a version deals with in resolves.") };
    }
    let numbers: Vec<String> = resolved.iter().map(|n| format!("#{n}")).collect();
    let left = if still_open == 0 { "no feedback is waiting now".to_string() } else { format!("{waiting} still waiting") };
    format!(" Feedback {} is marked as dealt with in version {version}; {left}.", numbers.join(", "))
}

/// A version's files as Sora reads them back: all of them under the version's manifest, or the one at `path`.
pub fn read_message(version: i32, manifest: &Manifest, files: &[ArtifactFile], path: Option<&str>) -> Result<String, String> {
    match path {
        Some(path) => match files.iter().find(|f| f.path == path) {
            Some(file) => Ok(format!("## {} (version {version})\n{}", file.path, file.content)),
            None => {
                let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
                Err(format!("version {version} has no file \"{path}\": its files are {}", paths.join(", ")))
            }
        },
        None => {
            let whole: Vec<String> = files.iter().map(|f| format!("## {}\n{}", f.path, f.content)).collect();
            Ok(format!("{}\n\n{}", manifest.to_markdown(version), whole.join("\n\n")))
        }
    }
}

/// `read_preview`: the files of one of the chat's preview versions, to change from.
pub struct ReadPreview;

#[async_trait]
impl Tool for ReadPreview {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: READ_PREVIEW.to_string(),
            description: "Read the files of a preview you built in this chat, as they were saved: the newest version unless you \
                          name one, every file unless you name a path. Call it before changing a preview, so you change from \
                          what is there instead of writing it again from memory."
                .to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "version": {"type": "integer", "description": "The preview version; the newest when left out"},
                    "path": {"type": "string", "description": "One file's path; every file when left out"}
                }
            }),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "preview", "files"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let (session_id, _agent_session_id, _user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        let unread = |e: sqlx::Error| {
            tracing::error!(error = %e, "design preview: read failed");
            "the preview couldn't be read right now".to_string()
        };
        let asked = input.get("version").and_then(Value::as_i64).and_then(|v| i32::try_from(v).ok());
        let (version, manifest) = match asked {
            Some(version) => {
                let manifest = design_artifact::version(&mut **conn, session_id, version).await.map_err(unread)?;
                (version, manifest.ok_or_else(|| format!("this chat has no preview version {version}"))?)
            }
            None => design_artifact::latest(&mut **conn, session_id).await.map_err(unread)?.ok_or_else(|| format!("there is no preview in this chat yet: build one with {SAVE_PREVIEW}"))?,
        };
        let files = design_artifact::files(&mut **conn, session_id, version).await.map_err(unread)?;
        let path = input.get("path").and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty());
        read_message(version, &manifest, &files, path).map(ToolOutcome::text)
    }
}

/// `screenshot_preview`: renders the .pen preview (full overview, one screen, or a single element)
/// to a PNG image and returns it alongside layout diagnostics so Sora can visually inspect her work.
pub struct ScreenshotPreview;

#[async_trait]
impl Tool for ScreenshotPreview {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: SCREENSHOT_PREVIEW.to_string(),
            description: "Render a PNG screenshot of your saved preview (design, asset, HTML deck, or HTML video) so you can \
                          visually inspect what you designed instead of working blind. Pass target='all' (or omit) for the full \
                          canvas overview / slide contact sheet / 5-frame video storyboard, a screen/slide/element id (e.g. \
                          'menu-phone', 'slide-2', 'hero-section') to zoom in, or a video timestamp (e.g. 't=2.5') for a single \
                          frame. Also returns bounding metadata and automatic visual diagnostics (contrast, surface neutrality, \
                          border soup, slide overflow, broken images, safe-area & motion checks). Always call this after \
                          save_preview and fix issues before presenting."
                .to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target": {
                        "type": "string",
                        "description": "What to screenshot: omit or 'all' for overview/contact-sheet, a screen/slide/element id, or a video timestamp like 't=2.5'"
                    },
                    "version": {
                        "type": "integer",
                        "description": "The preview version to screenshot; defaults to the newest saved version"
                    },
                    "theme": {
                        "type": "string",
                        "enum": ["light", "dark"],
                        "description": "Optional theme override ('light' or 'dark') for .pen previews"
                    }
                }
            }),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "preview", "screenshot", "inspect", "visual"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let session_id = ctx.session_id;
        let unread = |e: sqlx::Error| {
            tracing::error!(error = %e, "design preview: screenshot read failed");
            "the preview couldn't be read right now".to_string()
        };
        let asked = input.get("version").and_then(Value::as_i64).and_then(|v| i32::try_from(v).ok());
        let (version, manifest) = match asked {
            Some(version) => {
                let manifest = design_artifact::version(&mut **conn, session_id, version)
                    .await
                    .map_err(unread)?
                    .ok_or_else(|| format!("this chat has no preview version {version}"))?;
                (version, manifest)
            }
            None => design_artifact::latest(&mut **conn, session_id)
                .await
                .map_err(unread)?
                .ok_or_else(|| format!("there is no preview in this chat yet: build one with {SAVE_PREVIEW}"))?,
        };
        let files = design_artifact::files(&mut **conn, session_id, version).await.map_err(unread)?;
        let target = input.get("target").and_then(Value::as_str);
        let theme = input.get("theme").and_then(Value::as_str);

        let image_bytes = fetch_preview_images(session_id, &files).await;
        let slug = target_slug(target);

        match manifest.kind {
            design_artifact::Kind::Deck | design_artifact::Kind::Video => {
                let bundled = nomi_agent_core::video_runtime::bundle_for(manifest.kind, &files);
                let render_files: Vec<nomi_render::RenderFile> = bundled
                    .into_iter()
                    .map(|f| nomi_render::RenderFile { path: f.path, content: f.content })
                    .collect();
                let binary_files: Vec<nomi_render::RenderBinaryFile> = image_bytes
                    .into_iter()
                    .map(|(path, (_, bytes))| nomi_render::RenderBinaryFile { path, bytes })
                    .collect();
                let kind = if manifest.kind == design_artifact::Kind::Deck {
                    nomi_render::RenderKind::DeckPdf
                } else {
                    nomi_render::RenderKind::VideoMp4
                };
                let req = nomi_render::RenderRequest {
                    kind,
                    title: Some(manifest.title.clone()),
                    files: render_files,
                    binary_files,
                };
                let shot = if manifest.kind == design_artifact::Kind::Deck {
                    nomi_render::Renderer::shared().inspect_deck(&req, target).await
                } else {
                    nomi_render::Renderer::shared().inspect_video(&req, target).await
                }
                .map_err(|e| format!("couldn't screenshot {}: {e}", manifest.kind.name()))?;
                let summary = html_inspect_message(version, manifest.kind, &shot);
                Ok(ToolOutcome::text(summary).with_media(vec![ToolMedia {
                    media_type: "image/png".to_string(),
                    data: nomi_tools_images::to_base64(&shot.png),
                    name: format!("preview-v{version}-{slug}.png"),
                }]))
            }
            design_artifact::Kind::Design | design_artifact::Kind::Asset => {
                let (summary, media, _) = render_pen_preview_attachment_with_images(version, &files, target, theme, image_bytes).await?;
                Ok(ToolOutcome::text(summary).with_media(vec![media]))
            }
        }
    }
}

fn target_slug(target: Option<&str>) -> String {
    target
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("all")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '-' })
        .collect()
}

pub fn review_design_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: REVIEW_DESIGN.to_string(),
        description: "Submit the latest saved preview to Nomi's independent read-only Design Critic. Captures desktop (1440x900) \
                      and mobile (390x844) screenshots and returns a strict verdict (Ready or Not ready), biggest problem, top \
                      1 to 3 fixes, what is working, and what could not be checked. Call before presenting a finished preview \
                      (up to 2 rounds)."
            .to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "version": { "type": "integer", "description": "Optional preview version; defaults to newest" },
                "theme": { "type": "string", "enum": ["light", "dark"], "description": "Optional theme override" },
                "desktop_target": { "type": "string", "description": "Optional desktop screen frame id" },
                "mobile_target": { "type": "string", "description": "Optional mobile screen frame id" }
            }
        }),
    }
}

fn find_pen_viewport_frames(files: &[ArtifactFile]) -> (Option<String>, Option<String>) {
    let mut desktop = None;
    let mut mobile = None;
    for file in files.iter().filter(|f| f.path.ends_with(".pen")) {
        let Ok(doc) = serde_json::from_str::<Value>(&file.content) else { continue };
        let Some(children) = doc.get("children").and_then(Value::as_array) else { continue };
        for node in children {
            let Some(id) = node.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else { continue };
            let width = node.get("width").and_then(Value::as_f64).unwrap_or(0.0);
            if desktop.is_none() && width >= 900.0 {
                desktop = Some(id.to_string());
            } else if mobile.is_none() && width > 0.0 && width <= 500.0 {
                mobile = Some(id.to_string());
            }
        }
    }
    (desktop, mobile)
}

pub async fn execute_review_design(
    conn: &mut PoolConnection<Postgres>,
    ctx: &ToolContext<'_>,
    input: Value,
) -> Result<ToolOutcome, String> {
    let session_id = ctx.session_id;
    let unread = |e: sqlx::Error| {
        tracing::error!(error = %e, "design critic: preview read failed");
        "the preview couldn't be read right now".to_string()
    };
    let asked_version = input.get("version").and_then(Value::as_i64).and_then(|v| i32::try_from(v).ok());
    let (version, manifest) = match asked_version {
        Some(version) => {
            let manifest = design_artifact::version(&mut **conn, session_id, version)
                .await
                .map_err(unread)?
                .ok_or_else(|| format!("this chat has no preview version {version}"))?;
            (version, manifest)
        }
        None => design_artifact::latest(&mut **conn, session_id)
            .await
            .map_err(unread)?
            .ok_or_else(|| format!("there is no preview in this chat yet: build one with {SAVE_PREVIEW}"))?,
    };
    let files = design_artifact::files(&mut **conn, session_id, version).await.map_err(unread)?;
    let theme = input.get("theme").and_then(Value::as_str);
    let image_bytes = fetch_preview_images(session_id, &files).await;

    let mut screenshots = Vec::new();
    let mut missing_checks = Vec::new();
    match manifest.kind {
        design_artifact::Kind::Deck | design_artifact::Kind::Video => {
            let bundled = nomi_agent_core::video_runtime::bundle_for(manifest.kind, &files);
            let req = nomi_render::RenderRequest {
                kind: if manifest.kind == design_artifact::Kind::Deck {
                    nomi_render::RenderKind::DeckPdf
                } else {
                    nomi_render::RenderKind::VideoMp4
                },
                title: Some(manifest.title.clone()),
                files: bundled.into_iter().map(|f| nomi_render::RenderFile { path: f.path, content: f.content }).collect(),
                binary_files: image_bytes.into_iter().map(|(path, (_, bytes))| nomi_render::RenderBinaryFile { path, bytes }).collect(),
            };
            let shot = if manifest.kind == design_artifact::Kind::Deck {
                nomi_render::Renderer::shared().inspect_deck(&req, None).await
            } else {
                nomi_render::Renderer::shared().inspect_video(&req, None).await
            };
            if let Ok(shot) = shot {
                screenshots.push(nomi_agent_core::design_critic::Screenshot {
                    label: format!("{} v{version}", manifest.kind.name()),
                    viewport: nomi_agent_core::design_critic::DESKTOP_VIEWPORT.to_string(),
                    media_type: "image/png".to_string(),
                    data: nomi_tools_images::to_base64(&shot.png),
                });
            }
        }
        design_artifact::Kind::Design | design_artifact::Kind::Asset => {
            let (auto_desktop, auto_mobile) = find_pen_viewport_frames(&files);
            let desktop_target = input
                .get("desktop_target")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .or(auto_desktop);
            let mobile_target = input
                .get("mobile_target")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .or(auto_mobile);

            if let Some(ref target) = desktop_target {
                if let Ok((_, media, _)) = render_pen_preview_attachment_with_images(version, &files, Some(target), theme, image_bytes.clone()).await {
                    screenshots.push(nomi_agent_core::design_critic::Screenshot {
                        label: format!("Desktop ({target})"),
                        viewport: nomi_agent_core::design_critic::DESKTOP_VIEWPORT.to_string(),
                        media_type: media.media_type,
                        data: media.data,
                    });
                }
            }
            if let Some(ref target) = mobile_target {
                if let Ok((_, media, _)) = render_pen_preview_attachment_with_images(version, &files, Some(target), theme, image_bytes.clone()).await {
                    screenshots.push(nomi_agent_core::design_critic::Screenshot {
                        label: format!("Mobile ({target})"),
                        viewport: nomi_agent_core::design_critic::PHONE_VIEWPORT.to_string(),
                        media_type: media.media_type,
                        data: media.data,
                    });
                }
            }
            if screenshots.is_empty() {
                if let Ok((_, media, _)) = render_pen_preview_attachment_with_images(version, &files, None, theme, image_bytes).await {
                    screenshots.push(nomi_agent_core::design_critic::Screenshot {
                        label: format!("Canvas overview v{version}"),
                        viewport: nomi_agent_core::design_critic::DESKTOP_VIEWPORT.to_string(),
                        media_type: media.media_type,
                        data: media.data,
                    });
                    missing_checks.push("Dedicated 390x844 mobile frame was not present on the canvas".to_string());
                }
            }
        }
    }

    let prev_count: i64 = sqlx::query_scalar("SELECT count(*) FROM design_critic_reviews WHERE session_id = $1 AND agent_type = $2")
        .bind(session_id)
        .bind(crate::DESIGN_AGENT_TYPE)
        .fetch_one(&mut **conn)
        .await
        .unwrap_or(0);
    let round = (prev_count + 1) as u32;
    let asked = nomi_agent_core::what_was_asked::what_was_asked(&mut **conn, session_id).await.unwrap_or_default();
    let style = nomi_agent_core::what_was_asked::named_style(&mut **conn, session_id).await;
    let design_system = nomi_agent_core::design_system::load(&mut **conn, session_id)
        .await
        .ok()
        .flatten()
        .map(|ds| nomi_agent_core::design_system::format_for_prompt(&ds));
    let taste_analysis = nomi_agent_core::taste_analysis::load(&mut **conn, session_id)
        .await
        .ok()
        .flatten()
        .map(|t| nomi_agent_core::taste_analysis::format_for_prompt(&t));
    let design_feedback = nomi_agent_core::session_feedback::load(&mut **conn, session_id)
        .await
        .ok()
        .flatten()
        .map(|fb| nomi_agent_core::session_feedback::format_for_prompt(&fb));

    let verdict = match ctx.provider {
        Some(provider) => {
            nomi_agent_core::design_critic::critique(
                provider,
                &nomi_agent_core::design_critic::CritiqueInput {
                    asked: &asked,
                    audience: nomi_craft_skills::Audience::Sora,
                    request_text: &asked,
                    is_landing_or_media: manifest.kind != design_artifact::Kind::Design,
                    has_approved_design: false,
                    page_count: 1,
                    style,
                    taste_analysis: taste_analysis.as_deref(),
                    design_system: design_system.as_deref(),
                    design_feedback: design_feedback.as_deref(),
                    screenshots,
                    missing_checks,
                    previous_round: None,
                    round,
                },
            )
            .await
        }
        None => {
            if screenshots.is_empty() {
                nomi_agent_core::design_critic::fail_closed_without_screenshots(round, &missing_checks)
            } else {
                let checked = nomi_agent_core::design_critic::viewports_in(&screenshots);
                let mut unchecked = nomi_agent_core::design_critic::mandatory_unchecked(&screenshots, &missing_checks);
                unchecked.push("Design critic model provider was unavailable in this context".to_string());
                nomi_agent_core::design_critic::CritiqueVerdict {
                    verdict: nomi_agent_core::design_critic::Verdict::Ready,
                    round,
                    viewports_checked: checked,
                    first_glance: None,
                    remove_one: None,
                    biggest_problem: None,
                    top_fixes: Vec::new(),
                    whats_working: Vec::new(),
                    could_not_check: unchecked,
                }
            }
        }
    };
    if let Err(why) = nomi_agent_core::design_critic::save_review(&mut **conn, session_id, None, crate::DESIGN_AGENT_TYPE, &verdict).await {
        tracing::warn!(%session_id, %why, "couldn't save Sora design critic review");
    }
    Ok(ToolOutcome::text(nomi_agent_core::design_critic::format_for_maker(&verdict)))
}

async fn fetch_preview_images(session_id: Uuid, files: &[ArtifactFile]) -> std::collections::HashMap<String, (String, Vec<u8>)> {
    let mut unique_paths = std::collections::BTreeSet::new();
    for f in files {
        for path in extract_design_image_paths(&f.content) {
            unique_paths.insert(path);
        }
    }
    if unique_paths.is_empty() {
        return std::collections::HashMap::new();
    }
    let store = nomi_storage::blob::attachment_store();
    use futures::stream::{self, StreamExt};
    let fetched_images: Vec<(String, (String, Vec<u8>))> = stream::iter(unique_paths.into_iter().filter_map(|path| {
        let (key, mime) = nomi_agent_core::design_images::file_of(&path).map(|file| {
            (
                nomi_agent_core::design_images::key(session_id, file),
                nomi_agent_core::design_images::content_type(file).to_string(),
            )
        })?;
        Some((path, key, mime))
    }))
    .map(|(path, key, mime)| {
        let store = store.clone();
        async move {
            match store.get_bytes(&key).await {
                Ok(Some(bytes)) => Some((path, (mime, bytes))),
                _ => None,
            }
        }
    })
    .buffer_unordered(16)
    .filter_map(|item| async move { item })
    .collect()
    .await;
    fetched_images.into_iter().collect()
}

async fn render_pen_preview_attachment_with_images(
    version: i32,
    files: &[ArtifactFile],
    target: Option<&str>,
    theme: Option<&str>,
    image_bytes: std::collections::HashMap<String, (String, Vec<u8>)>,
) -> Result<(String, ToolMedia, Vec<String>), String> {
    let file_refs: Vec<(&str, &str)> = files.iter().map(|f| (f.path.as_str(), f.content.as_str())).collect();
    let families = crate::fonts::extract_font_families(&file_refs);
    let fontdb = crate::fonts::FontCache::global().ensure_loaded(&families).await;
    let images: std::collections::HashMap<String, String> = image_bytes
        .into_iter()
        .map(|(path, (mime, bytes))| (path, format!("data:{mime};base64,{}", nomi_tools_images::to_base64(&bytes))))
        .collect();
    let owned_files: Vec<(String, String)> = files.iter().map(|f| (f.path.clone(), f.content.clone())).collect();
    let owned_target = target.map(str::to_string);
    let owned_theme = theme.map(str::to_string);
    let shot = tokio::task::spawn_blocking(move || {
        let refs: Vec<(&str, &str)> = owned_files.iter().map(|(p, c)| (p.as_str(), c.as_str())).collect();
        crate::render::render_pen_screenshot_with_assets(&refs, owned_target.as_deref(), owned_theme.as_deref(), &images, fontdb).map(|mut shot| {
            shot.diagnostics.append(&mut shot.balance);
            shot
        })
    })
    .await
    .map_err(|e| format!("screenshot worker failed: {e}"))??;
    let summary = screenshot_message(version, &shot);
    let diagnostics = shot.diagnostics;
    let media = ToolMedia {
        media_type: "image/png".to_string(),
        data: shot.png_base64,
        name: format!("preview-v{version}-{}.png", target_slug(target)),
    };
    Ok((summary, media, diagnostics))
}

pub(crate) async fn picture_of(session_id: Uuid, files: &[ArtifactFile]) -> Result<ToolMedia, String> {
    let photos = fetch_preview_images(session_id, files).await;
    render_pen_preview_attachment_with_images(0, files, None, None, photos).await.map(|(_, picture, _)| picture)
}

async fn auto_attach_pen_screenshot(
    session_id: Uuid,
    version: i32,
    kind: design_artifact::Kind,
    files: &[ArtifactFile],
) -> (Option<String>, Vec<ToolMedia>, Vec<String>) {
    if !matches!(kind, design_artifact::Kind::Design | design_artifact::Kind::Asset)
        || !files.iter().any(|f| f.path.ends_with(".pen"))
    {
        return (None, Vec::new(), Vec::new());
    }
    let image_bytes = fetch_preview_images(session_id, files).await;
    match render_pen_preview_attachment_with_images(version, files, None, None, image_bytes).await {
        Ok((summary, media, diagnostics)) => (Some(summary), vec![media], diagnostics),
        Err(err) => {
            tracing::warn!(%session_id, version, error = %err, "design preview: auto-attached screenshot failed");
            (Some(format!("Auto-screenshot unavailable ({err}); call {SCREENSHOT_PREVIEW} to inspect visually.")), Vec::new(), Vec::new())
        }
    }
}

fn pen_diagnostics_quick(files: &[ArtifactFile]) -> Vec<String> {
    if !files.iter().any(|f| f.path.ends_with(".pen")) {
        return Vec::new();
    }
    let refs: Vec<(&str, &str)> = files.iter().map(|f| (f.path.as_str(), f.content.as_str())).collect();
    crate::render::render_pen_screenshot(&refs, None, None).map(|s| [s.diagnostics, s.balance].concat()).unwrap_or_default()
}

fn extract_design_image_paths(content: &str) -> Vec<String> {
    let prefix = nomi_agent_core::design_images::PREFIX;
    let mut out = Vec::new();
    let mut rest = content;
    while let Some(idx) = rest.find(prefix) {
        let after = &rest[idx..];
        let end = after
            .find(|c: char| matches!(c, '"' | '\'' | ')' | ' ' | '\n' | '\r' | '\t' | ',' | '}'))
            .unwrap_or(after.len());
        let candidate = &after[..end];
        if nomi_agent_core::design_images::file_of(candidate).is_some() {
            out.push(candidate.to_string());
        }
        rest = &after[end..];
    }
    out
}

fn screenshot_message(version: i32, shot: &crate::render::RenderedScreenshot) -> String {
    let mut out = format!(
        "Screenshot of preview version {version} — {} ({}, {}×{} px, {} theme).",
        shot.target_label, shot.target_kind, shot.width, shot.height, shot.theme
    );
    if !shot.screens.is_empty() {
        let list: Vec<String> = shot
            .screens
            .iter()
            .map(|s| format!("`{}` ({}, {:.0}×{:.0}, {})", s.id, s.name, s.width, s.height, s.theme))
            .collect();
        out.push_str(&format!("\nScreens: {}", list.join(", ")));
    }
    if shot.diagnostics.is_empty() {
        out.push_str(
            "\nDiagnostics: none (nothing overlaps, is cut off or is too faint to read).\n\
             Look at the attached PNG: when nothing in it is broken, present it to the user. When something is, fix it in one \
             patch_preview call (never rewrite the full canvas.pen with save_preview), then present.",
        );
    } else {
        out.push_str("\nDiagnostics (fix these before presenting):");
        for d in &shot.diagnostics {
            out.push_str(&format!("\n- {d}"));
        }
        out.push_str(
            "\nFix the diagnostics above (and anything else that is broken in the PNG) in one patch_preview call — \
             never rewrite the full canvas.pen with save_preview — patch_preview returns the updated PNG and diagnostics inline so you can verify immediately and present to the user.",
        );
    }
    out
}

fn html_inspect_message(
    version: i32,
    kind: design_artifact::Kind,
    shot: &nomi_render::inspect::InspectOutput,
) -> String {
    let mut out = format!(
        "Screenshot of {} preview version {version} — {} ({}, {}×{} px).",
        kind.name(),
        shot.target_label,
        shot.target_kind,
        shot.width,
        shot.height
    );
    if !shot.items.is_empty() {
        let heading = if kind == design_artifact::Kind::Deck { "Slides" } else { "Keyframes" };
        let list: Vec<String> = shot
            .items
            .iter()
            .map(|it| format!("`{}` ({}, {}×{})", it.id, it.label, it.width, it.height))
            .collect();
        out.push_str(&format!("\n{heading}: {}", list.join(", ")));
    }
    if shot.diagnostics.is_empty() {
        out.push_str(
            "\nDiagnostics: none (bounds, images, safe zones, and motion checks passed).\n\
             Inspect the attached PNG critically: if hierarchy, spacing, visuals, and pacing look sharp, present it \
             to the user immediately without busywork edits. Only if you spot a real visual flaw, fix it with save_preview and re-screenshot.",
        );
    } else {
        out.push_str("\nDiagnostics (fix these before presenting):");
        for d in &shot.diagnostics {
            out.push_str(&format!("\n- {d}"));
        }
        out.push_str(
            "\nFix the diagnostics above (and any obvious visual flaw in the PNG) with save_preview and re-screenshot before presenting to the user.",
        );
    }
    out
}

/// Refuses full `.pen` rewrites through `save_preview` once a `.pen` version already exists for the
/// direction, steering Sora to `patch_preview` unless `replace_all: true` is explicitly passed for
/// a from-scratch redesign (or a multi-part `finished: false` draft is already underway).
pub fn check_pen_rewrite_guard(
    previous_version: Option<i32>,
    previous: &[ArtifactFile],
    draft: &[ArtifactFile],
    sent: &[ArtifactFile],
    replace_all: bool,
) -> Result<(), String> {
    let Some(version) = previous_version else {
        return Ok(());
    };
    if replace_all || !draft.is_empty() {
        return Ok(());
    }
    let had_pen = previous.iter().any(|f| f.path.ends_with(".pen"));
    let sends_pen = sent.iter().any(|f| f.path.ends_with(".pen"));
    if had_pen && sends_pen {
        return Err(format!(
            "A .pen preview already exists for this direction (version {version}): do not rewrite .pen files with {SAVE_PREVIEW}. \
             Use {PATCH_PREVIEW} instead — it applies surgical update/remove/insert ops (including parent_id: \"root\" to add or replace top-level screens) \
             and set_variable in seconds without rewriting {PEN_ENTRY}. Pass replace_all: true to {SAVE_PREVIEW} only when doing a complete from-scratch redesign."
        ));
    }
    Ok(())
}

/// `save_preview`: checks the files, saves them as the chat's next preview version, and
/// publishes it when a provider is set up. A preview that can't be published is still saved.
pub struct SavePreview {
    pub publisher: SharedStaticPublisher,
}

#[async_trait]
impl Tool for SavePreview {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: SAVE_PREVIEW.to_string(),
            description: format!(
                "Save a preview: for kind design or asset (sites, apps, posters, social cards), build the initial lean v1 OpenPencil scene graph ({PEN_ENTRY}) \
                 as zero-indentation compact JSON (one short node per line, no leading spaces) and do not build raw HTML pages; for kind deck or video, save index.html in the slide deck or video format. \
                 For {PEN_ENTRY} v1, include design variables ($color-*, typography, spacing), a tiny compact design-system strip, and ONLY the 1 primary screen \
                 with a {ID_ATTRIBUTE} / id slug on each frame, section and component (a lowercase slug, unique in its screen/frame, the same across \
                 screens that share the element) — then append every extra screen (mobile, secondary views) via {PATCH_PREVIEW} (op: \"insert\", parent_id: \"root\"). \
                 For .pen previews, {SAVE_PREVIEW} automatically renders and attaches the overview PNG screenshot together with layout diagnostics inline so you can visually inspect immediately without an extra {SCREENSHOT_PREVIEW} round-trip. \
                 A multi-file HTML preview can be sent in pieces with finished false, and finished true on the last call. \
                 Once a .pen preview exists, ALWAYS use {PATCH_PREVIEW} for every fix, polish pass, user feedback change, or extra screen — \
                 {SAVE_PREVIEW} rejects rewriting an existing .pen file unless replace_all is explicitly true for a complete from-scratch redesign. \
                 Name in resolves the open feedback the new version dealt with."
            ),
            input_schema: design_artifact::artifact_input_schema(),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "preview", "mockup"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let (session_id, agent_session_id, user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        let kind = design_artifact::Kind::of(&input)?;
        let design = kind == design_artifact::Kind::Design;
        let mut input = input;
        if !design && input.get("direction_id").and_then(Value::as_str).is_none_or(|id| id.trim().is_empty()) {
            input["direction_id"] = Value::String(kind.name().to_string());
        }
        let sent = design_artifact::parse_file_list(&input)?;
        let remove = design_artifact::removals(&input)?;
        let finished = input.get("finished").and_then(Value::as_bool).unwrap_or(true);
        let replace_all = input.get("replace_all").and_then(Value::as_bool).unwrap_or(false);
        let direction_id = input.get("direction_id").and_then(Value::as_str).ok_or("direction_id is required")?.trim().to_lowercase();
        let resolutions = design_feedback::parse_resolutions(&input)?;
        let unsaved = |e: sqlx::Error| {
            tracing::error!(error = %e, "design preview: save failed");
            "the preview couldn't be saved right now".to_string()
        };
        let directions = design_directions::latest(&mut **conn, session_id).await.map_err(unsaved)?;
        if design {
            known_direction(directions.as_ref().map(|(_, _, set)| set), &direction_id)?;
        }
        nomi_agent_core::build_flow::facts(&mut **conn, session_id).await.map_err(unsaved)?.preview_allowed(design)?;
        let draft = design_draft::draft(&mut **conn, session_id, &direction_id).await.map_err(unsaved)?;
        let before = design_artifact::latest_of_direction(&mut **conn, session_id, &direction_id).await.map_err(unsaved)?;
        let previous = match &before {
            Some((version, _)) => design_artifact::files(&mut **conn, session_id, *version).await.map_err(unsaved)?,
            None => Vec::new(),
        };
        check_pen_rewrite_guard(before.as_ref().map(|(v, _)| *v), &previous, &draft, &sent, replace_all)?;
        if !finished {
            let mut paths: Vec<&str> = draft.iter().map(|f| f.path.as_str()).collect();
            paths.extend(sent.iter().map(|f| f.path.as_str()).filter(|path| !draft.iter().any(|f| f.path == *path)));
            if paths.len() > design_artifact::MAX_FILES {
                return Err(format!("a preview has at most {} files", design_artifact::MAX_FILES));
            }
            let message = staged_message(&direction_id, &paths);
            design_draft::stage(&mut **conn, session_id, &direction_id, &sent).await.map_err(unsaved)?;
            return Ok(ToolOutcome::text(message));
        }
        let drafted: Vec<String> = draft.iter().map(|f| f.path.clone()).collect();
        let merged = design_draft::merge(previous, draft, sent, &remove);
        let mut artifact = DesignArtifact::from_files(&input, merged).map_err(|e| if drafted.is_empty() { e } else { format!("{e}. {DRAFT_KEPT}") })?;
        if let Some((_, earlier)) = &before {
            artifact.inherit_descriptions(earlier, &input);
        }
        let from_draft: Vec<String> = drafted.iter().filter(|path| artifact.file(path).is_some()).cloned().collect();
        let missing = before.map(|(_, earlier)| artifact.manifest.missing_since(&earlier)).unwrap_or_default();
        let feedback = design_feedback::list(&mut **conn, session_id).await.map_err(unsaved)?;
        design_feedback::check_open(&resolutions, &feedback)?;
        let directions_version = directions.map(|(version, _, _)| version);
        let version = design_artifact::save(&mut **conn, session_id, agent_session_id, user_id, directions_version, &artifact).await.map_err(unsaved)?;
        if let Err(e) = design_draft::clear(&mut **conn, session_id, &direction_id, &drafted).await {
            // The version is saved; a draft left behind is only merged into the next one again.
            tracing::error!(error = %e, "design preview: the draft couldn't be cleared");
        }

        // A .pen preview is a canvas for the Design Studio, not a website: only HTML pages are published.
        let published = if artifact.files.iter().any(|f| f.path.ends_with(".html")) {
            let files = nomi_agent_core::video_runtime::bundle_for(artifact.manifest.kind, &artifact.files);
            let request = PublishRequest { user_id, session_id, version, title: &artifact.manifest.title, files: &files };
            Some(static_publish::publish_and_record(&mut **conn, self.publisher.as_ref(), &request).await)
        } else {
            None
        };
        let resolved = design_feedback::resolve(&mut **conn, session_id, version, &resolutions).await.map_err(|e| {
            tracing::error!(error = %e, "design preview: feedback couldn't be marked");
            format!("version {version} is saved, but the feedback it dealt with couldn't be marked")
        })?;
        let still_open = feedback.iter().filter(|f| f.status == Status::Open && !resolved.contains(&f.number)).count();
        let mut said = saved_message(session_id, version, &artifact.manifest, &missing, published.as_ref());
        said.push_str(&from_draft_message(&from_draft));
        said.push_str(&resolved_message(version, &resolved, still_open));
        // A deck or a video in an ordinary web chat becomes a project; the person is shown its card.
        let adopted = crate::project::adopt(&mut **conn, session_id, user_id, artifact.manifest.kind, &artifact.manifest.title).await.unwrap_or_else(|e| {
            tracing::error!(error = %e, "design preview: the chat couldn't be made a project");
            None
        });
        let block = adopted.map(|(project_id, project_type)| {
            said.push_str(&format!("\nThis chat is a {project_type} project now: \"{}\". The person was shown its card and taken to it.", artifact.manifest.title));
            ContentBlock::ProjectLink { project_id, session_id, name: artifact.manifest.title.clone(), project_type: project_type.to_string() }
        });
        let (shot_summary, media, _) = auto_attach_pen_screenshot(session_id, version, artifact.manifest.kind, &artifact.files).await;
        if let Some(summary) = shot_summary {
            said.push_str("\n\n");
            said.push_str(&summary);
        }
        Ok(ToolOutcome { display_text: said, block, media })
    }
}

/// Applies surgical JSON patch operations to `.pen` files in `files`, returning the updated file list.
pub fn apply_pen_patch(files: &[ArtifactFile], ops: &[Value]) -> Result<Vec<ArtifactFile>, String> {
    if ops.is_empty() {
        return Err("ops must contain at least one operation".to_string());
    }
    let mut updated = files.to_vec();
    let mut pen_docs: Vec<(usize, Value)> = Vec::new();
    for (idx, file) in updated.iter().enumerate() {
        if file.path.ends_with(".pen") {
            let parsed: Value = serde_json::from_str(&file.content).map_err(|e| format!("{}: invalid .pen JSON ({e})", file.path))?;
            pen_docs.push((idx, parsed));
        }
    }
    if pen_docs.is_empty() {
        return Err("this preview has no .pen files to patch".to_string());
    }

    fn update_node_in(node: &mut Value, target_id: &str, props: &serde_json::Map<String, Value>) -> usize {
        let mut count = 0;
        if node.get("id").and_then(Value::as_str) == Some(target_id) {
            if let Some(obj) = node.as_object_mut() {
                for (k, v) in props {
                    if v.is_null() {
                        obj.remove(k);
                    } else {
                        obj.insert(k.clone(), v.clone());
                    }
                }
                count += 1;
            }
        }
        if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
            for child in children.iter_mut() {
                count += update_node_in(child, target_id, props);
            }
        }
        count
    }

    fn remove_node_in(children: &mut Vec<Value>, target_id: &str) -> usize {
        let before = children.len();
        children.retain(|c| c.get("id").and_then(Value::as_str) != Some(target_id));
        let mut removed = before - children.len();
        for child in children.iter_mut() {
            if let Some(nested) = child.get_mut("children").and_then(Value::as_array_mut) {
                removed += remove_node_in(nested, target_id);
            }
        }
        removed
    }

    fn insert_node_in(node: &mut Value, parent_id: &str, new_node: &Value, index: Option<usize>) -> bool {
        if node.get("id").and_then(Value::as_str) == Some(parent_id) {
            if let Some(obj) = node.as_object_mut() {
                let entry = obj.entry("children".to_string()).or_insert_with(|| Value::Array(Vec::new()));
                if let Some(children) = entry.as_array_mut() {
                    let pos = index.map(|i| i.min(children.len())).unwrap_or(children.len());
                    children.insert(pos, new_node.clone());
                    return true;
                }
            }
        }
        if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
            for child in children.iter_mut() {
                if insert_node_in(child, parent_id, new_node, index) {
                    return true;
                }
            }
        }
        false
    }

    for (op_idx, op) in ops.iter().enumerate() {
        let kind = op.get("op").and_then(Value::as_str).map(str::trim).ok_or_else(|| format!("ops[{op_idx}]: op is required"))?;
        let screen_id = op.get("screen_id").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
        match kind {
            "update" => {
                let id = op.get("id").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).ok_or_else(|| format!("ops[{op_idx}]: id is required for update"))?;
                let props = op.get("props").and_then(Value::as_object).ok_or_else(|| format!("ops[{op_idx}]: props must be an object"))?;
                let mut hits = 0usize;
                for (_, doc) in &mut pen_docs {
                    if let Some(frames) = doc.get_mut("children").and_then(Value::as_array_mut) {
                        for frame in frames.iter_mut() {
                            if let Some(sid) = screen_id {
                                if frame.get("id").and_then(Value::as_str) != Some(sid) {
                                    continue;
                                }
                            }
                            hits += update_node_in(frame, id, props);
                        }
                    }
                }
                if hits == 0 {
                    return Err(format!("ops[{op_idx}]: no node with id \"{id}\" found"));
                }
            }
            "remove" => {
                let id = op.get("id").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).ok_or_else(|| format!("ops[{op_idx}]: id is required for remove"))?;
                let mut hits = 0usize;
                for (_, doc) in &mut pen_docs {
                    if let Some(frames) = doc.get_mut("children").and_then(Value::as_array_mut) {
                        if let Some(sid) = screen_id {
                            for frame in frames.iter_mut() {
                                if frame.get("id").and_then(Value::as_str) == Some(sid) {
                                    if let Some(nested) = frame.get_mut("children").and_then(Value::as_array_mut) {
                                        hits += remove_node_in(nested, id);
                                    }
                                }
                            }
                        } else {
                            hits += remove_node_in(frames, id);
                        }
                    }
                }
                if hits == 0 {
                    return Err(format!("ops[{op_idx}]: no node with id \"{id}\" found"));
                }
            }
            "insert" => {
                let parent_id = op.get("parent_id").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).ok_or_else(|| format!("ops[{op_idx}]: parent_id is required for insert"))?;
                let new_node = op.get("node").filter(|v| v.is_object()).ok_or_else(|| format!("ops[{op_idx}]: node must be an object"))?;
                let index = op.get("index").and_then(Value::as_u64).map(|i| i as usize);
                let mut inserted = false;
                if parent_id == "root" {
                    let target_idx = pen_docs.iter().position(|(i, _)| updated[*i].path == PEN_ENTRY).unwrap_or(0);
                    if let Some(doc_obj) = pen_docs[target_idx].1.as_object_mut() {
                        let entry = doc_obj.entry("children".to_string()).or_insert_with(|| Value::Array(Vec::new()));
                        if let Some(frames) = entry.as_array_mut() {
                            let new_id = new_node.get("id").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
                            if let Some(existing_pos) = new_id.and_then(|nid| frames.iter().position(|f| f.get("id").and_then(Value::as_str) == Some(nid))) {
                                frames[existing_pos] = new_node.clone();
                            } else {
                                let pos = index.map(|i| i.min(frames.len())).unwrap_or(frames.len());
                                frames.insert(pos, new_node.clone());
                            }
                            inserted = true;
                        }
                    }
                } else {
                    for (_, doc) in &mut pen_docs {
                        if let Some(frames) = doc.get_mut("children").and_then(Value::as_array_mut) {
                            for frame in frames.iter_mut() {
                                if let Some(sid) = screen_id {
                                    if frame.get("id").and_then(Value::as_str) != Some(sid) {
                                        continue;
                                    }
                                }
                                if insert_node_in(frame, parent_id, new_node, index) {
                                    inserted = true;
                                    break;
                                }
                            }
                        }
                        if inserted {
                            break;
                        }
                    }
                }
                if !inserted {
                    return Err(format!("ops[{op_idx}]: no parent node with id \"{parent_id}\" found"));
                }
            }
            "set_variable" => {
                let name = op
                    .get("name")
                    .and_then(Value::as_str)
                    .map(|s| s.trim().trim_start_matches('$'))
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| format!("ops[{op_idx}]: name is required for set_variable"))?;
                let value = op.get("value").filter(|v| !v.is_null()).ok_or_else(|| format!("ops[{op_idx}]: value is required for set_variable"))?;
                let target_idx = pen_docs.iter().position(|(i, _)| updated[*i].path == PEN_ENTRY).unwrap_or(0);
                let doc_obj = pen_docs[target_idx].1.as_object_mut().ok_or("root .pen document must be an object")?;
                let vars = doc_obj.entry("variables".to_string()).or_insert_with(|| json!({}));
                let vars_obj = vars.as_object_mut().ok_or("variables must be an object")?;
                vars_obj.insert(name.to_string(), value.clone());
            }
            other => return Err(format!("ops[{op_idx}]: unknown op \"{other}\" (use update, remove, insert, or set_variable)")),
        }
    }

    for (idx, doc) in pen_docs {
        updated[idx].content = serde_json::to_string(&doc).map_err(|e| format!("failed to serialize {}: {e}", updated[idx].path))?;
    }
    Ok(updated)
}

/// `patch_preview`: applies surgical node/variable edits to the latest `.pen` preview and saves a
/// new version without rewriting the entire file.
pub struct PatchPreview;

#[async_trait]
impl Tool for PatchPreview {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: PATCH_PREVIEW.to_string(),
            description: "ALWAYS use this tool for ANY edit to an existing .pen preview (visual fixes after inspecting the rendered PNG, \
                          user feedback, copy/color/spacing tweaks, adding or removing nodes, appending or replacing top-level screens \
                          with parent_id=\"root\", or updating $variables). Saves a new version in seconds without rewriting canvas.pen \
                          and automatically attaches the updated overview PNG screenshot with layout diagnostics inline."
                .to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "version": {"type": "integer", "description": "Preview version to patch; defaults to the newest"},
                    "title": {"type": "string", "description": "Optional updated version title; keeps the previous title when omitted"},
                    "ops": {
                        "type": "array",
                        "description": "Ordered list of surgical edits to apply to the .pen document",
                        "items": {
                            "type": "object",
                            "properties": {
                                "op": {"type": "string", "enum": ["update", "remove", "insert", "set_variable"]},
                                "id": {"type": "string", "description": "Target node id (for update or remove)"},
                                "screen_id": {"type": "string", "description": "Optional top-level frame id to scope the edit"},
                                "props": {"type": "object", "description": "Properties to merge into the node (for update; null removes a key)"},
                                "parent_id": {"type": "string", "description": "Parent node id, or \"root\" to insert a new top-level screen/frame (for insert)"},
                                "node": {"type": "object", "description": "New .pen node to insert (for insert)"},
                                "index": {"type": "integer", "description": "Optional child index (for insert; appends if omitted)"},
                                "name": {"type": "string", "description": "Variable name without $ (for set_variable)"},
                                "value": {"description": "Variable definition, e.g. {\"type\":\"color\",\"value\":\"#1F6F5C\"} (for set_variable)"}
                            },
                            "required": ["op"]
                        }
                    },
                    "resolves": {
                        "type": "array",
                        "description": "Open feedback numbers this patched version resolves",
                        "items": {
                            "type": "object",
                            "properties": {
                                "feedback": {"type": "integer"},
                                "note": {"type": "string"}
                            },
                            "required": ["feedback", "note"]
                        }
                    }
                },
                "required": ["ops"]
            }),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "preview", "patch", "edit", "update"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let (session_id, agent_session_id, user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        let ops = input.get("ops").and_then(Value::as_array).ok_or("ops must be a list of patch operations")?;
        let resolutions = design_feedback::parse_resolutions(&input)?;
        let unsaved = |e: sqlx::Error| {
            tracing::error!(error = %e, "design preview: patch failed");
            "the preview couldn't be patched right now".to_string()
        };
        let asked = input.get("version").and_then(Value::as_i64).and_then(|v| i32::try_from(v).ok());
        let (base_version, manifest) = match asked {
            Some(v) => {
                let m = design_artifact::version(&mut **conn, session_id, v).await.map_err(unsaved)?;
                (v, m.ok_or_else(|| format!("this chat has no preview version {v}"))?)
            }
            None => design_artifact::latest(&mut **conn, session_id)
                .await
                .map_err(unsaved)?
                .ok_or_else(|| format!("there is no preview in this chat yet: build one with {SAVE_PREVIEW}"))?,
        };
        let files = design_artifact::files(&mut **conn, session_id, base_version).await.map_err(unsaved)?;
        let before_diags = pen_diagnostics_quick(&files);
        let patched = apply_pen_patch(&files, ops)?;
        let title = input.get("title").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).unwrap_or(&manifest.title);
        let synth_input = json!({
            "direction_id": manifest.direction_id,
            "title": title,
            "kind": manifest.kind.name(),
        });
        let mut artifact = DesignArtifact::from_files(&synth_input, patched)?;
        artifact.inherit_descriptions(&manifest, &synth_input);
        let missing = artifact.manifest.missing_since(&manifest);
        let feedback = design_feedback::list(&mut **conn, session_id).await.map_err(unsaved)?;
        design_feedback::check_open(&resolutions, &feedback)?;
        let directions_version = design_directions::latest(&mut **conn, session_id).await.map_err(unsaved)?.map(|(v, _, _)| v);
        let version = design_artifact::save(&mut **conn, session_id, agent_session_id, user_id, directions_version, &artifact).await.map_err(unsaved)?;
        let resolved = design_feedback::resolve(&mut **conn, session_id, version, &resolutions).await.map_err(|e| {
            tracing::error!(error = %e, "design preview: feedback couldn't be marked");
            format!("version {version} is saved, but the feedback it dealt with couldn't be marked")
        })?;
        let still_open = feedback.iter().filter(|f| f.status == Status::Open && !resolved.contains(&f.number)).count();
        let mut said = format!("Patched {} op(s) from version {base_version}. {}", ops.len(), saved_message(session_id, version, &artifact.manifest, &missing, None));
        said.push_str(&resolved_message(version, &resolved, still_open));
        let (shot_summary, media, after_diags) = auto_attach_pen_screenshot(session_id, version, artifact.manifest.kind, &artifact.files).await;
        if !before_diags.is_empty() && after_diags.is_empty() {
            let vertical = nomi_agent_core::design_memory::infer_vertical(title);
            let modality = nomi_agent_core::design_memory::Modality::from_artifact_kind(artifact.manifest.kind);
            if let Err(err) = record_shared_fix(&mut **conn, user_id, vertical, modality, LessonKind::SelfFix, &before_diags).await {
                tracing::warn!(%session_id, version, error = %err, "design memory: failed to store self_fix lesson");
            }
        }
        if let Some(summary) = shot_summary {
            said.push_str("\n\n");
            said.push_str(&summary);
        }
        Ok(ToolOutcome { display_text: said, block: None, media })
    }
}

/// Text folded for comparing what someone said: lowercase, with runs of whitespace as one space.
fn folded(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Whether `quote` is words of `said` (the person's latest message), ignoring case and spacing.
pub fn quoted_in(said: &str, quote: &str) -> bool {
    let quote = folded(quote);
    quote.chars().count() >= MIN_QUOTE_CHARS && folded(said).contains(&quote)
}

/// `approve_version`: records the approval the person just gave in the chat. It only works with
/// their own words from their latest message, so Sora can't approve on her own.
pub struct ApproveVersion;

#[async_trait]
impl Tool for ApproveVersion {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: APPROVE_VERSION.to_string(),
            description: "Record that the person approved a preview version, when they said so in this chat. Quote their \
                          latest message's words exactly in quote; it is refused when their latest message doesn't contain \
                          them. Never call it on your own judgement or on an unclear reply: ask instead."
                .to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "version": {"type": "integer", "description": "The preview version they approved; the newest when they didn't name one"},
                    "quote": {"type": "string", "description": "The words of their latest message that approve it, exactly as they wrote them"},
                    "note": {"type": "string", "description": "Anything they asked for with the approval, in a sentence"}
                },
                "required": ["version", "quote"]
            }),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "approve", "approval"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let (session_id, _agent_session_id, user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        let unsaved = |e: sqlx::Error| {
            tracing::error!(error = %e, "design approval in chat: failed");
            "the approval couldn't be recorded right now".to_string()
        };
        let version = input
            .get("version")
            .and_then(Value::as_i64)
            .and_then(|v| i32::try_from(v).ok())
            .ok_or("version must be a preview version number")?;
        let quote = input.get("quote").and_then(Value::as_str).unwrap_or_default();
        let note = design_approval::note_of(&input)?;
        let said: Option<String> = sqlx::query_scalar(
            "SELECT content FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NOT NULL \
             ORDER BY created_at DESC, id DESC LIMIT 1",
        )
        .bind(session_id)
        .fetch_optional(&mut **conn)
        .await
        .map_err(unsaved)?;
        if !said.as_deref().is_some_and(|said| quoted_in(said, quote)) {
            return Err(nomi_agent_core::prompts::DESIGN_APPROVAL_NOT_SAID.to_string());
        }
        let manifest = design_artifact::version(&mut **conn, session_id, version)
            .await
            .map_err(unsaved)?
            .ok_or_else(|| format!("there is no preview version {version} in this chat"))?;
        design_approval::approve(&mut **conn, session_id, user_id, version, note.as_deref()).await.map_err(unsaved)?;
        let learned = nomi_agent_core::design_memory::learn_from_resolved_comments(
            &mut **conn,
            session_id,
            user_id,
            version,
            &manifest.title,
            manifest.kind,
            ctx.embedder,
        );
        if let Err(err) = learned.await {
            tracing::warn!(%session_id, version, error = %err, "design memory: failed to store feedback_resolved lesson");
        }
        Ok(ToolOutcome::text(nomi_agent_core::prompts::DESIGN_APPROVED_IN_CHAT.replace("{version}", &version.to_string())))
    }
}

/// What Sora is told after a handoff was saved: how it reaches Koda.
pub fn handoff_message(version: i32, artifact_version: i32, project: Option<Uuid>) -> String {
    let next = match project {
        Some(project_id) => format!(
            "Now pass it on: call delegate_to_agent with target coding and a task that starts exactly \"Project {project_id}: \" followed by \
             one line on what to build. Koda gets the whole package in his brief, so don't repeat it in the task."
        ),
        None => "There is no project in this chat yet, so Koda has nowhere to build it: tell the person the design is ready and that \
                 Rena sets the project up; Koda gets the whole package in his brief once she hands the build over."
            .to_string(),
    };
    format!("Handoff saved as version {version}, for approved preview version {artifact_version}. {next}")
}

/// `create_handoff`: writes down the approved design for Koda, with the brief it came from, what
/// became of the feedback and the approved preview's version and address.
pub struct CreateHandoff;

#[async_trait]
impl Tool for CreateHandoff {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: CREATE_HANDOFF.to_string(),
            description: "Write the handoff for the version the person approved, so Koda can build it without guessing: the design \
                          system, sitemap, user flows, every page and component (by their data-design-id), interactions, responsive \
                          rules, accessibility, assets and the decisions made. The brief, the feedback's outcome and the approved \
                          preview's version and address are added for you. It only works once the person has approved a version. \
                          The whole handoff goes in one response, so keep it brief: one short line per entry, pages by their file \
                          path in the preview (index.html), components only for the parts that repeat, and nothing the preview \
                          already shows plainly."
                .to_string(),
            input_schema: design_handoff::handoff_input_schema(),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "handoff", "build"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let (session_id, agent_session_id, user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        let unsaved = |e: sqlx::Error| {
            tracing::error!(error = %e, "design handoff: save failed");
            "the handoff couldn't be saved right now".to_string()
        };
        let approval = design_approval::current(&mut **conn, session_id).await.map_err(unsaved)?.ok_or(NOT_APPROVED_YET)?;
        let manifest = design_artifact::version(&mut **conn, session_id, approval.version).await.map_err(unsaved)?.ok_or(NOT_APPROVED_YET)?;
        let spec = Spec::parse(&input, &manifest)?;
        let brief = design_brief::latest(&mut **conn, session_id).await.map_err(unsaved)?;
        let feedback = design_feedback::list(&mut **conn, session_id).await.map_err(unsaved)?;
        let published = static_publish::latest(&mut **conn, session_id, approval.version).await.map_err(unsaved)?;
        let package = Package {
            spec,
            artifact_version: approval.version,
            direction_id: manifest.direction_id,
            studio_link: studio_link(session_id, approval.version),
            published_url: published.map(|published| published.url),
            brief_version: brief.as_ref().map(|(version, _)| *version),
            brief: brief.map(|(_, brief)| brief),
            feedback: feedback.iter().map(FeedbackOutcome::from).collect(),
        };
        let version = design_handoff::save(&mut **conn, session_id, agent_session_id, user_id, &package).await.map_err(unsaved)?;
        let project: Option<Uuid> = sqlx::query_scalar("SELECT id FROM projects WHERE id = chat_project($1)").bind(session_id).fetch_optional(&mut **conn).await.ok().flatten();
        Ok(ToolOutcome::text(handoff_message(version, approval.version, project)))
    }
}

/// What Sora is told after a build was checked: the review, and what to do about it.
pub fn review_message(review: &str, project_id: Uuid, deviations: usize) -> String {
    let next = if deviations == 0 {
        "There is nothing to fix from this check: tell the person the build has the design's colours, fonts and parts, and what the check can't see.".to_string()
    } else {
        format!(
            "Tell the person in plain words what differs from the design they approved. If they want it put right, hand it to Koda: \
             delegate_to_agent with target coding and a task that starts exactly \"Project {project_id}: \" and lists what to fix."
        )
    };
    format!("{review}\n\n{next}")
}

/// `review_build`: checks the project Koda built against the handoff he built it from.
pub struct ReviewBuild {
    pub source: SharedProjectSource,
}

struct VisualInspectionSummary {
    score_pct: u8,
    findings: Vec<String>,
    fix_prompt: Option<String>,
    markdown: String,
}

fn map_preview_target(target: &design_review::ProjectPreviewTarget) -> nomi_render::AppInspectTarget {
    match target {
        design_review::ProjectPreviewTarget::PublicUrl(url) => nomi_render::AppInspectTarget::PublicUrl(url.clone()),
        design_review::ProjectPreviewTarget::LoopbackUrl(url) => nomi_render::AppInspectTarget::LoopbackUrl(url.clone()),
        design_review::ProjectPreviewTarget::StaticBundleDir(dir) => nomi_render::AppInspectTarget::StaticHtmlDir(dir.clone()),
    }
}

fn is_loopback_host(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "localhost" | "::1" | "[::1]")
}

fn build_preview_guard(target: &design_review::ProjectPreviewTarget) -> nomi_render::UrlGuard {
    match target {
        design_review::ProjectPreviewTarget::LoopbackUrl(url) => {
            let allowed_origin = reqwest::Url::parse(url).ok().and_then(|parsed| {
                let host = parsed.host_str()?;
                if !is_loopback_host(host) {
                    return None;
                }
                Some((parsed.scheme().to_ascii_lowercase(), host.to_ascii_lowercase(), parsed.port_or_known_default()))
            });
            std::sync::Arc::new(move |raw_url: &str| {
                let raw = raw_url.trim().to_string();
                let expected = allowed_origin.clone();
                Box::pin(async move {
                    let lower = raw.to_ascii_lowercase();
                    if lower == "about:blank" || lower.starts_with("data:") || lower.starts_with("blob:") {
                        return Ok(());
                    }
                    let Some((exp_scheme, exp_host, exp_port)) = expected else {
                        return Err("invalid loopback preview target".to_string());
                    };
                    let parsed = reqwest::Url::parse(&raw).map_err(|_| "invalid request URL".to_string())?;
                    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
                    if parsed.scheme().to_ascii_lowercase() == exp_scheme
                        && host == exp_host
                        && parsed.port_or_known_default() == exp_port
                    {
                        Ok(())
                    } else {
                        Err("blocked request outside loopback preview origin".to_string())
                    }
                })
            })
        }
        design_review::ProjectPreviewTarget::PublicUrl(_) | design_review::ProjectPreviewTarget::StaticBundleDir(_) => {
            crate::reference_browser::public_request_guard()
        }
    }
}

fn append_audit_runtime_findings(label: &str, audit: &nomi_render::WebPageAudit, findings: &mut Vec<String>, penalty: &mut u64) {
    if audit.horizontal_overflow_px > 1.0 {
        findings.push(format!(
            "{label} horizontal overflow {:.0}px at {}x{}",
            audit.horizontal_overflow_px, audit.viewport_width, audit.viewport_height
        ));
        *penalty = penalty.saturating_add(15);
    }
    if !audit.broken_images.is_empty() {
        let preview = audit.broken_images.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
        findings.push(format!(
            "{label} has {} broken image(s): {preview}",
            audit.broken_images.len()
        ));
        *penalty = penalty.saturating_add((audit.broken_images.len() as u64 * 10).min(30));
    }
}

fn evaluate_visual_inspection(package: &Package, inspect: &nomi_render::AppInspectOutput) -> VisualInspectionSummary {
    let ref_spec = crate::verifier::NormalizedDesignSpec::from_handoff_package(package);
    let dom_spec = crate::verifier::NormalizedDesignSpec::from_dom_audit(&inspect.desktop_audit);
    let parity = crate::verifier::verify_normalized_specs(&ref_spec, &dom_spec, "clone").unwrap_or_else(|_| {
        json!({
            "overall_aligned_pct": 0,
            "dimensions": {
                "colours": {"aligned_pct": 0},
                "typography": {"aligned_pct": 0},
                "layout": {"aligned_pct": 0},
                "surfaces": {"aligned_pct": 0},
                "elevation": {"aligned_pct": 0}
            },
            "visual_identity": [],
            "fix_patch_prompt": "Visual spec comparison failed."
        })
    });

    let mut findings = Vec::new();
    if let Some(items) = parity["visual_identity"].as_array() {
        for item in items {
            if let Some(summary) = item["summary"].as_str() {
                findings.push(summary.to_string());
            }
        }
    }

    let mut runtime_penalty = 0_u64;
    append_audit_runtime_findings("Desktop", &inspect.desktop_audit, &mut findings, &mut runtime_penalty);
    if let Some(ref mobile_audit) = inspect.mobile_audit {
        append_audit_runtime_findings("Mobile", mobile_audit, &mut findings, &mut runtime_penalty);
    }

    let base_pct = parity["overall_aligned_pct"].as_u64().unwrap_or(0);
    let score_pct = base_pct.saturating_sub(runtime_penalty).min(100) as u8;
    let fix_prompt = if findings.is_empty() {
        None
    } else {
        let base_prompt = parity["fix_patch_prompt"].as_str().unwrap_or_default().trim();
        let joined = findings.join("; ");
        Some(if base_prompt.is_empty() {
            format!("Fix visual review issues: {joined}")
        } else {
            format!("{base_prompt} Runtime checks: {joined}")
        })
    };

    let c = parity["dimensions"]["colours"]["aligned_pct"].as_u64().unwrap_or(0);
    let t = parity["dimensions"]["typography"]["aligned_pct"].as_u64().unwrap_or(0);
    let l = parity["dimensions"]["layout"]["aligned_pct"].as_u64().unwrap_or(0);
    let s = parity["dimensions"]["surfaces"]["aligned_pct"].as_u64().unwrap_or(0);
    let e = parity["dimensions"]["elevation"]["aligned_pct"].as_u64().unwrap_or(0);
    let mut markdown = format!(
        "## Visual verification (Chromium desktop + mobile)\nScore: {score_pct}%\n- Parity: colours={c}%, typography={t}%, layout={l}%, surfaces={s}%, elevation={e}%\n"
    );
    if findings.is_empty() {
        markdown.push_str("- No visual regressions detected across desktop and mobile viewports.");
    } else {
        for finding in &findings {
            markdown.push_str(&format!("- {finding}\n"));
        }
        markdown.truncate(markdown.trim_end().len());
    }

    VisualInspectionSummary {
        score_pct,
        findings,
        fix_prompt,
        markdown,
    }
}

#[async_trait]
impl Tool for ReviewBuild {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: REVIEW_BUILD.to_string(),
            description: "Check what Koda built against the design that was handed over: it looks for the handoff's colours, fonts and \
                          element ids in the project's files and says which are there and which aren't. It can't judge spacing or \
                          feel. Checks this chat's project unless you name another."
                .to_string(),
            input_schema: json!({"type": "object", "properties": {"project_id": {"type": "string", "description": "The project to check; this chat's project when left out"}}}),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "review", "build"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let (session_id, agent_session_id, user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        let unsaved = |e: sqlx::Error| {
            tracing::error!(error = %e, "design review: failed");
            "the build couldn't be checked right now".to_string()
        };
        let (handoff_version, package) =
            design_handoff::latest(&mut **conn, session_id).await.map_err(unsaved)?.ok_or(format!("there is no handoff in this chat yet: a build is checked against the handoff it was built from ({CREATE_HANDOFF})"))?;
        let named = match input.get("project_id").and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty()) {
            Some(id) => Some(id.parse::<Uuid>().map_err(|_| "project_id isn't a project's id".to_string())?),
            None => sqlx::query_scalar("SELECT id FROM projects WHERE id = chat_project($1)").bind(session_id).fetch_optional(&mut **conn).await.map_err(unsaved)?,
        };
        let project_id = named.ok_or("there is no project in this chat to check")?;
        let files = self.source.files(user_id, project_id).await.map_err(|why| format!("the build couldn't be checked: {why}"))?;
        let mut review = Review::of(&package, &files);
        let adherence = crate::adherence::scan_build_adherence(&package, &files);
        let mut visual_section: Option<String> = None;
        let mut visual_media: Vec<ToolMedia> = Vec::new();
        if let Ok(Some(target)) = self.source.preview_target(user_id, project_id).await {
            let renderer = nomi_render::Renderer::shared();
            if renderer.is_available() {
                let mapped_target = map_preview_target(&target);
                let ssrf_guard = build_preview_guard(&target);
                match renderer.inspect_app(mapped_target, &[(1280, 800), (390, 844)], ssrf_guard).await {
                    Ok(inspect) => {
                        let summary = evaluate_visual_inspection(&package, &inspect);
                        review.visual_score_pct = Some(summary.score_pct);
                        review.visual_findings = summary.findings;
                        review.visual_fix_prompt = summary.fix_prompt;
                        visual_section = Some(summary.markdown);
                        visual_media.push(ToolMedia {
                            media_type: "image/png".to_string(),
                            data: nomi_tools_images::to_base64(&inspect.contact_sheet_png),
                            name: "review-build-desktop-mobile.png".to_string(),
                        });
                    }
                    Err(err) => {
                        tracing::warn!(error = %err, %project_id, "design review: live visual inspection skipped");
                    }
                }
            }
        }
        let prev_review = design_review::latest(&mut **conn, session_id).await.ok().flatten().map(|(_, _, r)| r);
        let version = design_review::save(&mut **conn, session_id, agent_session_id, user_id, handoff_version, project_id, &review).await.map_err(unsaved)?;
        let total_issues = review.deviations().len() + adherence.violations.len() + review.visual_findings.len();
        if let (0, Some(previous)) = (total_issues, &prev_review) {
            let vertical = nomi_agent_core::design_memory::infer_vertical(&package.direction_id);
            let modality = nomi_agent_core::design_memory::Modality::Design;
            if let Err(err) = record_shared_fix(&mut **conn, user_id, vertical, modality, LessonKind::VisualQaFix, &previous.visual_findings).await {
                tracing::warn!(%session_id, version, error = %err, "design memory: failed to store visual_qa_fix lesson");
            }
        }
        let mut body = format!("{}\n\n{}", review.to_markdown(version, handoff_version), adherence.to_markdown());
        if let Some(section) = visual_section {
            body.push_str("\n\n");
            body.push_str(&section);
        }
        let msg = review_message(&body, project_id, total_issues);
        if visual_media.is_empty() {
            Ok(ToolOutcome::text(msg))
        } else {
            Ok(ToolOutcome::text(msg).with_media(visual_media))
        }
    }
}

/// `browse_reference`: SSRF-safe live URL visual/CSS reference digest extractor.
pub struct BrowseReference;

#[async_trait]
impl Tool for BrowseReference {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: BROWSE_REFERENCE.to_string(),
            description: "Inspect a public inspiration URL (SSRF-safe) and extract its palette hexes, CSS custom properties, \
                          Google Fonts, layout landmarks, and heading rhythm so you can work from it in an \
                          original direction without copying third-party branding."
                .to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "url": {"type": "string", "description": "Public http:// or https:// reference website URL"}
                },
                "required": ["url"]
            }),
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "reference", "url", "inspiration", "browse", "css"]
    }

    async fn execute(&self, _conn: &mut PoolConnection<Postgres>, _ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let url = input
            .get("url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or("url is required")?;
        let capture = crate::reference_browser::browse_public_reference_with_capture(url)
            .await
            .map_err(|why| format!("couldn't inspect reference URL: {why}. {CARRY_ON}"))?;
        let mode_note = match capture.capture_mode {
            crate::reference_browser::CaptureMode::HeadlessChromium => {
                "\n\n*Capture mode: Observed via Headless Chromium (1280×800 viewport attached).*"
            }
            crate::reference_browser::CaptureMode::StaticHtmlFallback => {
                "\n\n*Capture mode: Static HTML/CSS fallback (no rendered viewport screenshot).*"
            }
        };
        let md = format!("{}{mode_note}", capture.digest.to_markdown());
        if let Some(png) = capture.screenshot_png {
            Ok(ToolOutcome::text(md).with_media(vec![ToolMedia {
                media_type: "image/png".to_string(),
                data: nomi_tools_images::to_base64(&png),
                name: "reference-viewport.png".to_string(),
            }]))
        } else {
            Ok(ToolOutcome::text(md))
        }
    }
}

/// `generate_visual_directions`: runs 3 parallel `.pen` workers to produce 3 complete, side-by-side
/// visual directions on one zoomable canvas (Design 1, Design 2, Design 3), saves both the
/// structured direction set and the combined visual preview, records any verified `self_fix`
/// lessons, and attaches the overview screenshot for immediate review.
pub struct GenerateVisualDirections {
    pub worker: crate::directions_engine::SharedDirectionWorker,
    pub mcp: SharedMcpOps,
}

#[async_trait]
impl Tool for GenerateVisualDirections {
    fn definition(&self) -> ToolDefinition {
        let mut input_schema = json!({
            "type": "object",
            "properties": {
                "title": {"type": "string", "description": "Short project/exploration title (e.g. 'Kopi Pagi — 3 Directions')"},
                "screen_type": {"type": "string", "enum": ["landing", "webapp", "mobile"], "description": "Artboard geometry: landing (1280x1800), webapp (1280x900), or mobile (390x844)"},
                "shared_copy": {
                    "type": "object",
                    "description": "Real domain copy shared across all 3 directions for apples-to-apples comparison (brand, headline, subhead, primary_cta, secondary_cta, nav_items, metrics)"
                },
                "hero_image": {"type": "string", "description": "Optional _images/<file> path shared across directions"},
                "directions": {
                    "type": "array",
                    "minItems": 2,
                    "maxItems": 4,
                    "description": "The 2 to 4 (prefer 3) clearly distinct directions; each may optionally include inline pen JSON",
                    "items": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string"},
                            "name": {"type": "string"},
                            "idea": {"type": "string", "description": design_directions::IDEA_DESCRIPTION},
                            "summary": {"type": "string"},
                            "rationale": {"type": "string"},
                            "trade_offs": {"type": "array", "items": {"type": "string"}},
                            "palette": {
                                "type": "array",
                                "items": {
                                    "type": "object",
                                    "properties": {"name": {"type": "string"}, "hex": {"type": "string"}},
                                    "required": ["name", "hex"]
                                }
                            },
                            "typography": {
                                "type": "object",
                                "properties": {"heading": {"type": "string"}, "body": {"type": "string"}},
                                "required": ["heading", "body"]
                            },
                            "layout": {"type": "string"},
                            "imagery": {"type": "string"},
                            "recommended": {"type": "boolean"},
                            "images": {"type": "array", "items": {"type": "string"}, "description": "The _images/<file> photos made for this direction, main one first; without any it uses hero_image"},
                            "pen": {"type": "object", "description": "Optional inline .pen JSON for this direction (skips worker call)"}
                        },
                        "required": ["id", "name", "idea", "summary", "rationale", "trade_offs", "palette", "typography", "layout"]
                    }
                }
            },
            "required": ["screen_type", "shared_copy", "directions"]
        });
        if self.mcp.has_references() {
            input_schema["properties"]["directions"]["items"]["properties"]["references"] = references::schema();
        }
        ToolDefinition {
            name: GENERATE_VISUAL_DIRECTIONS.to_string(),
            description: "Generate 3 complete, clearly distinct visual designs (Design 1, Design 2, Design 3) in parallel on one \
                          zoomable canvas so the person picks by looking at real screens instead of blind colour swatches. \
                          Saves both the structured direction set and a side-by-side .pen canvas preview, repairs what is \
                          broken on each artboard, and attaches the overview screenshot. Use screen_type \
                          'landing' for marketing/landing pages, 'webapp' for web apps/dashboards, or 'mobile' for mobile apps. \
                          When the screens show food, products, places or people, first make the \
                          photos in ONE generate_image batch, then give each direction its own in images: the workers can't make photos."
                .to_string(),
            input_schema,
        }
    }

    fn group(&self) -> &'static str {
        GROUP
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["design", "directions", "visual", "canvas", "explore", "parallel"]
    }

    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let (session_id, agent_session_id, user_id) = (ctx.session_id, ctx.agent_session_id, ctx.user_id);
        let set = DesignDirections::parse(&input)?;
        let seen = references::seen_before_directions(conn, session_id, self.mcp.as_ref()).await?;
        let moodboards = references::moodboards(&input, &set.directions, &seen)?;
        let screen_type = crate::directions_engine::ScreenType::parse(input.get("screen_type").and_then(Value::as_str));
        let shared_copy = input.get("shared_copy").cloned().unwrap_or_else(|| json!({}));
        let hero_image = input.get("hero_image").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
        let title = input
            .get("title")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| {
                shared_copy
                    .get("brand")
                    .and_then(Value::as_str)
                    .map(|b| format!("{b} — {} Visual Directions", set.directions.len()))
            })
            .unwrap_or_else(|| format!("{} Visual Directions", set.directions.len()));

        let raw_dirs = input.get("directions").and_then(Value::as_array).cloned().unwrap_or_default();
        let inline_pens: Vec<Option<Value>> = raw_dirs.iter().map(|d| d.get("pen").cloned().filter(Value::is_object)).collect();
        let photos: Vec<Vec<String>> = raw_dirs
            .iter()
            .map(|d| d.get("images").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect())
            .collect();

        let unsaved = |e: sqlx::Error| {
            tracing::error!(error = %e, "generate_visual_directions: db error");
            "the visual directions couldn't be saved right now".to_string()
        };

        let brief_version = design_brief::latest(&mut **conn, session_id).await.map_err(unsaved)?.map(|(v, _)| v);
        let query_hint = format!("{title} {}", shared_copy);
        let recalled = nomi_agent_core::design_memory::retrieve_for_turn(
            &mut **conn,
            ctx.embedder,
            user_id,
            &query_hint,
            nomi_agent_core::design_memory::Modality::Design,
        )
        .await;
        let mut rag_block = nomi_agent_core::design_memory::format_for_prompt(&recalled);
        if let Ok(Some(taste)) = nomi_agent_core::taste_analysis::load(&mut **conn, session_id).await {
            let formatted = nomi_agent_core::taste_analysis::format_for_prompt(&taste);
            rag_block = Some(match rag_block {
                Some(existing) => format!("{existing}\n\n{formatted}"),
                None => formatted,
            });
        }

        let primary_dir_id = set
            .directions
            .iter()
            .find(|d| d.recommended)
            .or_else(|| set.directions.first())
            .map(|d| d.id.as_str())
            .unwrap_or("directions");
        let (live, updates) = futures::channel::mpsc::unbounded();
        let style = nomi_agent_core::what_was_asked::named_style(&mut **conn, session_id).await;
        let job = DirectionsJob {
            session_id,
            user_id,
            directions: &set.directions,
            screen_type,
            shared_copy: &shared_copy,
            hero_image,
            photos: &photos,
            inline_pens: &inline_pens,
            moodboards: &moodboards,
            rag_memory: rag_block.as_deref(),
            style,
            live: ctx.mqtt.is_some().then_some(&live),
        };
        let canvas_with = |outcomes: &[DirectionArtboardOutcome]| -> Result<DesignArtifact, String> {
            let mut artifact = DesignArtifact::parse(&json!({
                "direction_id": primary_dir_id,
                "title": title,
                "kind": "design",
                "files": [{"path": PEN_ENTRY, "content": side_by_side_canvas(&set.directions, screen_type, outcomes)}],
            }))?;
            artifact.manifest.drawing = undrawn(&set.directions, outcomes);
            Ok(artifact)
        };
        let tell_studio = |update: StreamEnvelope| async move {
            if let Some((publisher, _)) = ctx.mqtt {
                let _ = publisher.publish(session_id, &update).await;
            }
        };
        let mut artifact = canvas_with(&[])?;
        let dir_version = design_directions::save(&mut **conn, session_id, agent_session_id, user_id, brief_version, &set).await.map_err(unsaved)?;
        let preview_version = design_artifact::save(&mut **conn, session_id, agent_session_id, user_id, Some(dir_version), &artifact).await.map_err(unsaved)?;
        tell_studio(StreamEnvelope::DesignChanged { tool: GENERATE_VISUAL_DIRECTIONS.to_string() }).await;

        let began = stop::database_clock(conn).await.map_err(unsaved)?;
        let mut stop_checks = tokio::time::interval(STOP_CHECK_EVERY);
        let mut stopped = false;
        let started = Instant::now();
        let mut outcomes: Vec<DirectionArtboardOutcome> = Vec::with_capacity(set.directions.len());
        let mut steps = std::pin::pin!(futures::stream::select(updates.map(DrawingStep::Grew), draw_directions(self.worker.as_ref(), job).map(DrawingStep::Ready)));
        while outcomes.len() < set.directions.len() {
            let step = tokio::select! {
                step = steps.next() => step,
                _ = stop_checks.tick() => {
                    stopped = stop::is_stop_requested(conn, user_id, session_id, ctx.agent_type, began).await;
                    if stopped {
                        break;
                    }
                    continue;
                }
            };
            let outcome = match step {
                Some(DrawingStep::Ready(outcome)) => outcome,
                Some(DrawingStep::Grew(update)) => {
                    if !outcomes.iter().any(|outcome| outcome.direction_id == update.direction_id) {
                        tell_studio(update.on_preview(preview_version)).await;
                    }
                    continue;
                }
                None => break,
            };
            tracing::info!(
                %session_id,
                direction = %outcome.direction_id,
                template = outcome.used_fallback,
                looks = outcome.looks,
                drawing_ms = outcome.timing.drawing.as_millis() as u64,
                repairing_ms = outcome.timing.repairing.as_millis() as u64,
                ready_after_ms = started.elapsed().as_millis() as u64,
                "visual directions: a design is ready"
            );
            outcomes.push(outcome);
            artifact = canvas_with(&outcomes)?;
            let finished = artifact.manifest.drawing.is_empty();
            match design_artifact::fill_in(&mut **conn, session_id, preview_version, &artifact).await {
                Ok(true) => {}
                Ok(false) => return Err("the visual directions couldn't be saved right now".to_string()),
                Err(e) if finished => return Err(unsaved(e)),
                Err(e) => tracing::warn!(%session_id, error = %e, "visual directions: a design will show with the next one"),
            }
            if !finished {
                tell_studio(StreamEnvelope::DesignChanged { tool: GENERATE_VISUAL_DIRECTIONS.to_string() }).await;
            }
        }
        if stopped {
            return Ok(ToolOutcome {
                display_text: format!(
                    "The person asked you to stop while you were drawing. {} of {} designs are finished in preview v{preview_version}. Don't draw the others unless they ask.",
                    outcomes.len(),
                    set.directions.len()
                ),
                block: None,
                media: Vec::new(),
            });
        }
        outcomes.sort_by_key(|outcome| outcome.index);

        let vertical = nomi_agent_core::design_memory::infer_vertical(&query_hint);
        for outcome in &outcomes {
            let modality = nomi_agent_core::design_memory::Modality::Design;
            if let Err(err) = record_shared_fix(&mut **conn, user_id, vertical, modality, LessonKind::SelfFix, &outcome.self_healed_diagnostics).await {
                tracing::warn!(%session_id, preview_version, error = %err, "design memory: failed to store worker self_fix");
            }
        }

        let names: Vec<String> = set
            .directions
            .iter()
            .enumerate()
            .map(|(i, d)| format!("Design {}: {} ({})", i + 1, d.name, d.id))
            .collect();
        let studio = studio_link(session_id, preview_version);
        let mut said = format!(
            "Generated {} visual directions (directions v{dir_version}, preview v{preview_version}) side-by-side on the Design Studio canvas: {}.\n\
             Design Studio: {studio}\n\
             The person can now compare all {} full visual screens directly on the canvas and click 'Build with Design X' to send their pick straight to Koda. \
             Write one crisp sentence inviting them to compare and pick a direction.",
            set.directions.len(),
            names.join(", "),
            set.directions.len(),
        );
        let (shot_summary, media, _) = auto_attach_pen_screenshot(session_id, preview_version, artifact.manifest.kind, &artifact.files).await;
        let comments = design_feedback::list(&mut **conn, session_id).await.map_err(unsaved)?;
        for note in [templates_note(&outcomes), shot_summary, comments_note(&comments, preview_version)].into_iter().flatten() {
            said.push_str("\n\n");
            said.push_str(&note);
        }
        Ok(ToolOutcome { display_text: said, block: None, media })
    }
}

enum DrawingStep {
    Grew(DrawingUpdate),
    Ready(DirectionArtboardOutcome),
}

fn undrawn(directions: &[Direction], outcomes: &[DirectionArtboardOutcome]) -> Vec<String> {
    directions.iter().filter(|dir| !outcomes.iter().any(|outcome| outcome.direction_id == dir.id)).map(|dir| dir.id.clone()).collect()
}

fn comments_note(feedback: &[design_feedback::Feedback], preview_version: i32) -> Option<String> {
    let while_drawing: Vec<design_feedback::Feedback> = feedback.iter().filter(|item| item.version == preview_version).cloned().collect();
    design_feedback::open_markdown(&while_drawing)
        .map(|open| format!("{open}\nThe person said this while you were drawing. Change it now with patch_preview and name each number in resolves, then reply."))
}

fn templates_note(outcomes: &[DirectionArtboardOutcome]) -> Option<String> {
    let templates: Vec<String> = outcomes
        .iter()
        .filter(|outcome| outcome.used_fallback)
        .map(|outcome| format!("Design {} ({})", outcome.index + 1, outcome.fallback_reason.as_deref().unwrap_or("no design came back")))
        .collect();
    if templates.is_empty() {
        return None;
    }
    Some(format!(
        "Only a plain template stands in for: {}. Draw it properly with patch_preview before you invite a comparison, or tell the person \
         plainly that it didn't come out and offer to redraw it. Leave the technical reason out.",
        templates.join(", ")
    ))
}

/// Sora's own tools.
pub fn own_tools(
    mcp: &SharedMcpOps,
    publisher: &SharedStaticPublisher,
    source: &SharedProjectSource,
    images: &Option<Vec<Maker>>,
    direction_worker: &crate::directions_engine::SharedDirectionWorker,
) -> Vec<Box<dyn Tool>> {
    let mut own: Vec<Box<dyn Tool>> = vec![
        Box::new(BrowseReference),
        Box::new(GenerateImage { makers: images.clone() }),
        Box::new(ProposeDirections { mcp: mcp.clone() }),
        Box::new(GenerateVisualDirections { worker: direction_worker.clone(), mcp: mcp.clone() }),
        Box::new(SavePreview { publisher: publisher.clone() }),
        Box::new(PatchPreview),
        Box::new(ReadPreview),
        Box::new(ScreenshotPreview),
        Box::new(ApproveVersion),
        Box::new(CreateHandoff),
        Box::new(ReviewBuild { source: source.clone() }),
        Box::new(ListConnectedTools { mcp: mcp.clone() }),
        Box::new(UseConnectedTool { mcp: mcp.clone() }),
    ];
    if mcp.has_references() {
        own.push(Box::new(SaveTasteAnalysis));
    }
    if !crate::library::LIBRARY.is_empty() {
        own.insert(0, Box::new(ReadDesignSkill));
    }
    own
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use async_trait::async_trait;
    use nomi_agent_core::mcp_ops::{McpListing, McpOps, McpToolInfo, CARRY_ON, NOTHING_CONNECTED};
    use serde_json::json;
    use std::sync::Mutex;

    #[test]
    fn a_version_says_which_files_came_from_the_draft() {
        assert_eq!(from_draft_message(&[]), "");
        let said = from_draft_message(&["about.html".to_string(), "styles.css".to_string()]);
        assert!(said.contains("about.html, styles.css"), "{said}");
    }

    #[test]
    fn a_refused_finish_says_how_to_drop_a_bad_draft_file() {
        assert!(DRAFT_KEPT.contains("remove"));
    }

    /// The person's servers as a test wants them, recording what was called.
    #[derive(Default)]
    struct FakeMcp {
        listing: McpListing,
        answer: Option<Result<String, String>>,
        called: Mutex<Vec<(String, String, Value)>>,
    }

    #[async_trait]
    impl McpOps for FakeMcp {
        async fn tools(&self, _: Uuid) -> McpListing {
            self.listing.clone()
        }
        async fn call(&self, _: Uuid, server: &str, tool: &str, arguments: Value) -> Result<String, String> {
            self.called.lock().unwrap().push((server.to_string(), tool.to_string(), arguments));
            self.answer.clone().unwrap_or(Ok("done".to_string()))
        }
    }

    pub(crate) fn two_directions() -> Value {
        let direction = |id: &str, name: &str, accent: &str, font: &str| {
            json!({
                "id": id, "name": name,
                "summary": "What it looks like.", "rationale": "Why it fits.", "trade_offs": ["What it costs"],
                "palette": [{"name": "Paper", "hex": "#F6EFE4"}, {"name": "Accent", "hex": accent}],
                "typography": {"heading": font, "body": "Inter"},
                "layout": "One long page."
            })
        };
        json!({"directions": [direction("editorial", "Editorial", "#B5532A", "Fraunces"), direction("swiss", "Swiss utility", "#1F4FFF", "Helvetica")]})
    }

    #[test]
    fn proposing_tells_sora_the_version_the_brief_it_came_from_and_to_wait() {
        let set = DesignDirections::parse(&two_directions()).unwrap();
        let said = proposed_message(3, Some(2), &set);
        assert!(said.starts_with("Directions saved as version 3, from design brief version 2: Editorial (editorial), Swiss utility (swiss)."), "{said}");
        assert!(said.contains("wait for their answer"));
        assert!(proposed_message(1, None, &set).starts_with("Directions saved as version 1: Editorial"));
    }

    #[test]
    fn the_propose_tool_takes_the_directions_schema() {
        let tool = ProposeDirections { mcp: std::sync::Arc::new(nomi_agent_core::mcp_ops::NoMcpOps) }.definition();
        assert_eq!(tool.name, PROPOSE_DIRECTIONS);
        assert_eq!(tool.input_schema, nomi_agent_core::design_directions::directions_input_schema());
    }

    fn manifest() -> nomi_agent_core::design_artifact::Manifest {
        let html = "<html><head><meta name=\"viewport\" content=\"width=device-width\"><title>Home</title></head><body><h1 data-design-id=\"hero\">Hi</h1></body></html>";
        nomi_agent_core::design_artifact::DesignArtifact::parse(&json!({"direction_id": "editorial", "title": "First pass", "files": [{"path": "index.html", "content": html}]}))
            .unwrap()
            .manifest
    }

    #[test]
    fn a_saved_preview_gives_sora_the_studio_link_and_no_other() {
        let said = saved_message(Uuid::nil(), 2, &manifest(), &[], Some(&Err(nomi_agent_core::static_publish::NOT_SET_UP.to_string())));
        assert!(said.starts_with("Preview saved as version 2 of direction editorial: 1 page, 1 element id."), "{said}");
        assert!(said.contains("[Open in Design Studio](/chat/00000000-0000-0000-0000-000000000000/design?version=2)"), "{said}");
        assert!(said.contains("It isn't published outside Nomi (publishing previews isn't set up)"));
        assert!(said.contains("never give another"));
    }

    #[test]
    fn a_published_preview_tells_sora_its_address() {
        let published = nomi_agent_core::static_publish::Published { provider: "fake".into(), url: "https://previews.example/a".into() };
        let said = saved_message(Uuid::nil(), 1, &manifest(), &[], Some(&Ok(published)));
        assert!(said.contains("It is also published at https://previews.example/a"), "{said}");
        assert!(said.contains("/design?version=1"));
        assert!(!said.contains("isn't published"));
    }

    #[test]
    fn ids_that_went_missing_are_pointed_out() {
        let said = saved_message(Uuid::nil(), 3, &manifest(), &["menu-list".to_string(), "footer".to_string()], Some(&Err("down".into())));
        assert!(said.contains("These ids from the last version of this direction are gone: menu-list, footer."), "{said}");
        assert!(said.contains("keep an element's id"));
    }

    #[test]
    fn sora_reads_a_versions_files_whole_or_one_at_a_time() {
        use nomi_agent_core::design_artifact::ArtifactFile;
        let files = [ArtifactFile { path: "index.html".into(), content: "<h1>Hi</h1>".into() }, ArtifactFile { path: "styles.css".into(), content: "h1 { margin: 0 }".into() }];
        let all = read_message(2, &manifest(), &files, None).unwrap();
        assert!(all.starts_with("# Design preview (version 2, direction: editorial)"), "{all}");
        assert!(all.contains("\n## index.html\n<h1>Hi</h1>\n") && all.ends_with("## styles.css\nh1 { margin: 0 }"), "{all}");
        assert_eq!(read_message(2, &manifest(), &files, Some("styles.css")).unwrap(), "## styles.css (version 2)\nh1 { margin: 0 }");
        assert_eq!(read_message(2, &manifest(), &files, Some("app.js")).unwrap_err(), "version 2 has no file \"app.js\": its files are index.html, styles.css");
    }

    #[test]
    fn the_read_tool_asks_for_nothing_and_takes_a_version_and_a_path() {
        let tool = ReadPreview.definition();
        assert_eq!(tool.name, READ_PREVIEW);
        assert_eq!(tool.input_schema["properties"].as_object().unwrap().keys().collect::<Vec<_>>(), ["path", "version"]);
        assert!(tool.input_schema.get("required").is_none());
    }

    #[test]
    fn a_version_that_dealt_with_feedback_says_which_and_what_is_left() {
        assert_eq!(resolved_message(3, &[2, 4], 1), " Feedback #2, #4 is marked as dealt with in version 3; 1 piece of feedback is still waiting.");
        assert_eq!(resolved_message(3, &[2], 0), " Feedback #2 is marked as dealt with in version 3; no feedback is waiting now.");
        assert_eq!(resolved_message(3, &[], 2), " 2 pieces of feedback are still waiting: name the ones a version deals with in resolves.");
        assert_eq!(resolved_message(3, &[], 0), "");
    }

    #[test]
    fn the_preview_tool_lets_a_version_name_the_feedback_it_dealt_with() {
        let schema = SavePreview { publisher: std::sync::Arc::new(nomi_agent_core::static_publish::NoStaticPublisher) }.definition().input_schema;
        assert_eq!(schema["properties"]["resolves"]["items"]["required"], json!(["feedback", "note"]));
        assert_eq!(schema["required"], json!(["title", "files"]), "resolves stays optional, and a deck, video or asset needs no direction");
    }

    #[test]
    fn a_saved_handoff_tells_sora_how_to_pass_it_to_koda() {
        let project = Uuid::parse_str("0193309a-4f5b-7b00-8cb5-123456789abc").unwrap();
        let said = handoff_message(2, 3, Some(project));
        assert!(said.starts_with("Handoff saved as version 2, for approved preview version 3."), "{said}");
        assert!(said.contains("delegate_to_agent") && said.contains("\"Project 0193309a-4f5b-7b00-8cb5-123456789abc: "), "{said}");
        assert!(said.contains("Koda gets the whole package in his brief"));
        let nowhere = handoff_message(1, 3, None);
        assert!(nowhere.contains("There is no project in this chat yet") && !nowhere.contains("\"Project "), "{nowhere}");
    }

    #[test]
    fn a_handoff_waits_for_the_persons_approval() {
        assert!(NOT_APPROVED_YET.contains("approve") && NOT_APPROVED_YET.contains("Design Studio"));
        let tool = CreateHandoff.definition();
        assert_eq!(tool.name, CREATE_HANDOFF);
        assert_eq!(tool.input_schema, nomi_agent_core::design_handoff::handoff_input_schema());
        assert!(tool.description.contains("approved"));
    }

    #[test]
    fn a_handoff_is_asked_for_briefly_and_a_cut_off_one_is_written_shorter() {
        use nomi_agent_core::SubAgent;
        let tool = CreateHandoff.definition();
        assert!(tool.description.contains("one response") && tool.description.contains("one short line"), "{}", tool.description);
        let hint = crate::DesignAgent::new().cut_off_hint();
        assert!(hint.contains("save_preview") && hint.contains(CREATE_HANDOFF), "{hint}");
    }

    #[test]
    fn a_review_tells_sora_what_to_do_about_what_it_found() {
        let project = Uuid::parse_str("0193309a-4f5b-7b00-8cb5-123456789abc").unwrap();
        let off = review_message("# Design check (version 1, against handoff version 1)", project, 2);
        assert!(off.starts_with("# Design check (version 1, against handoff version 1)\n\n"), "{off}");
        assert!(off.contains("delegate_to_agent") && off.contains("\"Project 0193309a-4f5b-7b00-8cb5-123456789abc: "), "{off}");
        let clean = review_message("# Design check", project, 0);
        assert!(clean.contains("nothing to fix") && !clean.contains("delegate_to_agent"), "{clean}");
    }

    #[test]
    fn the_review_tool_checks_the_chats_project_unless_told_another() {
        let tool = ReviewBuild { source: std::sync::Arc::new(nomi_agent_core::design_review::NoProjectSource) }.definition();
        assert_eq!(tool.name, REVIEW_BUILD);
        assert!(tool.input_schema["properties"]["project_id"].is_object() && tool.input_schema.get("required").is_none());
        assert!(tool.description.contains("colours, fonts and element ids"));
    }

    #[tokio::test]
    async fn visual_review_helpers_flag_overflow_broken_images_and_scope_loopback_guards() {
        let html = "<html><head><meta name=\"viewport\" content=\"width=device-width\"><title>Home</title></head><body><section data-design-id=\"hero\"></section></body></html>";
        let manifest = DesignArtifact::parse(&json!({
            "direction_id": "editorial",
            "title": "Approved",
            "files": [{"path": "index.html", "content": html}]
        }))
        .unwrap()
        .manifest;
        let spec = Spec::parse(
            &json!({
                "design_system": {
                    "colors": [{"name": "Paper", "value": "#F6EFE4"}, {"name": "Accent", "value": "#B5532A"}],
                    "typography": [{"role": "Heading", "font": "Fraunces", "size": "48/56"}, {"role": "Body", "font": "Inter", "size": "16px"}]
                },
                "sitemap": [{"path": "index.html", "title": "Home", "purpose": "Landing"}],
                "user_flows": [{"name": "Read", "steps": ["Open"]}],
                "pages": [{"path": "index.html", "purpose": "Landing", "sections": ["hero"]}],
                "components": [{"id": "hero", "name": "Hero", "description": "Banner"}],
                "responsive": ["Desktop 1280px"],
                "accessibility": ["4.5:1"],
                "decisions": [{"decision": "Warm", "reason": "Fit"}]
            }),
            &manifest,
        )
        .unwrap();
        let pkg = Package {
            spec,
            artifact_version: 1,
            direction_id: "editorial".into(),
            studio_link: "/chat/c1/design?version=1".into(),
            published_url: None,
            brief_version: None,
            brief: None,
            feedback: vec![],
        };
        let desktop = nomi_render::WebPageAudit {
            viewport_width: 1280,
            viewport_height: 800,
            palette_hexes: vec!["#F6EFE4".into(), "#B5532A".into()],
            font_families: vec!["Fraunces".into(), "Inter".into()],
            heading_body_ratio: Some(3.0),
            ..Default::default()
        };
        let mobile = nomi_render::WebPageAudit {
            viewport_width: 390,
            viewport_height: 844,
            horizontal_overflow_px: 28.0,
            broken_images: vec!["/hero.png".into()],
            ..Default::default()
        };
        let summary = evaluate_visual_inspection(
            &pkg,
            &nomi_render::AppInspectOutput {
                desktop_audit: desktop,
                mobile_audit: Some(mobile),
                contact_sheet_png: vec![],
                desktop_png: vec![],
                mobile_png: None,
            },
        );
        assert_eq!(summary.score_pct, 75);
        assert_eq!(summary.findings.len(), 2);
        assert!(summary.findings[0].contains("Mobile horizontal overflow 28px"));
        assert!(summary.findings[1].contains("broken image"));
        assert!(summary.fix_prompt.is_some());

        let learned: Vec<_> = summary.findings.iter().filter_map(|f| nomi_agent_core::craft_rules::CraftRule::for_check(f)).map(|rule| rule.slug).collect();
        assert_eq!(learned, ["sideways_scroll", "broken_images"]);

        let target = design_review::ProjectPreviewTarget::LoopbackUrl("http://127.0.0.1:4173/".into());
        assert!(matches!(map_preview_target(&target), nomi_render::AppInspectTarget::LoopbackUrl(_)));
        let guard = build_preview_guard(&target);
        assert!(guard("http://127.0.0.1:4173/assets/app.css").await.is_ok());
        assert!(guard("http://169.254.169.254/latest/meta-data/").await.is_err());
        assert!(guard("http://127.0.0.1:9999/other").await.is_err());
    }

    #[test]
    fn the_studio_link_is_inside_nomi_and_names_the_version() {
        let session_id = Uuid::parse_str("0193309a-4f5b-7b00-8cb5-123456789abc").unwrap();
        assert_eq!(studio_link(session_id, 4), "/chat/0193309a-4f5b-7b00-8cb5-123456789abc/design?version=4");
    }

    #[test]
    fn a_preview_is_of_a_direction_that_was_proposed() {
        let set = DesignDirections::parse(&two_directions()).unwrap();
        assert_eq!(known_direction(Some(&set), "swiss"), Ok(()));
        assert_eq!(known_direction(Some(&set), "brutalist").unwrap_err(), "there is no direction \"brutalist\": the directions are editorial, swiss");
        assert_eq!(known_direction(None, "swiss").unwrap_err(), "propose directions with propose_directions first, then build the one the person picks");
    }

    #[test]
    fn the_preview_tool_takes_the_artifact_schema() {
        let tool = SavePreview { publisher: std::sync::Arc::new(nomi_agent_core::static_publish::NoStaticPublisher) }.definition();
        assert_eq!(tool.name, SAVE_PREVIEW);
        assert_eq!(tool.input_schema, nomi_agent_core::design_artifact::artifact_input_schema());
        assert!(tool.description.contains("data-design-id"));
    }

    #[tokio::test]
    async fn listing_shows_what_is_connected_or_says_nothing_is() {
        assert_eq!(list_connected(&FakeMcp::default(), Uuid::nil()).await, NOTHING_CONNECTED);
        let refs = McpToolInfo { server: "Refs".into(), tool: "search_references".into(), description: None, input_schema: json!({"type": "object"}), read_only: false };
        let listed = list_connected(&FakeMcp { listing: McpListing { tools: vec![refs], unavailable: vec![] }, ..Default::default() }, Uuid::nil()).await;
        assert!(listed.contains("server \"Refs\", tool \"search_references\""));
    }

    #[tokio::test]
    async fn using_a_tool_passes_the_server_tool_and_arguments_through() {
        let mcp = FakeMcp { answer: Some(Ok("Three references".into())), ..Default::default() };
        let answer = use_connected(&mcp, Uuid::nil(), &json!({"server": " Refs ", "tool": "search_references", "arguments": {"query": "bakery"}})).await;
        assert_eq!(answer.as_deref(), Ok("Three references"));
        assert_eq!(*mcp.called.lock().unwrap(), [("Refs".to_string(), "search_references".to_string(), json!({"query": "bakery"}))]);
    }

    #[tokio::test]
    async fn arguments_left_out_are_an_empty_object() {
        let mcp = FakeMcp::default();
        use_connected(&mcp, Uuid::nil(), &json!({"server": "Refs", "tool": "list_boards"})).await.unwrap();
        assert_eq!(mcp.called.lock().unwrap()[0].2, json!({}));
    }

    #[tokio::test]
    async fn a_call_without_its_server_or_tool_is_not_made() {
        let mcp = FakeMcp::default();
        assert_eq!(use_connected(&mcp, Uuid::nil(), &json!({"tool": "x"})).await.unwrap_err(), "server is required");
        assert_eq!(use_connected(&mcp, Uuid::nil(), &json!({"server": "Refs", "tool": " "})).await.unwrap_err(), "tool is required");
        assert_eq!(use_connected(&mcp, Uuid::nil(), &json!({"server": "Refs", "tool": "x", "arguments": "nope"})).await.unwrap_err(), "arguments must be an object");
        assert!(mcp.called.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_tool_that_fails_tells_sora_why_and_to_carry_on() {
        let mcp = FakeMcp { answer: Some(Err("the server couldn't be reached (no connection)".into())), ..Default::default() };
        let failed = use_connected(&mcp, Uuid::nil(), &json!({"server": "Refs", "tool": "search_references"})).await.unwrap_err();
        assert!(failed.starts_with("search_references on Refs didn't work: the server couldn't be reached (no connection)."), "{failed}");
        assert!(failed.ends_with(CARRY_ON));
    }
    #[test]
    fn an_approval_quotes_the_persons_own_words() {
        assert!(quoted_in("Looks great,  APPROVE it please", "approve it"));
        assert!(quoted_in("yes v3", "Yes v3"));
        assert!(!quoted_in("can you make the header bigger?", "approve"));
        assert!(!quoted_in("ok", ""), "an empty quote is no approval");
        assert!(!quoted_in("ok", "o"), "one letter is no approval");
    }

    #[test]
    fn patch_preview_updates_inserts_removes_and_sets_variables() {
        let doc = json!({
            "version": "1.0",
            "variables": { "color-primary": { "type": "color", "value": "#1F6F5C" } },
            "children": [
                {
                    "type": "frame",
                    "id": "home",
                    "name": "Home",
                    "width": 390,
                    "children": [
                        { "type": "text", "id": "hero-title", "content": "Old", "fontSize": 24, "fill": "#111111" },
                        { "type": "rectangle", "id": "old-box", "width": 100, "height": 40 }
                    ]
                }
            ]
        });
        let files = vec![ArtifactFile { path: "canvas.pen".into(), content: doc.to_string() }];
        let ops = vec![
            json!({ "op": "update", "id": "hero-title", "props": { "content": "New", "fontSize": 32 } }),
            json!({ "op": "remove", "id": "old-box" }),
            json!({ "op": "insert", "parent_id": "home", "node": { "type": "text", "id": "hero-sub", "content": "Sub" } }),
            json!({ "op": "set_variable", "name": "color-primary", "value": { "type": "color", "value": "#C85A32" } }),
        ];
        let patched = apply_pen_patch(&files, &ops).unwrap();
        let out: Value = serde_json::from_str(&patched[0].content).unwrap();
        assert_eq!(out["variables"]["color-primary"]["value"], "#C85A32");
        let children = out["children"][0]["children"].as_array().unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0]["content"], "New");
        assert_eq!(children[0]["fontSize"], 32);
        assert_eq!(children[1]["id"], "hero-sub");

        let err = apply_pen_patch(&files, &[json!({ "op": "update", "id": "missing", "props": { "x": 1 } })]).unwrap_err();
        assert!(err.contains("no node with id \"missing\""), "{err}");
    }

    #[test]
    fn generate_image_schema_and_batch_parsers_enforce_limits() {
        let def = GenerateImage { makers: None }.definition();
        let props = def.input_schema["properties"].as_object().unwrap();
        for key in ["prompt", "prompts", "aspect_ratio", "source", "sources", "format", "image_size"] {
            assert!(props.contains_key(key), "missing schema property {key}");
        }
        assert!(def.input_schema.get("required").is_none());

        assert_eq!(parse_image_prompts(&json!({"prompt": " warm batik "})).unwrap(), vec!["warm batik"]);
        assert_eq!(parse_image_prompts(&json!({"prompts": [" a ", " b "]})).unwrap(), vec!["a", "b"]);
        assert!(parse_image_prompts(&json!({"prompts": ["1", "2", "3", "4", "5"]})).is_err());
        assert!(parse_image_prompts(&json!({})).is_err());

        assert_eq!(
            parse_image_sources(&json!({"source": "_images/a.png", "sources": ["_images/a.png", "_images/b.jpg"]})).unwrap(),
            vec!["_images/a.png", "_images/b.jpg"]
        );
        assert!(parse_image_sources(&json!({"sources": ["1", "2", "3", "4", "5"]})).is_err());
    }

    #[test]
    fn patch_preview_inserts_top_level_screens_at_root_and_strips_dollar_from_variables() {
        let doc = json!({
            "version": "1.0",
            "variables": {},
            "children": [
                { "type": "frame", "id": "home", "name": "Home", "width": 1440, "children": [] }
            ]
        });
        let files = vec![ArtifactFile { path: "canvas.pen".into(), content: doc.to_string() }];
        let ops = vec![
            json!({
                "op": "insert",
                "parent_id": "root",
                "node": { "type": "frame", "id": "mobile", "name": "Mobile", "x": 1560, "width": 390, "children": [] }
            }),
            json!({
                "op": "insert",
                "parent_id": "root",
                "index": 0,
                "node": { "type": "frame", "id": "tokens", "name": "Design System", "x": -480, "width": 360, "children": [] }
            }),
            json!({
                "op": "set_variable",
                "name": "$color-accent",
                "value": { "type": "color", "value": "#B5532A" }
            }),
        ];
        let patched = apply_pen_patch(&files, &ops).unwrap();
        let out: Value = serde_json::from_str(&patched[0].content).unwrap();
        let ids: Vec<&str> = out["children"].as_array().unwrap().iter().filter_map(|n| n["id"].as_str()).collect();
        assert_eq!(ids, vec!["tokens", "home", "mobile"]);
        assert_eq!(out["variables"]["color-accent"]["value"], "#B5532A");
        assert!(out["variables"].get("$color-accent").is_none());
    }

    #[test]
    fn save_preview_refuses_full_pen_rewrite_unless_replace_all_or_first_version() {
        let pen = vec![ArtifactFile { path: "canvas.pen".into(), content: "{}".into() }];
        let html = vec![ArtifactFile { path: "index.html".into(), content: "<html></html>".into() }];

        // v1 creation is always allowed.
        assert!(check_pen_rewrite_guard(None, &[], &[], &pen, false).is_ok());
        // Updating an existing .pen via save_preview without replace_all is rejected.
        let err = check_pen_rewrite_guard(Some(1), &pen, &[], &pen, false).unwrap_err();
        assert!(err.contains("patch_preview") && err.contains("replace_all"), "{err}");
        // Explicit replace_all: true allows a from-scratch redesign.
        assert!(check_pen_rewrite_guard(Some(1), &pen, &[], &pen, true).is_ok());
        // Completing an already-staged multi-part draft is allowed.
        assert!(check_pen_rewrite_guard(Some(1), &pen, &pen, &pen, false).is_ok());
        // HTML decks/videos are completely unaffected.
        assert!(check_pen_rewrite_guard(Some(1), &html, &[], &html, false).is_ok());
    }

    #[test]
    fn own_tools_expose_group_keywords_and_sora_v5_schemas() {
        let mcp: SharedMcpOps = std::sync::Arc::new(FakeMcp::default());
        let publisher: SharedStaticPublisher = std::sync::Arc::new(nomi_agent_core::static_publish::NoStaticPublisher);
        let source: SharedProjectSource = std::sync::Arc::new(nomi_agent_core::design_review::NoProjectSource);
        let worker: crate::directions_engine::SharedDirectionWorker = std::sync::Arc::new(crate::directions_engine::NoDirectionWorker);
        let tools = own_tools(&mcp, &publisher, &source, &None, &worker);
        assert_eq!(tools.len(), 13);
        for tool in &tools {
            assert_eq!(tool.group(), GROUP);
            assert!(!tool.keywords().is_empty());
            assert!(!tool.definition().name.is_empty());
        }
        let browse_def = BrowseReference.definition();
        assert_eq!(browse_def.name, BROWSE_REFERENCE);
        assert_eq!(browse_def.input_schema["required"], json!(["url"]));
        let dir_def = GenerateVisualDirections { worker, mcp: std::sync::Arc::new(nomi_agent_core::mcp_ops::NoMcpOps) }.definition();
        assert_eq!(dir_def.name, GENERATE_VISUAL_DIRECTIONS);
        assert_eq!(dir_def.input_schema["required"], json!(["screen_type", "shared_copy", "directions"]));
        assert_eq!(target_slug(None), "all");
        assert_eq!(target_slug(Some(" ")), "all");
        assert_eq!(target_slug(Some("Hero Card/v2")), "hero-card-v2");
    }
}

#[cfg(test)]
mod templates_note_tests {
    use super::templates_note;
    use crate::directions_engine::DirectionArtboardOutcome;
    use serde_json::{json, Map};

    fn outcome(index: usize, reason: Option<&str>) -> DirectionArtboardOutcome {
        DirectionArtboardOutcome {
            index,
            direction_id: format!("direction-{index}"),
            screen_id: format!("design-{}", index + 1),
            frame: json!({}),
            variables: Map::new(),
            used_fallback: reason.is_some(),
            fallback_reason: reason.map(str::to_string),
            remaining_diagnostics: Vec::new(),
            self_healed_diagnostics: Vec::new(),
            looks: 0,
            timing: Default::default(),
        }
    }

    #[test]
    fn sora_hears_which_designs_are_only_templates() {
        let note = templates_note(&[outcome(0, None), outcome(1, Some("the reply was cut off")), outcome(2, None)]).unwrap();
        assert!(note.contains("Design 2") && !note.contains("Design 1") && !note.contains("Design 3"), "{note}");
        assert!(note.contains("the reply was cut off"), "{note}");
    }

    #[test]
    fn three_real_designs_need_no_note() {
        assert_eq!(templates_note(&[outcome(0, None), outcome(1, None), outcome(2, None)]), None);
    }
}

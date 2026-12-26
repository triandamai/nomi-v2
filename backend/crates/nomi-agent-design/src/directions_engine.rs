use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use futures::stream::{FuturesUnordered, Stream, StreamExt};
use nomi_agent_core::design_artifact::{ArtifactFile, PEN_ENTRY};
use nomi_agent_core::design_directions::Direction;
use nomi_agent_core::ToolMedia;
use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::library::{closest_reference, taste_card, Mode, Reference};
use crate::live_drawing::{LiveArtboard, LiveUpdates};
use crate::render::{canonical_hex6, variable_colours, DEFAULT_PURPLES};
use crate::taste_lint::idea_note;
use crate::tools::{apply_pen_patch, picture_of};

/// Artboard geometry preset based on what the user is building.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenType {
    Landing,
    WebApp,
    Mobile,
}

impl ScreenType {
    pub fn parse(raw: Option<&str>) -> Self {
        match raw.map(|s| s.trim().to_lowercase()).as_deref() {
            Some("landing" | "landing_page" | "marketing" | "website" | "site") => ScreenType::Landing,
            Some("mobile" | "ios" | "android" | "phone" | "mobile_app") => ScreenType::Mobile,
            _ => ScreenType::WebApp,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ScreenType::Landing => "landing",
            ScreenType::WebApp => "webapp",
            ScreenType::Mobile => "mobile",
        }
    }

    /// `(width, height, horizontal_gap)` for each side-by-side artboard on the canvas.
    pub fn dimensions(self) -> (u32, u32, u32) {
        match self {
            ScreenType::Landing => (1280, 1800, 80),
            ScreenType::WebApp => (1280, 900, 80),
            ScreenType::Mobile => (390, 844, 72),
        }
    }
}

#[async_trait]
pub trait DirectionWorker: Send + Sync {
    async fn generate_artboard(
        &self,
        session_id: Uuid,
        user_id: Uuid,
        system_prompt: String,
        user_prompt: String,
        so_far: &TextSoFar,
    ) -> Result<String, String>;

    fn can_look(&self) -> bool {
        false
    }

    async fn look_at_artboard(
        &self,
        _session_id: Uuid,
        _user_id: Uuid,
        _system_prompt: String,
        _user_prompt: String,
        _picture: ToolMedia,
    ) -> Result<String, String> {
        Err("this worker can't see pictures".to_string())
    }
}

pub type TextSoFar<'a> = dyn Fn(&str) + Send + Sync + 'a;

pub type SharedDirectionWorker = Arc<dyn DirectionWorker>;

/// Default no-op worker (used in unit tests or when inline artboards / fallback rendering are used).
pub struct NoDirectionWorker;

#[async_trait]
impl DirectionWorker for NoDirectionWorker {
    async fn generate_artboard(
        &self,
        _session_id: Uuid,
        _user_id: Uuid,
        _system_prompt: String,
        _user_prompt: String,
        _so_far: &TextSoFar,
    ) -> Result<String, String> {
        Err("no parallel direction worker configured".to_string())
    }
}

#[derive(Debug, Clone)]
pub struct DirectionArtboardOutcome {
    pub index: usize,
    pub direction_id: String,
    pub screen_id: String,
    pub frame: Value,
    pub variables: Map<String, Value>,
    pub used_fallback: bool,
    pub fallback_reason: Option<String>,
    pub remaining_diagnostics: Vec<String>,
    pub self_healed_diagnostics: Vec<String>,
    pub reference: Option<String>,
    pub looks: usize,
    pub timing: DirectionTiming,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DirectionTiming {
    pub drawing: Duration,
    pub repairing: Duration,
}

#[derive(Debug, Clone)]
pub struct MergedDirectionsCanvas {
    pub canvas_pen: String,
    pub outcomes: Vec<DirectionArtboardOutcome>,
}

fn extract_fenced_json_object(trimmed: &str) -> Option<Value> {
    let mut rest = trimmed;
    while let Some(open) = rest.find("```") {
        let after_open = &rest[open + 3..];
        let body_start = after_open.find('\n')?;
        let after_header = &after_open[body_start + 1..];
        let close = after_header.find("```")?;
        let block = after_header[..close].trim();
        if let Ok(v) = serde_json::from_str::<Value>(block) {
            if v.is_object() {
                return Some(v);
            }
        }
        rest = &after_header[close + 3..];
    }
    None
}

/// Extracts a JSON object from raw model output (stripping markdown fences or leading prose).
pub fn extract_json_object(raw: &str) -> Option<Value> {
    let trimmed = raw.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        if v.is_object() {
            return Some(v);
        }
    }
    if let Some(v) = extract_fenced_json_object(trimmed) {
        return Some(v);
    }
    let start = trimmed.find('{')?;
    let end = trimmed.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str::<Value>(&trimmed[start..=end]).ok().filter(Value::is_object)
}

fn is_safe_image_path(path: &str) -> bool {
    path.starts_with("_images/") && path.len() > "_images/".len() && !path.contains("..")
}

fn hex_luminance(hex: &str) -> Option<f32> {
    let digits = hex.trim().strip_prefix('#')?;
    let expanded = if digits.len() == 3 {
        digits.chars().flat_map(|c| [c, c]).collect::<String>()
    } else if digits.len() == 6 {
        digits.to_string()
    } else {
        return None;
    };
    let r = u8::from_str_radix(&expanded[0..2], 16).ok()? as f32 / 255.0;
    let g = u8::from_str_radix(&expanded[2..4], 16).ok()? as f32 / 255.0;
    let b = u8::from_str_radix(&expanded[4..6], 16).ok()? as f32 / 255.0;
    let to_lin = |c: f32| if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    Some(0.2126 * to_lin(r) + 0.7152 * to_lin(g) + 0.0722 * to_lin(b))
}

/// Prefixes `$var` references inside a single artboard subtree with `d{slot}-` so 3 directions
/// with different palettes can coexist cleanly inside one `canvas.pen` document without colliding.
fn namespace_variables_in_node(node: &mut Value, prefix: &str, known_vars: &[String]) {
    match node {
        Value::String(s) => {
            if let Some(name) = s.strip_prefix('$') {
                if known_vars.iter().any(|k| k == name) {
                    *s = format!("${prefix}{name}");
                }
            }
        }
        Value::Array(arr) => {
            for item in arr {
                namespace_variables_in_node(item, prefix, known_vars);
            }
        }
        Value::Object(map) => {
            for (k, v) in map.iter_mut() {
                if k == "content" {
                    continue;
                }
                namespace_variables_in_node(v, prefix, known_vars);
            }
        }
        _ => {}
    }
}

fn give_elements_their_own_ids(artboard: &mut Value, prefix: &str) {
    let mut names = ElementNames { prefix, taken: HashSet::new(), renamed: HashMap::new() };
    names.rename_children(artboard, "part");
    names.follow_references(artboard);
}

struct ElementNames<'a> {
    prefix: &'a str,
    taken: HashSet<String>,
    renamed: HashMap<String, String>,
}

impl ElementNames<'_> {
    fn rename_children(&mut self, node: &mut Value, place: &str) {
        for (index, child) in node.get_mut("children").and_then(Value::as_array_mut).into_iter().flatten().enumerate() {
            let place = format!("{place}-{index}");
            let given = child.get("id").and_then(Value::as_str).map(str::to_string);
            let own = self.free_name(given.as_deref().unwrap_or(&place));
            if let Some(element) = child.as_object_mut() {
                element.insert("id".into(), json!(own));
            }
            if let Some(given) = given {
                self.renamed.entry(given).or_insert(own);
            }
            self.rename_children(child, &place);
        }
    }

    fn free_name(&mut self, wanted: &str) -> String {
        let own = if wanted.starts_with(self.prefix) { wanted.to_string() } else { format!("{}{wanted}", self.prefix) };
        let free = std::iter::once(own.clone()).chain((2..).map(|n| format!("{own}-{n}"))).find(|name| !self.taken.contains(name)).unwrap_or(own);
        self.taken.insert(free.clone());
        free
    }

    fn follow_references(&self, node: &mut Value) {
        if let Some(target) = node.get("ref").and_then(Value::as_str).and_then(|given| self.renamed.get(given)).cloned() {
            node["ref"] = json!(target);
        }
        if let Some(overrides) = node.get_mut("descendants").and_then(Value::as_object_mut) {
            *overrides = std::mem::take(overrides).into_iter().map(|(path, change)| (self.renamed_path(&path), change)).collect();
        }
        node.get_mut("children").and_then(Value::as_array_mut).into_iter().flatten().for_each(|child| self.follow_references(child));
    }

    fn renamed_path(&self, path: &str) -> String {
        path.split('/').map(|given| self.renamed.get(given).map_or(given, String::as_str)).collect::<Vec<_>>().join("/")
    }
}

fn color_or(dir: &Direction, idx: usize, fallback: &str) -> String {
    dir.palette.get(idx).map(|c| c.hex.clone()).unwrap_or_else(|| fallback.to_string())
}

/// Deterministic, palette- and typography-faithful fallback artboard if a parallel worker times
/// out or isn't configured, ensuring all 3 slots on the canvas always render cleanly.
pub fn build_fallback_artboard(
    slot: usize,
    dir: &Direction,
    screen_type: ScreenType,
    shared_copy: &Value,
    hero_image: Option<&str>,
) -> (Value, Map<String, Value>) {
    let (w, h, gap) = screen_type.dimensions();
    let x = (slot as u32) * (w + gap);
    let screen_id = screen_id(slot);
    let prefix = slot_prefix(slot);

    let bg = color_or(dir, 0, "#FAF8F5");
    let surface = color_or(dir, 1, "#FFFFFF");
    let ink = color_or(dir, 2, "#18181B");
    let accent = color_or(dir, 3, &color_or(dir, 1, "#2563EB"));
    let muted = if hex_luminance(&bg).is_some_and(|l| l < 0.2) {
        "#A1A1AA".to_string()
    } else {
        "#52525B".to_string()
    };
    let cta_ink = if hex_luminance(&accent).is_some_and(|l| l > 0.35) {
        "#111827"
    } else {
        "#FFFFFF"
    };

    let mut vars = Map::new();
    vars.insert(format!("{prefix}bg"), json!({"type": "color", "value": bg}));
    vars.insert(format!("{prefix}surface"), json!({"type": "color", "value": surface}));
    vars.insert(format!("{prefix}ink"), json!({"type": "color", "value": ink}));
    vars.insert(format!("{prefix}accent"), json!({"type": "color", "value": accent}));
    vars.insert(format!("{prefix}muted"), json!({"type": "color", "value": muted}));

    let copy_str = |key: &str, default: &str| -> String {
        shared_copy
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(default)
            .to_string()
    };

    let brand = copy_str("brand", &dir.name);
    let headline = copy_str("headline", &dir.summary);
    let subhead = copy_str("subhead", &dir.rationale);
    let primary_cta = copy_str("primary_cta", "Get Started");
    let is_mobile = screen_type == ScreenType::Mobile;
    let pad = if is_mobile { 20 } else { 48 };
    let title_size = if is_mobile { 28 } else { 46 };
    let body_size = if is_mobile { 14 } else { 16 };

    let mut children = vec![
        json!({
            "id": format!("{screen_id}-nav"),
            "name": "Top Navigation",
            "type": "frame",
            "layout": "horizontal",
            "width": "fill_container",
            "height": 64,
            "padding": [0, pad],
            "alignItems": "center",
            "justifyContent": "space_between",
            "children": [
                {
                    "id": format!("{screen_id}-brand"),
                    "type": "text",
                    "content": brand,
                    "fontFamily": dir.typography.heading,
                    "fontSize": if is_mobile { 18 } else { 20 },
                    "fontWeight": "700",
                    "fill": format!("${prefix}ink")
                },
                {
                    "id": format!("{screen_id}-cta-nav"),
                    "type": "frame",
                    "layout": "horizontal",
                    "padding": [10, 18],
                    "cornerRadius": 10,
                    "fill": format!("${prefix}accent"),
                    "children": [
                        {
                            "id": format!("{screen_id}-cta-nav-label"),
                            "type": "text",
                            "content": primary_cta,
                            "fontFamily": dir.typography.body,
                            "fontSize": 13,
                            "fontWeight": "600",
                            "fill": cta_ink
                        }
                    ]
                }
            ]
        }),
        json!({
            "id": format!("{screen_id}-hero"),
            "name": "Hero Section",
            "type": "frame",
            "layout": "vertical",
            "width": "fill_container",
            "padding": [32, pad],
            "gap": 16,
            "children": [
                {
                    "id": format!("{screen_id}-headline"),
                    "type": "text",
                    "content": headline,
                    "fontFamily": dir.typography.heading,
                    "fontSize": title_size,
                    "fontWeight": "700",
                    "width": "fill_container",
                    "fill": format!("${prefix}ink")
                },
                {
                    "id": format!("{screen_id}-subhead"),
                    "type": "text",
                    "content": subhead,
                    "fontFamily": dir.typography.body,
                    "fontSize": body_size,
                    "fontWeight": "400",
                    "width": "fill_container",
                    "fill": format!("${prefix}muted")
                }
            ]
        }),
    ];

    if let Some(img) = hero_image.filter(|s| is_safe_image_path(s)) {
        children.push(json!({
            "id": format!("{screen_id}-media"),
            "name": "Hero Visual",
            "type": "frame",
            "width": "fill_container",
            "height": if is_mobile { 220 } else { 360 },
            "padding": [0, pad],
            "children": [{
                "id": format!("{screen_id}-photo"),
                "type": "frame",
                "width": "fill_container",
                "height": "fill_container",
                "cornerRadius": 16,
                "fill": {"type": "image", "src": img, "scaleMode": "fill"}
            }]
        }));
    }

    let frame = json!({
        "id": screen_id,
        "name": format!("Design {} — {}", slot + 1, dir.name),
        "type": "frame",
        "layout": "vertical",
        "x": x,
        "y": 0,
        "width": w,
        "height": h,
        "fill": format!("${prefix}bg"),
        "gap": 16,
        "children": children
    });

    (frame, vars)
}

fn normalize_worker_document(
    raw_doc: Value,
    slot: usize,
    dir: &Direction,
    screen_type: ScreenType,
) -> Option<(Value, Map<String, Value>)> {
    let (w, h, gap) = screen_type.dimensions();
    let x = (slot as u32) * (w + gap);
    let screen_id = screen_id(slot);
    let prefix = slot_prefix(slot);

    let mut vars = Map::new();
    let mut known_var_names: Vec<String> = Vec::new();
    if let Some(var_obj) = raw_doc.get("variables").and_then(Value::as_object) {
        for (k, v) in var_obj {
            known_var_names.push(k.clone());
            vars.insert(format!("{prefix}{k}"), v.clone());
        }
    }

    let mut frame = if raw_doc.get("type").and_then(Value::as_str) == Some("frame") {
        raw_doc
    } else if let Some(first) = raw_doc.get("children").and_then(Value::as_array).and_then(|c| c.first()).cloned() {
        first
    } else {
        return None;
    };

    if !frame.is_object() {
        return None;
    }

    namespace_variables_in_node(&mut frame, &prefix, &known_var_names);
    settle_row_labels(&mut frame);
    give_elements_their_own_ids(&mut frame, &prefix);
    let obj = frame.as_object_mut()?;
    obj.remove("variables");
    obj.insert("id".into(), json!(screen_id));
    obj.insert("name".into(), json!(artboard_name(slot, dir)));
    match (&dir.idea, screen_type) {
        (Some(idea), ScreenType::Landing) => obj.insert("context".into(), json!(idea_note(idea))),
        _ => obj.remove("context"),
    };
    obj.insert("x".into(), json!(x));
    obj.insert("y".into(), json!(0));
    if !obj.contains_key("width") {
        obj.insert("width".into(), json!(w));
    }
    if !obj.contains_key("height") {
        obj.insert("height".into(), json!(h));
    }
    say_which_purples_were_chosen(&mut vars, dir, &prefix);
    Some((frame, vars))
}

fn audit_single_artboard(frame: &Value, vars: &Map<String, Value>) -> Vec<String> {
    measured_problems(&single_artboard_file(frame, vars).content)
}

fn say_which_purples_were_chosen(vars: &mut Map<String, Value>, dir: &Direction, prefix: &str) {
    for colour in &dir.palette {
        let Some(hex) = canonical_hex6(&colour.hex).filter(|hex| DEFAULT_PURPLES.contains(&hex.as_str())) else { continue };
        if !vars.values().any(|variable| variable_colours(variable).contains(&hex)) {
            vars.insert(format!("{prefix}chosen-{}", hex.trim_start_matches('#')), json!({"type": "color", "value": hex}));
        }
        let reason = idea_note(&format!("{}, a colour of this direction", colour.name));
        for variable in vars.values_mut().filter(|variable| variable_colours(variable).contains(&hex)) {
            variable["context"] = json!(reason);
        }
    }
}

pub fn measured_problems(pen: &str) -> Vec<String> {
    let files = [(PEN_ENTRY, pen)];
    let mut diagnostics = crate::render::render_pen_screenshot(&files, None, None).map(|shot| [shot.diagnostics, shot.balance].concat()).unwrap_or_default();
    diagnostics.extend(crate::taste_lint::diagnostics(&files));
    diagnostics
}

fn hugs_width(node: &Value) -> bool {
    match node.get("width") {
        None | Some(Value::Null) => true,
        Some(width) => width.as_str().is_some_and(|w| w.starts_with("fit_content")),
    }
}

fn settle_row_labels(node: &mut Value) {
    let is_row = node.get("layout").and_then(Value::as_str).unwrap_or("horizontal") == "horizontal";
    let row_hugs = hugs_width(node);
    let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) else { return };
    for child in children {
        let fills_width = child.get("width").and_then(Value::as_str).is_some_and(|w| w.starts_with("fill_container"));
        let wraps_without_a_width =
            child.get("textGrowth").and_then(Value::as_str) == Some("fixed-width") && (hugs_width(child) || (row_hugs && fills_width));
        if is_row && wraps_without_a_width {
            if let Some(label) = child.as_object_mut() {
                label.remove("textGrowth");
                label.insert("width".into(), json!("fit_content"));
            }
        }
        settle_row_labels(child);
    }
}

type Artboard = (Value, Map<String, Value>);

async fn ask_for_artboard(
    worker: &dyn DirectionWorker,
    (session_id, user_id): (Uuid, Uuid),
    (system, prompt): (String, String),
    (slot, dir, screen_type): (usize, &Direction, ScreenType),
    live: Option<&LiveArtboard<'_>>,
) -> Result<Artboard, String> {
    let show = |text: &str| {
        if let Some(live) = live {
            live.look(text, |doc| normalize_worker_document(doc, slot, dir, screen_type));
        }
    };
    let reply = worker.generate_artboard(session_id, user_id, system, prompt, &show).await?;
    extract_json_object(&reply)
        .and_then(|doc| normalize_worker_document(doc, slot, dir, screen_type))
        .ok_or_else(|| "the reply wasn't one complete `.pen` JSON object".to_string())
}

fn needs_a_new_photo(diagnostic: &str) -> bool {
    diagnostic.starts_with(crate::render::MISSING_PHOTOS)
}

const LOOKING_TASTE_SECTIONS: [&str; 2] = ["The last 20%", "Ready to send"];
const WORKER_CRAFT_SECTIONS: [&str; 2] = ["Choose the Mode First", "Anti-Slop Bans & Interface Precision"];

fn guide(topic: &str) -> String {
    crate::library::read_design_skill(&json!({"topic": topic})).unwrap_or_default().trim().to_string()
}

fn pen_guide() -> String {
    guide("pen-format")
}

fn craft_rules() -> String {
    sections_of("sora-craft", &WORKER_CRAFT_SECTIONS)
}

fn sections_of(topic: &str, titles: &[&str]) -> String {
    let guide = guide(topic);
    let sections: Vec<String> = guide.split("\n## ").filter(|s| titles.iter().any(|title| s.lines().next().is_some_and(|heading| heading.contains(title)))).map(|section| format!("## {}", section.trim())).collect();
    sections.join("\n\n")
}

fn idea_line(dir: &Direction) -> String {
    dir.idea.as_ref().map(|idea| format!("Idea: {idea}\n")).unwrap_or_default()
}

fn slot_prefix(slot: usize) -> String {
    format!("d{}-", slot + 1)
}

fn screen_id(slot: usize) -> String {
    format!("design-{}", slot + 1)
}

fn artboard_name(slot: usize, dir: &Direction) -> String {
    format!("Design {} — {}", slot + 1, dir.name)
}

fn build_worker_prompts(
    slot: usize,
    dir: &Direction,
    screen_type: ScreenType,
    shared_copy: &Value,
    photos: &[&str],
    taste_excerpt: Option<&str>,
    rag_memory: Option<&str>,
) -> (String, String) {
    let (w, h, _) = screen_type.dimensions();
    let (pen_guide, taste_guide, craft_rules) = (pen_guide(), guide("sora-taste"), craft_rules());

    let mut system = format!(
        "You are one of 3 parallel visual design workers for Nomi Sora.\n\
         Output ONLY one valid OpenPencil `.pen` JSON object (`{{\"version\":\"1.0\",\"variables\":{{...}},\"children\":[{{...}}]}}`) \
         with a SINGLE top-level frame of {w}x{h}px. No prose, no markdown fences.\n\
         Build the whole artboard on the direction's idea, with its fonts and colours. Use a crisp hierarchy, tabular-nums for metrics, \
         zero placeholder lorem ipsum, and zero overlapping elements.\n\
         For public pages, make the offer and next step obvious within 3 seconds in the first screen; \
         for dashboards/apps, stay task-first with real work areas and zero marketing hero fluff.\n\n\
         ## Layout contract\n\
         - Paragraphs and headlines: `\"textGrowth\":\"fixed-width\"` with `\"width\":\"fill_container\"`, inside a `\"layout\":\"vertical\"` frame.\n\
         - Button, pill, badge and nav labels: `\"width\":\"fit_content\"` and no `textGrowth`, or the label collapses to one letter per line.\n\
         - Set space with the parent's `gap` and `padding`, taking each value from the steps in \"Space by relationship\" below; a row of text-only links takes `24`.\n\
         - Leave `height` off text and off frames that hold text, so they grow with it.\n\n\
         ## Craft Rules\n\
         These are the rules Sora works by. You have no tools and draw this one artboard only: use only the photos and copy given to you, \
         skip any step that calls a tool, and leave out section counts and motion. Colours and fonts come from the direction. \
         Where Sora's Taste and a rule after it differ, Sora's Taste wins.\n\n\
         {taste_guide}\n\n\
         {craft_rules}\n\n\
         ## OpenPencil Format Reference\n{pen_guide}"
    );
    if let Some(mem) = rag_memory.filter(|s| !s.trim().is_empty()) {
        system.push_str("\n\n");
        system.push_str(mem);
    }

    let palette_list: Vec<String> = dir.palette.iter().map(|c| format!("{}={}", c.name, c.hex)).collect();
    let mut user = format!(
        "Design Direction #{n}: {name} (id: {id})\n\
         Screen Type: {st} ({w}x{h}px)\n\
         {idea}Summary: {summary}\n\
         Layout Strategy: {layout}\n\
         Palette: {palette}\n\
         Typography: Heading={heading}, Body={body}\n\
         Shared Domain Copy (use verbatim for apples-to-apples comparison):\n{copy}\n",
        n = slot + 1,
        name = dir.name,
        id = dir.id,
        st = screen_type.as_str(),
        idea = idea_line(dir),
        summary = dir.summary,
        layout = dir.layout,
        palette = palette_list.join(", "),
        heading = dir.typography.heading,
        body = dir.typography.body,
        copy = serde_json::to_string_pretty(shared_copy).unwrap_or_else(|_| "{}".into()),
    );
    for (n, img) in photos.iter().filter(|s| is_safe_image_path(s)).enumerate() {
        let role = if n == 0 { "hero image" } else { "supporting photo" };
        user.push_str(&format!("\nUse {role} `{img}` via `{{\"type\":\"image\",\"src\":\"{img}\",\"scaleMode\":\"fill\"}}`.\n"));
    }
    if let Some(taste) = taste_excerpt {
        let clipped: String = taste.chars().take(TASTE_CARD_CHARS).collect();
        user.push_str(&format!("\n## Taste Card Reference\n{clipped}\n"));
    }
    (system, user)
}

pub const MOST_LOOKS: usize = 2;

const TASTE_CARD_CHARS: usize = 4_000;
const DARK_PAPER: f32 = 0.18;

const REPAIR_TASK: &str = "You repair one `.pen` artboard for Nomi Sora. Change only what the listed problems need and leave the rest of the design alone.";

pub const LOOKING_TASK: &str = "You are Nomi Sora, looking at the picture of one artboard you just drew. Judge the picture, not the code. \
     Look for what the person would notice: half-empty screens, cards stretched past their content, text cut off, wrapped badly or overlapping, uneven edges and gaps, \
     weak contrast, a missing or badly cropped photo, a headline or main button that doesn't stand out, an idea that doesn't read at once, and anything that breaks the direction's palette, type or layout. \
     Fix what is wrong and leave the rest alone; never restyle a design that already works. \
     When the picture looks right and no problem is listed, or you can't see the picture and no problem is listed, reply `{\"ops\":[]}`.";

const EDIT_FORMAT: &str = "Reply with ONLY one JSON object: `{\"ops\":[...]}`. No prose, no markdown fences, and never the whole document. Each op is one of:\n\
     - `{\"op\":\"update\",\"id\":\"<node id>\",\"props\":{...}}` merges properties into a node; null removes one.\n\
     - `{\"op\":\"remove\",\"id\":\"<node id>\"}`\n\
     - `{\"op\":\"insert\",\"parent_id\":\"<node id>\",\"index\":0,\"node\":{...}}`\n\
     Use only node ids and `$variables` that are in the draft; write any new colour as a hex value.";

fn single_artboard_file(frame: &Value, vars: &Map<String, Value>) -> ArtifactFile {
    ArtifactFile {
        path: PEN_ENTRY.to_string(),
        content: json!({"version": "1.0", "variables": vars, "children": [frame]}).to_string(),
    }
}

fn edited_artboard((frame, vars): &Artboard, ops: &[Value], slot: usize) -> Option<Artboard> {
    let mut files = vec![single_artboard_file(frame, vars)];
    for op in ops {
        match apply_pen_patch(&files, std::slice::from_ref(op)) {
            Ok(edited) => files = edited,
            Err(reason) => tracing::debug!(%reason, "direction worker: skipping an edit"),
        }
    }
    let mut doc: Value = serde_json::from_str(&files[0].content).ok()?;
    let [edited] = doc.get_mut("children")?.as_array_mut()?.as_mut_slice() else { return None };
    let mut edited = edited.take();
    let stays_in_place = ["id", "type", "name", "x", "y", "width"].iter().all(|key| edited.get(key) == frame.get(key));
    if !stays_in_place {
        return None;
    }
    match frame.get("context") {
        Some(context) => edited["context"] = context.clone(),
        None => drop(edited.as_object_mut()?.remove("context")),
    }
    settle_row_labels(&mut edited);
    give_elements_their_own_ids(&mut edited, &slot_prefix(slot));
    Some((edited, doc.get("variables")?.as_object()?.clone()))
}

async fn repaired_artboard(
    worker: &dyn DirectionWorker,
    ids: (Uuid, Uuid),
    draft: &Artboard,
    to_fix: &[String],
    (slot, dir, screen_type): (usize, &Direction, ScreenType),
) -> Option<Artboard> {
    let system = format!("{REPAIR_TASK}\n{EDIT_FORMAT}\n\n## OpenPencil Format Reference\n{}", pen_guide());
    let prompt = format!(
        "Your previous `.pen` draft triggered these layout/contrast diagnostics:\n- {}\n\n## Draft\n{}",
        to_fix.join("\n- "),
        single_artboard_file(&draft.0, &draft.1).content
    );
    let reply = worker.generate_artboard(ids.0, ids.1, system, prompt, &|_| {}).await.ok()?;
    let reply = extract_json_object(&reply)?;
    match reply.get("ops").and_then(Value::as_array) {
        Some(ops) => edited_artboard(draft, ops, slot),
        None => normalize_worker_document(reply, slot, dir, screen_type),
    }
}

pub fn looking_prompts(dir: &Direction, screen_type: ScreenType, artboard: &str, measured_problems: &[String]) -> (String, String) {
    let finishing_rules = sections_of("sora-taste", &LOOKING_TASTE_SECTIONS);
    let system = format!("{LOOKING_TASK}\n{EDIT_FORMAT}\n\n{finishing_rules}\n\n## OpenPencil Format Reference\n{}", pen_guide());
    let palette: Vec<String> = dir.palette.iter().map(|c| format!("{}={}", c.name, c.hex)).collect();
    let problems = match measured_problems {
        [] => "none".to_string(),
        found => format!("\n- {}", found.join("\n- ")),
    };
    let user = format!(
        "Direction: {} — {}\n{}Layout: {}\nPalette: {}\nTypography: {} and {}\nScreen: {}\nProblems already measured: {problems}\n\n## The artboard in the picture\n{artboard}",
        dir.name,
        dir.summary,
        idea_line(dir),
        dir.layout,
        palette.join(", "),
        dir.typography.heading,
        dir.typography.body,
        screen_type.as_str(),
    );
    (system, user)
}

enum Seen {
    LooksRight,
    Changed(Artboard),
}

async fn look(
    worker: &dyn DirectionWorker,
    (session_id, user_id): (Uuid, Uuid),
    artboard: &Artboard,
    measured_problems: &[String],
    (slot, dir, screen_type): (usize, &Direction, ScreenType),
) -> Result<Seen, String> {
    let file = single_artboard_file(&artboard.0, &artboard.1);
    let picture = picture_of(session_id, std::slice::from_ref(&file)).await?;
    let (system, user) = looking_prompts(dir, screen_type, &file.content, measured_problems);
    let reply = worker.look_at_artboard(session_id, user_id, system, user, picture).await?;
    let reply = extract_json_object(&reply).ok_or("the reply wasn't one JSON object")?;
    let ops = reply.get("ops").and_then(Value::as_array).ok_or("the reply had no list of edits")?;
    if ops.is_empty() {
        return Ok(Seen::LooksRight);
    }
    match edited_artboard(artboard, ops, slot) {
        Some(edited) if edited != *artboard => Ok(Seen::Changed(edited)),
        Some(_) => Ok(Seen::LooksRight),
        None => Err("the edits would have moved or removed the artboard".to_string()),
    }
}

#[derive(Clone, Copy)]
pub struct DirectionsJob<'a> {
    pub session_id: Uuid,
    pub user_id: Uuid,
    pub directions: &'a [Direction],
    pub screen_type: ScreenType,
    pub shared_copy: &'a Value,
    pub hero_image: Option<&'a str>,
    pub photos: &'a [Vec<String>],
    pub inline_pens: &'a [Option<Value>],
    pub taste_slugs: &'a [Option<String>],
    pub moodboards: &'a [String],
    pub rag_memory: Option<&'a str>,
    pub live: Option<&'a LiveUpdates>,
}

impl<'a> DirectionsJob<'a> {
    fn photos_for(&self, slot: usize) -> Vec<&'a str> {
        match self.photos.get(slot) {
            Some(own) if !own.is_empty() => own.iter().map(String::as_str).collect(),
            _ => self.hero_image.into_iter().collect(),
        }
    }

    fn moodboard(&self, slot: usize) -> Option<&'a str> {
        self.moodboards.get(slot).map(String::as_str)
    }

    fn references(&self) -> Vec<Option<&'static Reference>> {
        let named: Vec<Option<&'static Reference>> =
            (0..self.directions.len()).map(|slot| self.taste_slugs.get(slot).and_then(|slug| slug.as_deref()).and_then(taste_card)).collect();
        let mut used: Vec<&str> = named.iter().flatten().map(|card| card.name).collect();
        named
            .iter()
            .zip(self.directions)
            .enumerate()
            .map(|(slot, (named, dir))| {
                if self.moodboard(slot).is_some() {
                    return None;
                }
                named.or_else(|| {
                    let paper_is_dark = dir.palette.first().and_then(|paper| hex_luminance(&paper.hex)).is_some_and(|luminance| luminance < DARK_PAPER);
                    let mode = if paper_is_dark { Mode::Dark } else { Mode::Light };
                    let mood = format!("{} {} {}", dir.name, dir.summary, dir.layout);
                    let found = closest_reference(&self.shared_copy.to_string(), &mood, mode, &used);
                    used.extend(found.map(|card| card.name));
                    found
                })
            })
            .collect()
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct DrawingBrief {
    pub direction_id: String,
    pub reference: Option<String>,
    pub system: String,
    pub prompt: String,
}

pub fn drawing_briefs(job: DirectionsJob<'_>) -> Vec<DrawingBrief> {
    job.references()
        .into_iter()
        .enumerate()
        .map(|(slot, reference)| {
            let dir = &job.directions[slot];
            let card = reference.map(|card| card.text);
            let (system, mut prompt) = build_worker_prompts(slot, dir, job.screen_type, job.shared_copy, &job.photos_for(slot), card, job.rag_memory);
            if let Some(moodboard) = job.moodboard(slot) {
                prompt.push_str(moodboard);
            }
            DrawingBrief { direction_id: dir.id.clone(), reference: reference.map(|card| card.name.to_string()), system, prompt }
        })
        .collect()
}

async fn draw_direction(worker: &dyn DirectionWorker, job: DirectionsJob<'_>, slot: usize, brief: DrawingBrief) -> DirectionArtboardOutcome {
    let DirectionsJob { session_id, user_id, screen_type, shared_copy, .. } = job;
    let DrawingBrief { reference, system, prompt: user, .. } = brief;
    let dir = &job.directions[slot];
    let photos = job.photos_for(slot);
    let outcome = |(frame, variables): Artboard| DirectionArtboardOutcome {
        index: slot,
        direction_id: dir.id.clone(),
        screen_id: screen_id(slot),
        frame,
        variables,
        used_fallback: false,
        fallback_reason: None,
        remaining_diagnostics: Vec::new(),
        self_healed_diagnostics: Vec::new(),
        reference: None,
        looks: 0,
        timing: DirectionTiming::default(),
    };

    let inline = job.inline_pens.get(slot).cloned().flatten();
    if let Some(artboard) = inline.and_then(|doc| normalize_worker_document(doc, slot, dir, screen_type)) {
        let remaining_diagnostics = audit_single_artboard(&artboard.0, &artboard.1);
        return DirectionArtboardOutcome { remaining_diagnostics, ..outcome(artboard) };
    }

    let ids = (session_id, user_id);
    let place = (slot, dir, screen_type);
    let live = job.live.map(|updates| LiveArtboard::new(updates, &dir.id, screen_id(slot)));
    let started = Instant::now();
    let mut drawn = ask_for_artboard(worker, ids, (system.clone(), user.clone()), place, live.as_ref()).await;
    if let Err(reason) = &drawn {
        tracing::warn!(%session_id, slot, direction = %dir.id, %reason, "direction worker: asking once more");
        let again = format!(
            "{user}\n\nYour previous reply couldn't be read: {reason}. \
             Output ONLY one complete `.pen` JSON object, with fewer nodes if it ran long."
        );
        drawn = ask_for_artboard(worker, ids, (system, again), place, live.as_ref()).await;
    }
    let mut timing = DirectionTiming { drawing: started.elapsed(), repairing: Duration::ZERO };

    let draft = match drawn {
        Ok(artboard) => artboard,
        Err(reason) => {
            tracing::warn!(%session_id, slot, direction = %dir.id, %reason, "direction worker: using the template");
            let template = build_fallback_artboard(slot, dir, screen_type, shared_copy, photos.first().copied());
            return DirectionArtboardOutcome { used_fallback: true, fallback_reason: Some(reason), timing, ..outcome(template) };
        }
    };
    let outcome = |artboard: Artboard| DirectionArtboardOutcome { reference: reference.clone(), ..outcome(artboard) };

    let draft_diagnostics = audit_single_artboard(&draft.0, &draft.1);
    let has_photo_to_use = !photos.is_empty();
    let fixable = |diags: &[String]| -> Vec<String> {
        diags.iter().filter(|d| has_photo_to_use || !needs_a_new_photo(d)).cloned().collect()
    };
    let to_fix = fixable(&draft_diagnostics);
    let started = Instant::now();
    let (mut current, mut diagnostics, mut looks) = (draft, draft_diagnostics, 0);
    while worker.can_look() && looks < MOST_LOOKS {
        let changed = match look(worker, ids, &current, &fixable(&diagnostics), place).await {
            Ok(Seen::Changed(changed)) => changed,
            Ok(Seen::LooksRight) => {
                looks += 1;
                break;
            }
            Err(reason) => {
                tracing::warn!(%session_id, slot, direction = %dir.id, %reason, "direction worker: couldn't look at the design");
                break;
            }
        };
        looks += 1;
        let changed_diagnostics = audit_single_artboard(&changed.0, &changed.1);
        if fixable(&changed_diagnostics).len() > fixable(&diagnostics).len() {
            break;
        }
        (current, diagnostics) = (changed, changed_diagnostics);
    }

    let left_to_fix = fixable(&diagnostics);
    if looks == 0 && !left_to_fix.is_empty() {
        if let Some(repaired) = repaired_artboard(worker, ids, &current, &left_to_fix, place).await {
            let repaired_diagnostics = audit_single_artboard(&repaired.0, &repaired.1);
            if fixable(&repaired_diagnostics).len() <= left_to_fix.len() {
                (current, diagnostics) = (repaired, repaired_diagnostics);
            }
        }
    }
    if looks > 0 || !left_to_fix.is_empty() {
        timing.repairing = started.elapsed();
    }
    let self_healed_diagnostics = if fixable(&diagnostics).is_empty() { to_fix } else { Vec::new() };
    DirectionArtboardOutcome { remaining_diagnostics: diagnostics, self_healed_diagnostics, looks, timing, ..outcome(current) }
}

pub fn draw_directions<'a>(worker: &'a dyn DirectionWorker, job: DirectionsJob<'a>) -> impl Stream<Item = DirectionArtboardOutcome> + Send + 'a {
    drawing_briefs(job).into_iter().enumerate().map(|(slot, brief)| draw_direction(worker, job, slot, brief)).collect::<FuturesUnordered<_>>()
}

fn blank_artboard(slot: usize, dir: &Direction, screen_type: ScreenType) -> Value {
    let (w, h, gap) = screen_type.dimensions();
    let paper = color_or(dir, 0, "#FFFFFF");
    let ink = if hex_luminance(&paper).is_some_and(|l| l < DARK_PAPER) { "#F9FAFB" } else { "#111827" };
    json!({
        "id": screen_id(slot),
        "name": artboard_name(slot, dir),
        "type": "frame",
        "layout": "vertical",
        "x": (slot as u32) * (w + gap),
        "y": 0,
        "width": w,
        "height": h,
        "padding": 64,
        "justifyContent": "center",
        "alignItems": "center",
        "fill": paper,
        "children": [{
            "id": format!("design-{}-name", slot + 1),
            "type": "text",
            "content": dir.name,
            "fontFamily": dir.typography.heading,
            "fontSize": 40,
            "fill": ink
        }]
    })
}

pub fn side_by_side_canvas(directions: &[Direction], screen_type: ScreenType, outcomes: &[DirectionArtboardOutcome]) -> String {
    let mut variables = Map::new();
    let children: Vec<Value> = directions
        .iter()
        .enumerate()
        .map(|(slot, dir)| match outcomes.iter().find(|outcome| outcome.index == slot) {
            Some(outcome) => {
                variables.extend(outcome.variables.clone());
                outcome.frame.clone()
            }
            None => blank_artboard(slot, dir, screen_type),
        })
        .collect();
    json!({"version": "1.0", "variables": variables, "children": children}).to_string()
}

#[allow(clippy::too_many_arguments)]
pub async fn generate_parallel_directions_canvas(
    worker: &dyn DirectionWorker,
    session_id: Uuid,
    user_id: Uuid,
    directions: &[Direction],
    screen_type: ScreenType,
    shared_copy: &Value,
    hero_image: Option<&str>,
    inline_pens: &[Option<Value>],
    taste_slugs: &[Option<String>],
    rag_memory: Option<&str>,
) -> MergedDirectionsCanvas {
    let job = DirectionsJob { session_id, user_id, directions, screen_type, shared_copy, hero_image, photos: &[], inline_pens, taste_slugs, moodboards: &[], rag_memory, live: None };
    let mut outcomes: Vec<DirectionArtboardOutcome> = draw_directions(worker, job).collect().await;
    outcomes.sort_by_key(|outcome| outcome.index);
    let canvas_pen = side_by_side_canvas(directions, screen_type, &outcomes);
    MergedDirectionsCanvas { canvas_pen, outcomes }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_agent_core::design_directions::{Colour, Typography};

    fn sample_directions() -> Vec<Direction> {
        vec![
            Direction {
                id: "warm-editorial".into(),
                name: "Warm Editorial".into(),
                idea: None,
                summary: "Calm sunlit paper surface with crisp serif headers.".into(),
                rationale: "Fits artisanal hospitality".into(),
                trade_offs: vec!["Softer contrast for dense data".into()],
                palette: vec![
                    Colour { name: "Paper".into(), hex: "#FAF7F2".into() },
                    Colour { name: "Surface".into(), hex: "#FFFFFF".into() },
                    Colour { name: "Ink".into(), hex: "#1C1917".into() },
                    Colour { name: "Accent".into(), hex: "#B45309".into() },
                ],
                typography: Typography { heading: "Fraunces".into(), body: "Plus Jakarta Sans".into() },
                layout: "Editorial split hero".into(),
                imagery: None,
                recommended: true,
            },
            Direction {
                id: "clean-swiss".into(),
                name: "Clean Swiss".into(),
                idea: None,
                summary: "High-precision monochrome grid with cobalt accent.".into(),
                rationale: "Fast scanning for repeat users".into(),
                trade_offs: vec!["Feels more utilitarian".into()],
                palette: vec![
                    Colour { name: "Paper".into(), hex: "#FFFFFF".into() },
                    Colour { name: "Surface".into(), hex: "#F4F4F5".into() },
                    Colour { name: "Ink".into(), hex: "#09090B".into() },
                    Colour { name: "Accent".into(), hex: "#2563EB".into() },
                ],
                typography: Typography { heading: "Inter".into(), body: "Inter".into() },
                layout: "Modular bento cards".into(),
                imagery: None,
                recommended: false,
            },
            Direction {
                id: "obsidian-craft".into(),
                name: "Obsidian Craft".into(),
                idea: None,
                summary: "Focused dark canvas with amber highlights.".into(),
                rationale: "Premium studio mood".into(),
                trade_offs: vec!["Dark default may feel bold".into()],
                palette: vec![
                    Colour { name: "Canvas".into(), hex: "#0F1115".into() },
                    Colour { name: "Surface".into(), hex: "#171A21".into() },
                    Colour { name: "Ink".into(), hex: "#F4F4F5".into() },
                    Colour { name: "Accent".into(), hex: "#F59E0B".into() },
                ],
                typography: Typography { heading: "Space Grotesk".into(), body: "Inter".into() },
                layout: "Full-bleed dark hero".into(),
                imagery: None,
                recommended: false,
            },
        ]
    }

    #[tokio::test]
    async fn parallel_engine_merges_three_side_by_side_artboards_with_namespaced_tokens() {
        let dirs = sample_directions();
        let copy = json!({"brand": "Kopi Pagi", "headline": "Single-origin morning brew", "primary_cta": "Order Now"});
        let merged = generate_parallel_directions_canvas(
            &NoDirectionWorker,
            Uuid::nil(),
            Uuid::nil(),
            &dirs,
            ScreenType::WebApp,
            &copy,
            None,
            &[],
            &[],
            None,
        )
        .await;

        assert_eq!(merged.outcomes.len(), 3);
        let parsed: Value = serde_json::from_str(&merged.canvas_pen).unwrap();
        let frames = parsed["children"].as_array().unwrap();
        assert_eq!(frames.len(), 3);
        assert_eq!(frames[0]["id"], "design-1");
        assert_eq!(frames[0]["x"], 0);
        assert_eq!(frames[1]["id"], "design-2");
        assert_eq!(frames[1]["x"], 1360);
        assert_eq!(frames[2]["id"], "design-3");
        assert_eq!(frames[2]["x"], 2720);
        assert!(parsed["variables"]["d1-accent"]["value"] == "#B45309");
        assert!(parsed["variables"]["d2-accent"]["value"] == "#2563EB");
        assert!(parsed["variables"]["d3-accent"]["value"] == "#F59E0B");
    }

    #[test]
    fn screen_type_dimensions_match_prd() {
        assert_eq!(ScreenType::parse(Some("landing")).dimensions(), (1280, 1800, 80));
        assert_eq!(ScreenType::parse(Some("webapp")).dimensions(), (1280, 900, 80));
        assert_eq!(ScreenType::parse(Some("mobile")).dimensions(), (390, 844, 72));
    }

    #[test]
    fn extract_json_object_handles_raw_fenced_and_invalid_inputs() {
        let plain = extract_json_object(r#"{"version":"1.0","children":[]}"#).unwrap();
        assert_eq!(plain["version"], "1.0");
        let fenced = extract_json_object("Here is the draft:\n```json\n{\"type\":\"frame\",\"id\":\"a\"}\n```").unwrap();
        assert_eq!(fenced["id"], "a");
        assert!(extract_json_object("[1, 2, 3]").is_none());
        assert!(extract_json_object("no json here").is_none());
    }

    struct HealingFakeWorker {
        calls: std::sync::atomic::AtomicUsize,
    }

    #[async_trait]
    impl DirectionWorker for HealingFakeWorker {
        async fn generate_artboard(
            &self,
            _session_id: Uuid,
            _user_id: Uuid,
            _system_prompt: String,
            user_prompt: String,
            _so_far: &TextSoFar,
        ) -> Result<String, String> {
            let n = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if user_prompt.contains("Your previous `.pen` draft triggered") {
                return Ok(json!({
                    "version": "1.0",
                    "variables": {
                        "bg": {"type": "color", "value": "#FFFFFF"},
                        "ink": {"type": "color", "value": "#111827"}
                    },
                    "children": [{
                        "id": "root-fixed",
                        "type": "frame",
                        "layout": "vertical",
                        "width": 1280,
                        "height": 900,
                        "fill": "$bg",
                        "children": [{
                            "id": "title",
                            "type": "text",
                            "content": "Kopi Pagi",
                            "fontFamily": "Inter",
                            "fontSize": 32,
                            "fill": "$ink"
                        }]
                    }]
                })
                .to_string());
            }
            if n == 0 {
                return Ok(format!(
                    "```json\n{}\n```",
                    json!({
                        "version": "1.0",
                        "variables": {
                            "bg": {"type": "color", "value": "#FFFFFF"},
                            "ink": {"type": "color", "value": "#F5F5F4"}
                        },
                        "children": [{
                            "id": "root-bad",
                            "type": "frame",
                            "layout": "vertical",
                            "width": 1280,
                            "height": 900,
                            "fill": "$bg",
                            "children": [{
                                "id": "title",
                                "type": "text",
                                "content": "Kopi Pagi",
                                "fontFamily": "Inter",
                                "fontSize": 16,
                                "fill": "$ink"
                            }]
                        }]
                    })
                ));
            }
            Err("worker timeout".into())
        }
    }

    #[tokio::test]
    async fn parallel_engine_runs_worker_self_heal_inline_and_hero_fallback() {
        let dirs = sample_directions();
        let copy = json!({"brand": "Kopi Pagi", "headline": "Single-origin morning brew", "primary_cta": "Order Now"});
        let inline_doc = json!({
            "type": "frame",
            "id": "inline-root",
            "layout": "vertical",
            "width": 1280,
            "height": 900,
            "fill": "#0F1115",
            "children": [{
                "id": "inline-title",
                "type": "text",
                "content": "Kopi Pagi",
                "fontFamily": "Inter",
                "fontSize": 32,
                "fill": "#F4F4F5"
            }]
        });
        let worker = HealingFakeWorker { calls: std::sync::atomic::AtomicUsize::new(0) };
        let merged = generate_parallel_directions_canvas(
            &worker,
            Uuid::nil(),
            Uuid::nil(),
            &dirs,
            ScreenType::Mobile,
            &copy,
            Some("_images/kopi-hero.jpg"),
            &[None, None, Some(inline_doc)],
            &[Some("linear".into()), None, None],
            Some("Maintain strong ink contrast on light surfaces."),
        )
        .await;

        assert_eq!(merged.outcomes.len(), 3);
        assert!(!merged.outcomes[0].used_fallback);
        assert!(merged.outcomes[1].used_fallback);
        assert!(!merged.outcomes[2].used_fallback);

        let parsed: Value = serde_json::from_str(&merged.canvas_pen).unwrap();
        assert_eq!(parsed["variables"]["d1-ink"]["value"], "#111827");
        let frames = parsed["children"].as_array().unwrap();
        assert_eq!(frames[0]["fill"], "$d1-bg");
        assert!(frames[1]["children"].as_array().unwrap().iter().any(|c| c["id"] == "design-2-media"));
        assert_eq!(frames[2]["id"], "design-3");
    }

    #[test]
    fn fallback_artboard_omits_eyebrow_and_worker_prompt_includes_taste_26_rules() {
        let dirs = sample_directions();
        let copy = json!({"brand": "Kopi Pagi", "headline": "Single-origin morning brew", "primary_cta": "Order Now"});
        let (frame, _) = build_fallback_artboard(0, &dirs[0], ScreenType::Landing, &copy, None);
        let serialized = serde_json::to_string(&frame).unwrap();
        assert!(!serialized.contains("design-1-eyebrow"), "fallback artboard must not emit banned eyebrow nodes");

        let (system, _) = build_worker_prompts(0, &dirs[0], ScreenType::Landing, &copy, &[], None, None);
        assert!(
            system.contains("3 seconds") || system.contains("three seconds"),
            "worker prompt carries Taste 2.6 3-second opening rule"
        );
        assert!(system.contains("eyebrows"), "worker prompt carries Taste 2.6 anti-slop bans");
    }

    #[test]
    fn extract_json_object_prefers_fenced_block_when_prose_contains_braces() {
        let raw = "Notes {draft}: here is the result.\n```json\n{\"version\":\"1.0\",\"children\":[{\"id\":\"a\"}]}\n```\nDone {ok}.";
        let parsed = extract_json_object(raw).expect("extracts fenced JSON despite prose braces");
        assert_eq!(parsed["version"], "1.0");
        assert_eq!(parsed["children"][0]["id"], "a");
    }

    #[test]
    fn hero_image_uses_src_and_rejects_traversal_paths() {
        let dirs = sample_directions();
        let copy = json!({"brand": "Kopi Pagi", "headline": "Morning brew", "primary_cta": "Order Now"});
        let (good, _) = build_fallback_artboard(0, &dirs[0], ScreenType::Landing, &copy, Some("_images/kopi.jpg"));
        let good_str = serde_json::to_string(&good).unwrap();
        assert!(good_str.contains(r#""src":"_images/kopi.jpg""#), "uses canonical src key: {good_str}");

        let (bad, _) = build_fallback_artboard(0, &dirs[0], ScreenType::Landing, &copy, Some("_images/../secret.png"));
        let bad_str = serde_json::to_string(&bad).unwrap();
        assert!(!bad_str.contains("design-1-media"), "rejects traversal path: {bad_str}");

        let (_, worker_prompt) = build_worker_prompts(0, &dirs[0], ScreenType::Landing, &copy, &["_images/kopi.jpg"], None, None);
        assert!(worker_prompt.contains(r#""src":"_images/kopi.jpg""#), "worker prompt uses canonical src key: {worker_prompt}");

        let (_, bad_prompt) = build_worker_prompts(0, &dirs[0], ScreenType::Landing, &copy, &["_images/../secret.png"], None, None);
        assert!(!bad_prompt.contains("secret.png"), "worker prompt rejects traversal path: {bad_prompt}");
    }

    #[test]
    fn normalize_worker_document_strips_frame_variables_and_preserves_literal_content() {
        let raw = json!({
            "type": "frame",
            "variables": {"bg": {"type": "color", "value": "#FFFFFF"}},
            "fill": "$bg",
            "children": [{
                "id": "lbl",
                "type": "text",
                "content": "$bg"
            }]
        });
        let dirs = sample_directions();
        let (frame, vars) = normalize_worker_document(raw, 0, &dirs[0], ScreenType::WebApp).unwrap();
        assert!(frame.get("variables").is_none(), "frame node must not keep nested variables");
        assert_eq!(frame["fill"], "$d1-bg");
        assert_eq!(frame["children"][0]["content"], "$bg");
        assert_eq!(vars["d1-bg"]["value"], "#FFFFFF");
    }

    #[test]
    fn fallback_artboard_picks_readable_contrast_on_dark_and_light_accents() {
        let dirs = sample_directions();
        let copy = json!({"brand": "Kopi Pagi", "headline": "Morning brew", "primary_cta": "Order Now"});
        let (_, dark_vars) = build_fallback_artboard(2, &dirs[2], ScreenType::WebApp, &copy, None);
        let (dark_frame, _) = build_fallback_artboard(2, &dirs[2], ScreenType::WebApp, &copy, None);
        assert_ne!(dark_vars["d3-muted"]["value"], "#6B7280", "dark canvas uses lighter muted token for AA contrast");
        let cta_label_fill = dark_frame["children"][0]["children"][1]["children"][0]["fill"].as_str().unwrap();
        assert_eq!(cta_label_fill, "#111827", "bright amber accent (#F59E0B) uses dark ink");
    }

    struct ScriptedWorker {
        replies: std::sync::Mutex<std::collections::VecDeque<Result<String, String>>>,
        prompts: std::sync::Mutex<Vec<String>>,
    }

    impl ScriptedWorker {
        fn new(replies: Vec<Result<String, String>>) -> Self {
            Self { replies: std::sync::Mutex::new(replies.into()), prompts: std::sync::Mutex::new(Vec::new()) }
        }
    }

    #[async_trait]
    impl DirectionWorker for ScriptedWorker {
        async fn generate_artboard(&self, _session_id: Uuid, _user_id: Uuid, _system_prompt: String, user_prompt: String, _so_far: &TextSoFar) -> Result<String, String> {
            self.prompts.lock().unwrap().push(user_prompt);
            self.replies.lock().unwrap().pop_front().unwrap_or_else(|| Err("no reply left".into()))
        }
    }

    fn clean_artboard(texts: &[&str]) -> String {
        let children: Vec<Value> = texts
            .iter()
            .enumerate()
            .map(|(i, text)| json!({"id": format!("line-{i}"), "type": "text", "content": text, "fontFamily": "Inter", "fontSize": if i == 0 { 60 } else { 24 }, "fill": "#111827"}))
            .collect();
        json!({
            "version": "1.0",
            "variables": {},
            "children": [{
                "id": "root", "type": "frame", "layout": "vertical", "gap": 24, "padding": 48, "justifyContent": "center",
                "width": 1280, "height": 900, "fill": "#FFFFFF", "children": children
            }]
        })
        .to_string()
    }

    async fn one_direction(worker: &dyn DirectionWorker) -> DirectionArtboardOutcome {
        let copy = json!({"brand": "Prezip", "headline": "Kaos santai, dibuat dengan jujur", "primary_cta": "Shop di Shopify"});
        generate_parallel_directions_canvas(worker, Uuid::nil(), Uuid::nil(), &sample_directions()[..1], ScreenType::WebApp, &copy, None, &[], &[], None)
            .await
            .outcomes
            .remove(0)
    }

    #[test]
    fn a_worker_reads_the_whole_canvas_guide() {
        let (system, _) = build_worker_prompts(0, &sample_directions()[0], ScreenType::Landing, &json!({}), &[], None, None);
        let guide = crate::library::read_design_skill(&json!({"topic": "pen-format"})).unwrap();
        assert!(guide.contains("## Text") && guide.contains("## Limits"), "the guide has the sections this test looks for");
        assert!(system.contains(guide.trim()), "no section of the canvas guide is cut from the worker's prompt");
    }

    #[test]
    fn a_worker_follows_the_craft_guide_as_it_is_written_today() {
        let (system, _) = build_worker_prompts(0, &sample_directions()[0], ScreenType::Landing, &json!({}), &[], None, None);
        let guide = crate::library::read_design_skill(&json!({"topic": "sora-craft"})).unwrap();
        let section = |heading: &str| guide.split("\n## ").find(|s| s.lines().next().is_some_and(|line| line.contains(heading))).unwrap_or_else(|| panic!("the guide has a section {heading:?}")).trim();
        assert!(system.contains(section("Choose the Mode First")), "the worker knows what each kind of screen needs");
        assert!(system.contains(section("Anti-Slop Bans")), "the worker knows the craft rules");
        assert!(section("Anti-Slop Bans").contains("Photography over vector clipart"));
        assert!(!system.contains("White Link Blue"), "the palette comes from the direction, not from the guide's table");
        assert!(system.contains("You have no tools"), "the worker isn't left trying to call the tools the guide mentions");
    }

    fn direction_with_an_idea() -> Direction {
        Direction { idea: Some("The oven is the clock of the street.".into()), ..sample_directions().remove(0) }
    }

    #[test]
    fn a_worker_draws_with_the_whole_taste_guide_and_the_directions_idea() {
        let (system, user) = build_worker_prompts(0, &direction_with_an_idea(), ScreenType::Landing, &json!({}), &[], None, None);
        let guide = crate::library::read_design_skill(&json!({"topic": "sora-taste"})).unwrap();
        assert!(system.contains(guide.trim()));
        assert!(user.contains("Idea: The oven is the clock of the street."), "{user}");
        let (_, without) = build_worker_prompts(0, &sample_directions()[0], ScreenType::Landing, &json!({}), &[], None, None);
        assert!(!without.contains("Idea:"), "{without}");
    }

    #[test]
    fn a_worker_isnt_told_two_different_things_about_a_look() {
        let (system, _) = build_worker_prompts(0, &sample_directions()[0], ScreenType::Landing, &json!({}), &[], None, None);
        for ban in ["Zero eyebrows above headings", "zero identical 3-card feature trios"] {
            assert!(!system.contains(ban), "{ban:?} has no room for a reason");
        }
    }

    #[test]
    fn looking_checks_the_idea_and_the_finishing_rules() {
        let (system, user) = looking_prompts(&direction_with_an_idea(), ScreenType::Landing, "{}", &[]);
        let guide = crate::library::read_design_skill(&json!({"topic": "sora-taste"})).unwrap();
        for heading in ["The last 20%", "Ready to send"] {
            let section = guide.split("\n## ").find(|s| s.starts_with(heading)).unwrap_or_else(|| panic!("the guide has {heading:?}"));
            assert!(system.contains(section.trim()), "she looks with {heading:?}");
        }
        assert!(user.contains("Idea: The oven is the clock of the street."), "{user}");
    }

    #[test]
    fn a_landing_page_carries_its_idea_and_an_app_screen_is_held_to_the_app_checks() {
        let raw = json!({"type": "frame", "fill": "#0B1F4B", "children": []});
        let drawn = |dir: &Direction, screen_type| normalize_worker_document(raw.clone(), 0, dir, screen_type).unwrap().0;
        assert_eq!(drawn(&direction_with_an_idea(), ScreenType::Landing)["context"], "idea: The oven is the clock of the street.");
        for screen_type in [ScreenType::WebApp, ScreenType::Mobile] {
            assert!(drawn(&direction_with_an_idea(), screen_type).get("context").is_none());
        }
        assert!(drawn(&sample_directions()[0], ScreenType::Landing).get("context").is_none(), "no idea, no excuse");
    }

    #[test]
    fn a_directions_own_colour_is_never_called_a_cliche_even_after_the_design_is_saved() {
        let purple_button = |fill: &str, variables: Value| {
            json!({"version": "1.0", "variables": variables, "children": [{
                "type": "frame", "layout": "vertical", "fill": "#FFFFFF",
                "children": [{"id": "main-button", "type": "frame", "width": 200, "height": 48, "fill": fill}]
            }]})
        };
        let cliches = |raw: Value, dir: &Direction| {
            let (frame, vars) = normalize_worker_document(raw, 0, dir, ScreenType::WebApp).unwrap();
            let saved = single_artboard_file(&frame, &vars).content;
            measured_problems(&saved).into_iter().filter(|d| d.contains("Taste (palette)")).count()
        };
        let nobody_chose_it = sample_directions().remove(0);
        let mut chosen = nobody_chose_it.clone();
        chosen.palette.push(Colour { name: "Brand".into(), hex: "#6366f1".into() });
        for (fill, variables) in [("$brand", json!({"brand": {"type": "color", "value": "#6366F1"}})), ("#6366F1", json!({}))] {
            assert_eq!(cliches(purple_button(fill, variables.clone()), &nobody_chose_it), 1, "{fill}");
            assert_eq!(cliches(purple_button(fill, variables), &chosen), 0, "{fill}");
        }
    }

    #[test]
    fn a_later_edit_cannot_change_which_checks_a_screen_is_held_to() {
        let draft = |dir: &Direction, screen_type| normalize_worker_document(json!({"type": "frame", "fill": "#FFFFFF", "children": []}), 0, dir, screen_type).unwrap();
        let edited = |artboard: &Artboard, context: Value| {
            let ops = [json!({"op": "update", "id": "design-1", "props": {"context": context, "gap": 24}})];
            edited_artboard(artboard, &ops, 0).unwrap().0
        };
        let app = edited(&draft(&direction_with_an_idea(), ScreenType::WebApp), json!("idea: neon because it glows"));
        assert!(app.get("context").is_none() && app["gap"] == 24, "{app}");
        let landing = edited(&draft(&direction_with_an_idea(), ScreenType::Landing), Value::Null);
        assert_eq!(landing["context"], "idea: The oven is the clock of the street.");
    }

    #[tokio::test]
    async fn each_design_uses_its_own_photos_and_falls_back_to_the_shared_one() {
        let worker = ScriptedWorker::new(vec![Err("stopped".into()), Err("stopped".into()), Err("stopped".into()), Err("stopped".into())]);
        let (dirs, copy) = (sample_directions(), json!({"brand": "Prezip"}));
        let photos = vec![vec!["_images/kaos-pagi.jpg".to_string(), "_images/kaos-rak.jpg".to_string()], Vec::new()];
        let job = DirectionsJob {
            session_id: Uuid::nil(),
            user_id: Uuid::nil(),
            directions: &dirs[..2],
            screen_type: ScreenType::Landing,
            shared_copy: &copy,
            hero_image: Some("_images/bersama.jpg"),
            photos: &photos,
            inline_pens: &[],
            taste_slugs: &[],
            moodboards: &[],
            rag_memory: None,
            live: None,
        };
        let mut drawn: Vec<_> = draw_directions(&worker, job).collect().await;
        drawn.sort_by_key(|outcome| outcome.index);

        let prompts = worker.prompts.lock().unwrap();
        let asked = |n: usize| prompts.iter().find(|p| p.contains(&format!("Design Direction #{n}"))).unwrap();
        assert!(asked(1).contains("_images/kaos-pagi.jpg") && asked(1).contains("_images/kaos-rak.jpg"));
        assert!(!asked(1).contains("_images/bersama.jpg"));
        assert!(asked(2).contains("_images/bersama.jpg"));
        assert!(drawn[0].frame.to_string().contains("_images/kaos-pagi.jpg"), "the template uses it too");
    }

    #[test]
    fn a_draft_is_held_to_the_same_checks_as_in_the_lab() {
        let shape = |n: u32| json!({"id": format!("shape-{n}"), "type": "ellipse", "width": 40, "height": 40, "fill": "#6F4E37"});
        let frame = json!({
            "id": "design-1", "name": "Design 1", "type": "frame", "layout": "vertical", "x": 0, "y": 0, "width": 1280, "height": 900, "fill": "#FFFFFF",
            "children": [
                {"id": "note", "type": "text", "content": "Contoh data penjualan", "fontSize": 16, "fill": "#111827"},
                {"id": "product-photo", "type": "frame", "width": 320, "height": 240, "fill": "#F4F4F5", "children": [shape(1), shape(2), shape(3)]}
            ]
        });
        let found = audit_single_artboard(&frame, &Map::new());
        assert!(found.iter().any(|d| d.contains("note") && d.contains("contoh data")), "{found:?}");
        let clipart = found.iter().find(|d| d.contains("product-photo")).unwrap_or_else(|| panic!("{found:?}"));
        assert!(needs_a_new_photo(clipart), "it can only be fixed when there is a photo to use");
    }

    #[test]
    fn a_worker_is_told_how_text_and_labels_take_their_size() {
        let (system, _) = build_worker_prompts(0, &sample_directions()[0], ScreenType::Landing, &json!({}), &[], None, None);
        let contract = system.split("## Layout contract").nth(1).expect("the prompt has a layout contract");
        let contract = contract.split("\n## ").next().unwrap();
        for said in ["fixed-width", "fill_container", "fit_content", "gap"] {
            assert!(contract.contains(said), "the layout contract covers {said:?}: {contract}");
        }
    }

    #[test]
    fn a_worker_is_given_one_space_for_each_relationship() {
        let (system, _) = build_worker_prompts(0, &sample_directions()[0], ScreenType::Landing, &json!({}), &[], None, None);
        for step in [
            "two parts of one fact `2`",
            "one labels the other `4`",
            "siblings in a group `8`",
            "different groups `16`",
            "different sections `24`",
            "page regions `40`",
            "card `16`, dialog `24`, large dialog `32`",
        ] {
            assert!(system.contains(step), "the worker is told {step:?}");
        }
        assert!(!system.contains(r#""gap": 12"#), "no rule asks for a space between the steps");
    }

    #[test]
    fn a_row_label_hugs_its_text_and_a_paragraph_still_wraps() {
        let raw = json!({
            "type": "frame", "layout": "vertical", "fill": "#FFFFFF",
            "children": [
                {"id": "sub", "type": "text", "content": "Kenali dulu, lalu belanja.", "textGrowth": "fixed-width", "width": "fill_container"},
                {"id": "cta", "type": "frame", "layout": "horizontal", "children": [
                    {"id": "cta-label", "type": "text", "content": "Shop di Shopify", "textGrowth": "fixed-width", "width": "fit_content"}
                ]},
                {"id": "nav", "type": "frame", "children": [
                    {"id": "nav-label", "type": "text", "content": "Katalog", "textGrowth": "fixed-width"},
                    {"id": "nav-price", "type": "text", "content": "Rp 249.000", "textGrowth": "fixed-width", "width": 120}
                ]},
                {"id": "pill", "type": "frame", "layout": "horizontal", "width": "fit_content", "children": [
                    {"id": "pill-label", "type": "text", "content": "Stok baru", "textGrowth": "fixed-width", "width": "fill_container"}
                ]},
                {"id": "card-row", "type": "frame", "layout": "horizontal", "width": "fill_container", "children": [
                    {"id": "card-text", "type": "text", "content": "Katun adem untuk harian.", "textGrowth": "fixed-width", "width": "fill_container"}
                ]}
            ]
        });
        let (frame, _) = normalize_worker_document(raw, 0, &sample_directions()[0], ScreenType::Landing).unwrap();
        let children = frame["children"].as_array().unwrap();
        assert_eq!(children[0]["textGrowth"], "fixed-width", "a paragraph in a column keeps wrapping");
        assert_eq!(children[4]["children"][0]["width"], "fill_container", "text filling a row that has a width keeps wrapping");
        for label in [&children[1]["children"][0], &children[2]["children"][0], &children[3]["children"][0]] {
            assert_eq!(label["width"], "fit_content", "{label}");
            assert!(label.get("textGrowth").is_none(), "{label}");
        }
        assert_eq!(children[2]["children"][1]["textGrowth"], "fixed-width", "a width in pixels is meant");
    }

    #[tokio::test]
    async fn an_unreadable_reply_is_asked_for_once_more() {
        let worker = ScriptedWorker::new(vec![Ok("{\"version\":\"1.0\",\"children\":[{\"id\":".into()), Ok(clean_artboard(&["Kaos santai"]))]);
        let outcome = one_direction(&worker).await;
        assert!(!outcome.used_fallback, "the second reply is used: {:?}", outcome.fallback_reason);
        let prompts = worker.prompts.lock().unwrap();
        assert_eq!(prompts.len(), 2);
        assert!(prompts[1].contains("couldn't be read"), "the worker is told why it is asked again: {}", prompts[1]);
    }

    #[tokio::test]
    async fn a_template_in_place_of_a_design_says_why() {
        let worker = ScriptedWorker::new(vec![Err("the model is overloaded".into()), Err("the model is overloaded".into())]);
        let outcome = one_direction(&worker).await;
        assert!(outcome.used_fallback);
        assert_eq!(outcome.fallback_reason.as_deref(), Some("the model is overloaded"));
        assert_eq!(worker.prompts.lock().unwrap().len(), 2, "asked twice, never more");
    }

    #[tokio::test]
    async fn missing_photos_are_reported_without_another_drawing_round() {
        let worker = ScriptedWorker::new(vec![Ok(clean_artboard(&["Foto kaos harian", "Foto kaos oversize", "Kaos santai"]))]);
        let outcome = one_direction(&worker).await;
        assert_eq!(worker.prompts.lock().unwrap().len(), 1, "a worker can't make photos, so it isn't asked to: {:?}", outcome.remaining_diagnostics);
        assert!(outcome.remaining_diagnostics.iter().any(|d| d.starts_with("Taste (imagery)")), "{:?}", outcome.remaining_diagnostics);
    }

    fn artboard_with_a_pale_line() -> String {
        let mut doc: Value = serde_json::from_str(&clean_artboard(&["Kaos santai", "Rp 249.000"])).unwrap();
        doc["children"][0]["children"][1]["fill"] = json!("#F3F4F6");
        doc.to_string()
    }

    #[tokio::test]
    async fn a_repair_edits_the_draft_instead_of_drawing_it_again() {
        let ops = json!({"ops": [{"op": "update", "id": "d1-line-1", "props": {"fill": "#111827"}}]}).to_string();
        let worker = ScriptedWorker::new(vec![Ok(artboard_with_a_pale_line()), Ok(ops)]);
        let outcome = one_direction(&worker).await;
        let prompts = worker.prompts.lock().unwrap();
        assert_eq!(prompts.len(), 2, "{:?}", outcome.remaining_diagnostics);
        assert!(prompts[1].contains("\"d1-line-1\"") && prompts[1].contains("Rp 249.000"), "the worker is shown the draft it repairs: {}", prompts[1]);
        assert_eq!(outcome.frame["children"][1]["fill"], "#111827");
        assert_eq!(outcome.frame["children"][0]["content"], "Kaos santai", "the rest of the draft stays as it was");
        assert!(outcome.remaining_diagnostics.is_empty(), "{:?}", outcome.remaining_diagnostics);
        assert!(!outcome.self_healed_diagnostics.is_empty());
    }

    #[tokio::test]
    async fn an_element_a_repair_adds_gets_its_own_id_too() {
        let ops = json!({"ops": [
            {"op": "update", "id": "d1-line-1", "props": {"fill": "#111827"}},
            {"op": "insert", "parent_id": "design-1", "node": {"id": "note", "type": "text", "content": "Gratis ongkir", "fontFamily": "Inter", "fontSize": 24, "fill": "#111827"}}
        ]})
        .to_string();
        let outcome = one_direction(&ScriptedWorker::new(vec![Ok(artboard_with_a_pale_line()), Ok(ops)])).await;
        let mut ids = Vec::new();
        ids_in(&outcome.frame, &mut ids);
        assert!(ids.contains(&"d1-note".to_string()), "{ids:?}");
    }

    #[tokio::test]
    async fn one_bad_edit_does_not_lose_the_good_ones() {
        let ops = json!({"ops": [
            {"op": "update", "id": "not-in-the-draft", "props": {"fill": "#111827"}},
            {"op": "update", "id": "d1-line-1", "props": {"fill": "#111827"}}
        ]})
        .to_string();
        let worker = ScriptedWorker::new(vec![Ok(artboard_with_a_pale_line()), Ok(ops)]);
        let outcome = one_direction(&worker).await;
        assert_eq!(outcome.frame["children"][1]["fill"], "#111827");
        assert!(outcome.remaining_diagnostics.is_empty(), "{:?}", outcome.remaining_diagnostics);
    }

    #[tokio::test]
    async fn a_repair_cannot_drop_move_or_add_an_artboard() {
        for op in [
            json!({"op": "remove", "id": "design-1"}),
            json!({"op": "update", "id": "design-1", "props": {"x": 4000}}),
            json!({"op": "insert", "parent_id": "root", "node": {"id": "extra", "type": "frame", "width": 10, "height": 10}}),
        ] {
            let worker = ScriptedWorker::new(vec![Ok(artboard_with_a_pale_line()), Ok(json!({"ops": [op]}).to_string())]);
            let outcome = one_direction(&worker).await;
            assert_eq!((&outcome.frame["id"], &outcome.frame["x"]), (&json!("design-1"), &json!(0)), "{op}");
            assert_eq!(outcome.frame["children"][0]["content"], "Kaos santai", "{op}");
        }
    }

    fn ids_in(node: &Value, found: &mut Vec<String>) {
        found.push(node["id"].as_str().unwrap_or("(none)").to_string());
        node["children"].as_array().into_iter().flatten().for_each(|child| ids_in(child, found));
    }

    #[test]
    fn designs_drawn_apart_never_share_an_element_id() {
        let reply = json!({"version": "1.0", "variables": {}, "children": [{"id": "root", "type": "frame", "children": [
            {"id": "button", "type": "frame", "reusable": true, "children": [{"id": "label", "type": "text", "content": "Beli"}]},
            {"id": "cta", "type": "ref", "ref": "button", "descendants": {"label": {"content": "Shop di Shopify"}}},
            {"type": "frame", "children": [{"type": "text", "content": "Tanpa id"}]},
            {"id": "label", "type": "text", "content": "Rp 249.000"}
        ]}]});
        let directions = sample_directions();
        let frames: Vec<Value> = (0..3).map(|slot| normalize_worker_document(reply.clone(), slot, &directions[slot], ScreenType::WebApp).unwrap().0).collect();

        let mut ids = Vec::new();
        frames.iter().for_each(|frame| ids_in(frame, &mut ids));
        let unique: std::collections::HashSet<&String> = ids.iter().collect();
        assert_eq!((ids.len(), unique.len()), (21, 21), "{ids:?}");
        assert!(!ids.contains(&"(none)".to_string()));
        let cta = &frames[1]["children"][1];
        assert_eq!(cta["ref"], frames[1]["children"][0]["id"], "an instance still points at its component");
        let label = frames[1]["children"][0]["children"][0]["id"].as_str().unwrap();
        assert_eq!(cta["descendants"][label]["content"], "Shop di Shopify");
        let again = normalize_worker_document(frames[1].clone(), 1, &directions[1], ScreenType::WebApp).unwrap().0;
        assert_eq!(again, frames[1], "a design that already has its own ids keeps them");
    }

    struct TypingWorker;

    #[async_trait]
    impl DirectionWorker for TypingWorker {
        async fn generate_artboard(&self, _session_id: Uuid, _user_id: Uuid, _system: String, _user: String, so_far: &TextSoFar) -> Result<String, String> {
            let line = |id: &str, text: &str, size: u32| format!(r##"{{"id":"{id}","type":"text","content":"{text}","fontFamily":"Inter","fontSize":{size},"fill":"#111827"}}"##);
            let whole = format!(
                r##"{{"version":"1.0","variables":{{}},"children":[{{"id":"root","type":"frame","layout":"vertical","gap":24,"padding":48,"width":1280,"height":900,"fill":"#FFFFFF","children":[{},{}]}}]}}"##,
                line("headline", "Kaos santai, dibuat dengan jujur", 60),
                line("origin", "Dijahit di Bandung", 24),
            );
            for end in (0..=whole.len()).filter(|end| whole.is_char_boundary(*end)) {
                so_far(&whole[..end]);
            }
            Ok(whole)
        }
    }

    #[tokio::test]
    async fn a_design_arrives_in_parts_while_it_is_written() {
        let (live, mut updates) = futures::channel::mpsc::unbounded();
        let copy = json!({"brand": "Prezip"});
        let directions = sample_directions();
        let job = DirectionsJob {
            session_id: Uuid::nil(),
            user_id: Uuid::nil(),
            directions: &directions[1..2],
            screen_type: ScreenType::WebApp,
            shared_copy: &copy,
            hero_image: None,
            photos: &[],
            inline_pens: &[],
            taste_slugs: &[],
            moodboards: &[],
            rag_memory: None,
            live: Some(&live),
        };
        let outcomes: Vec<_> = draw_directions(&TypingWorker, job).collect().await;
        drop(live);
        let mut seen = Vec::new();
        while let Some(update) = updates.next().await {
            seen.push(update);
        }

        assert_eq!(seen.iter().map(|u| u.step).collect::<Vec<_>>(), (1..=seen.len() as u32).collect::<Vec<_>>());
        assert!(seen.iter().all(|u| u.direction_id == directions[1].id && u.screen_id == "design-1"));
        assert_eq!(seen[0].parts[0].path, Vec::<usize>::new(), "the artboard comes first");
        assert_eq!(seen[0].parts[0].node["name"], json!(artboard_name(0, &directions[1])));
        assert_eq!(seen[0].parts[0].node["children"], json!([]));
        assert!(seen[0].variables.is_some());
        let later: Vec<_> = seen[1..].iter().map(|u| (u.parts[0].path.clone(), u.parts[0].node["content"].clone())).collect();
        assert_eq!(later, vec![(vec![0], json!("Kaos santai, dibuat dengan jujur")), (vec![1], json!("Dijahit di Bandung"))]);
        assert!(seen[1].variables.is_none(), "colours that didn't change aren't sent again");
        assert_eq!(outcomes[0].frame["children"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn an_outcome_says_how_long_drawing_and_repairing_took() {
        struct SlowWorker(ScriptedWorker);
        #[async_trait]
        impl DirectionWorker for SlowWorker {
            async fn generate_artboard(&self, session_id: Uuid, user_id: Uuid, system: String, user: String, so_far: &TextSoFar) -> Result<String, String> {
                tokio::time::sleep(std::time::Duration::from_millis(40)).await;
                self.0.generate_artboard(session_id, user_id, system, user, so_far).await
            }
        }
        let ops = json!({"ops": [{"op": "update", "id": "d1-line-1", "props": {"fill": "#111827"}}]}).to_string();
        let repaired = one_direction(&SlowWorker(ScriptedWorker::new(vec![Ok(artboard_with_a_pale_line()), Ok(ops)]))).await;
        assert!(repaired.timing.drawing.as_millis() >= 40 && repaired.timing.repairing.as_millis() >= 40, "{:?}", repaired.timing);
        let clean = one_direction(&SlowWorker(ScriptedWorker::new(vec![Ok(clean_artboard(&["Kaos santai"]))]))).await;
        assert!(clean.timing.repairing.is_zero(), "{:?}", clean.timing);
    }
    struct LookingWorker {
        draws: ScriptedWorker,
        looks: ScriptedWorker,
        pictures: std::sync::Mutex<Vec<String>>,
    }

    impl LookingWorker {
        fn new(draws: Vec<Result<String, String>>, looks: Vec<Result<String, String>>) -> Self {
            Self { draws: ScriptedWorker::new(draws), looks: ScriptedWorker::new(looks), pictures: std::sync::Mutex::default() }
        }

        fn asked_while_looking(&self) -> Vec<String> {
            self.looks.prompts.lock().unwrap().clone()
        }
    }

    #[async_trait]
    impl DirectionWorker for LookingWorker {
        async fn generate_artboard(&self, session_id: Uuid, user_id: Uuid, system: String, user: String, so_far: &TextSoFar) -> Result<String, String> {
            self.draws.generate_artboard(session_id, user_id, system, user, so_far).await
        }

        fn can_look(&self) -> bool {
            true
        }

        async fn look_at_artboard(&self, session_id: Uuid, user_id: Uuid, system: String, user: String, picture: ToolMedia) -> Result<String, String> {
            assert_eq!(picture.media_type, "image/png");
            self.pictures.lock().unwrap().push(picture.data);
            self.looks.generate_artboard(session_id, user_id, system, user, &|_| {}).await
        }
    }

    fn nothing_to_change() -> Result<String, String> {
        Ok(json!({"ops": []}).to_string())
    }

    fn bigger_price() -> Result<String, String> {
        Ok(json!({"ops": [{"op": "update", "id": "d1-line-1", "props": {"fontSize": 40}}]}).to_string())
    }

    #[tokio::test]
    async fn sora_looks_at_a_design_and_fixes_what_she_sees_then_looks_again() {
        let worker = LookingWorker::new(vec![Ok(clean_artboard(&["Kaos santai", "Rp 249.000"]))], vec![bigger_price(), nothing_to_change()]);
        let outcome = one_direction(&worker).await;

        assert_eq!(outcome.frame["children"][1]["fontSize"], 40);
        let pictures = worker.pictures.lock().unwrap();
        assert_eq!(pictures.len(), 2, "she looks again after her last change");
        assert_ne!(pictures[0], pictures[1], "the second picture shows the change");
        assert!(worker.asked_while_looking()[0].contains("d1-line-1"), "she can name the element to change");
    }

    #[tokio::test]
    async fn a_design_that_looks_right_is_left_alone() {
        let worker = LookingWorker::new(vec![Ok(clean_artboard(&["Kaos santai", "Rp 249.000"]))], vec![nothing_to_change()]);
        let outcome = one_direction(&worker).await;

        assert_eq!(outcome.frame["children"][1]["fontSize"], 24);
        assert_eq!(worker.asked_while_looking().len(), 1);
    }

    #[tokio::test]
    async fn looking_never_goes_on_forever() {
        let worker = LookingWorker::new(vec![Ok(clean_artboard(&["Kaos santai", "Rp 249.000"]))], vec![bigger_price(), bigger_price(), bigger_price(), bigger_price()]);
        one_direction(&worker).await;

        assert_eq!(worker.asked_while_looking().len(), MOST_LOOKS);
    }

    #[tokio::test]
    async fn measured_problems_are_fixed_in_the_same_look() {
        let fixed = json!({"ops": [{"op": "update", "id": "d1-line-1", "props": {"fill": "#111827"}}]}).to_string();
        let worker = LookingWorker::new(vec![Ok(artboard_with_a_pale_line())], vec![Ok(fixed), nothing_to_change()]);
        let outcome = one_direction(&worker).await;

        assert!(worker.asked_while_looking()[0].contains("contrast"), "{}", worker.asked_while_looking()[0]);
        assert_eq!(worker.draws.prompts.lock().unwrap().len(), 1, "no separate repair round");
        assert!(outcome.remaining_diagnostics.is_empty(), "{:?}", outcome.remaining_diagnostics);
        assert!(!outcome.self_healed_diagnostics.is_empty());
    }

    #[tokio::test]
    async fn a_change_that_makes_it_worse_is_not_kept() {
        let worse = json!({"ops": [{"op": "update", "id": "d1-line-1", "props": {"fill": "#FAFAFA"}}]}).to_string();
        let worker = LookingWorker::new(vec![Ok(clean_artboard(&["Kaos santai", "Rp 249.000"]))], vec![Ok(worse)]);
        let outcome = one_direction(&worker).await;

        assert_eq!(outcome.frame["children"][1]["fill"], "#111827");
    }

    #[tokio::test]
    async fn when_looking_fails_the_measured_repair_still_runs() {
        let fixed = json!({"ops": [{"op": "update", "id": "d1-line-1", "props": {"fill": "#111827"}}]}).to_string();
        let worker = LookingWorker::new(vec![Ok(artboard_with_a_pale_line()), Ok(fixed)], vec![Err("the picture model is down".into())]);
        let outcome = one_direction(&worker).await;

        assert_eq!(outcome.frame["children"][1]["fill"], "#111827");
        assert!(outcome.remaining_diagnostics.is_empty(), "{:?}", outcome.remaining_diagnostics);
    }

    async fn references_used(slugs: &[Option<String>]) -> (Vec<Option<String>>, Vec<String>) {
        let worker = ScriptedWorker::new((0..3).map(|_| Ok(clean_artboard(&["Kopi Pagi", "Rp 28.000"]))).collect());
        let (dirs, copy) = (sample_directions(), json!({"brand": "Kopi Pagi", "headline": "Coffee roastery in Bandung"}));
        let drawn = generate_parallel_directions_canvas(&worker, Uuid::nil(), Uuid::nil(), &dirs, ScreenType::Landing, &copy, None, &[], slugs, None).await;
        let prompts = worker.prompts.lock().unwrap().clone();
        (drawn.outcomes.into_iter().map(|outcome| outcome.reference).collect(), prompts)
    }

    #[tokio::test]
    async fn every_direction_is_drawn_from_its_own_reference_even_when_none_was_named() {
        let (used, prompts) = references_used(&[]).await;
        let named: std::collections::HashSet<&String> = used.iter().flatten().collect();
        assert_eq!(named.len(), 3, "three directions, three references: {used:?}");
        assert!(prompts.iter().all(|p| p.contains("## Taste Card Reference")));
    }

    #[tokio::test]
    async fn a_named_reference_is_kept_and_a_made_up_one_is_replaced() {
        let (used, _) = references_used(&[Some("warm-cream-payment-rail".into()), Some("not-in-the-library".into())]).await;
        assert_eq!(used[0].as_deref(), Some("warm-cream-payment-rail"));
        assert!(used[1].as_deref().is_some_and(|slug| slug != "not-in-the-library"), "{used:?}");
    }
}

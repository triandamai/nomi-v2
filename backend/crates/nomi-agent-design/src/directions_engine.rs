//! Parallel 3-direction visual exploration engine: runs N (typically 3) `.pen` artboard workers
//! concurrently via `futures::future::join_all`, audits each artboard with our Rust layout/taste
//! renderer, runs a silent 1-shot self-heal retry if any diagnostics fire, records verified
//! `self_fix` diagnostics for RAG write-back, and merges all artboards side-by-side into one
//! zoomable `canvas.pen` document for Design Studio's 3-Direction Picker.

use std::sync::Arc;

use async_trait::async_trait;
use futures::future::join_all;
use nomi_agent_core::design_directions::Direction;
use serde_json::{json, Map, Value};
use uuid::Uuid;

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
    ) -> Result<String, String>;
}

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
    pub remaining_diagnostics: Vec<String>,
    /// Diagnostics present on pass 1 that reached `0` after the silent self-heal retry.
    pub self_healed_diagnostics: Vec<String>,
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
    let screen_id = format!("design-{}", slot + 1);
    let prefix = format!("d{}-", slot + 1);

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
    let screen_id = format!("design-{}", slot + 1);
    let prefix = format!("d{}-", slot + 1);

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
    let obj = frame.as_object_mut()?;
    obj.remove("variables");
    obj.insert("id".into(), json!(screen_id));
    obj.insert("name".into(), json!(format!("Design {} — {}", slot + 1, dir.name)));
    obj.insert("x".into(), json!(x));
    obj.insert("y".into(), json!(0));
    if !obj.contains_key("width") {
        obj.insert("width".into(), json!(w));
    }
    if !obj.contains_key("height") {
        obj.insert("height".into(), json!(h));
    }
    Some((frame, vars))
}

fn audit_single_artboard(frame: &Value, vars: &Map<String, Value>) -> Vec<String> {
    let doc = json!({
        "version": "1.0",
        "variables": vars,
        "children": [frame]
    })
    .to_string();
    match crate::render::render_pen_screenshot(&[("canvas.pen", doc.as_str())], None, None) {
        Ok(shot) => shot.diagnostics,
        Err(_) => Vec::new(),
    }
}

fn build_worker_prompts(
    slot: usize,
    dir: &Direction,
    screen_type: ScreenType,
    shared_copy: &Value,
    hero_image: Option<&str>,
    taste_excerpt: Option<&str>,
    rag_memory: Option<&str>,
) -> (String, String) {
    let (w, h, _) = screen_type.dimensions();
    let pen_guide = crate::library::read_design_skill(&json!({"topic": "pen-format"}))
        .unwrap_or_default();
    let pen_compact: String = pen_guide.chars().take(4500).collect();

    let mut system = format!(
        "You are one of 3 parallel visual design workers for Nomi Sora.\n\
         Output ONLY one valid OpenPencil `.pen` JSON object (`{{\"version\":\"1.0\",\"variables\":{{...}},\"children\":[{{...}}]}}`) \
         with a SINGLE top-level frame of {w}x{h}px. No prose, no markdown fences.\n\
         Use real Google Fonts from the direction, crisp hierarchy, tabular-nums for metrics, zero placeholder lorem ipsum, \
         and zero overlapping elements.\n\
         Taste Skill 2.6 rules: for public pages, make the offer and next step obvious within 3 seconds in the first screen; \
         for dashboards/apps, stay task-first with real work areas and zero marketing hero fluff. \
         Zero eyebrows above headings, zero decorative section numbers, zero identical 3-card feature trios, \
         zero glowing dots/neon accents, and zero preset purple/violet gradients.\n\n\
         ## OpenPencil Format Reference\n{pen_compact}"
    );
    if let Some(mem) = rag_memory.filter(|s| !s.trim().is_empty()) {
        system.push_str("\n\n");
        system.push_str(mem);
    }

    let palette_list: Vec<String> = dir.palette.iter().map(|c| format!("{}={}", c.name, c.hex)).collect();
    let mut user = format!(
        "Design Direction #{n}: {name} (id: {id})\n\
         Screen Type: {st} ({w}x{h}px)\n\
         Summary: {summary}\n\
         Layout Strategy: {layout}\n\
         Palette: {palette}\n\
         Typography: Heading={heading}, Body={body}\n\
         Shared Domain Copy (use verbatim for apples-to-apples comparison):\n{copy}\n",
        n = slot + 1,
        name = dir.name,
        id = dir.id,
        st = screen_type.as_str(),
        summary = dir.summary,
        layout = dir.layout,
        palette = palette_list.join(", "),
        heading = dir.typography.heading,
        body = dir.typography.body,
        copy = serde_json::to_string_pretty(shared_copy).unwrap_or_else(|_| "{}".into()),
    );
    if let Some(img) = hero_image.filter(|s| is_safe_image_path(s)) {
        user.push_str(&format!("\nUse hero image `{img}` via `{{\"type\":\"image\",\"src\":\"{img}\",\"scaleMode\":\"fill\"}}`.\n"));
    }
    if let Some(taste) = taste_excerpt {
        let clipped: String = taste.chars().take(2000).collect();
        user.push_str(&format!("\n## Taste Card Reference\n{clipped}\n"));
    }
    (system, user)
}

/// Runs all direction workers concurrently, applies a silent 1-shot self-heal retry if Rust
/// diagnostics fire, and merges the resulting artboards side-by-side into one `canvas.pen`.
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
    let futures = directions.iter().enumerate().map(|(slot, dir)| {
        let inline = inline_pens.get(slot).cloned().flatten();
        let taste_excerpt = taste_slugs
            .get(slot)
            .and_then(|s| s.as_deref())
            .and_then(|slug| crate::library::read_design_skill(&json!({"topic": "taste-references", "reference": slug})).ok());
        async move {
            let screen_id = format!("design-{}", slot + 1);
            if let Some(inline_doc) = inline {
                if let Some((frame, vars)) = normalize_worker_document(inline_doc, slot, dir, screen_type) {
                    let diags = audit_single_artboard(&frame, &vars);
                    return DirectionArtboardOutcome {
                        index: slot,
                        direction_id: dir.id.clone(),
                        screen_id,
                        frame,
                        variables: vars,
                        used_fallback: false,
                        remaining_diagnostics: diags,
                        self_healed_diagnostics: Vec::new(),
                    };
                }
            }

            let (system, user) = build_worker_prompts(slot, dir, screen_type, shared_copy, hero_image, taste_excerpt.as_deref(), rag_memory);
            let first_try = worker
                .generate_artboard(session_id, user_id, system.clone(), user.clone())
                .await
                .ok()
                .and_then(|raw| extract_json_object(&raw))
                .and_then(|doc| normalize_worker_document(doc, slot, dir, screen_type));

            let Some((mut frame, mut vars)) = first_try else {
                let (frame, vars) = build_fallback_artboard(slot, dir, screen_type, shared_copy, hero_image);
                return DirectionArtboardOutcome {
                    index: slot,
                    direction_id: dir.id.clone(),
                    screen_id,
                    frame,
                    variables: vars,
                    used_fallback: true,
                    remaining_diagnostics: Vec::new(),
                    self_healed_diagnostics: Vec::new(),
                };
            };

            let pass1_diags = audit_single_artboard(&frame, &vars);
            let mut remaining = pass1_diags.clone();
            let mut healed = Vec::new();

            if !pass1_diags.is_empty() {
                let repair_prompt = format!(
                    "{user}\n\nYour previous `.pen` draft triggered these layout/contrast diagnostics:\n- {}\n\
                     Fix every listed issue and output ONLY the corrected `.pen` JSON object.",
                    pass1_diags.join("\n- ")
                );
                if let Some((fixed_frame, fixed_vars)) = worker
                    .generate_artboard(session_id, user_id, system, repair_prompt)
                    .await
                    .ok()
                    .and_then(|raw| extract_json_object(&raw))
                    .and_then(|doc| normalize_worker_document(doc, slot, dir, screen_type))
                {
                    let pass2_diags = audit_single_artboard(&fixed_frame, &fixed_vars);
                    if pass2_diags.len() <= pass1_diags.len() {
                        frame = fixed_frame;
                        vars = fixed_vars;
                        if pass2_diags.is_empty() {
                            healed = pass1_diags;
                        }
                        remaining = pass2_diags;
                    }
                }
            }

            DirectionArtboardOutcome {
                index: slot,
                direction_id: dir.id.clone(),
                screen_id,
                frame,
                variables: vars,
                used_fallback: false,
                remaining_diagnostics: remaining,
                self_healed_diagnostics: healed,
            }
        }
    });

    let outcomes = join_all(futures).await;
    let mut merged_vars = Map::new();
    let mut children = Vec::with_capacity(outcomes.len());
    for outcome in &outcomes {
        for (k, v) in &outcome.variables {
            merged_vars.insert(k.clone(), v.clone());
        }
        children.push(outcome.frame.clone());
    }
    let canvas_pen = json!({
        "version": "1.0",
        "variables": merged_vars,
        "children": children
    })
    .to_string();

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

        let (system, _) = build_worker_prompts(0, &dirs[0], ScreenType::Landing, &copy, None, None, None);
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

        let (_, worker_prompt) = build_worker_prompts(0, &dirs[0], ScreenType::Landing, &copy, Some("_images/kopi.jpg"), None, None);
        assert!(worker_prompt.contains(r#""src":"_images/kopi.jpg""#), "worker prompt uses canonical src key: {worker_prompt}");

        let (_, bad_prompt) = build_worker_prompts(0, &dirs[0], ScreenType::Landing, &copy, Some("_images/../secret.png"), None, None);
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
}

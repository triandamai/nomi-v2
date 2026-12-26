use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::render::MISSING_PHOTOS;

const CLIPART_FOR_A_PHOTO: &str = "vector_clipart_in_photo_slot";
const COVERED_BY_THE_RENDERER: &[&str] = &["ai_purple_cliche", "invalid_json"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasteLintIssue {
    pub file: String,
    pub node_id: Option<String>,
    pub rule: String,
    pub detail: String,
    pub penalty: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasteLintReport {
    pub issues: Vec<TasteLintIssue>,
    pub score_penalty: u32,
    pub passed: bool,
}

const PLACEHOLDER_TERMS: &[&str] = &[
    "lorem ipsum",
    "john doe",
    "acme corp",
    "example.com",
    "sample telemetry",
    "contoh data",
    "dummy data",
];
const PURPLE_CLICHES: &[&str] = &["#6366F1", "#8B5CF6", "#A855F7"];
const DECORATIVE_INDEXES: &[&str] = &["01", "02", "03", "01.", "02.", "03."];
const PHOTO_SLOT_TOKENS: &[&str] = &[
    "photo", "image", "img", "thumb", "thumbnail", "portrait", "avatar", "product-art", "drink-art",
    "cup-art", "food-art", "bag-art", "hero-visual", "hero-media", "pdp-media",
];
const NON_PHOTO_GRAPHIC_TOKENS: &[&str] = &[
    "icon", "logo", "mark", "qr", "chart", "graph", "bar", "spark", "poster", "stage", "grid",
    "tile", "swatch", "badge", "indicator", "divider", "line", "rule",
];
const VECTOR_PRIMITIVE_TYPES: &[&str] = &["rectangle", "ellipse", "path", "polygon"];
const SPARKLE_ICON_NAMES: &[&str] = &["sparkle", "sparkles", "wand", "wand-2", "wand-sparkles", "magic"];
const PROMPT_BAR_TOKENS: &[&str] = &["prompt-bar", "prompt_bar", "prompt bar", "composer", "chat-input", "chat input", "ask-bar", "ask bar"];

const IDEA_PREFIX: &str = "idea:";
const SAY_THE_REASON: &str = "remove it, or if the design's idea needs it, set its `context` to `idea: <the reason>`";

pub(crate) fn idea_note(idea: &str) -> String {
    format!("{IDEA_PREFIX} {}", idea.trim())
}

pub(crate) fn serves_an_idea(node: &Value) -> bool {
    node.get("context").and_then(Value::as_str).and_then(|context| context.trim().strip_prefix(IDEA_PREFIX)).is_some_and(|idea| !idea.trim().is_empty())
}

fn contains_placeholder(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    PLACEHOLDER_TERMS.iter().copied().find(|term| lower.contains(term))
}

fn find_purple_cliche(text: &str) -> Option<&'static str> {
    let upper = text.to_ascii_uppercase();
    PURPLE_CLICHES.iter().copied().find(|hex| upper.contains(hex))
}

fn is_all_caps_text(text: &str) -> bool {
    let letters: Vec<char> = text.chars().filter(|c| c.is_alphabetic()).collect();
    letters.len() >= 2 && letters.iter().all(|c| c.is_uppercase())
}

fn fill_value_has_image(val: &Value) -> bool {
    match val {
        Value::Object(obj) => {
            obj.get("type").and_then(Value::as_str) == Some("image")
                || obj.get("src").and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty())
        }
        Value::Array(arr) => arr.iter().any(fill_value_has_image),
        _ => false,
    }
}

fn has_image_fill_recursive(node: &Value) -> bool {
    if node.get("fill").is_some_and(fill_value_has_image)
        || node.get("fills").is_some_and(fill_value_has_image)
    {
        return true;
    }
    if node.get("type").and_then(Value::as_str) == Some("image") {
        return true;
    }
    node.get("children")
        .and_then(Value::as_array)
        .is_some_and(|children| children.iter().any(has_image_fill_recursive))
}

fn count_vector_primitives_recursive(node: &Value) -> usize {
    let self_count = usize::from(
        node.get("type")
            .and_then(Value::as_str)
            .is_some_and(|t| VECTOR_PRIMITIVE_TYPES.contains(&t)),
    );
    let child_count: usize = node
        .get("children")
        .and_then(Value::as_array)
        .map(|children| children.iter().map(count_vector_primitives_recursive).sum())
        .unwrap_or(0);
    self_count + child_count
}

fn is_photo_slot_frame(node: &Value) -> bool {
    if node.get("type").and_then(Value::as_str) != Some("frame") {
        return false;
    }
    let id = node.get("id").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
    let name = node.get("name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
    let combined = format!("{id} {name}");
    if NON_PHOTO_GRAPHIC_TOKENS.iter().any(|tok| combined.contains(tok)) {
        return false;
    }
    PHOTO_SLOT_TOKENS.iter().any(|tok| combined.contains(tok))
}

fn parse_uniform_radius(node: &Value) -> Option<f64> {
    match node.get("cornerRadius") {
        Some(Value::Number(n)) => n.as_f64(),
        _ => None,
    }
}

fn parse_uniform_padding(node: &Value) -> Option<f64> {
    match node.get("padding") {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::Array(arr)) if arr.len() == 2 => {
            let a = arr[0].as_f64()?;
            let b = arr[1].as_f64()?;
            if (a - b).abs() < 0.01 { Some(a) } else { None }
        }
        Some(Value::Array(arr)) if arr.len() == 4 => {
            let a = arr[0].as_f64()?;
            let b = arr[1].as_f64()?;
            let c = arr[2].as_f64()?;
            let d = arr[3].as_f64()?;
            if (a - b).abs() < 0.01 && (b - c).abs() < 0.01 && (c - d).abs() < 0.01 {
                Some(a)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn is_bottom_only_stroke(node: &Value) -> bool {
    let Some(thickness) = node.get("stroke").and_then(|s| s.get("thickness")).and_then(Value::as_object) else {
        return false;
    };
    let bottom = thickness.get("bottom").and_then(Value::as_f64).unwrap_or(0.0);
    let top = thickness.get("top").and_then(Value::as_f64).unwrap_or(0.0);
    let left = thickness.get("left").and_then(Value::as_f64).unwrap_or(0.0);
    let right = thickness.get("right").and_then(Value::as_f64).unwrap_or(0.0);
    bottom > 0.0 && top == 0.0 && left == 0.0 && right == 0.0
}

fn is_single_text_button_or_tab(node: &Value) -> Option<(f64, f64)> {
    if node.get("type").and_then(Value::as_str) != Some("frame") {
        return None;
    }
    let has_surface = node.get("fill").is_some() || node.get("stroke").is_some();
    if !has_surface {
        return None;
    }
    let height = node.get("height").and_then(Value::as_f64)?;
    if !(24.0..=56.0).contains(&height) {
        return None;
    }
    let children = node.get("children").and_then(Value::as_array)?;
    if children.is_empty() || children.len() > 2 {
        return None;
    }
    let has_text = children.iter().any(|c| c.get("type").and_then(Value::as_str) == Some("text"));
    let only_leaf = children.iter().all(|c| {
        matches!(c.get("type").and_then(Value::as_str), Some("text" | "icon" | "ellipse"))
    });
    if !has_text || !only_leaf {
        return None;
    }
    let raw_r = parse_uniform_radius(node).unwrap_or(0.0);
    let clamped_r = raw_r.min(height / 2.0);
    Some((height, clamped_r))
}

fn has_drop_shadow(node: &Value) -> bool {
    let check_obj = |v: &Value| {
        v.get("type")
            .and_then(Value::as_str)
            .is_some_and(|t| t.eq_ignore_ascii_case("shadow") || t.eq_ignore_ascii_case("drop-shadow") || t.eq_ignore_ascii_case("drop_shadow"))
    };
    if let Some(eff) = node.get("effect") {
        if check_obj(eff) || eff.as_array().is_some_and(|a| a.iter().any(check_obj)) {
            return true;
        }
    }
    if let Some(effs) = node.get("effects").and_then(Value::as_array) {
        if effs.iter().any(check_obj) {
            return true;
        }
    }
    false
}

fn check_micro_craft_node(file: &str, node: &Value, node_id: Option<&str>, issues: &mut Vec<TasteLintIssue>) {
    let node_type = node.get("type").and_then(Value::as_str).unwrap_or("");

    // 0. AI sparkle/wand icon cliché (product-design-rules check #11).
    if node_type == "icon" {
        if let Some(icon_name) = node.get("icon").and_then(Value::as_str) {
            let lower = icon_name.trim().to_ascii_lowercase();
            if SPARKLE_ICON_NAMES.contains(&lower.as_str()) {
                issues.push(TasteLintIssue {
                    file: file.to_string(),
                    node_id: node_id.map(ToString::to_string),
                    rule: "sparkle_icon_cliche".to_string(),
                    detail: format!(
                        "AI sparkle/wand icon cliché `{icon_name}` on `{}` — use a domain-meaningful action icon instead.",
                        node_id.unwrap_or("unnamed")
                    ),
                    penalty: 10,
                });
            }
        }
        return;
    }

    if node_type != "frame" {
        return;
    }

    // 0b. Generic 1-2 uppercase letter initials avatar circle (product-design-rules check #31).
    let id_lower = node.get("id").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
    let name_lower = node.get("name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
    let combined_label = format!("{id_lower} {name_lower}");
    if !has_image_fill_recursive(node) {
        if let (Some(w), Some(h), Some(children)) = (
            node.get("width").and_then(Value::as_f64),
            node.get("height").and_then(Value::as_f64),
            node.get("children").and_then(Value::as_array),
        ) {
            let is_round_badge = (w - h).abs() <= 2.0
                && (24.0..=64.0).contains(&w)
                && parse_uniform_radius(node).is_some_and(|r| r >= w / 2.0 - 1.0);
            if is_round_badge && children.len() == 1 && combined_label.contains("avatar") {
                if let Some(txt) = children[0].get("content").and_then(Value::as_str) {
                    let trimmed = txt.trim();
                    if (1..=2).contains(&trimmed.len()) && trimmed.chars().all(|c| c.is_ascii_uppercase()) {
                        issues.push(TasteLintIssue {
                            file: file.to_string(),
                            node_id: node_id.map(ToString::to_string),
                            rule: "initials_avatar_cliche".to_string(),
                            detail: format!(
                                "Initials monogram avatar `{}` (\"{trimmed}\") — use a real `_images/...` portrait or geometric/dithered avatar motif.",
                                node_id.unwrap_or("unnamed")
                            ),
                            penalty: 10,
                        });
                    }
                }
            }
        }
    }

    // 0c. Drop shadow on flat AI prompt/composer bar (product-design-rules check #19).
    if PROMPT_BAR_TOKENS.iter().any(|tok| combined_label.contains(tok)) && has_drop_shadow(node) {
        issues.push(TasteLintIssue {
            file: file.to_string(),
            node_id: node_id.map(ToString::to_string),
            rule: "floating_prompt_bar_shadow".to_string(),
            detail: format!(
                "Prompt/composer bar `{}` has a drop shadow — keep prompt bars flat with a crisp surface/border and concentric send button.",
                node_id.unwrap_or("unnamed")
            ),
            penalty: 10,
        });
    }

    // 1. Floating underline on single-text link frame (fixed height much taller than font size).
    if node.get("fill").is_none() && is_bottom_only_stroke(node) {
        if let (Some(h), Some(children)) = (
            node.get("height").and_then(Value::as_f64),
            node.get("children").and_then(Value::as_array),
        ) {
            if children.len() == 1 && children[0].get("type").and_then(Value::as_str) == Some("text") {
                let fs = children[0].get("fontSize").and_then(Value::as_f64).unwrap_or(14.0);
                if h > fs * 1.65 {
                    issues.push(TasteLintIssue {
                        file: file.to_string(),
                        node_id: node_id.map(ToString::to_string),
                        rule: "floating_link_underline".to_string(),
                        detail: format!(
                            "Underlined link `{}` has fixed height {h:.0}px (> 1.65x {fs:.0}px font) — use `height: \"fit_content\"` with `padding: [0,0,2,0]` so the underline hugs the text.",
                            node_id.unwrap_or("unnamed")
                        ),
                        penalty: 10,
                    });
                }
            }
        }
    }

    // 2. Horizontal sibling button/tab radius consistency + concentric segmented controls.
    let layout = node.get("layout").and_then(Value::as_str).unwrap_or("horizontal");
    if layout == "horizontal" {
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            // 2a. Concentric segmented control check: outer pill/rounded track with uniform padding and fill_container inner tabs.
            if let (Some(outer_r), Some(pad), Some(outer_h)) = (
                parse_uniform_radius(node),
                parse_uniform_padding(node),
                node.get("height").and_then(Value::as_f64),
            ) {
                if outer_r > 0.0 && (2.0..=10.0).contains(&pad) && (32.0..=56.0).contains(&outer_h) && children.len() >= 2 {
                    let seg_tabs: Vec<f64> = children
                        .iter()
                        .filter(|c| {
                            c.get("type").and_then(Value::as_str) == Some("frame")
                                && c.get("height").and_then(Value::as_str) == Some("fill_container")
                        })
                        .filter_map(parse_uniform_radius)
                        .collect();
                    if seg_tabs.len() == children.len() {
                        let outer_clamped = outer_r.min(outer_h / 2.0);
                        let inner_max = ((outer_h - pad * 2.0) / 2.0).max(0.0);
                        let expected_inner = (outer_clamped - pad).max(0.0).min(inner_max);
                        let any_off = seg_tabs.iter().any(|&r| {
                            let inner_clamped = r.min(inner_max);
                            (inner_clamped - expected_inner).abs() > 1.5
                        });
                        if any_off {
                            issues.push(TasteLintIssue {
                                file: file.to_string(),
                                node_id: node_id.map(ToString::to_string),
                                rule: "non_concentric_segmented_control".to_string(),
                                detail: format!(
                                    "Segmented control `{}` (outer radius {outer_clamped:.0}px, padding {pad:.0}px) expects inner tab radius ~{expected_inner:.0}px for concentric corners.",
                                    node_id.unwrap_or("unnamed")
                                ),
                                penalty: 10,
                            });
                        }
                    }
                }
            }

            // 2b. Sibling button/tab radius mismatch in same control group.
            let siblings: Vec<(f64, f64)> = children.iter().filter_map(is_single_text_button_or_tab).collect();
            if siblings.len() >= 2 && siblings.len() == children.len() {
                let min_h = siblings.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
                let max_h = siblings.iter().map(|s| s.0).fold(0.0_f64, f64::max);
                let min_r = siblings.iter().map(|s| s.1).fold(f64::INFINITY, f64::min);
                let max_r = siblings.iter().map(|s| s.1).fold(0.0_f64, f64::max);
                if (max_h - min_h).abs() <= 4.0 && (max_r - min_r) >= 6.0 {
                    issues.push(TasteLintIssue {
                        file: file.to_string(),
                        node_id: node_id.map(ToString::to_string),
                        rule: "sibling_button_radius_mismatch".to_string(),
                        detail: format!(
                            "Sibling buttons/tabs inside `{}` mix corner radii ({min_r:.0}px vs {max_r:.0}px) — use one consistent radius across the group.",
                            node_id.unwrap_or("unnamed")
                        ),
                        penalty: 10,
                    });
                }
            }
        }
    }
}

fn check_value_strings_for_tokens(
    file: &str,
    node_id: Option<&str>,
    value: &Value,
    has_an_idea: bool,
    issues: &mut Vec<TasteLintIssue>,
) {
    match value {
        Value::String(s) => {
            if let Some(term) = contains_placeholder(s) {
                issues.push(TasteLintIssue {
                    file: file.to_string(),
                    node_id: node_id.map(ToString::to_string),
                    rule: "placeholder_slop".to_string(),
                    detail: format!("Placeholder slop \"{term}\" found"),
                    penalty: 20,
                });
            }
            if let Some(hex) = find_purple_cliche(s).filter(|_| !has_an_idea) {
                issues.push(TasteLintIssue {
                    file: file.to_string(),
                    node_id: node_id.map(ToString::to_string),
                    rule: "ai_purple_cliche".to_string(),
                    detail: format!("Generic AI purple cliche {hex} found"),
                    penalty: 15,
                });
            }
        }
        Value::Array(arr) => {
            for item in arr {
                check_value_strings_for_tokens(file, node_id, item, has_an_idea, issues);
            }
        }
        Value::Object(obj) => {
            for (k, v) in obj {
                if k == "children" {
                    continue;
                }
                check_value_strings_for_tokens(file, node_id, v, has_an_idea, issues);
            }
        }
        _ => {}
    }
}

fn lint_node(file: &str, node: &Value, issues: &mut Vec<TasteLintIssue>) {
    let node_id = node.get("id").and_then(Value::as_str);
    let has_an_idea = serves_an_idea(node);
    check_value_strings_for_tokens(file, node_id, node, has_an_idea, issues);

    if is_photo_slot_frame(node)
        && !has_image_fill_recursive(node)
        && count_vector_primitives_recursive(node) >= 3
    {
        issues.push(TasteLintIssue {
            file: file.to_string(),
            node_id: node_id.map(ToString::to_string),
            rule: CLIPART_FOR_A_PHOTO.to_string(),
            detail: format!(
                "Photo/product slot `{}` uses geometric vector shapes instead of a real `_images/...` photo",
                node_id.unwrap_or("unnamed")
            ),
            penalty: 15,
        });
    }

    check_micro_craft_node(file, node, node_id, issues);

    let is_text = node.get("type").and_then(Value::as_str) == Some("text")
        || node.get("content").and_then(Value::as_str).is_some();

    if is_text {
        if let Some(content) = node.get("content").and_then(Value::as_str) {
            let trimmed = content.trim();
            if !has_an_idea && DECORATIVE_INDEXES.contains(&trimmed) {
                issues.push(TasteLintIssue {
                    file: file.to_string(),
                    node_id: node_id.map(ToString::to_string),
                    rule: "decorative_index_number".to_string(),
                    detail: format!("Decorative standalone index number \"{trimmed}\"; {SAY_THE_REASON}"),
                    penalty: 10,
                });
            }
            let font_size = node.get("fontSize").and_then(Value::as_f64);
            let letter_spacing = node.get("letterSpacing").and_then(Value::as_f64);
            let text_case_upper = node
                .get("textCase")
                .and_then(Value::as_str)
                .is_some_and(|c| c.eq_ignore_ascii_case("upper"));
            if !has_an_idea
                && font_size.is_some_and(|s| s <= 12.0)
                && letter_spacing.is_some_and(|ls| ls >= 1.0)
                && (text_case_upper || is_all_caps_text(trimmed))
            {
                issues.push(TasteLintIssue {
                    file: file.to_string(),
                    node_id: node_id.map(ToString::to_string),
                    rule: "eyebrow_spam".to_string(),
                    detail: format!("Small tracked uppercase eyebrow \"{trimmed}\"; {SAY_THE_REASON}"),
                    penalty: 10,
                });
            }
        }
    }

    if let Some(children) = node.get("children").and_then(Value::as_array) {
        for child in children {
            lint_node(file, child, issues);
        }
    }
    if let Some(descendants) = node.get("descendants").and_then(Value::as_object) {
        for ov in descendants.values() {
            lint_node(file, ov, issues);
        }
    }
}

pub(crate) fn diagnostics(files: &[(&str, &str)]) -> Vec<String> {
    lint_pen_files(files)
        .issues
        .into_iter()
        .filter(|issue| !COVERED_BY_THE_RENDERER.contains(&issue.rule.as_str()))
        .map(|issue| {
            let place = issue.node_id.map(|id| format!(" on `{id}`")).unwrap_or_default();
            if issue.rule == CLIPART_FOR_A_PHOTO {
                return format!("{MISSING_PHOTOS}{place}: {}", issue.detail);
            }
            format!("Taste ({}){place}: {}", issue.rule.replace('_', " "), issue.detail)
        })
        .collect()
}

/// Audits `.pen` documents for anti-slop taste violations.
pub fn lint_pen_files(files: &[(&str, &str)]) -> TasteLintReport {
    let mut issues = Vec::new();
    for (path, content) in files {
        if !path.ends_with(".pen") {
            continue;
        }
        let Ok(doc) = serde_json::from_str::<Value>(content) else {
            issues.push(TasteLintIssue {
                file: (*path).to_string(),
                node_id: None,
                rule: "invalid_json".to_string(),
                detail: "File is not valid .pen JSON".to_string(),
                penalty: 100,
            });
            continue;
        };

        match doc.get("variables").and_then(Value::as_object) {
            Some(vars) => {
                for val in vars.values() {
                    check_value_strings_for_tokens(path, None, val, serves_an_idea(val), &mut issues);
                }
            }
            None => {
                issues.push(TasteLintIssue {
                    file: (*path).to_string(),
                    node_id: None,
                    rule: "missing_variables".to_string(),
                    detail: "Missing top-level `variables` token block in .pen document".to_string(),
                    penalty: 15,
                });
            }
        }

        if let Some(children) = doc.get("children").and_then(Value::as_array) {
            for child in children {
                lint_node(path, child, &mut issues);
            }
        }
    }

    let score_penalty = issues.iter().map(|i| i.penalty).sum();
    let passed = issues.is_empty();
    TasteLintReport {
        issues,
        score_penalty,
        passed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_the_lint_flags_has_a_shared_rule() {
        let pen = r##"{
            "variables": { "accent": { "value": "#6366f1" } },
            "children": [{ "id": "home", "type": "frame", "layout": "horizontal", "children": [
                { "id": "eyebrow", "type": "text", "content": "KLINIK SEHAT BUDI", "fontSize": 11, "letterSpacing": 2 },
                { "id": "index", "type": "text", "content": "01", "fontSize": 12 },
                { "id": "copy", "type": "text", "content": "Lorem ipsum John Doe", "fontSize": 14 },
                { "id": "wand", "type": "icon_font", "iconFontName": "sparkles" },
                { "id": "avatar", "type": "frame", "width": 40, "height": 40, "cornerRadius": 20, "children": [
                    { "id": "letters", "type": "text", "content": "BS", "fontSize": 14 }
                ] }
            ] }]
        }"##;
        let flagged = diagnostics(&[("canvas.pen", pen)]);
        assert!(flagged.len() >= 4, "{flagged:?}");
        for message in &flagged {
            let rule = nomi_agent_core::craft_rules::CraftRule::for_check(message);
            assert!(rule.is_some(), "no shared rule for: {message}");
        }
    }

    #[test]
    fn clean_pen_passes_taste_lint() {
        let pen = r##"{
            "variables": { "bg": { "value": "#FAF7F2" } },
            "children": [
                {
                    "id": "hero",
                    "type": "frame",
                    "children": [
                        { "id": "title", "type": "text", "content": "Kopi Pagi Bandung", "fontSize": 32, "fill": "#1C1917" },
                        { "id": "subtitle", "type": "text", "content": "Fresh single-origin roast", "fontSize": 14, "letterSpacing": 0, "fill": "#57534E" }
                    ]
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", pen)]);
        assert!(report.passed, "expected clean pen to pass, got {:?}", report.issues);
        assert_eq!(report.score_penalty, 0);
    }

    #[test]
    fn detects_placeholder_slop_and_purple_cliches() {
        let pen = r##"{
            "variables": { "accent": { "value": "#6366f1" } },
            "children": [
                {
                    "id": "card",
                    "type": "frame",
                    "fill": "#8B5CF6",
                    "children": [
                        { "id": "h", "type": "text", "content": "Lorem ipsum dolor sit amet" },
                        { "id": "author", "type": "text", "content": "John Doe at Acme Corp (example.com)" },
                        { "id": "badge", "type": "text", "content": "Pro", "fill": "#a855f7" }
                    ]
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", pen)]);
        assert!(!report.passed);
        assert!(report.score_penalty > 0);
        assert!(report.issues.iter().any(|i| i.rule == "placeholder_slop"));
        assert!(report.issues.iter().any(|i| i.rule == "ai_purple_cliche"));
    }

    #[test]
    fn detects_decorative_index_numbers_and_eyebrow_spam() {
        let pen = r##"{
            "variables": { "bg": { "value": "#FFFFFF" } },
            "children": [
                {
                    "id": "step-card",
                    "type": "frame",
                    "children": [
                        { "id": "idx", "type": "text", "content": "01", "fontSize": 24 },
                        { "id": "idx2", "type": "text", "content": "02", "fontSize": 24 },
                        { "id": "eyebrow", "type": "text", "content": "FEATURED WORK", "fontSize": 11, "letterSpacing": 2.5 }
                    ]
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", pen)]);
        assert!(!report.passed);
        assert_eq!(report.issues.iter().filter(|i| i.rule == "decorative_index_number").count(), 2);
        assert!(report.issues.iter().any(|i| i.rule == "eyebrow_spam" && i.node_id.as_deref() == Some("eyebrow")));
    }

    #[test]
    fn a_part_that_says_which_idea_it_serves_keeps_its_look() {
        let ticket = |context: &str| {
            serde_json::json!({
                "variables": { "brand": { "type": "color", "value": "#6366F1", "context": context } },
                "children": [{ "id": "ticket", "type": "frame", "children": [
                    { "id": "field", "type": "text", "content": "TANGGAL", "fontSize": 11, "letterSpacing": 2, "context": context },
                    { "id": "stop", "type": "text", "content": "01", "fontSize": 24, "context": context },
                    { "id": "copy", "type": "text", "content": "Lorem ipsum", "fontSize": 14, "context": context }
                ] }]
            })
            .to_string()
        };
        let rules = |context: &str| -> Vec<String> { lint_pen_files(&[("canvas.pen", &ticket(context))]).issues.into_iter().map(|issue| issue.rule).collect() };
        assert_eq!(rules("idea: printed like the train ticket the trip starts with"), ["placeholder_slop"], "no idea excuses filler text");
        for no_reason in ["idea:", "a nice label", ""] {
            assert_eq!(rules(no_reason), ["ai_purple_cliche", "eyebrow_spam", "decorative_index_number", "placeholder_slop"], "{no_reason:?}");
        }
    }

    #[test]
    fn a_flagged_label_says_how_to_keep_it_when_the_idea_needs_it() {
        let pen = r##"{ "variables": {}, "children": [{ "id": "label", "type": "text", "content": "TANGGAL", "fontSize": 11, "letterSpacing": 2 }] }"##;
        let flagged = diagnostics(&[("canvas.pen", pen)]);
        assert!(flagged.len() == 1 && flagged[0].contains("idea:"), "{flagged:?}");
    }

    #[test]
    fn detects_missing_variables_block_and_invalid_json() {
        let no_vars = r##"{ "children": [{ "id": "s1", "type": "frame" }] }"##;
        let r1 = lint_pen_files(&[("canvas.pen", no_vars)]);
        assert!(!r1.passed);
        assert!(r1.issues.iter().any(|i| i.rule == "missing_variables"));

        let r2 = lint_pen_files(&[("broken.pen", "{not valid json")]);
        assert!(!r2.passed);
        assert!(r2.issues.iter().any(|i| i.rule == "invalid_json"));
    }

    #[test]
    fn ignores_non_pen_files() {
        let report = lint_pen_files(&[("index.html", "<html>Lorem ipsum #6366F1</html>")]);
        assert!(report.passed);
        assert_eq!(report.score_penalty, 0);
    }

    #[test]
    fn detects_text_case_upper_eyebrow_and_descendant_slop() {
        let pen = r##"{
            "variables": { "bg": { "value": "#FFFFFF" } },
            "children": [
                {
                    "id": "comp",
                    "type": "ref",
                    "descendants": {
                        "tag": {
                            "id": "tag",
                            "type": "text",
                            "content": "Overview",
                            "fontSize": 12,
                            "letterSpacing": 1.0,
                            "textCase": "upper"
                        }
                    }
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", pen)]);
        assert!(!report.passed);
        assert!(report.issues.iter().any(|i| i.rule == "eyebrow_spam"));
    }

    #[test]
    fn lints_nested_arrays_and_preserves_derived_traits() {
        let pen = r##"{
            "variables": {
                "bg": { "value": "#FFFFFF" },
                "tags": ["Lorem ipsum", "#8b5cf6"],
                "nested": [42, true]
            },
            "children": [
                {
                    "type": "text",
                    "content": "Overview",
                    "fontSize": 16,
                    "letterSpacing": 0.2
                },
                {
                    "type": "text",
                    "content": "SECTION",
                    "fontSize": 11,
                    "letterSpacing": 1.5
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", pen)]);
        assert!(!report.passed);
        assert!(report.issues.iter().any(|i| i.rule == "placeholder_slop" && i.node_id.is_none()));
        assert!(report.issues.iter().any(|i| i.rule == "ai_purple_cliche" && i.node_id.is_none()));
        assert!(report.issues.iter().any(|i| i.rule == "eyebrow_spam" && i.node_id.is_none()));

        let cloned_report = report.clone();
        assert_eq!(report, cloned_report);
        assert!(!format!("{report:?}").is_empty());
        assert_eq!(report.issues[0], report.issues[0].clone());
        assert!(!format!("{:?}", report.issues[0]).is_empty());
    }

    #[test]
    fn detects_vector_clipart_in_photo_slots_without_false_positives() {
        let bad_pen = r##"{
            "variables": { "bg": { "value": "#FAF7F2" } },
            "children": [
                {
                    "id": "menu-photo-kopi",
                    "name": "Kopi Product Photo",
                    "type": "frame",
                    "children": [
                        { "id": "cup-body", "type": "rectangle", "width": 40, "height": 50 },
                        { "id": "cup-lid", "type": "ellipse", "width": 44, "height": 10 },
                        { "id": "cup-sleeve", "type": "rectangle", "width": 40, "height": 14 }
                    ]
                },
                {
                    "id": "poster-stage-grid",
                    "name": "Swiss Poster Graphic",
                    "type": "frame",
                    "children": [
                        { "id": "t1", "type": "rectangle", "width": 80, "height": 80 },
                        { "id": "t2", "type": "ellipse", "width": 80, "height": 80 },
                        { "id": "t3", "type": "path", "d": "M0 0 L10 10" }
                    ]
                },
                {
                    "id": "bag-photo-real",
                    "name": "Product Photo Real",
                    "type": "frame",
                    "fill": [{ "type": "image", "src": "_images/weekender.jpg" }],
                    "children": [
                        { "id": "scrim-1", "type": "rectangle", "width": 10, "height": 10 },
                        { "id": "dot-1", "type": "ellipse", "width": 4, "height": 4 },
                        { "id": "dot-2", "type": "ellipse", "width": 4, "height": 4 }
                    ]
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", bad_pen)]);
        assert!(!report.passed);
        let clipart_issues: Vec<_> = report
            .issues
            .iter()
            .filter(|i| i.rule == "vector_clipart_in_photo_slot")
            .collect();
        assert_eq!(clipart_issues.len(), 1, "expected exactly 1 clipart issue, got {clipart_issues:?}");
        assert_eq!(clipart_issues[0].node_id.as_deref(), Some("menu-photo-kopi"));
    }

    #[test]
    fn detects_sample_and_contoh_data_copy_leaks() {
        let pen = r##"{
            "variables": { "bg": { "value": "#09090B" } },
            "children": [
                {
                    "id": "footer",
                    "type": "frame",
                    "children": [
                        { "id": "note-1", "type": "text", "content": "Sample telemetry for staging", "fontSize": 12 },
                        { "id": "note-2", "type": "text", "content": "Contoh data jadwal dokter", "fontSize": 12 }
                    ]
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", pen)]);
        assert!(!report.passed);
        assert_eq!(
            report.issues.iter().filter(|i| i.rule == "placeholder_slop").count(),
            2,
            "expected both sample telemetry and contoh data to be flagged, got {:?}",
            report.issues
        );
    }

    #[test]
    fn detects_floating_link_underline() {
        let pen = r##"{
            "variables": { "fg": { "value": "#1A1714" } },
            "children": [
                {
                    "id": "bad-link",
                    "type": "frame",
                    "height": 34,
                    "stroke": { "align": "inside", "thickness": { "bottom": 1 }, "fill": "$fg" },
                    "children": [
                        { "id": "lbl", "type": "text", "content": "Lihat Biji Pilihan", "fontSize": 15 }
                    ]
                },
                {
                    "id": "good-link",
                    "type": "frame",
                    "height": "fit_content",
                    "padding": [0, 0, 2, 0],
                    "stroke": { "align": "inside", "thickness": { "bottom": 1 }, "fill": "$fg" },
                    "children": [
                        { "id": "lbl2", "type": "text", "content": "Lihat Biji Pilihan", "fontSize": 15 }
                    ]
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", pen)]);
        let hits: Vec<_> = report.issues.iter().filter(|i| i.rule == "floating_link_underline").collect();
        assert_eq!(hits.len(), 1, "expected 1 floating_link_underline, got {:?}", report.issues);
        assert_eq!(hits[0].node_id.as_deref(), Some("bad-link"));
    }

    #[test]
    fn detects_sibling_button_radius_mismatch_and_non_concentric_segmented_control() {
        let pen = r##"{
            "variables": { "bg": { "value": "#FFFFFF" } },
            "children": [
                {
                    "id": "mixed-tabs",
                    "type": "frame",
                    "layout": "horizontal",
                    "gap": 8,
                    "children": [
                        { "id": "t1", "type": "frame", "height": 32, "cornerRadius": 999, "fill": "#111111", "children": [{ "type": "text", "content": "Semua", "fontSize": 12 }] },
                        { "id": "t2", "type": "frame", "height": 32, "cornerRadius": 8, "fill": "#F3F2EE", "children": [{ "type": "text", "content": "Pencegahan", "fontSize": 12 }] }
                    ]
                },
                {
                    "id": "bad-seg",
                    "type": "frame",
                    "layout": "horizontal",
                    "height": 42,
                    "padding": 4,
                    "cornerRadius": 16,
                    "fill": "#EFECE4",
                    "children": [
                        { "id": "seg1", "type": "frame", "width": "fill_container", "height": "fill_container", "cornerRadius": 16, "fill": "#FFFFFF", "children": [{ "type": "text", "content": "Dine-In", "fontSize": 13 }] },
                        { "id": "seg2", "type": "frame", "width": "fill_container", "height": "fill_container", "cornerRadius": 16, "children": [{ "type": "text", "content": "Bawa Pulang", "fontSize": 13 }] }
                    ]
                },
                {
                    "id": "good-seg",
                    "type": "frame",
                    "layout": "horizontal",
                    "height": 42,
                    "padding": 4,
                    "cornerRadius": 16,
                    "fill": "#EFECE4",
                    "children": [
                        { "id": "gseg1", "type": "frame", "width": "fill_container", "height": "fill_container", "cornerRadius": 12, "fill": "#FFFFFF", "children": [{ "type": "text", "content": "Dine-In", "fontSize": 13 }] },
                        { "id": "gseg2", "type": "frame", "width": "fill_container", "height": "fill_container", "cornerRadius": 12, "children": [{ "type": "text", "content": "Bawa Pulang", "fontSize": 13 }] }
                    ]
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", pen)]);
        assert!(
            report.issues.iter().any(|i| i.rule == "sibling_button_radius_mismatch" && i.node_id.as_deref() == Some("mixed-tabs")),
            "expected sibling_button_radius_mismatch on mixed-tabs, got {:?}",
            report.issues
        );
        let seg_hits: Vec<_> = report.issues.iter().filter(|i| i.rule == "non_concentric_segmented_control").collect();
        assert_eq!(seg_hits.len(), 1, "expected 1 non_concentric_segmented_control on bad-seg only, got {seg_hits:?}");
        assert_eq!(seg_hits[0].node_id.as_deref(), Some("bad-seg"));
    }

    #[test]
    fn detects_sparkle_icon_initials_avatar_and_shadowed_prompt_bar() {
        let pen = r##"{
            "variables": { "bg": { "value": "#FFFFFF" } },
            "children": [
                {
                    "id": "ai-btn",
                    "type": "frame",
                    "children": [
                        { "id": "ai-ic", "type": "icon", "icon": "sparkles", "width": 16, "height": 16 },
                        { "id": "ok-ic", "type": "icon", "icon": "plus", "width": 16, "height": 16 }
                    ]
                },
                {
                    "id": "dr-avatar",
                    "type": "frame",
                    "width": 44,
                    "height": 44,
                    "cornerRadius": 999,
                    "fill": "#0D7480",
                    "children": [
                        { "id": "dr-init", "type": "text", "content": "NK", "fontSize": 14 }
                    ]
                },
                {
                    "id": "dr-avatar-photo",
                    "type": "frame",
                    "width": 44,
                    "height": 44,
                    "cornerRadius": 999,
                    "fill": [{ "type": "image", "src": "_images/drg-nadia.jpg" }]
                },
                {
                    "id": "prompt-bar",
                    "name": "Prompt bar",
                    "type": "frame",
                    "width": 640,
                    "height": 64,
                    "cornerRadius": 16,
                    "fill": "#FFFFFF",
                    "effect": { "type": "shadow", "color": "#0000001A", "offset": { "x": 0, "y": 4 }, "blur": 16 },
                    "children": [
                        { "id": "prompt-txt", "type": "text", "content": "Ask anything...", "fontSize": 14 }
                    ]
                }
            ]
        }"##;
        let report = lint_pen_files(&[("canvas.pen", pen)]);
        assert!(!report.passed);
        assert!(
            report.issues.iter().any(|i| i.rule == "sparkle_icon_cliche" && i.node_id.as_deref() == Some("ai-ic")),
            "expected sparkle_icon_cliche, got {:?}",
            report.issues
        );
        let avatar_hits: Vec<_> = report.issues.iter().filter(|i| i.rule == "initials_avatar_cliche").collect();
        assert_eq!(avatar_hits.len(), 1, "expected 1 initials_avatar_cliche, got {avatar_hits:?}");
        assert_eq!(avatar_hits[0].node_id.as_deref(), Some("dr-avatar"));
        assert!(
            report.issues.iter().any(|i| i.rule == "floating_prompt_bar_shadow" && i.node_id.as_deref() == Some("prompt-bar")),
            "expected floating_prompt_bar_shadow, got {:?}",
            report.issues
        );
    }
}

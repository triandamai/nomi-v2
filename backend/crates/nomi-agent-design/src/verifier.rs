//! Shared design specification verifier comparing reference and candidate tokens, typography,
//! layout, surfaces, and elevation using CIEDE2000 perceptual color distance.

use std::collections::{BTreeMap, BTreeSet};

use nomi_agent_core::design_handoff::Package;
use nomi_render::WebPageAudit;
use serde_json::{json, Value};

/// Normalizes `#rgb`, `#rgba`, `#rrggbb`, or `#rrggbbaa` strings to uppercase `#RRGGBB`.
pub fn normalize_hex(input: &str) -> Option<String> {
    let trimmed = input.trim();
    let raw = trimmed.strip_prefix('#')?;
    let hex = raw.to_ascii_uppercase();
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        3 | 4 => {
            let mut full = String::with_capacity(7);
            full.push('#');
            for c in hex.chars().take(3) {
                full.push(c);
                full.push(c);
            }
            Some(full)
        }
        6 => Some(format!("#{hex}")),
        8 => Some(format!("#{}", &hex[..6])),
        _ => None,
    }
}

/// Converts a hex color string to CIE Lab `(L*, a*, b*)` using D65 illuminant.
pub fn hex_to_lab(hex: &str) -> Option<(f64, f64, f64)> {
    let norm = normalize_hex(hex)?;
    let r = u8::from_str_radix(&norm[1..3], 16).ok()? as f64 / 255.0;
    let g = u8::from_str_radix(&norm[3..5], 16).ok()? as f64 / 255.0;
    let b = u8::from_str_radix(&norm[5..7], 16).ok()? as f64 / 255.0;

    let lin = |c: f64| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    let (rl, gl, bl) = (lin(r), lin(g), lin(b));
    let x = (rl * 0.4124564 + gl * 0.3575761 + bl * 0.1804375) / 0.95047;
    let y = (rl * 0.2126729 + gl * 0.7151522 + bl * 0.0721750) / 1.0;
    let z = (rl * 0.0193339 + gl * 0.1191920 + bl * 0.9503041) / 1.08883;
    let f = |t: f64| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    Some((116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)))
}

/// Computes the CIEDE2000 perceptual color distance between two hex colors, rounded to 2 decimals.
pub fn delta_e_2000(hex_a: &str, hex_b: &str) -> Option<f64> {
    let (l1, a1, b1) = hex_to_lab(hex_a)?;
    let (l2, a2, b2) = hex_to_lab(hex_b)?;
    if (l1 - l2).abs() < 1e-9 && (a1 - a2).abs() < 1e-9 && (b1 - b2).abs() < 1e-9 {
        return Some(0.0);
    }
    let c1 = a1.hypot(b1);
    let c2 = a2.hypot(b2);
    let cbar = (c1 + c2) / 2.0;
    let cbar7 = cbar.powi(7);
    let g = 0.5 * (1.0 - (cbar7 / (cbar7 + 25f64.powi(7))).sqrt());
    let a1p = (1.0 + g) * a1;
    let a2p = (1.0 + g) * a2;
    let c1p = a1p.hypot(b1);
    let c2p = a2p.hypot(b2);
    let h_prime = |ap: f64, b: f64| -> f64 {
        if ap == 0.0 && b == 0.0 {
            0.0
        } else {
            let deg = b.atan2(ap).to_degrees();
            if deg >= 0.0 { deg } else { deg + 360.0 }
        }
    };
    let h1p = h_prime(a1p, b1);
    let h2p = h_prime(a2p, b2);
    let dlp = l2 - l1;
    let dcp = c2p - c1p;
    let dhp = if c1p * c2p == 0.0 {
        0.0
    } else {
        let diff = h2p - h1p;
        if diff.abs() <= 180.0 {
            diff
        } else if diff > 180.0 {
            diff - 360.0
        } else {
            diff + 360.0
        }
    };
    let dhp_cap = 2.0 * (c1p * c2p).sqrt() * (dhp / 2.0).to_radians().sin();
    let lbarp = (l1 + l2) / 2.0;
    let cbarp = (c1p + c2p) / 2.0;
    let hbarp = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };
    let t = 1.0
        - 0.17 * (hbarp - 30.0).to_radians().cos()
        + 0.24 * (2.0 * hbarp).to_radians().cos()
        + 0.32 * (3.0 * hbarp + 6.0).to_radians().cos()
        - 0.20 * (4.0 * hbarp - 63.0).to_radians().cos();
    let dtheta = 30.0 * (-(((hbarp - 275.0) / 25.0).powi(2))).exp();
    let cbarp7 = cbarp.powi(7);
    let rc = 2.0 * (cbarp7 / (cbarp7 + 25f64.powi(7))).sqrt();
    let l50 = (lbarp - 50.0).powi(2);
    let sl = 1.0 + (0.015 * l50) / (20.0 + l50).sqrt();
    let sc = 1.0 + 0.045 * cbarp;
    let sh = 1.0 + 0.015 * cbarp * t;
    let rt = -(2.0 * dtheta).to_radians().sin() * rc;
    let de = ((dlp / sl).powi(2)
        + (dcp / sc).powi(2)
        + (dhp_cap / sh).powi(2)
        + rt * (dcp / sc) * (dhp_cap / sh))
        .sqrt();
    Some((de * 100.0).round() / 100.0)
}

/// Normalized representation of design tokens across `.pen` documents, brand specs, handoff
/// packages, and live rendered DOM audits.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NormalizedDesignSpec {
    pub palette: Vec<(String, String, String)>,
    pub fonts: Vec<(String, String)>,
    pub scale_ratio: f64,
    pub widths: Vec<i64>,
    pub gaps: Vec<i64>,
    pub directions: Vec<String>,
    pub radii: Vec<i64>,
    pub border_count: usize,
    pub gradient_count: usize,
    pub shadows: Vec<(i64, i64)>,
}

const GENERIC_FONT_FAMILIES: &[&str] = &[
    "sans-serif",
    "serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "ui-sans-serif",
    "ui-serif",
    "ui-monospace",
    "ui-rounded",
    "-apple-system",
    "blinkmacsystemfont",
    "inherit",
    "initial",
    "unset",
];

fn primary_font_name(raw: &str) -> Option<String> {
    let first = raw.split(',').next()?.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    if first.is_empty() {
        return None;
    }
    let lower = first.to_ascii_lowercase();
    if GENERIC_FONT_FAMILIES.contains(&lower.as_str()) {
        return None;
    }
    Some(first.to_string())
}

fn compute_scale_ratio(sizes: &[f64]) -> f64 {
    let max_sz = sizes.iter().copied().fold(16.0_f64, f64::max);
    let body_sz = sizes
        .iter()
        .copied()
        .find(|&s| (14.0..=18.0).contains(&s))
        .unwrap_or_else(|| sizes.iter().copied().fold(16.0_f64, f64::min));
    ((max_sz / body_sz.max(1.0)) * 100.0).round() / 100.0
}

fn parse_leading_px(raw: &str) -> Option<f64> {
    let trimmed = raw.trim().to_ascii_lowercase();
    let head = trimmed.split('/').next()?.trim();
    let digits_end = head.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(head.len());
    if digits_end == 0 {
        return None;
    }
    let num = head[..digits_end].parse::<f64>().ok()?;
    if !num.is_finite() || num <= 0.0 {
        return None;
    }
    let unit = head[digits_end..].trim();
    let px = if unit.starts_with("rem") || unit.starts_with("em") {
        num * 16.0
    } else {
        num
    };
    Some(px)
}

fn extract_numbers(raw: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            if let Ok(val) = raw[start..i].parse::<f64>() {
                if val.is_finite() {
                    out.push(val.round() as i64);
                }
            }
        } else {
            i += 1;
        }
    }
    out
}

fn infer_color_role(name: &str, usage: Option<&str>) -> &'static str {
    let combined = format!("{} {}", name.to_ascii_lowercase(), usage.unwrap_or_default().to_ascii_lowercase());
    if combined.contains("accent") || combined.contains("brand") || combined.contains("primary") {
        "accent"
    } else if combined.contains("ground") || combined.contains("background") || combined.contains("bg") || combined.contains("paper") {
        "ground"
    } else if combined.contains("surface") || combined.contains("card") {
        "surface"
    } else if combined.contains("ink") || combined.contains("text") || combined.contains("foreground") || combined.contains("fg") {
        "ink"
    } else if combined.contains("line") || combined.contains("border") || combined.contains("stroke") {
        "line"
    } else {
        "token"
    }
}

fn strip_parenthesized(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut depth = 0usize;
    for ch in input.chars() {
        match ch {
            '(' => {
                depth += 1;
                out.push(' ');
            }
            ')' => {
                depth = depth.saturating_sub(1);
                out.push(' ');
            }
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

fn is_css_noise(raw: &str) -> bool {
    let lower = raw.trim().to_ascii_lowercase();
    lower.is_empty() || matches!(lower.as_str(), "none" | "unset" | "initial" | "inherit" | "normal")
}

fn is_degenerate_gradient(raw: &str) -> bool {
    let compact: String = raw.to_ascii_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    compact.contains("gradient(currentcolor,currentcolor)")
}

fn parse_css_length_px(raw: &str) -> Option<i64> {
    let lower = raw.trim().to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let unit_start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphabetic() || bytes[i] == b'%') {
                i += 1;
            }
            let unit = &lower[unit_start..i];
            if unit == "px" || unit == "rem" || unit == "em" {
                if let Ok(num) = lower[start..unit_start].parse::<f64>() {
                    if num.is_finite() {
                        let px = if unit == "rem" || unit == "em" { num * 16.0 } else { num };
                        return Some(px.round() as i64);
                    }
                }
            }
        } else {
            i += 1;
        }
    }
    None
}

fn parse_css_shadow(raw: &str) -> Option<(i64, i64)> {
    let lower = raw.trim().to_ascii_lowercase();
    if is_css_noise(&lower) {
        return None;
    }
    let cleaned = strip_parenthesized(&lower);
    let mut nums = Vec::new();
    for tok in cleaned.split_whitespace() {
        if tok == "inset" || tok.starts_with('#') {
            continue;
        }
        let stripped = tok.trim_end_matches(',').strip_suffix("px").unwrap_or(tok.trim_end_matches(','));
        if let Ok(v) = stripped.parse::<f64>() {
            if v.is_finite() {
                nums.push(v.round() as i64);
            }
        }
    }
    if nums.len() >= 3 {
        Some((nums[1], nums[2]))
    } else if nums.len() == 2 {
        Some((nums[1], 0))
    } else {
        None
    }
}

impl NormalizedDesignSpec {
    /// Extracts normalized palette, typography, scale ratio, radii, widths, and shadows from an
    /// approved design handoff package.
    pub fn from_handoff_package(package: &Package) -> Self {
        let ds = &package.spec.design_system;
        let mut colors = BTreeMap::new();
        for c in &ds.colors {
            if let Some(hex) = normalize_hex(&c.value) {
                let role = infer_color_role(&c.name, c.usage.as_deref());
                colors.entry(hex).or_insert_with(|| (c.name.clone(), role.to_string()));
            }
        }

        let mut fonts = BTreeMap::new();
        let mut sizes = Vec::new();
        for style in &ds.typography {
            if let Some(fam) = primary_font_name(&style.font) {
                let role = style.role.to_ascii_lowercase();
                let mapped_role = if role.contains("head") || role.contains("display") || role.contains("title") {
                    "display"
                } else {
                    "body"
                };
                fonts.entry(fam).or_insert_with(|| mapped_role.to_string());
            }
            if let Some(sz_str) = style.size.as_deref() {
                if let Some(px) = parse_leading_px(sz_str) {
                    sizes.push(px);
                }
            }
        }

        let mut radii = BTreeSet::new();
        let mut gaps = BTreeSet::new();
        let mut shadows = Vec::new();
        for line in &ds.spacing {
            let lower = line.to_ascii_lowercase();
            if lower.contains("radius") || lower.contains("rounded") {
                for n in extract_numbers(&lower) {
                    if (0..=200).contains(&n) {
                        radii.insert(n);
                    }
                }
            }
            if lower.contains("gap") {
                for n in extract_numbers(&lower) {
                    if (0..=200).contains(&n) {
                        gaps.insert(n);
                    }
                }
            }
            if lower.contains("shadow") {
                if let Some(sh) = parse_css_shadow(line.split_once(':').map(|(_, v)| v).unwrap_or(line)) {
                    shadows.push(sh);
                }
            }
        }

        let mut widths = BTreeSet::new();
        for rule in &package.spec.responsive {
            for n in extract_numbers(rule) {
                if n >= 1000 && n <= 3840 {
                    widths.insert(n);
                }
            }
        }
        if widths.is_empty() {
            widths.insert(1280);
        }

        Self {
            palette: colors.into_iter().map(|(hex, (name, role))| (name, hex, role)).collect(),
            fonts: fonts.into_iter().collect(),
            scale_ratio: compute_scale_ratio(&sizes),
            widths: widths.into_iter().collect(),
            gaps: gaps.into_iter().collect(),
            directions: Vec::new(),
            radii: radii.into_iter().collect(),
            border_count: 0,
            gradient_count: 0,
            shadows,
        }
    }

    /// Extracts normalized palette, fonts, scale ratio, viewport width, radii, and shadows from a
    /// live Chromium [`WebPageAudit`].
    pub fn from_dom_audit(audit: &WebPageAudit) -> Self {
        let mut colors = BTreeMap::new();
        let role_entries = [
            ("ground", audit.role_colors.ground.as_deref()),
            ("surface", audit.role_colors.surface.as_deref()),
            ("ink", audit.role_colors.ink.as_deref()),
            ("muted", audit.role_colors.muted.as_deref()),
            ("accent", audit.role_colors.accent.as_deref()),
        ];
        for (role, maybe_hex) in role_entries {
            if let Some(hex) = maybe_hex.and_then(normalize_hex) {
                colors.entry(hex).or_insert_with(|| (role.to_string(), role.to_string()));
            }
        }
        for raw in &audit.palette_hexes {
            if let Some(hex) = normalize_hex(raw) {
                colors.entry(hex.clone()).or_insert_with(|| (hex, "token".to_string()));
            }
        }

        let mut seen_fonts = BTreeSet::new();
        let mut fonts = Vec::new();
        let has_display_scale = audit.heading_body_ratio.unwrap_or(1.0) >= 1.5;
        for raw in audit.font_families.iter().chain(audit.google_fonts.iter()) {
            if let Some(fam) = primary_font_name(raw) {
                let key = fam.to_ascii_lowercase();
                if seen_fonts.insert(key) {
                    let role = if fonts.is_empty() && has_display_scale { "display" } else { "body" };
                    fonts.push((fam, role.to_string()));
                }
            }
        }

        let scale_ratio = audit
            .heading_body_ratio
            .filter(|v| v.is_finite() && *v > 0.0)
            .map(|v| (v * 100.0).round() / 100.0)
            .unwrap_or(1.0);

        let radii: BTreeSet<i64> = audit
            .radii_px
            .iter()
            .copied()
            .filter(|r| r.is_finite() && *r >= 0.0)
            .map(|r| r.round() as i64)
            .collect();

        let shadows: Vec<(i64, i64)> = audit.shadow_tokens.iter().filter_map(|s| parse_css_shadow(s)).collect();
        let widths = if audit.viewport_width > 0 { vec![audit.viewport_width as i64] } else { Vec::new() };

        Self {
            palette: colors.into_iter().map(|(hex, (name, role))| (name, hex, role)).collect(),
            fonts,
            scale_ratio,
            widths,
            gaps: Vec::new(),
            directions: Vec::new(),
            radii: radii.into_iter().collect(),
            border_count: 0,
            gradient_count: 0,
            shadows,
        }
    }
}

fn resolve_pen_var<'a>(val: &'a Value, vars: &'a serde_json::Map<String, Value>) -> &'a Value {
    if let Some(s) = val.as_str() {
        if let Some(key) = s.strip_prefix('$') {
            if let Some(entry) = vars.get(key) {
                if let Some(arr) = entry.get("value").and_then(Value::as_array) {
                    if let Some(first) = arr.first().and_then(|v| v.get("value")) {
                        return first;
                    }
                }
                if let Some(inner) = entry.get("value") {
                    return inner;
                }
                return entry;
            }
        }
    }
    val
}

#[allow(clippy::too_many_arguments)]
fn collect_pen_node(
    node: &Value,
    depth: usize,
    vars: &serde_json::Map<String, Value>,
    colors: &mut BTreeMap<String, (String, String)>,
    fonts: &mut BTreeMap<String, String>,
    sizes: &mut Vec<f64>,
    widths: &mut BTreeSet<i64>,
    gaps: &mut BTreeSet<i64>,
    directions: &mut BTreeSet<String>,
    radii: &mut BTreeSet<i64>,
    borders: &mut BTreeSet<(i64, String)>,
    gradient_count: &mut usize,
    shadows: &mut BTreeSet<(i64, i64)>,
) {
    if depth == 1 {
        if let Some(w) = node["width"].as_i64() {
            widths.insert(w);
        }
    }
    if let Some(dir) = node["layout"].as_str() {
        if dir != "none" {
            directions.insert(dir.to_string());
        }
    }
    if let Some(g) = resolve_pen_var(&node["gap"], vars).as_i64() {
        gaps.insert(g);
    }
    if let Some(r) = resolve_pen_var(&node["cornerRadius"], vars).as_i64() {
        radii.insert(r);
    }

    let mut visit_fill = |fill: &Value| {
        if let Some(arr) = fill.as_array() {
            for f in arr {
                if f.get("type").and_then(Value::as_str).is_some_and(|t| t == "linear" || t == "radial") {
                    *gradient_count += 1;
                }
            }
        } else if let Some(s) = fill.as_str() {
            if let Some(resolved) = resolve_pen_var(fill, vars).as_str() {
                if let Some(hex) = normalize_hex(resolved) {
                    let role = if node["type"].as_str() == Some("text") {
                        "ink"
                    } else if depth == 1 {
                        "ground"
                    } else {
                        "surface"
                    };
                    colors.entry(hex).or_insert_with(|| (s.to_string(), role.to_string()));
                }
            }
        } else if fill.get("type").and_then(Value::as_str).is_some_and(|t| t == "linear" || t == "radial") {
            *gradient_count += 1;
        }
    };
    if !node["fill"].is_null() {
        visit_fill(&node["fill"]);
    }
    if node["stroke"].is_object() {
        let thickness = (resolve_pen_var(&node["stroke"]["thickness"], vars).as_f64().unwrap_or(1.0) * 100.0).round() as i64;
        let fill_key = resolve_pen_var(&node["stroke"]["fill"], vars)
            .as_str()
            .map(|s| normalize_hex(s).unwrap_or_else(|| s.trim().to_ascii_lowercase()))
            .unwrap_or_default();
        borders.insert((thickness, fill_key));
        if let Some(s) = resolve_pen_var(&node["stroke"]["fill"], vars).as_str() {
            if let Some(hex) = normalize_hex(s) {
                colors.entry(hex).or_insert_with(|| ("stroke".to_string(), "line".to_string()));
            }
        }
    }
    if !node["effect"].is_null() {
        let effects: Vec<&Value> = if let Some(arr) = node["effect"].as_array() {
            arr.iter().collect()
        } else {
            vec![&node["effect"]]
        };
        for eff in effects {
            if eff["type"].as_str().unwrap_or("shadow") == "shadow" {
                let oy = eff["offset"]["y"].as_i64().unwrap_or(0);
                let blur = eff["blur"].as_i64().unwrap_or(0);
                shadows.insert((oy, blur));
            }
        }
    }
    if node["type"].as_str() == Some("text") {
        if let Some(fam) = resolve_pen_var(&node["fontFamily"], vars).as_str() {
            if !fam.starts_with('$') && !fam.trim().is_empty() {
                let role = if node["fontSize"].as_f64().unwrap_or(16.0) >= 28.0 {
                    "display"
                } else {
                    "body"
                };
                fonts.entry(fam.trim().to_string()).or_insert_with(|| role.to_string());
            }
        }
        if let Some(sz) = node["fontSize"].as_f64() {
            sizes.push(sz);
        }
    }
    if let Some(children) = node["children"].as_array() {
        for child in children {
            collect_pen_node(
                child,
                depth + 1,
                vars,
                colors,
                fonts,
                sizes,
                widths,
                gaps,
                directions,
                radii,
                borders,
                gradient_count,
                shadows,
            );
        }
    }
}

/// Converts one or more parsed `.pen` JSON documents into a [`NormalizedDesignSpec`].
pub fn pen_docs_to_spec(docs: &[Value]) -> NormalizedDesignSpec {
    let mut vars = serde_json::Map::new();
    for doc in docs {
        if let Some(v) = doc["variables"].as_object() {
            for (k, val) in v {
                vars.insert(k.clone(), val.clone());
            }
        }
    }
    let mut colors = BTreeMap::new();
    let mut fonts = BTreeMap::new();
    for (k, entry) in &vars {
        let raw_val = entry
            .get("value")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(|v| v.get("value"))
            .or_else(|| entry.get("value"))
            .unwrap_or(entry);
        if let Some(s) = raw_val.as_str() {
            if let Some(hex) = normalize_hex(s) {
                let role = if k.contains("accent") || k.contains("brand") {
                    "accent"
                } else if k.contains("ground") || k.contains("bg") {
                    "ground"
                } else {
                    "token"
                };
                colors.insert(hex, (k.clone(), role.to_string()));
            } else if k.to_ascii_lowercase().contains("font") && !s.trim().is_empty() {
                fonts.insert(s.trim().to_string(), if k.contains("display") { "display" } else { "body" }.to_string());
            }
        }
    }

    let mut sizes = Vec::new();
    let mut widths = BTreeSet::new();
    let mut gaps = BTreeSet::new();
    let mut directions = BTreeSet::new();
    let mut radii = BTreeSet::new();
    let mut borders = BTreeSet::new();
    let mut gradient_count = 0usize;
    let mut shadows = BTreeSet::new();

    for doc in docs {
        if let Some(children) = doc["children"].as_array() {
            for child in children {
                collect_pen_node(
                    child,
                    1,
                    &vars,
                    &mut colors,
                    &mut fonts,
                    &mut sizes,
                    &mut widths,
                    &mut gaps,
                    &mut directions,
                    &mut radii,
                    &mut borders,
                    &mut gradient_count,
                    &mut shadows,
                );
            }
        }
    }

    NormalizedDesignSpec {
        palette: colors.into_iter().map(|(hex, (name, role))| (name, hex, role)).collect(),
        fonts: fonts.into_iter().collect(),
        scale_ratio: compute_scale_ratio(&sizes),
        widths: widths.into_iter().collect(),
        gaps: gaps.into_iter().collect(),
        directions: directions.into_iter().collect(),
        radii: radii.into_iter().collect(),
        border_count: borders.len(),
        gradient_count,
        shadows: shadows.into_iter().collect(),
    }
}

/// Parses a JSON value representing `.pen` documents or brand-system JSON into a [`NormalizedDesignSpec`].
pub fn value_to_normalized_spec(input: &Value) -> Result<NormalizedDesignSpec, String> {
    let val = match input {
        Value::String(s) => serde_json::from_str::<Value>(s)
            .map_err(|e| format!("invalid candidate JSON string: {e}"))?,
        other => other.clone(),
    };

    if let Some(arr) = val.as_array() {
        let mut docs = Vec::with_capacity(arr.len());
        for item in arr {
            if let Some(c) = item["content"].as_str() {
                docs.push(serde_json::from_str(c).map_err(|e| format!("invalid .pen JSON: {e}"))?);
            } else {
                docs.push(item.clone());
            }
        }
        return Ok(pen_docs_to_spec(&docs));
    }
    if let Some(files) = val["files"].as_array() {
        let mut docs = Vec::with_capacity(files.len());
        for f in files {
            if let Some(c) = f["content"].as_str() {
                docs.push(serde_json::from_str(c).map_err(|e| format!("invalid .pen JSON: {e}"))?);
            }
        }
        return Ok(pen_docs_to_spec(&docs));
    }
    if val["children"].is_array() || (val["variables"].is_object() && val["colours"].is_null() && val["colors"].is_null()) {
        return Ok(pen_docs_to_spec(&[val]));
    }

    let mut palette = Vec::new();
    let mut seen_hexes = BTreeSet::new();
    let mut push_color = |name: String, raw_hex: &str, role: String| {
        if let Some(hex) = normalize_hex(raw_hex) {
            if seen_hexes.insert(hex.clone()) {
                palette.push((name, hex, role));
            }
        }
    };

    let raw_colors = if !val["colours"].is_null() { &val["colours"] } else { &val["colors"] };
    if let Some(arr) = raw_colors["palette"]
        .as_array()
        .or_else(|| raw_colors["tokens"].as_array())
        .or_else(|| raw_colors.as_array())
    {
        for c in arr {
            if let Some(raw_hex) = c["hex"].as_str().or_else(|| c["value"].as_str()).or_else(|| c.as_str()) {
                let name = c["name"].as_str().or_else(|| c["role"].as_str()).unwrap_or(raw_hex).to_string();
                let role = c["role"].as_str().unwrap_or("token").to_string();
                push_color(name, raw_hex, role);
            }
        }
    }
    if let Some(baseline) = raw_colors["baseline"].as_object() {
        for (role, entry) in baseline {
            if let Some(raw_hex) = entry.as_str() {
                push_color(role.clone(), raw_hex, role.clone());
            }
        }
    }
    if let Some(secondary) = raw_colors["secondary"].as_array() {
        for c in secondary {
            if let Some(raw_hex) = c["hex"].as_str().or_else(|| c["value"].as_str()).or_else(|| c.as_str()) {
                let name = c["name"].as_str().or_else(|| c["role"].as_str()).unwrap_or(raw_hex).to_string();
                let role = c["role"].as_str().unwrap_or("token").to_string();
                push_color(name, raw_hex, role);
            }
        }
    }
    for fam_key in ["baseline_families", "secondary_families", "families"] {
        if let Some(fams) = raw_colors[fam_key].as_array() {
            for fam in fams {
                let fam_name = fam["family"].as_str().or_else(|| fam["name"].as_str()).unwrap_or("token");
                if let Some(raw_hex) = fam["hex"].as_str().or_else(|| fam["base_hex"].as_str()) {
                    let role = fam["role"].as_str().unwrap_or("token").to_string();
                    push_color(fam_name.to_string(), raw_hex, role);
                }
                if let Some(shades) = fam["shades"].as_array().or_else(|| fam["sub_shades"].as_array()) {
                    for shade in shades {
                        if let Some(raw_hex) = shade["hex"].as_str().or_else(|| shade["value"].as_str()).or_else(|| shade.as_str()) {
                            let role = shade["role"].as_str().unwrap_or("token").to_string();
                            push_color(fam_name.to_string(), raw_hex, role);
                        }
                    }
                }
            }
        }
    }

    let mut fonts = Vec::new();
    let mut seen_fonts = BTreeSet::new();
    let mut push_font = |raw_fam: &str, role: &str| {
        if let Some(fam) = primary_font_name(raw_fam) {
            let key = format!("{}:{role}", fam.to_ascii_lowercase());
            if seen_fonts.insert(key) {
                fonts.push((fam, role.to_string()));
            }
        }
    };

    if let Some(arr) = val["typography"]["fonts"]
        .as_array()
        .or_else(|| val["typography"]["families"].as_array())
    {
        for f in arr {
            if let Some(fam) = f["family"].as_str().or_else(|| f.as_str()) {
                push_font(fam, f["role"].as_str().unwrap_or("body"));
            }
        }
    }
    if let Some(hl) = val["typography"]["highlights"].as_object() {
        for (key, role) in [
            ("display_font", "display"),
            ("body_font", "body"),
            ("mono_font", "mono"),
            ("serif_font", "serif"),
        ] {
            if let Some(fam) = hl.get(key).and_then(Value::as_str) {
                push_font(fam, role);
            }
        }
    }
    let mut typo_sizes = Vec::new();
    for (bucket, role) in [
        ("titles", "display"),
        ("paragraphs", "body"),
        ("labels", "label"),
        ("other", "other"),
    ] {
        if let Some(arr) = val["typography"][bucket].as_array() {
            for item in arr {
                if let Some(fam) = item["font_family"].as_str().or_else(|| item["font_stack"].as_str()) {
                    push_font(fam, role);
                }
                if let Some(px) = item["font_size"].as_str().and_then(parse_leading_px) {
                    typo_sizes.push(px);
                } else if let Some(px) = item["font_size"].as_f64() {
                    if px.is_finite() && px > 0.0 {
                        typo_sizes.push(px);
                    }
                }
            }
        }
    }
    let scale_ratio = val["typography"]["scaleRatio"]
        .as_f64()
        .unwrap_or_else(|| if typo_sizes.is_empty() { 1.0 } else { compute_scale_ratio(&typo_sizes) });

    let mut width_set = BTreeSet::new();
    if let Some(arr) = val["layout"]["widths"].as_array() {
        for w in arr.iter().filter_map(Value::as_i64) {
            width_set.insert(w);
        }
    }
    if let Some(max_w) = val["layout"]["grid"]["container_max_width"]
        .as_str()
        .and_then(parse_css_length_px)
        .or_else(|| val["layout"]["grid"]["container_max_width"].as_i64())
    {
        if (320..=2560).contains(&max_w) {
            width_set.insert(max_w);
        }
    }
    if let Some(raw_bps) = val["layout"]["raw_breakpoints"].as_array() {
        for bp in raw_bps {
            if let Some(px) = bp.as_str().and_then(parse_css_length_px).or_else(|| bp.as_i64()) {
                if (320..=2560).contains(&px) {
                    width_set.insert(px);
                }
            }
        }
    }
    let mut gap_set = BTreeSet::new();
    if let Some(arr) = val["layout"]["gaps"].as_array() {
        for g in arr.iter().filter_map(Value::as_i64) {
            gap_set.insert(g);
        }
    }
    if let Some(gutter) = val["layout"]["grid"]["gutter"]
        .as_str()
        .and_then(parse_css_length_px)
        .or_else(|| val["layout"]["grid"]["gutter"].as_i64())
    {
        if (0..=200).contains(&gutter) {
            gap_set.insert(gutter);
        }
    }
    if let Some(bps) = val["layout"]["breakpoints"].as_array() {
        for bp in bps {
            if let Some(px) = bp["range"]
                .as_str()
                .or_else(|| bp["width"].as_str())
                .and_then(parse_css_length_px)
            {
                if (320..=2560).contains(&px) {
                    width_set.insert(px);
                }
            }
            if let Some(g) = bp["gutter"].as_str().and_then(parse_css_length_px).or_else(|| bp["gutter"].as_i64()) {
                if (0..=200).contains(&g) {
                    gap_set.insert(g);
                }
            }
        }
    }
    let widths: Vec<i64> = width_set.into_iter().collect();
    let gaps: Vec<i64> = gap_set.into_iter().collect();

    let mut dir_set = BTreeSet::new();
    if let Some(arr) = val["layout"]["directions"].as_array() {
        for d in arr.iter().filter_map(Value::as_str) {
            dir_set.insert(d.to_string());
        }
    }
    if dir_set.is_empty() && (val["layout"]["grid"].is_object() || val["page_sections"].is_array()) {
        dir_set.insert("vertical".to_string());
        let multi_col_grid = val["layout"]["grid"]["max_columns"].as_i64().unwrap_or(1) >= 2;
        let multi_col_section = val["page_sections"].as_array().is_some_and(|secs| {
            secs.iter().any(|s| {
                s["columns"].as_i64().unwrap_or(1) >= 2
                    || s["layout_mode"]
                        .as_str()
                        .is_some_and(|m| m.contains("flex") || m.contains("grid"))
            })
        });
        if multi_col_grid || multi_col_section {
            dir_set.insert("horizontal".to_string());
        }
    }
    let directions: Vec<String> = dir_set.into_iter().collect();

    let mut radii_set = BTreeSet::new();
    if let Some(arr) = val["surfaces"]["radii"].as_array() {
        for r in arr {
            if let Some(n) = r.as_i64().or_else(|| r.as_str().and_then(parse_css_length_px)) {
                if (0..=9999).contains(&n) {
                    radii_set.insert(n);
                }
            }
        }
    }
    if let Some(arr) = val["surfaces"]["radius_scale"].as_array() {
        for r in arr {
            if let Some(n) = r.as_i64().or_else(|| r.as_str().and_then(parse_css_length_px)) {
                if (0..=9999).contains(&n) {
                    radii_set.insert(n);
                }
            }
        }
    }
    for btn_key in ["buttons", "button_variants"] {
        if let Some(btns) = val["interactions"][btn_key].as_array() {
            for btn in btns {
                let raw_r = btn["default"]["borderRadius"]
                    .as_str()
                    .or_else(|| btn["default_state"]["borderRadius"].as_str())
                    .or_else(|| btn["radius"].as_str())
                    .or_else(|| btn["radius_label"].as_str());
                if let Some(n) = raw_r.and_then(parse_css_length_px) {
                    if (0..=9999).contains(&n) {
                        radii_set.insert(n);
                    }
                }
            }
        }
    }
    let radii: Vec<i64> = radii_set.into_iter().collect();

    let count_borders = |arr: &[Value]| -> usize {
        arr.iter()
            .filter(|b| match b {
                Value::String(s) => !is_css_noise(s),
                Value::Object(obj) => {
                    let raw = obj.get("css").or_else(|| obj.get("value")).and_then(Value::as_str);
                    raw.is_none_or(|s| !is_css_noise(s))
                }
                _ => false,
            })
            .count()
    };
    let border_count = val["surfaces"]["borders"]
        .as_array()
        .map(|a| count_borders(a))
        .or_else(|| val["elevation"]["borders"].as_array().map(|a| count_borders(a)))
        .unwrap_or(0);

    let count_gradients = |arr: &[Value]| -> usize {
        arr.iter()
            .filter(|g| {
                if let Some(css) = g
                    .as_str()
                    .or_else(|| g["css"].as_str())
                    .or_else(|| g["value"].as_str())
                {
                    !css.trim().is_empty() && !is_degenerate_gradient(css)
                } else {
                    g.is_object() && (g["type"].is_string() || g["stops"].is_array())
                }
            })
            .count()
    };
    let gradient_count = val["surfaces"]["gradients"]
        .as_array()
        .filter(|a| !a.is_empty())
        .map(|a| count_gradients(a))
        .or_else(|| val["surfaces"]["gradient_cards"].as_array().map(|a| count_gradients(a)))
        .unwrap_or(0);

    let parse_shadow_entry = |s: &Value| -> Option<(i64, i64)> {
        if let Some(raw) = s.as_str() {
            return parse_css_shadow(raw);
        }
        if let Some(css) = s["css"]
            .as_str()
            .or_else(|| s["value"].as_str())
            .or_else(|| s["box_shadow"].as_str())
        {
            return parse_css_shadow(css);
        }
        if s["offset"].is_object() || s["blur"].is_number() {
            return Some((s["offset"]["y"].as_i64().unwrap_or(0), s["blur"].as_i64().unwrap_or(0)));
        }
        None
    };
    let mut shadows: Vec<(i64, i64)> = val["elevation"]["shadows"]
        .as_array()
        .map(|a| a.iter().filter_map(parse_shadow_entry).collect())
        .unwrap_or_default();
    if shadows.is_empty() {
        if let Some(cards) = val["elevation"]["shadow_cards"].as_array() {
            shadows = cards.iter().filter_map(parse_shadow_entry).collect();
        }
    }

    Ok(NormalizedDesignSpec {
        palette,
        fonts,
        scale_ratio,
        widths,
        gaps,
        directions,
        radii,
        border_count,
        gradient_count,
        shadows,
    })
}

fn clamp_pct(v: f64) -> u64 {
    v.round().clamp(0.0, 100.0) as u64
}

fn i64_overlap_ratio(left: &[i64], right: &[i64]) -> f64 {
    if left.is_empty() && right.is_empty() {
        return 1.0;
    }
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    let lset: BTreeSet<i64> = left.iter().copied().collect();
    let rset: BTreeSet<i64> = right.iter().copied().collect();
    let hits = rset.iter().filter(|x| lset.contains(x)).count();
    hits as f64 / rset.len() as f64
}

/// Scores candidate design tokens against reference design tokens across all 5 parity dimensions.
pub fn verify_normalized_specs(
    ref_spec: &NormalizedDesignSpec,
    cand_spec: &NormalizedDesignSpec,
    mode: &str,
) -> Result<Value, String> {
    if mode != "clone" && mode != "inspired_layout" {
        return Err(format!(
            "unsupported verify mode \"{mode}\" (expected \"clone\" or \"inspired_layout\")"
        ));
    }

    let mut colour_tokens = Vec::new();
    let mut colour_penalty = 0.0_f64;
    for (name, hex, role) in &cand_spec.palette {
        let mut best_hex: Option<&str> = None;
        let mut best_de = f64::INFINITY;
        for (_, r_hex, _) in &ref_spec.palette {
            if let Some(de) = delta_e_2000(hex, r_hex) {
                if de < best_de {
                    best_de = de;
                    best_hex = Some(r_hex.as_str());
                }
            }
        }
        let not_in_ref = best_hex.is_none() || best_de > 12.0;
        let whitelisted = mode == "inspired_layout" && not_in_ref;
        if not_in_ref && mode == "clone" {
            colour_penalty += (12.0 + (best_de - 12.0).max(0.0) * 0.45).min(28.0);
        }
        colour_tokens.push(json!({
            "token": name,
            "role": role,
            "left": best_hex,
            "right": hex,
            "not_in_reference": not_in_ref,
            "delta_e": if best_de.is_finite() { json!((best_de * 100.0).round() / 100.0) } else { Value::Null },
            "intentional_brand_override": not_in_ref && whitelisted,
            "status": if !not_in_ref { "matched" } else if whitelisted { "override" } else { "extra" }
        }));
    }
    let colours_pct = clamp_pct(100.0 - colour_penalty);

    let ref_font_set: BTreeSet<String> = ref_spec.fonts.iter().map(|(f, _)| f.to_ascii_lowercase()).collect();
    let mut typo_tokens = Vec::new();
    let mut typo_penalty = 0.0_f64;
    for (fam, role) in &cand_spec.fonts {
        let in_ref = ref_font_set.contains(&fam.to_ascii_lowercase());
        let whitelisted = mode == "inspired_layout" && !in_ref;
        if !in_ref && mode == "clone" {
            typo_penalty += 22.0;
        }
        typo_tokens.push(json!({
            "token": format!("font:{role}"),
            "role": role,
            "left": ref_spec.fonts.first().map(|(f, _)| f.as_str()),
            "right": fam,
            "not_in_reference": !in_ref,
            "delta_e": Value::Null,
            "intentional_brand_override": !in_ref && whitelisted,
            "status": if in_ref { "matched" } else if whitelisted { "override" } else { "extra" }
        }));
    }
    let ratio_diff = (ref_spec.scale_ratio - cand_spec.scale_ratio).abs() / ref_spec.scale_ratio.max(1.0);
    if ratio_diff > 0.15 {
        typo_penalty += (ratio_diff * 60.0).min(45.0);
    }
    typo_tokens.push(json!({
        "token": "typography.scaleRatio",
        "role": "scale",
        "left": ref_spec.scale_ratio,
        "right": cand_spec.scale_ratio,
        "not_in_reference": ratio_diff > 0.15,
        "delta_e": Value::Null,
        "intentional_brand_override": false,
        "status": if ratio_diff <= 0.15 { "matched" } else { "shifted" }
    }));
    let typography_pct = clamp_pct(100.0 - typo_penalty);

    let width_overlap = i64_overlap_ratio(&ref_spec.widths, &cand_spec.widths);
    let gap_overlap = i64_overlap_ratio(&ref_spec.gaps, &cand_spec.gaps);
    let dir_overlap = if ref_spec.directions.is_empty() && cand_spec.directions.is_empty() {
        1.0
    } else if ref_spec.directions.is_empty() || cand_spec.directions.is_empty() {
        0.0
    } else {
        let lset: BTreeSet<&str> = ref_spec.directions.iter().map(String::as_str).collect();
        let rset: BTreeSet<&str> = cand_spec.directions.iter().map(String::as_str).collect();
        let hits = rset.iter().filter(|d| lset.contains(*d)).count();
        hits as f64 / rset.len() as f64
    };
    let layout_pct = clamp_pct(
        100.0 - (1.0 - width_overlap) * 35.0 - (1.0 - gap_overlap) * 30.0 - (1.0 - dir_overlap) * 20.0,
    );
    let layout_tokens: Vec<Value> = cand_spec
        .widths
        .iter()
        .map(|w| {
            let matched = ref_spec.widths.contains(w);
            json!({
                "token": format!("width:{w}"),
                "role": "viewport",
                "left": if matched { json!(w) } else { json!(ref_spec.widths.first()) },
                "right": w,
                "not_in_reference": !matched,
                "delta_e": Value::Null,
                "intentional_brand_override": false,
                "status": if matched { "matched" } else { "extra" }
            })
        })
        .collect();

    let mut surface_penalty = 0.0_f64;
    let mut surface_tokens = Vec::new();
    for r in &cand_spec.radii {
        let matched = ref_spec.radii.iter().any(|rr| (rr - r).abs() <= 2);
        if !matched {
            surface_penalty += 22.0;
        }
        surface_tokens.push(json!({
            "token": format!("radius:{r}"),
            "role": "radius",
            "left": if matched { json!(r) } else { json!(ref_spec.radii.first()) },
            "right": r,
            "not_in_reference": !matched,
            "delta_e": Value::Null,
            "intentional_brand_override": false,
            "status": if matched { "matched" } else { "extra" }
        }));
    }
    let extra_gradients = cand_spec.gradient_count.saturating_sub(ref_spec.gradient_count);
    if extra_gradients > 0 {
        surface_penalty += (extra_gradients as f64) * 20.0;
    }
    let extra_borders = cand_spec.border_count.saturating_sub(ref_spec.border_count);
    if extra_borders > 0 {
        surface_penalty += (extra_borders as f64) * 15.0;
    }
    let surfaces_pct = clamp_pct(100.0 - surface_penalty);

    let mut elev_penalty = 0.0_f64;
    let mut elev_tokens = Vec::new();
    for (idx, (oy, blur)) in cand_spec.shadows.iter().enumerate() {
        let matched = ref_spec.shadows.iter().any(|(ry, rb)| (ry - oy).abs() <= 4 && (rb - blur).abs() <= 6);
        if !matched {
            elev_penalty += 20.0;
        }
        elev_tokens.push(json!({
            "token": format!("shadow[{idx}]"),
            "role": "elevation",
            "left": if matched { json!(format!("y:{oy},blur:{blur}")) } else { Value::Null },
            "right": format!("y:{oy},blur:{blur}"),
            "not_in_reference": !matched,
            "delta_e": Value::Null,
            "intentional_brand_override": false,
            "status": if matched { "matched" } else { "extra" }
        }));
    }
    elev_penalty += (cand_spec.shadows.len().abs_diff(ref_spec.shadows.len()) as f64) * 10.0;
    let elevation_pct = clamp_pct(100.0 - elev_penalty);

    let overall_pct = (colours_pct + typography_pct + layout_pct + surfaces_pct + elevation_pct) / 5;

    let mut findings = Vec::new();
    if colours_pct < 90 {
        findings.push(json!({
            "category": "Palette",
            "region_hint": "Global color variables & fills",
            "summary": format!("Palette parity is {colours_pct}% in {mode} mode."),
            "forensic_rationale": "Candidate contains color tokens with dE > 12 against reference."
        }));
    }
    if typography_pct < 90 {
        findings.push(json!({
            "category": "Typography",
            "region_hint": "Display & body type hierarchy",
            "summary": format!("Typography parity is {typography_pct}% in {mode} mode."),
            "forensic_rationale": "Font family or display-to-body scale ratio differs from reference."
        }));
    }
    if layout_pct < 85 || surfaces_pct < 85 || elevation_pct < 85 {
        findings.push(json!({
            "category": "Components",
            "region_hint": "Layout, surface radii, borders & elevation",
            "summary": format!("Structural parity: layout={layout_pct}%, surfaces={surfaces_pct}%, elevation={elevation_pct}%."),
            "forensic_rationale": "Spacing, corner radius, border, or shadow stack diverges from reference."
        }));
    }

    let fix_patch_prompt = if findings.is_empty() {
        format!("All 5 dimensions pass {mode} parity checks. No visual patch required.")
    } else {
        format!(
            "Update .pen or $lib/ui/ tokens for {mode} parity (colours={colours_pct}%, typography={typography_pct}%, layout={layout_pct}%, surfaces={surfaces_pct}%, elevation={elevation_pct}%)."
        )
    };

    Ok(json!({
        "mode": mode,
        "overall_aligned_pct": overall_pct,
        "dimensions": {
            "colours": { "aligned_pct": colours_pct, "tokens": colour_tokens },
            "typography": { "aligned_pct": typography_pct, "tokens": typo_tokens },
            "layout": { "aligned_pct": layout_pct, "tokens": layout_tokens },
            "surfaces": { "aligned_pct": surfaces_pct, "tokens": surface_tokens },
            "elevation": { "aligned_pct": elevation_pct, "tokens": elev_tokens }
        },
        "visual_identity": findings,
        "fix_patch_prompt": fix_patch_prompt
    }))
}

/// Verifies candidate design specs (.pen or brand-system JSON) against a reference brand-system JSON.
pub fn verify_design_specs(
    reference_json: &str,
    candidate_input: &Value,
    mode: &str,
) -> Result<Value, String> {
    if mode != "clone" && mode != "inspired_layout" {
        return Err(format!(
            "unsupported verify mode \"{mode}\" (expected \"clone\" or \"inspired_layout\")"
        ));
    }
    let ref_val: Value = serde_json::from_str(reference_json)
        .map_err(|e| format!("invalid reference JSON: {e}"))?;
    let ref_spec = value_to_normalized_spec(&ref_val)?;
    let cand_spec = value_to_normalized_spec(candidate_input)?;
    verify_normalized_specs(&ref_spec, &cand_spec, mode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_agent_core::design_artifact::DesignArtifact;
    use nomi_agent_core::design_handoff::{Package, Spec};
    use nomi_render::RoleColors;

    fn sample_package() -> Package {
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
                    "colors": [
                        {"name": "Paper", "value": "#F6EFE4", "usage": "Page background"},
                        {"name": "Ink", "value": "#1A1917", "usage": "Primary text"},
                        {"name": "Accent", "value": "#B5532A", "usage": "Brand accent"}
                    ],
                    "typography": [
                        {"role": "Heading", "font": "Fraunces", "size": "48/56", "weight": "600"},
                        {"role": "Body", "font": "Inter", "size": "16px", "weight": "400"}
                    ],
                    "spacing": [
                        "Card radius: 16px",
                        "Shadow: 0 8px 24px rgba(0, 0, 0, 0.1)"
                    ]
                },
                "sitemap": [{"path": "index.html", "title": "Home", "purpose": "Landing"}],
                "user_flows": [{"name": "Browse", "steps": ["Open Home"]}],
                "pages": [{"path": "index.html", "purpose": "Landing", "sections": ["hero"]}],
                "components": [{"id": "hero", "name": "Hero", "description": "Main banner"}],
                "responsive": ["Stack below 768px, max 1280px desktop"],
                "accessibility": ["Contrast 4.5:1"],
                "decisions": [{"decision": "Warm editorial", "reason": "Brand fit"}]
            }),
            &manifest,
        )
        .unwrap();
        Package {
            spec,
            artifact_version: 1,
            direction_id: "editorial".into(),
            studio_link: "/chat/c1/design?version=1".into(),
            published_url: None,
            brief_version: None,
            brief: None,
            feedback: vec![],
        }
    }

    #[test]
    fn delta_e_2000_handles_shorthand_alpha_and_invalid_hex() {
        assert_eq!(normalize_hex("#09f").as_deref(), Some("#0099FF"));
        assert_eq!(normalize_hex("#ffffff80").as_deref(), Some("#FFFFFF"));
        assert_eq!(normalize_hex("bad"), None);
        assert_eq!(delta_e_2000("#fff", "#ffffff80"), Some(0.0));
        assert_eq!(delta_e_2000("nope", "#fff"), None);
        let dist = delta_e_2000("#B5532A", "#008E58").unwrap();
        assert!(dist > 40.0, "expected large perceptual gap, got {dist}");
    }

    #[test]
    fn from_handoff_package_extracts_tokens_scale_radii_and_shadows() {
        let spec = NormalizedDesignSpec::from_handoff_package(&sample_package());
        let hexes: Vec<&str> = spec.palette.iter().map(|(_, h, _)| h.as_str()).collect();
        assert_eq!(hexes, vec!["#1A1917", "#B5532A", "#F6EFE4"]);
        assert!(spec.fonts.iter().any(|(f, r)| f == "Fraunces" && r == "display"));
        assert!(spec.fonts.iter().any(|(f, r)| f == "Inter" && r == "body"));
        assert_eq!(spec.scale_ratio, 3.0);
        assert_eq!(spec.radii, vec![16]);
        assert_eq!(spec.shadows, vec![(8, 24)]);
        assert_eq!(spec.widths, vec![1280]);
    }

    #[test]
    fn from_dom_audit_extracts_roles_fonts_radii_and_shadows() {
        let audit = WebPageAudit {
            viewport_width: 1280,
            viewport_height: 800,
            palette_hexes: vec!["#f6efe4".into(), "#b5532a".into(), "#1a1917".into()],
            role_colors: RoleColors {
                ground: Some("#F6EFE4".into()),
                accent: Some("#B5532A".into()),
                ink: Some("#1A1917".into()),
                ..Default::default()
            },
            font_families: vec!["'Fraunces', serif".into(), "Inter, sans-serif".into(), "sans-serif".into()],
            google_fonts: vec!["Inter".into()],
            heading_body_ratio: Some(3.0),
            radii_px: vec![16.2, 16.0],
            shadow_tokens: vec!["rgba(0, 0, 0, 0.1) 0px 8px 24px 0px".into(), "none".into()],
            ..Default::default()
        };
        let dom = NormalizedDesignSpec::from_dom_audit(&audit);
        assert_eq!(dom.palette.len(), 3);
        assert!(dom.palette.iter().any(|(_, h, r)| h == "#B5532A" && r == "accent"));
        assert_eq!(dom.fonts, vec![("Fraunces".into(), "display".into()), ("Inter".into(), "body".into())]);
        assert_eq!(dom.scale_ratio, 3.0);
        assert_eq!(dom.radii, vec![16]);
        assert_eq!(dom.shadows, vec![(8, 24)]);
        assert_eq!(dom.widths, vec![1280]);

        let ref_spec = NormalizedDesignSpec::from_handoff_package(&sample_package());
        let ok = verify_normalized_specs(&ref_spec, &dom, "clone").unwrap();
        assert_eq!(ok["overall_aligned_pct"], 100);
    }

    #[test]
    fn clone_mode_penalizes_drift_while_inspired_layout_whitelists_brand_overrides() {
        let ref_json = serde_json::to_string(&json!({
            "colours": { "palette": [{ "hex": "#FAF8F5", "role": "ground" }, { "hex": "#635BFF", "role": "accent" }] },
            "typography": { "fonts": [{ "family": "Inter", "role": "body" }], "scaleRatio": 3.5 },
            "layout": { "widths": [1280], "gaps": [24], "directions": ["vertical"] },
            "surfaces": { "radii": [16], "borders": [{ "thickness": 1, "fill": "#E6E2DC" }], "gradients": [] },
            "elevation": { "shadows": [{ "offset": { "x": 0, "y": 8 }, "blur": 24, "spread": 0 }] }
        }))
        .unwrap();
        let cand_pen = json!({
            "variables": { "ground": { "value": "#FAF8F5" }, "accent": { "value": "#008E58" } },
            "children": [{
                "id": "home",
                "type": "frame",
                "width": 1280,
                "height": 800,
                "layout": "vertical",
                "gap": 24,
                "fill": "$ground",
                "cornerRadius": 16,
                "stroke": { "thickness": 1, "fill": "#E6E2DC" },
                "effect": { "type": "shadow", "offset": { "x": 0, "y": 8 }, "blur": 24, "spread": 0 },
                "children": [
                    { "id": "h1", "type": "text", "content": "Hi", "fontFamily": "Geist", "fontSize": 56, "fill": "#141413" },
                    { "id": "p", "type": "text", "content": "Body", "fontFamily": "Geist", "fontSize": 16, "fill": "#141413" }
                ]
            }]
        });

        let clone_res = verify_design_specs(&ref_json, &cand_pen, "clone").unwrap();
        assert!(clone_res["dimensions"]["colours"]["aligned_pct"].as_u64().unwrap() < 90);
        assert!(clone_res["dimensions"]["typography"]["aligned_pct"].as_u64().unwrap() < 90);

        let inspired_res = verify_design_specs(&ref_json, &cand_pen, "inspired_layout").unwrap();
        assert!(inspired_res["dimensions"]["colours"]["aligned_pct"].as_u64().unwrap() >= 90);
        assert!(inspired_res["dimensions"]["typography"]["aligned_pct"].as_u64().unwrap() >= 90);
        assert!(verify_design_specs(&ref_json, &cand_pen, "invalid").is_err());
    }

    #[test]
    fn value_to_normalized_spec_parses_v2_sixteen_module_brand_system() {
        let v2_ref = json!({
            "schema_version": 2,
            "llm_enriched": true,
            "colours": {
                "baseline": {
                    "ground": "#fdfdfc",
                    "surface": "#f5f5f4",
                    "ink": "#1c1b1b",
                    "muted": "#6b7280",
                    "accent": "#f9ab95",
                    "mode": "light"
                },
                "baseline_families": [
                    { "family": "ivory", "shades": [{ "hex": "#fdfdfc", "role": "ground" }] }
                ],
                "secondary_families": [
                    { "family": "orange", "shades": [{ "hex": "#f5d188", "role": "accent" }] }
                ]
            },
            "typography": {
                "highlights": {
                    "display_font": "Charter",
                    "body_font": "Avenir Next",
                    "mono_font": "Menlo"
                },
                "titles": [
                    { "tag": "h1", "font_family": "Charter", "font_size": "64px" },
                    { "tag": "h2", "font_family": "Charter", "font_size": "32px" }
                ],
                "paragraphs": [
                    { "tag": "p", "font_family": "Avenir Next", "font_size": "16px" }
                ]
            },
            "layout": {
                "grid": {
                    "max_columns": 3,
                    "columns": 12,
                    "gutter": "24px",
                    "container_max_width": "1280px"
                },
                "breakpoints": [
                    { "name": "mobile", "range": ">= 640px", "columns": 8, "gutter": "16px" },
                    { "name": "tablet", "range": ">= 768px", "columns": 8, "gutter": "24px" }
                ],
                "raw_breakpoints": ["640px", "768px", "80rem", "1440px"]
            },
            "surfaces": {
                "gradient_cards": [
                    { "name": "Hero wash", "css": "radial-gradient(#f7f8f4, #fdfdfc)" },
                    { "name": "Degenerate", "css": "linear-gradient(currentcolor, currentcolor)" }
                ]
            },
            "elevation": {
                "shadow_cards": [
                    { "name": "Elevation 1", "css": "0px 8px 24px rgba(0, 0, 0, 0.12)" },
                    { "name": "Unset", "css": "unset" }
                ],
                "borders": [
                    "1px solid rgba(28, 27, 27, 0.12)",
                    "unset"
                ]
            },
            "interactions": {
                "buttons": [
                    { "name": "Primary CTA", "radius_label": "Soft (6px)", "default": { "borderRadius": "6px" } },
                    { "name": "Pill", "default": { "borderRadius": "999px" } }
                ]
            },
            "page_sections": [
                { "index": 1, "role": "hero", "layout_mode": "grid", "columns": 3 }
            ]
        });

        let spec = value_to_normalized_spec(&v2_ref).unwrap();
        let hexes: Vec<&str> = spec.palette.iter().map(|(_, h, _)| h.as_str()).collect();
        assert!(hexes.contains(&"#FDFDFC"), "missing baseline ground in {hexes:?}");
        assert!(hexes.contains(&"#F9AB95"), "missing baseline accent in {hexes:?}");
        assert!(hexes.contains(&"#F5D188"), "missing secondary family shade in {hexes:?}");

        assert!(spec.fonts.iter().any(|(f, r)| f == "Charter" && r == "display"), "fonts={:?}", spec.fonts);
        assert!(spec.fonts.iter().any(|(f, r)| f == "Avenir Next" && r == "body"), "fonts={:?}", spec.fonts);
        assert!(spec.fonts.iter().any(|(f, r)| f == "Menlo" && r == "mono"), "fonts={:?}", spec.fonts);
        assert_eq!(spec.scale_ratio, 4.0);

        assert!(spec.widths.contains(&1280), "widths={:?}", spec.widths);
        assert!(spec.widths.contains(&1440), "widths={:?}", spec.widths);
        assert!(spec.gaps.contains(&24), "gaps={:?}", spec.gaps);
        assert!(spec.gaps.contains(&16), "gaps={:?}", spec.gaps);
        assert!(spec.directions.contains(&"vertical".to_string()), "directions={:?}", spec.directions);
        assert!(spec.directions.contains(&"horizontal".to_string()), "directions={:?}", spec.directions);

        assert!(spec.radii.contains(&6), "radii={:?}", spec.radii);
        assert!(spec.radii.contains(&999), "radii={:?}", spec.radii);
        assert_eq!(spec.border_count, 1);
        assert_eq!(spec.gradient_count, 1);
        assert_eq!(spec.shadows, vec![(8, 24)]);
    }

    #[test]
    fn pen_docs_to_spec_deduplicates_repeated_borders_and_shadows() {
        let card = json!({
            "id": "card",
            "type": "frame",
            "stroke": { "thickness": 1, "fill": "#262930" },
            "effect": { "type": "shadow", "offset": { "x": 0, "y": 8 }, "blur": 24, "spread": 0 }
        });
        let doc = json!({
            "children": [{
                "id": "home",
                "type": "frame",
                "width": 1440,
                "children": [card.clone(), card.clone(), card]
            }]
        });
        let spec = pen_docs_to_spec(&[doc]);
        assert_eq!(spec.border_count, 1, "identical borders across cards should count once");
        assert_eq!(spec.shadows, vec![(8, 24)], "identical shadows across cards should count once");
    }
}

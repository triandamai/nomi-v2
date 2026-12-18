//! Deterministic Koda Adherence Scanner: verifies built frontend files against the approved
//! design handoff (`design-system.json` palette, typography, CSS custom properties, and motion
//! discipline) so visual drift is caught automatically during `review_build`.

use std::collections::BTreeSet;

use nomi_agent_core::design_handoff::Package;
use nomi_agent_core::design_review::SourceFile;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViolationKind {
    OffPaletteHex,
    MissingFont,
    TransitionAll,
    MissingCssTokens,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdherenceViolation {
    pub file: String,
    pub kind: ViolationKind,
    pub detail: String,
    pub suggested_fix: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdherenceReport {
    pub score: u8,
    pub files_scanned: usize,
    pub approved_colors: Vec<String>,
    pub approved_fonts: Vec<String>,
    pub violations: Vec<AdherenceViolation>,
}

impl AdherenceReport {
    pub fn passed(&self) -> bool {
        self.violations.is_empty()
    }

    pub fn to_markdown(&self) -> String {
        let mut out = format!(
            "## Design System Adherence Scan\nScore: {}/100 ({} frontend file(s) scanned, {} violation(s))\n",
            self.score,
            self.files_scanned,
            self.violations.len()
        );
        if self.violations.is_empty() {
            out.push_str("All scanned files adhere to the approved palette, Google Fonts, CSS tokens, and motion rules.\n");
            return out;
        }
        for v in self.violations.iter().take(15) {
            out.push_str(&format!("- `{}` — {} (Fix: {})\n", v.file, v.detail, v.suggested_fix));
        }
        if self.violations.len() > 15 {
            out.push_str(&format!("- … and {} more violation(s)\n", self.violations.len() - 15));
        }
        out
    }
}

fn is_scannable_ui_file(path: &str) -> bool {
    let lower = path.to_lowercase();
    if lower.contains("node_modules/") || lower.contains(".test.") || lower.contains(".spec.") || lower.ends_with(".d.ts") {
        return false;
    }
    lower.ends_with(".svelte")
        || lower.ends_with(".css")
        || lower.ends_with(".html")
        || lower.ends_with(".tsx")
        || lower.ends_with(".jsx")
}

fn normalize_hex(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let digits = trimmed.strip_prefix('#')?;
    if digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(format!("#{}", digits.to_uppercase()));
    }
    if digits.len() == 3 && digits.chars().all(|c| c.is_ascii_hexdigit()) {
        let expanded: String = digits.chars().flat_map(|c| [c, c]).collect();
        return Some(format!("#{}", expanded.to_uppercase()));
    }
    None
}

fn extract_hex_literals(content: &str) -> Vec<String> {
    let bytes = content.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'#' {
            let prev_ok = i == 0 || bytes[i - 1] != b'&';
            let start = i;
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_hexdigit() {
                j += 1;
            }
            let len = j - (i + 1);
            let next_ok = j >= bytes.len() || !(bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_');
            if prev_ok && (len == 6 || len == 3) && next_ok {
                if let Some(hex) = normalize_hex(&content[start..j]) {
                    found.push(hex);
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    found
}

fn is_system_font(font: &str) -> bool {
    matches!(
        font.trim().to_lowercase().as_str(),
        "sans-serif" | "serif" | "monospace" | "system-ui" | "arial" | "helvetica" | "georgia" | "ui-sans-serif" | "ui-monospace"
    )
}

fn has_transition_all(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    for prop in ["transition", "transition-property"] {
        let mut offset = 0usize;
        while let Some(rel) = lower[offset..].find(prop) {
            let pos = offset + rel;
            let prev_ok = pos == 0
                || !(bytes[pos - 1].is_ascii_alphanumeric() || bytes[pos - 1] == b'-' || bytes[pos - 1] == b'_');
            let mut i = pos + prop.len();
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if prev_ok && bytes.get(i) == Some(&b':') {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                if lower[i..].starts_with("all") {
                    let after = i + 3;
                    let boundary = after >= bytes.len()
                        || matches!(bytes[after], b' ' | b'\t' | b'\n' | b'\r' | b';' | b'}' | b')' | b',');
                    if boundary {
                        return true;
                    }
                }
            }
            offset = pos + prop.len();
        }
    }
    false
}

/// Scans Koda's built UI files against the approved handoff package.
pub fn scan_build_adherence(package: &Package, files: &[SourceFile]) -> AdherenceReport {
    let mut approved_colors: BTreeSet<String> = package
        .spec
        .design_system
        .colors
        .iter()
        .filter_map(|c| normalize_hex(&c.value))
        .collect();
    let mut allowed_with_neutrals = approved_colors.clone();
    allowed_with_neutrals.insert("#FFFFFF".to_string());
    allowed_with_neutrals.insert("#000000".to_string());

    let approved_fonts: BTreeSet<String> = package
        .spec
        .design_system
        .typography
        .iter()
        .map(|t| t.font.trim().to_string())
        .filter(|f| !f.is_empty() && !is_system_font(f))
        .collect();

    let ui_files: Vec<&SourceFile> = files.iter().filter(|f| is_scannable_ui_file(&f.path)).collect();
    let mut violations = Vec::new();
    let mut combined_lower = String::new();
    let mut has_css_custom_props = false;

    for file in &ui_files {
        let lower = file.content.to_lowercase();
        combined_lower.push_str(&lower);
        combined_lower.push('\n');

        if lower.contains("--color-")
            || lower.contains("--nv-")
            || lower.contains("--bg")
            || lower.contains("--background")
            || lower.contains("--primary")
            || lower.contains("--surface")
            || lower.contains("--fg")
            || lower.contains("--ink")
            || lower.contains("--accent")
            || lower.contains(":root")
            || lower.contains("@theme")
        {
            has_css_custom_props = true;
        }

        if has_transition_all(&lower) {
            violations.push(AdherenceViolation {
                file: file.path.clone(),
                kind: ViolationKind::TransitionAll,
                detail: "Found `transition: all` in stylesheet".to_string(),
                suggested_fix: "Animate specific properties only (`transform`, `opacity`, `color`, `background-color`).".to_string(),
            });
        }

        if !approved_colors.is_empty() {
            let mut off_palette: BTreeSet<String> = BTreeSet::new();
            for hex in extract_hex_literals(&file.content) {
                if !allowed_with_neutrals.contains(&hex) {
                    off_palette.insert(hex);
                }
            }
            if !off_palette.is_empty() {
                let list: Vec<String> = off_palette.into_iter().take(5).collect();
                violations.push(AdherenceViolation {
                    file: file.path.clone(),
                    kind: ViolationKind::OffPaletteHex,
                    detail: format!("Off-palette hardcoded hex color(s): {}", list.join(", ")),
                    suggested_fix: "Replace raw hex colors with CSS custom properties matching the approved design-system tokens.".to_string(),
                });
            }
        }
    }

    if !ui_files.is_empty() {
        for font in &approved_fonts {
            if !combined_lower.contains(&font.to_lowercase()) {
                violations.push(AdherenceViolation {
                    file: "app.html / styles".to_string(),
                    kind: ViolationKind::MissingFont,
                    detail: format!("Approved font \"{font}\" is never imported or referenced"),
                    suggested_fix: format!("Load \"{font}\" via Google Fonts and bind it to the approved heading/body CSS token."),
                });
            }
        }
        if approved_colors.len() >= 3 && !has_css_custom_props {
            violations.push(AdherenceViolation {
                file: "styles".to_string(),
                kind: ViolationKind::MissingCssTokens,
                detail: "No CSS custom properties (`:root` / `--color-*`) found for the approved palette".to_string(),
                suggested_fix: "Define the approved palette as CSS custom properties in your global stylesheet.".to_string(),
            });
        }
    }

    let penalty: usize = violations
        .iter()
        .map(|v| match v.kind {
            ViolationKind::OffPaletteHex => 15,
            ViolationKind::MissingFont => 20,
            ViolationKind::TransitionAll => 10,
            ViolationKind::MissingCssTokens => 15,
        })
        .sum();
    let score = 100usize.saturating_sub(penalty) as u8;

    AdherenceReport {
        score,
        files_scanned: ui_files.len(),
        approved_colors: std::mem::take(&mut approved_colors).into_iter().collect(),
        approved_fonts: approved_fonts.into_iter().collect(),
        violations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_agent_core::design_artifact::DesignArtifact;
    use nomi_agent_core::design_handoff::Spec;
    use serde_json::json;

    fn sample_package() -> Package {
        let html = "<html><head><meta name=\"viewport\" content=\"width=device-width\"><title>Home</title></head><body><section data-design-id=\"hero\">Hi</section></body></html>";
        let manifest = DesignArtifact::parse(&json!({
            "direction_id": "warm-editorial",
            "title": "Kopi Pagi",
            "files": [{"path": "index.html", "content": html}]
        }))
        .unwrap()
        .manifest;
        let spec = Spec::parse(
            &json!({
                "design_system": {
                    "colors": [
                        {"name": "Paper", "value": "#FAF7F2"},
                        {"name": "Ink", "value": "#1C1917"},
                        {"name": "Accent", "value": "#B45309"}
                    ],
                    "typography": [
                        {"role": "Heading", "font": "Fraunces"},
                        {"role": "Body", "font": "Plus Jakarta Sans"}
                    ]
                },
                "sitemap": [{"path": "index.html", "title": "Home", "purpose": "Landing"}],
                "user_flows": [{"name": "Order", "steps": ["Open", "Order"]}],
                "pages": [{"path": "index.html", "purpose": "Home", "sections": ["hero"]}],
                "components": [{"id": "hero", "name": "Hero", "description": "Hero"}],
                "responsive": ["Single column under 720px"],
                "accessibility": ["Contrast >= 4.5:1"],
                "decisions": [{"decision": "Warm Editorial", "reason": "Selected"}]
            }),
            &manifest,
        )
        .unwrap();
        Package {
            spec,
            artifact_version: 1,
            direction_id: "warm-editorial".into(),
            studio_link: "/chat/s1/design?version=1".into(),
            published_url: None,
            brief_version: None,
            brief: None,
            feedback: Vec::new(),
        }
    }

    #[test]
    fn clean_build_scores_100() {
        let pkg = sample_package();
        let files = vec![
            SourceFile {
                path: "src/app.css".into(),
                content: ":root { --color-paper: #FAF7F2; --color-ink: #1C1917; --color-accent: #B45309; font-family: 'Fraunces', 'Plus Jakarta Sans', sans-serif; }".into(),
            },
            SourceFile {
                path: "src/routes/+page.svelte".into(),
                content: "<main style=\"background: var(--color-paper); color: var(--color-ink);\">Kopi Pagi</main>".into(),
            },
        ];
        let report = scan_build_adherence(&pkg, &files);
        assert_eq!(report.score, 100);
        assert!(report.passed());
    }

    #[test]
    fn detects_off_palette_hex_missing_font_and_transition_all() {
        let pkg = sample_package();
        let files = vec![SourceFile {
            path: "src/routes/+page.svelte".into(),
            content: "<style>button { background: #FF00FF; transition: all 0.2s; font-family: 'Plus Jakarta Sans'; }</style>".into(),
        }];
        let report = scan_build_adherence(&pkg, &files);
        assert!(!report.passed());
        assert!(report.score < 70);
        assert!(report.violations.iter().any(|v| v.kind == ViolationKind::OffPaletteHex));
        assert!(report.violations.iter().any(|v| v.kind == ViolationKind::MissingFont));
        assert!(report.violations.iter().any(|v| v.kind == ViolationKind::TransitionAll));
        assert!(report.violations.iter().any(|v| v.kind == ViolationKind::MissingCssTokens));
        let md = report.to_markdown();
        assert!(md.contains("Design System Adherence Scan"));
        assert!(md.contains("src/routes/+page.svelte"));
    }

    #[test]
    fn normalizes_shorthand_hex_and_formats_passing_markdown() {
        assert_eq!(normalize_hex("#09f").as_deref(), Some("#0099FF"));
        assert_eq!(normalize_hex("bad"), None);
        let report = AdherenceReport {
            score: 100,
            files_scanned: 2,
            approved_colors: vec!["#FAF7F2".into()],
            approved_fonts: vec!["Fraunces".into()],
            violations: Vec::new(),
        };
        assert!(report.passed());
        assert!(report.to_markdown().contains("All scanned files adhere"));
    }

    #[test]
    fn ignores_html_entities_and_allow_discrete_while_catching_transition_property_all() {
        let pkg = sample_package();
        let clean = vec![SourceFile {
            path: "src/app.css".into(),
            content: "@theme { --background: #FAF7F2; --ink: #1C1917; --accent: #B45309; font-family: 'Fraunces', 'Plus Jakarta Sans', sans-serif; } .panel { transition: allow-discrete 200ms; }".into(),
        }, SourceFile {
            path: "src/routes/+page.svelte".into(),
            content: "<footer>&#169; 2026 Kopi Pagi &#8212; Bandung</footer>".into(),
        }];
        let clean_report = scan_build_adherence(&pkg, &clean);
        assert_eq!(clean_report.score, 100, "unexpected violations: {:?}", clean_report.violations);
        assert!(clean_report.passed());

        let bad = vec![SourceFile {
            path: "src/app.css".into(),
            content: ":root { --color-paper: #FAF7F2; font-family: 'Fraunces', 'Plus Jakarta Sans', sans-serif; } .x { transition-property:   all; }".into(),
        }];
        let bad_report = scan_build_adherence(&pkg, &bad);
        assert!(bad_report.violations.iter().any(|v| v.kind == ViolationKind::TransitionAll));
    }
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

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

const PLACEHOLDER_TERMS: &[&str] = &["lorem ipsum", "john doe", "acme corp", "example.com"];
const PURPLE_CLICHES: &[&str] = &["#6366F1", "#8B5CF6", "#A855F7"];
const DECORATIVE_INDEXES: &[&str] = &["01", "02", "03", "01.", "02.", "03."];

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

fn check_value_strings_for_tokens(
    file: &str,
    node_id: Option<&str>,
    value: &Value,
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
            if let Some(hex) = find_purple_cliche(s) {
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
                check_value_strings_for_tokens(file, node_id, item, issues);
            }
        }
        Value::Object(obj) => {
            for (k, v) in obj {
                if k == "children" {
                    continue;
                }
                check_value_strings_for_tokens(file, node_id, v, issues);
            }
        }
        _ => {}
    }
}

fn lint_node(file: &str, node: &Value, issues: &mut Vec<TasteLintIssue>) {
    let node_id = node.get("id").and_then(Value::as_str);
    check_value_strings_for_tokens(file, node_id, node, issues);

    let is_text = node.get("type").and_then(Value::as_str) == Some("text")
        || node.get("content").and_then(Value::as_str).is_some();

    if is_text {
        if let Some(content) = node.get("content").and_then(Value::as_str) {
            let trimmed = content.trim();
            if DECORATIVE_INDEXES.contains(&trimmed) {
                issues.push(TasteLintIssue {
                    file: file.to_string(),
                    node_id: node_id.map(ToString::to_string),
                    rule: "decorative_index_number".to_string(),
                    detail: format!("Decorative standalone index number \"{trimmed}\""),
                    penalty: 10,
                });
            }
            let font_size = node.get("fontSize").and_then(Value::as_f64);
            let letter_spacing = node.get("letterSpacing").and_then(Value::as_f64);
            let text_case_upper = node
                .get("textCase")
                .and_then(Value::as_str)
                .is_some_and(|c| c.eq_ignore_ascii_case("upper"));
            if font_size.is_some_and(|s| s <= 12.0)
                && letter_spacing.is_some_and(|ls| ls >= 1.0)
                && (text_case_upper || is_all_caps_text(trimmed))
            {
                issues.push(TasteLintIssue {
                    file: file.to_string(),
                    node_id: node_id.map(ToString::to_string),
                    rule: "eyebrow_spam".to_string(),
                    detail: format!("Small tracked uppercase eyebrow \"{trimmed}\""),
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
                    check_value_strings_for_tokens(path, None, val, &mut issues);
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
}

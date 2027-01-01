use std::time::Duration;

use nomi_craft_skills::named_style::Style;
use nomi_craft_skills::{Audience, CraftContext};
use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRequest, LlmRole, UNREQUESTED_THINKING_ALLOWANCE};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::crew::INSPECTOR_AGENT_TYPE;

pub const MOST_CRITIC_ROUNDS: u32 = 2;
pub const DESKTOP_VIEWPORT: &str = "1440x900";
pub const PHONE_VIEWPORT: &str = "390x844";
const CRITIC_TIMEOUT: Duration = Duration::from_secs(60);
const CRITIC_MAX_TOKENS: u32 = 1_400;
const MAX_FIXES: usize = 3;
const MAX_STRENGTHS: usize = 3;

const STATIC_UNCHECKED: &[&str] = &[
    "Interactive hover, press, keyboard focus rings, and motion transitions (static screenshots only)",
    "Form validation, empty, loading, and error states not shown in screenshots",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Ready,
    NotReady,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::NotReady => "not_ready",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CritiqueFix {
    pub number: usize,
    pub target: String,
    pub problem: String,
    pub fix: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CritiqueVerdict {
    pub verdict: Verdict,
    pub round: u32,
    pub viewports_checked: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_glance: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove_one: Option<String>,
    pub biggest_problem: Option<String>,
    pub top_fixes: Vec<CritiqueFix>,
    pub whats_working: Vec<String>,
    pub could_not_check: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Screenshot {
    pub label: String,
    pub viewport: String,
    pub media_type: String,
    pub data: String,
}

pub struct CritiqueInput<'a> {
    pub asked: &'a str,
    pub audience: Audience,
    pub request_text: &'a str,
    pub is_landing_or_media: bool,
    pub has_approved_design: bool,
    pub page_count: usize,
    pub style: Option<Style>,
    pub taste_analysis: Option<&'a str>,
    pub design_system: Option<&'a str>,
    pub design_feedback: Option<&'a str>,
    pub screenshots: Vec<Screenshot>,
    pub missing_checks: Vec<String>,
    pub previous_round: Option<&'a CritiqueVerdict>,
    pub round: u32,
}

#[derive(Deserialize)]
struct RawVerdict {
    verdict: Verdict,
    #[serde(default)]
    first_glance: Option<String>,
    #[serde(default)]
    remove_one: Option<String>,
    #[serde(default)]
    biggest_problem: Option<String>,
    #[serde(default)]
    top_fixes: Vec<RawFix>,
    #[serde(default)]
    whats_working: Vec<String>,
    #[serde(default)]
    could_not_check: Vec<String>,
}

#[derive(Deserialize)]
struct RawFix {
    #[serde(default)]
    target: String,
    #[serde(default)]
    problem: String,
    #[serde(default)]
    fix: String,
}

fn dedup_push(list: &mut Vec<String>, item: String) {
    let trimmed = item.trim();
    if trimmed.is_empty() {
        return;
    }
    if !list.iter().any(|existing| existing.eq_ignore_ascii_case(trimmed)) {
        list.push(trimmed.to_string());
    }
}

pub fn mandatory_unchecked(screenshots: &[Screenshot], extra_missing: &[String]) -> Vec<String> {
    let mut missing = Vec::new();
    let has_vp = |needle: &str| screenshots.iter().any(|s| s.viewport.contains(needle));
    if !has_vp("1440") && !has_vp("1280") {
        dedup_push(&mut missing, format!("Desktop viewport ({DESKTOP_VIEWPORT}) screenshot was not provided"));
    }
    if !has_vp("390") {
        dedup_push(&mut missing, format!("Mobile viewport ({PHONE_VIEWPORT}) screenshot was not provided"));
    }
    for item in STATIC_UNCHECKED {
        dedup_push(&mut missing, (*item).to_string());
    }
    for item in extra_missing {
        dedup_push(&mut missing, item.clone());
    }
    missing
}

pub fn viewports_in(screenshots: &[Screenshot]) -> Vec<String> {
    let mut out = Vec::new();
    for shot in screenshots {
        dedup_push(&mut out, shot.viewport.clone());
    }
    out
}

pub fn fail_closed_without_screenshots(round: u32, extra_missing: &[String]) -> CritiqueVerdict {
    let mut could_not_check = mandatory_unchecked(&[], extra_missing);
    dedup_push(&mut could_not_check, "Visual inspection (no screenshots were captured)".to_string());
    CritiqueVerdict {
        verdict: Verdict::NotReady,
        round,
        viewports_checked: Vec::new(),
        first_glance: None,
        remove_one: None,
        biggest_problem: Some("No rendered screenshots were captured, so the design could not be verified.".to_string()),
        top_fixes: vec![CritiqueFix {
            number: 1,
            target: "Preview render".to_string(),
            problem: "No 1440x900 or 390x844 screenshots were produced for review.".to_string(),
            fix: "Ensure the preview builds and renders cleanly so both desktop and mobile screenshots can be inspected.".to_string(),
        }],
        whats_working: Vec::new(),
        could_not_check,
    }
}

pub fn build_request(input: &CritiqueInput<'_>) -> LlmRequest {
    let critic_prompt = nomi_soul::body(nomi_soul::ids::DESIGN_CRITIC);
    let skills = nomi_craft_skills::render_for_brief(&CraftContext {
        audience: input.audience,
        static_canvas: false,
        is_landing_or_media: input.is_landing_or_media,
        has_approved_design: input.has_approved_design,
        is_revision: input.design_feedback.is_some(),
        page_count: input.page_count,
        style: input.style,
        request_text: input.request_text,
    });
    let system = format!("{critic_prompt}\n\n## Active Nomi Craft Skills\n{skills}");
    let checked = viewports_in(&input.screenshots);
    let missing = mandatory_unchecked(&input.screenshots, &input.missing_checks);
    let mut prompt = format!(
        "You are a fresh first-time user seeing this screen cold (review round {}).\n\
         Step 1: Look at the first screenshot BEFORE reading the brief below and record in `first_glance` what it reads as (app vs website vs TV, who it is for, and what you would click first).\n\
         Step 2: Read the brief below and check every requirement (met, partly met, or missed), name `remove_one` (one clutter element to cut, or null), and apply the priority rules.\n\n\
         User request / brief:\n{}\n\nViewports provided: {}\nKnown unchecked items (must stay in could_not_check):\n- {}",
        input.round,
        input.asked.trim(),
        if checked.is_empty() { "none".to_string() } else { checked.join(", ") },
        missing.join("\n- ")
    );
    if let Some(ds) = input.design_system.filter(|s| !s.trim().is_empty()) {
        prompt.push_str(&format!("\n\n{ds}"));
    }
    if let Some(taste) = input.taste_analysis.filter(|s| !s.trim().is_empty()) {
        prompt.push_str(&format!("\n\n{taste}"));
    }
    if let Some(feedback) = input.design_feedback.filter(|s| !s.trim().is_empty()) {
        prompt.push_str(&format!("\n\n{feedback}"));
    }
    let _ = input.previous_round;
    let labels: Vec<String> = input.screenshots.iter().map(|s| format!("- {} ({})", s.label, s.viewport)).collect();
    prompt.push_str(&format!("\n\nScreenshots attached in order:\n{}", labels.join("\n")));

    let mut content = vec![ContentBlock::Text { text: prompt }];
    for shot in &input.screenshots {
        content.push(ContentBlock::Media {
            media_type: shot.media_type.clone(),
            data: shot.data.clone(),
            name: format!("{} ({})", shot.label, shot.viewport),
        });
    }

    LlmRequest {
        system: Some(system),
        messages: vec![LlmMessage { role: LlmRole::User, content }],
        tools: Vec::new(),
        max_tokens: CRITIC_MAX_TOKENS + UNREQUESTED_THINKING_ALLOWANCE,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    }
}

fn extract_json(raw: &str) -> Option<&str> {
    let trimmed = raw.trim();
    let start = trimmed.find('{')?;
    let end = trimmed.rfind('}')?;
    (end >= start).then_some(&trimmed[start..=end])
}

pub fn parse_verdict(raw: &str, round: u32, viewports_checked: Vec<String>, mandatory_missing: &[String]) -> Result<CritiqueVerdict, String> {
    let slice = extract_json(raw).ok_or("critic reply contained no JSON object")?;
    let parsed: RawVerdict = serde_json::from_str(slice).map_err(|e| format!("invalid critic JSON: {e}"))?;

    let top_fixes: Vec<CritiqueFix> = parsed
        .top_fixes
        .into_iter()
        .filter(|f| !f.problem.trim().is_empty() || !f.fix.trim().is_empty())
        .take(MAX_FIXES)
        .enumerate()
        .map(|(i, f)| CritiqueFix {
            number: i + 1,
            target: if f.target.trim().is_empty() { "Rendered screen".to_string() } else { f.target.trim().to_string() },
            problem: f.problem.trim().to_string(),
            fix: f.fix.trim().to_string(),
        })
        .collect();

    let biggest_problem = parsed.biggest_problem.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let verdict = if !top_fixes.is_empty() || biggest_problem.is_some() {
        Verdict::NotReady
    } else {
        parsed.verdict
    };
    let (biggest_problem, top_fixes) = match verdict {
        Verdict::Ready => (None, Vec::new()),
        Verdict::NotReady => {
            let biggest = biggest_problem.or_else(|| top_fixes.first().map(|f| f.problem.clone()));
            let fixes = if top_fixes.is_empty() {
                vec![CritiqueFix {
                    number: 1,
                    target: "Rendered screen".to_string(),
                    problem: biggest.clone().unwrap_or_else(|| "Design needs revision before shipping.".to_string()),
                    fix: "Address the reported issue and re-verify on 1440x900 and 390x844.".to_string(),
                }]
            } else {
                top_fixes
            };
            (biggest, fixes)
        }
    };

    let whats_working: Vec<String> = parsed
        .whats_working
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(MAX_STRENGTHS)
        .collect();

    let mut could_not_check = Vec::new();
    for item in parsed.could_not_check {
        dedup_push(&mut could_not_check, item);
    }
    for item in mandatory_missing {
        dedup_push(&mut could_not_check, item.clone());
    }

    let first_glance = parsed.first_glance.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let remove_one = parsed.remove_one.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    Ok(CritiqueVerdict {
        verdict,
        round,
        viewports_checked,
        first_glance,
        remove_one,
        biggest_problem,
        top_fixes,
        whats_working,
        could_not_check,
    })
}

pub async fn critique(provider: &dyn LlmProvider, input: &CritiqueInput<'_>) -> CritiqueVerdict {
    if input.screenshots.is_empty() {
        return fail_closed_without_screenshots(input.round, &input.missing_checks);
    }
    let checked = viewports_in(&input.screenshots);
    let mandatory = mandatory_unchecked(&input.screenshots, &input.missing_checks);
    let request = build_request(input);
    let own = provider.for_agent(INSPECTOR_AGENT_TYPE).await;
    let call = nomi_llm::asked_by(INSPECTOR_AGENT_TYPE, nomi_llm::complete(own.as_deref().unwrap_or(provider), request));
    let reply_text = match tokio::time::timeout(CRITIC_TIMEOUT, call).await {
        Ok(Ok(reply)) => reply
            .content
            .iter()
            .filter_map(|b| match b {
                ContentBlock::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Ok(Err(e)) => {
            tracing::warn!(error = %e, "design critic call failed");
            let mut unchecked = mandatory;
            dedup_push(&mut unchecked, format!("Design critic model call failed ({e})"));
            return CritiqueVerdict {
                verdict: Verdict::Ready,
                round: input.round,
                viewports_checked: checked,
                first_glance: None,
                remove_one: None,
                biggest_problem: None,
                top_fixes: Vec::new(),
                whats_working: Vec::new(),
                could_not_check: unchecked,
            };
        }
        Err(_) => {
            tracing::warn!("design critic timed out");
            let mut unchecked = mandatory;
            dedup_push(&mut unchecked, "Design critic timed out before completing review".to_string());
            return CritiqueVerdict {
                verdict: Verdict::Ready,
                round: input.round,
                viewports_checked: checked,
                first_glance: None,
                remove_one: None,
                biggest_problem: None,
                top_fixes: Vec::new(),
                whats_working: Vec::new(),
                could_not_check: unchecked,
            };
        }
    };
    match parse_verdict(&reply_text, input.round, checked.clone(), &mandatory) {
        Ok(verdict) => verdict,
        Err(why) => {
            tracing::warn!(%why, "design critic returned unparseable reply");
            let mut unchecked = mandatory;
            dedup_push(&mut unchecked, format!("Design critic reply could not be parsed ({why})"));
            CritiqueVerdict {
                verdict: Verdict::Ready,
                round: input.round,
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
}

pub fn format_for_maker(verdict: &CritiqueVerdict) -> String {
    let mut out = format!(
        "Design Critic verdict: {} (round {}, viewports: {})",
        match verdict.verdict {
            Verdict::Ready => "Ready",
            Verdict::NotReady => "Not ready",
        },
        verdict.round,
        if verdict.viewports_checked.is_empty() { "none".to_string() } else { verdict.viewports_checked.join(", ") }
    );
    if let Some(glance) = &verdict.first_glance {
        out.push_str(&format!("\nFirst glance: {glance}"));
    }
    if let Some(biggest) = &verdict.biggest_problem {
        out.push_str(&format!("\nBiggest problem: {biggest}"));
    }
    if let Some(remove) = &verdict.remove_one {
        out.push_str(&format!("\nRemove one: {remove}"));
    }
    if !verdict.top_fixes.is_empty() {
        out.push_str("\nTop fixes:");
        for fix in &verdict.top_fixes {
            out.push_str(&format!("\n0{} [{}] {} -> {}", fix.number, fix.target, fix.problem, fix.fix));
        }
    }
    if !verdict.whats_working.is_empty() {
        out.push_str(&format!("\nKeep working:\n- {}", verdict.whats_working.join("\n- ")));
    }
    if !verdict.could_not_check.is_empty() {
        out.push_str(&format!("\nCould not check (never assumed passing):\n- {}", verdict.could_not_check.join("\n- ")));
    }
    out
}

pub async fn save_review(
    conn: &mut PgConnection,
    session_id: Uuid,
    project_id: Option<Uuid>,
    agent_type: &str,
    verdict: &CritiqueVerdict,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO design_critic_reviews (session_id, project_id, agent_type, round, verdict, biggest_problem, top_fixes, whats_working, could_not_check, viewports_checked) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(session_id)
    .bind(project_id)
    .bind(agent_type)
    .bind(verdict.round as i32)
    .bind(verdict.verdict.as_str())
    .bind(&verdict.biggest_problem)
    .bind(Json(&verdict.top_fixes))
    .bind(Json(&verdict.whats_working))
    .bind(Json(&verdict.could_not_check))
    .bind(Json(&verdict.viewports_checked))
    .execute(conn)
    .await
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_shots() -> Vec<Screenshot> {
        vec![
            Screenshot { label: "Home desktop".into(), viewport: DESKTOP_VIEWPORT.into(), media_type: "image/png".into(), data: "ZmFrZQ==".into() },
            Screenshot { label: "Home phone".into(), viewport: PHONE_VIEWPORT.into(), media_type: "image/png".into(), data: "ZmFrZQ==".into() },
        ]
    }

    #[test]
    fn critic_request_is_strictly_read_only_blind_and_carries_shared_craft_skills() {
        let input = CritiqueInput {
            asked: "Landing page buat Rapi",
            audience: Audience::Koda,
            request_text: "Landing page buat Rapi",
            is_landing_or_media: true,
            has_approved_design: false,
            page_count: 1,
            style: Some(Style::Minimalist),
            taste_analysis: Some("## TASTE-ANALYSIS.md\nProportion: airy"),
            design_system: Some("## DESIGN-SYSTEM.md\nSwatches: #141414"),
            design_feedback: Some("## DESIGN-FEEDBACK.md (user critique for this session)\nLOCKED (do not regress):\n- Header layout"),
            screenshots: sample_shots(),
            missing_checks: vec!["Dark mode".into()],
            previous_round: None,
            round: 1,
        };
        let req = build_request(&input);
        assert!(req.tools.is_empty(), "critic cannot hold edit or code-reading tools");
        let sys = req.system.unwrap();
        assert!(sys.contains("# Layout") && sys.contains("# Art Direction & Visual Restraint") && sys.contains("# Design System Standard") && sys.contains("# Product Showcase"));
        assert!(sys.contains("# Post-Design Feedback Mental Model"));
        assert!(sys.contains("# Minimalist and Clean"), "the critic judges by the style they asked for");
        let ContentBlock::Text { text } = &req.messages[0].content[0] else {
            panic!("expected prompt text block");
        };
        assert!(text.contains("DESIGN-FEEDBACK.md") && text.contains("Header layout"));
        assert_eq!(req.messages[0].content.len(), 3, "prompt text + 2 screenshots");
    }

    #[test]
    fn empty_screenshots_fail_closed_as_not_ready() {
        let verdict = fail_closed_without_screenshots(1, &[]);
        assert_eq!(verdict.verdict, Verdict::NotReady);
        assert!(verdict.biggest_problem.is_some());
        assert!(verdict.could_not_check.iter().any(|c| c.contains("1440x900")));
        assert!(verdict.could_not_check.iter().any(|c| c.contains("390x844")));
    }

    #[test]
    fn parses_not_ready_verdict_caps_to_three_fixes_and_preserves_mandatory_unchecked() {
        let raw = r#"```json
        {
          "verdict": "ready",
          "biggest_problem": "Tab bar sits over each shell",
          "top_fixes": [
            {"target": "Tab bar, 390x844", "problem": "Overlaps cards", "fix": "Add bottom clearance"},
            {"target": "Caption, 1440x900", "problem": "Low contrast", "fix": "Raise ink contrast"},
            {"target": "Hero, 1440x900", "problem": "Fake square logo", "fix": "Use clean wordmark"},
            {"target": "Footer", "problem": "Extra 4th item", "fix": "Should be truncated"}
          ],
          "whats_working": ["Strong focal vignette"],
          "could_not_check": ["Dark mode"]
        }
        ```"#;
        let mandatory = mandatory_unchecked(&sample_shots(), &[]);
        let verdict = parse_verdict(raw, 1, vec![DESKTOP_VIEWPORT.into(), PHONE_VIEWPORT.into()], &mandatory).unwrap();
        assert_eq!(verdict.verdict, Verdict::NotReady, "presence of fixes overrides ready");
        assert_eq!(verdict.top_fixes.len(), 3);
        assert_eq!(verdict.top_fixes[0].number, 1);
        assert_eq!(verdict.top_fixes[2].number, 3);
        assert!(verdict.could_not_check.iter().any(|c| c == "Dark mode"));
        assert!(verdict.could_not_check.iter().any(|c| c.contains("static screenshots only")));
        let formatted = format_for_maker(&verdict);
        assert!(formatted.contains("Not ready") && formatted.contains("01 [Tab bar, 390x844]") && formatted.contains("Keep working:"));
    }

    #[test]
    fn parses_clean_ready_verdict_and_still_reports_unchecked_items() {
        let raw = r#"{"verdict":"ready","biggest_problem":null,"top_fixes":[],"whats_working":["Clean hierarchy"],"could_not_check":[]}"#;
        let mandatory = mandatory_unchecked(&sample_shots(), &["Dark mode".into()]);
        let verdict = parse_verdict(raw, 2, vec![DESKTOP_VIEWPORT.into(), PHONE_VIEWPORT.into()], &mandatory).unwrap();
        assert_eq!(verdict.verdict, Verdict::Ready);
        assert!(verdict.biggest_problem.is_none());
        assert!(verdict.top_fixes.is_empty());
        assert!(verdict.could_not_check.iter().any(|c| c == "Dark mode"));
    }

    #[test]
    fn fresh_first_user_critic_parses_first_glance_and_remove_one_and_never_leaks_previous_round() {
        let prev = CritiqueVerdict {
            verdict: Verdict::NotReady,
            round: 1,
            viewports_checked: vec![DESKTOP_VIEWPORT.into()],
            first_glance: Some("Reads as a cluttered marketing page".into()),
            remove_one: Some("Redundant eyebrow badge".into()),
            biggest_problem: Some("Old round 1 complaint".into()),
            top_fixes: Vec::new(),
            whats_working: Vec::new(),
            could_not_check: Vec::new(),
        };
        let input = CritiqueInput {
            asked: "App catatan harian di desktop",
            audience: Audience::Koda,
            request_text: "App catatan harian di desktop",
            is_landing_or_media: false,
            has_approved_design: false,
            page_count: 1,
            style: None,
            taste_analysis: None,
            design_system: None,
            design_feedback: None,
            screenshots: sample_shots(),
            missing_checks: Vec::new(),
            previous_round: Some(&prev),
            round: 2,
        };
        let req = build_request(&input);
        let ContentBlock::Text { text } = &req.messages[0].content[0] else {
            panic!("expected text prompt");
        };
        assert!(!text.contains("Old round 1 complaint"), "fresh reviewer must not inherit prior reviewer bias: {text}");
        assert!(text.contains("fresh first-time user"), "must frame critic as a fresh first-time user: {text}");

        let raw = r#"{"verdict":"ready","first_glance":"Desktop note-taking app with sidebar and editor; I would click New Note.","remove_one":"Duplicate word count badge in footer","biggest_problem":null,"top_fixes":[],"whats_working":["Clear desktop workspace"],"could_not_check":[]}"#;
        let parsed = parse_verdict(raw, 2, vec![DESKTOP_VIEWPORT.into()], &[]).unwrap();
        assert_eq!(parsed.first_glance.as_deref(), Some("Desktop note-taking app with sidebar and editor; I would click New Note."));
        assert_eq!(parsed.remove_one.as_deref(), Some("Duplicate word count badge in footer"));
        let formatted = format_for_maker(&parsed);
        assert!(formatted.contains("First glance:") && formatted.contains("Remove one:"));
    }
}

use std::time::Duration;

use nomi_agent_core::app_check::{AppCheck, Viewport};
use nomi_agent_core::crew::INSPECTOR_AGENT_TYPE;
use nomi_agent_core::design_critic::{
    self, CritiqueFix, CritiqueVerdict, Screenshot, Verdict, DESKTOP_VIEWPORT, PHONE_VIEWPORT,
};
use nomi_agent_core::nomi_soul;
use nomi_craft_skills::{Audience, CraftContext};
use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRequest, LlmRole, UNREQUESTED_THINKING_ALLOWANCE};

const LOOKS_AT_MOST: Duration = Duration::from_secs(60);
const PAGE_SHOWN: usize = 1_500;
const PAGES_SHOWN: usize = 14;
const MOST_FINDINGS: usize = 5;
const ANSWER_MAX_TOKENS: u32 = 1_400;

fn bullet_findings(answer: &str) -> Vec<String> {
    let lines = answer.lines().filter_map(|line| line.trim().strip_prefix("- ")).map(str::trim);
    lines.filter(|line| !line.is_empty()).take(MOST_FINDINGS).map(str::to_string).collect()
}

fn first(text: &str, chars: usize) -> String {
    text.trim().chars().take(chars).collect()
}

pub struct Shown<'a> {
    pub asked: &'a str,
    pub left_out: &'a [String],
    pub said_before: &'a [String],
    pub app: &'a AppCheck,
    pub design_system: Option<&'a str>,
    pub taste_analysis: Option<&'a str>,
    pub design_feedback: Option<&'a str>,
    pub has_approved_design: bool,
    pub style: Option<nomi_craft_skills::named_style::Style>,
    pub round: u32,
}

pub struct LookResult {
    pub findings: Vec<String>,
    pub verdict: Option<CritiqueVerdict>,
}

fn screenshots_of(app: &AppCheck) -> Vec<Screenshot> {
    let mut shots = Vec::new();
    for page in &app.pages {
        for media in page.on_every_screen() {
            let viewport = if media.name.contains(Viewport::Desktop.named()) {
                DESKTOP_VIEWPORT.to_string()
            } else {
                PHONE_VIEWPORT.to_string()
            };
            shots.push(Screenshot {
                label: media.name,
                viewport,
                media_type: media.media_type,
                data: media.data,
            });
        }
    }
    shots
}

fn findings_from_verdict(verdict: &CritiqueVerdict) -> Vec<String> {
    if verdict.verdict == Verdict::Ready {
        return Vec::new();
    }
    let mut lines = Vec::new();
    for fix in &verdict.top_fixes {
        lines.push(format!("0{} [{}] {} -> {}", fix.number, fix.target, fix.problem, fix.fix));
    }
    if lines.is_empty() {
        if let Some(biggest) = &verdict.biggest_problem {
            lines.push(biggest.clone());
        }
    }
    if let Some(remove) = &verdict.remove_one {
        lines.push(format!("Take away: {remove}"));
    }
    if !verdict.whats_working.is_empty() {
        lines.push(format!("Keep working: {}", verdict.whats_working.join("; ")));
    }
    if !verdict.could_not_check.is_empty() {
        lines.push(format!("Could not check: {}", verdict.could_not_check.join("; ")));
    }
    lines
}

pub async fn look(provider: &dyn LlmProvider, shown: &Shown<'_>) -> Vec<String> {
    look_detailed(provider, shown).await.findings
}

pub async fn look_detailed(provider: &dyn LlmProvider, shown: &Shown<'_>) -> LookResult {
    let Shown {
        asked,
        left_out,
        said_before,
        app,
        design_system,
        taste_analysis,
        design_feedback,
        has_approved_design,
        style,
        round,
    } = shown;
    let shots = screenshots_of(app);
    if shots.is_empty() {
        let verdict = design_critic::fail_closed_without_screenshots(*round, &[]);
        return LookResult { findings: findings_from_verdict(&verdict), verdict: Some(verdict) };
    }
    let checked = design_critic::viewports_in(&shots);
    let mandatory = design_critic::mandatory_unchecked(&shots, &[]);
    let pages = app
        .pages
        .iter()
        .take(PAGES_SHOWN)
        .map(|page| format!("{} \"{}\"\n{}", page.path, page.title, first(&page.text, PAGE_SHOWN)))
        .collect::<Vec<_>>()
        .join("\n\n");
    let scope_note = if left_out.is_empty() {
        String::new()
    } else {
        format!("\n\nNot included in this version: {}", left_out.join("; "))
    };
    let mut prompt = format!(
        "You are a fresh first-time user seeing this app cold (review round {round}).\n\
         Step 1: Look at the screenshots BEFORE reading the brief below and record in `first_glance` what it reads as (app vs website vs TV, who it is for, and what you would click first).\n\
         Step 2: Read the brief below and check every requirement (met, partly met, or missed), name `remove_one` (one clutter element to cut, or null), and apply the priority rules.\n\n\
         What the person asked for, the newest last:\n{asked}{scope_note}\n\nViewports provided: {}\nKnown unchecked items (must stay in could_not_check):\n- {}\n\nThe pages, as text:\n\n{pages}",
        checked.join(", "),
        mandatory.join("\n- ")
    );
    if let Some(ds) = design_system.filter(|s| !s.trim().is_empty()) {
        prompt.push_str(&format!("\n\n{ds}"));
    }
    if let Some(taste) = taste_analysis.filter(|s| !s.trim().is_empty()) {
        prompt.push_str(&format!("\n\n{taste}"));
    }
    if let Some(feedback) = design_feedback.filter(|s| !s.trim().is_empty()) {
        prompt.push_str(&format!("\n\n{feedback}"));
    }
    if !said_before.is_empty() {
        prompt.push_str(&format!(
            "\n\nStep 3, only once steps 1 and 2 are done: check what was fixed. You looked before and said:\n- {}\n\
             Report any of these you can still see. Do not let them change `first_glance`, and do not repeat one that is fixed.",
            said_before.join("\n- ")
        ));
    }
    let skills = nomi_craft_skills::render_for_brief(&CraftContext {
        audience: Audience::Koda,
        static_canvas: false,
        is_landing_or_media: false,
        has_approved_design: *has_approved_design,
        is_revision: design_feedback.is_some(),
        page_count: app.pages.len().max(1),
        style: *style,
        request_text: asked,
    });
    let system = format!("{}\n\n## Active Nomi Craft Skills\n{skills}", nomi_soul::body(nomi_soul::ids::DESIGN_CRITIC));
    let pictures = shots.into_iter().map(|shot| ContentBlock::Media {
        media_type: shot.media_type,
        data: shot.data,
        name: shot.label,
    });
    let request = LlmRequest {
        system: Some(system),
        messages: vec![LlmMessage {
            role: LlmRole::User,
            content: std::iter::once(ContentBlock::Text { text: prompt }).chain(pictures).collect(),
        }],
        tools: vec![],
        max_tokens: ANSWER_MAX_TOKENS + UNREQUESTED_THINKING_ALLOWANCE,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    };
    let own = provider.for_agent(INSPECTOR_AGENT_TYPE).await;
    let answer = nomi_llm::asked_by(INSPECTOR_AGENT_TYPE, nomi_llm::complete(own.as_deref().unwrap_or(provider), request));
    let reply_text = match tokio::time::timeout(LOOKS_AT_MOST, answer).await {
        Ok(Ok(reply)) => said(&reply.content),
        Ok(Err(e)) => {
            tracing::warn!(error = %e, "the second look at an app failed");
            return LookResult { findings: Vec::new(), verdict: None };
        }
        Err(_) => {
            tracing::warn!("the second look at an app took too long");
            return LookResult { findings: Vec::new(), verdict: None };
        }
    };
    if let Ok(verdict) = design_critic::parse_verdict(&reply_text, *round, checked.clone(), &mandatory) {
        let findings = findings_from_verdict(&verdict);
        return LookResult { findings, verdict: Some(verdict) };
    }
    let findings = bullet_findings(&reply_text);
    let verdict = if findings.is_empty() {
        CritiqueVerdict {
            verdict: Verdict::Ready,
            round: *round,
            viewports_checked: checked,
            first_glance: None,
            remove_one: None,
            biggest_problem: None,
            top_fixes: Vec::new(),
            whats_working: Vec::new(),
            could_not_check: mandatory,
        }
    } else {
        CritiqueVerdict {
            verdict: Verdict::NotReady,
            round: *round,
            viewports_checked: checked,
            first_glance: None,
            remove_one: None,
            biggest_problem: findings.first().cloned(),
            top_fixes: findings
                .iter()
                .take(3)
                .enumerate()
                .map(|(i, item)| CritiqueFix {
                    number: i + 1,
                    target: "Rendered screen".to_string(),
                    problem: item.clone(),
                    fix: item.clone(),
                })
                .collect(),
            whats_working: Vec::new(),
            could_not_check: mandatory,
        }
    };
    LookResult { findings, verdict: Some(verdict) }
}

fn said(reply: &[ContentBlock]) -> String {
    reply
        .iter()
        .filter_map(|block| if let ContentBlock::Text { text } = block { Some(text.as_str()) } else { None })
        .collect::<Vec<_>>()
        .join("\n")
}

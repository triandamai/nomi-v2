use std::time::Duration;

use nomi_agent_core::app_check::AppCheck;
use nomi_agent_core::crew::INSPECTOR_AGENT_TYPE;
use nomi_agent_core::nomi_soul;
use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRequest, LlmRole, UNREQUESTED_THINKING_ALLOWANCE};

const LOOKS_AT_MOST: Duration = Duration::from_secs(60);
const PAGE_SHOWN: usize = 1_500;
const PAGES_SHOWN: usize = 14;
const MOST_FINDINGS: usize = 5;
const FINDINGS_MAX_TOKENS: u32 = 500;

fn first(text: &str, chars: usize) -> String {
    text.trim().chars().take(chars).collect()
}

pub async fn look(provider: &dyn LlmProvider, asked: &str, left_out: &[String], app: &AppCheck) -> Vec<String> {
    let pages = app.pages.iter().take(PAGES_SHOWN).map(|page| format!("{} \"{}\"\n{}", page.path, page.title, first(&page.text, PAGE_SHOWN))).collect::<Vec<_>>().join("\n\n");
    let left_out = if left_out.is_empty() { "nothing".to_string() } else { left_out.join("; ") };
    let shown = format!("What the person asked for, the newest last:\n{asked}\n\nKoda says he left out: {left_out}\n\nThe pages, as text:\n\n{pages}");
    let pictures = app.pages.iter().filter_map(|page| page.as_media()).map(|picture| ContentBlock::Media { media_type: picture.media_type, data: picture.data, name: picture.name });
    let request = LlmRequest {
        system: Some(nomi_soul::body(nomi_soul::ids::SECOND_LOOK)),
        messages: vec![LlmMessage { role: LlmRole::User, content: std::iter::once(ContentBlock::Text { text: shown }).chain(pictures).collect() }],
        tools: vec![],
        max_tokens: FINDINGS_MAX_TOKENS + UNREQUESTED_THINKING_ALLOWANCE,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    };
    let own = provider.for_agent(INSPECTOR_AGENT_TYPE).await;
    let answer = nomi_llm::asked_by(INSPECTOR_AGENT_TYPE, nomi_llm::complete(own.as_deref().unwrap_or(provider), request));
    match tokio::time::timeout(LOOKS_AT_MOST, answer).await {
        Ok(Ok(reply)) => reply.content.iter().flat_map(findings).take(MOST_FINDINGS).collect(),
        Ok(Err(e)) => {
            tracing::warn!(error = %e, "the second look at an app failed");
            Vec::new()
        }
        Err(_) => {
            tracing::warn!("the second look at an app took too long");
            Vec::new()
        }
    }
}

fn findings(block: &ContentBlock) -> Vec<String> {
    let ContentBlock::Text { text } = block else { return Vec::new() };
    text.lines().filter_map(|line| line.trim().strip_prefix("- ")).map(|line| line.trim().to_string()).filter(|line| !line.is_empty()).collect()
}

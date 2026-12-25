use std::time::Duration;

use sqlx::PgConnection;
use uuid::Uuid;

use nomi_agent_core::app_check::AppCheck;
use nomi_agent_core::crew::INSPECTOR_AGENT_TYPE;
use nomi_agent_core::locale::Locale;
use nomi_agent_core::{nomi_soul, plan_parts};
use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRequest, LlmRole, UNREQUESTED_THINKING_ALLOWANCE};

const LOOKS_AT_MOST: Duration = Duration::from_secs(60);
const LATEST_ASKS: i64 = 6;
const ASK_SHOWN: usize = 2_000;
const PLAN_SHOWN: usize = 6_000;
const PAGE_SHOWN: usize = 1_500;
const PAGES_SHOWN: usize = 14;
const MOST_FINDINGS: usize = 5;
const FINDINGS_MAX_TOKENS: u32 = 500;

fn first(text: &str, chars: usize) -> String {
    text.trim().chars().take(chars).collect()
}

pub async fn what_was_asked(conn: &mut PgConnection, session_id: Uuid) -> Result<String, sqlx::Error> {
    let mut asked: Vec<String> = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NOT NULL AND NOT is_notice ORDER BY created_at DESC LIMIT $2")
        .bind(session_id)
        .bind(LATEST_ASKS)
        .fetch_all(&mut *conn)
        .await?;
    asked.reverse();
    let mut text = asked.iter().map(|ask| format!("- {}", first(ask, ASK_SHOWN))).collect::<Vec<_>>().join("\n");
    if let Some(plan) = plan_parts::current(conn, session_id).await? {
        text.push_str(&format!("\n\nThe plan they agreed to:\n{}", first(&plan_parts::as_text(&plan.title, &plan.parts, Locale::En), PLAN_SHOWN)));
    }
    Ok(text)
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

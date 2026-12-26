use std::time::Duration;

use nomi_agent_core::app_check::AppCheck;
use nomi_agent_core::crew::INSPECTOR_AGENT_TYPE;
use nomi_agent_core::nomi_soul;
use crate::designs::LearnedFrom;
use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRequest, LlmRole, UNREQUESTED_THINKING_ALLOWANCE};

pub const LEARNED_FROM: &str = "the design Koda learned from";
const LOOKS_AT_MOST: Duration = Duration::from_secs(60);
const PAGE_SHOWN: usize = 1_500;
const PAGES_SHOWN: usize = 14;
const MOST_FINDINGS: usize = 5;
const MOST_LIFTS: usize = 3;
const ANSWER_MAX_TOKENS: u32 = 900;

#[derive(Debug, Default, PartialEq)]
pub struct Seen {
    pub wrong: Vec<String>,
    pub lifts: Vec<String>,
}

impl Seen {
    fn read(answer: &str) -> Self {
        let starting = |mark: &str, most: usize| {
            let lines = answer.lines().filter_map(|line| line.trim().strip_prefix(mark)).map(str::trim);
            lines.filter(|line| !line.is_empty()).take(most).map(str::to_string).collect()
        };
        Self { wrong: starting("- ", MOST_FINDINGS), lifts: starting("+ ", MOST_LIFTS) }
    }

    pub fn is_empty(&self) -> bool {
        self.wrong.is_empty() && self.lifts.is_empty()
    }
}

fn first(text: &str, chars: usize) -> String {
    text.trim().chars().take(chars).collect()
}

pub struct Shown<'a> {
    pub asked: &'a str,
    pub left_out: &'a [String],
    pub said_before: &'a [String],
    pub app: &'a AppCheck,
    pub learned_from: Option<LearnedFrom>,
}

pub async fn look(provider: &dyn LlmProvider, shown: &Shown<'_>) -> Seen {
    let Shown { asked, left_out, said_before, app, learned_from } = shown;
    let pages = app.pages.iter().take(PAGES_SHOWN).map(|page| format!("{} \"{}\"\n{}", page.path, page.title, first(&page.text, PAGE_SHOWN))).collect::<Vec<_>>().join("\n\n");
    let left_out = if left_out.is_empty() { "nothing".to_string() } else { left_out.join("; ") };
    let next_to = learned_from.as_ref().map(|from| format!("\n\nKoda built the look from this design, the last picture you get:\n{}", from.lesson)).unwrap_or_default();
    let before = if said_before.is_empty() { String::new() } else { format!("\n\nYou looked before and said:\n- {}\nThis is what Koda made of it.", said_before.join("\n- ")) };
    let shown = format!("What the person asked for, the newest last:\n{asked}\n\nKoda says he left out: {left_out}{before}{next_to}\n\nThe pages, as text:\n\n{pages}");
    let pictures = app.pages.iter().flat_map(|page| page.on_every_screen()).chain(learned_from.iter().map(|from| from.picture.clone())).map(|picture| ContentBlock::Media { media_type: picture.media_type, data: picture.data, name: picture.name });
    let request = LlmRequest {
        system: Some(nomi_soul::body(nomi_soul::ids::SECOND_LOOK)),
        messages: vec![LlmMessage { role: LlmRole::User, content: std::iter::once(ContentBlock::Text { text: shown }).chain(pictures).collect() }],
        tools: vec![],
        max_tokens: ANSWER_MAX_TOKENS + UNREQUESTED_THINKING_ALLOWANCE,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    };
    let own = provider.for_agent(INSPECTOR_AGENT_TYPE).await;
    let answer = nomi_llm::asked_by(INSPECTOR_AGENT_TYPE, nomi_llm::complete(own.as_deref().unwrap_or(provider), request));
    match tokio::time::timeout(LOOKS_AT_MOST, answer).await {
        Ok(Ok(reply)) => Seen::read(&said(&reply.content)),
        Ok(Err(e)) => {
            tracing::warn!(error = %e, "the second look at an app failed");
            Seen::default()
        }
        Err(_) => {
            tracing::warn!("the second look at an app took too long");
            Seen::default()
        }
    }
}

fn said(reply: &[ContentBlock]) -> String {
    reply.iter().filter_map(|block| if let ContentBlock::Text { text } = block { Some(text.as_str()) } else { None }).collect::<Vec<_>>().join("\n")
}

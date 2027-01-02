use std::time::Duration;

use base64::Engine;
use nomi_llm::{build_provider, ContentBlock, LlmMessage, LlmRequest, LlmRole, ModelConfig, ProviderKind, ReasoningEffort};
use serde::Serialize;

const PICTURE: &[u8] = include_bytes!("assets/picture-test.png");
const STRIPES: [&str; 3] = ["green", "black", "yellow"];
const QUESTION: &str = "This picture has three stripes. Name their colours from top to bottom, in English, separated by commas. If you can't see a picture, say so.";
const PATIENCE: Duration = Duration::from_secs(45);
const MAX_SAID_CHARS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PictureTestResult {
    Reads,
    CannotRead,
    NoAnswer,
    ConnectionCannotSend,
    Failed,
}

#[derive(Debug, Serialize)]
pub struct PictureTest {
    pub result: PictureTestResult,
    pub said: Option<String>,
}

fn saw_the_picture(answer: &str) -> bool {
    let answer = answer.to_lowercase();
    let mut rest = answer.as_str();
    for colour in STRIPES {
        match rest.split_once(colour) {
            Some((_, after)) => rest = after,
            None => return false,
        }
    }
    true
}

pub async fn run(config: ModelConfig, http_client: reqwest::Client) -> PictureTest {
    if config.provider == ProviderKind::DeepSeek {
        return PictureTest { result: PictureTestResult::ConnectionCannotSend, said: None };
    }
    let request = LlmRequest {
        system: None,
        messages: vec![LlmMessage {
            role: LlmRole::User,
            content: vec![
                ContentBlock::Text { text: QUESTION.to_string() },
                ContentBlock::Media {
                    media_type: "image/png".to_string(),
                    data: base64::engine::general_purpose::STANDARD.encode(PICTURE),
                    name: "test.png".to_string(),
                },
            ],
        }],
        tools: vec![],
        max_tokens: 2_000,
        enable_reasoning: false,
        reasoning_effort: ReasoningEffort::default(),
    };
    let model = config.model_id.clone();
    let provider = build_provider(config, http_client);
    let answer = match tokio::time::timeout(PATIENCE, nomi_llm::complete(provider.as_ref(), request)).await {
        Ok(Ok(answer)) => answer,
        Ok(Err(error)) => {
            tracing::warn!(model, %error, "the picture test failed");
            let words = error.failure_details().provider_message.filter(|words| !words.trim().is_empty());
            let said = match words {
                Some(words) => format!("{} “{}”", error.user_message(), words.trim()),
                None => error.user_message(),
            };
            return PictureTest { result: PictureTestResult::Failed, said: Some(said) };
        }
        Err(_) => return PictureTest { result: PictureTestResult::Failed, said: Some("The model took too long to answer.".to_string()) },
    };
    let said: String = answer
        .content
        .iter()
        .filter_map(|block| match block {
            ContentBlock::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ");
    if said.trim().is_empty() {
        tracing::warn!(model, stop_reason = ?answer.stop_reason, output_tokens = answer.output_tokens, "the picture test got no text back");
        return PictureTest { result: PictureTestResult::NoAnswer, said: None };
    }
    let result = if saw_the_picture(&said) { PictureTestResult::Reads } else { PictureTestResult::CannotRead };
    PictureTest { result, said: Some(said.trim().chars().take(MAX_SAID_CHARS).collect()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_colours_in_the_right_order_count() {
        assert!(saw_the_picture("Green, black, yellow"));
        assert!(saw_the_picture("From top to bottom: dark green, black and yellow."));
        assert!(!saw_the_picture("Yellow, black, green"));
        assert!(!saw_the_picture("I can't see a picture."));
    }

    async fn tested_with(answer: &str) -> PictureTest {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("POST"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_raw(answer.to_string(), "text/event-stream"))
            .mount(&server)
            .await;
        let config = ModelConfig {
            provider: ProviderKind::OpenAiCompatible,
            model_id: "some/model".to_string(),
            api_key: "key".to_string(),
            base_url: Some(server.uri()),
            extra_headers: vec![],
        };
        run(config, reqwest::Client::new()).await
    }

    #[tokio::test]
    async fn an_empty_answer_is_not_called_blind() {
        let thoughts_only = concat!(
            "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"three stripes\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"length\"}]}\n\n",
            "data: [DONE]\n\n",
        );
        let tested = tested_with(thoughts_only).await;
        assert_eq!(serde_json::json!(tested), serde_json::json!({ "result": "no_answer", "said": null }));
    }

    #[tokio::test]
    async fn a_wrong_answer_is_shown_as_it_was_said() {
        let wrong = "data: {\"choices\":[{\"delta\":{\"content\":\"I can't see it\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
        let tested = tested_with(wrong).await;
        assert_eq!(serde_json::json!(tested), serde_json::json!({ "result": "cannot_read", "said": "I can't see it" }));
    }

    #[tokio::test]
    async fn what_the_provider_refused_is_shown() {
        let refused = "data: {\"error\":{\"message\":\"This model only makes videos\",\"code\":400}}\n\ndata: [DONE]\n\n";
        let tested = tested_with(refused).await;
        assert_eq!(tested.result, PictureTestResult::Failed);
        assert!(tested.said.unwrap().ends_with("“This model only makes videos”"));
    }
}

//! Plain-language explanations of provider failures, for the person in the chat. The raw error
//! (status, provider JSON) stays in the logs; the user gets what happened and what to do.

use crate::LlmError;
use nomi_i18n::Locale;

/// The provider's display name and HTTP status, from a `"<provider> returned <status>: <body>"`
/// error (the format every provider module uses).
fn provider_and_status(text: &str) -> (Option<&'static str>, Option<u16>) {
    let (name, rest) = match text.split_once(" returned ") {
        Some(parts) => parts,
        None => return (None, None),
    };
    let provider = match name.trim() {
        "openrouter" => Some("OpenRouter"),
        "openai" => Some("OpenAI"),
        "anthropic" => Some("Anthropic"),
        "gemini" => Some("Gemini"),
        "deepseek" => Some("DeepSeek"),
        _ => None,
    };
    let status = rest.split_whitespace().next().and_then(|code| code.trim_end_matches(':').parse().ok());
    (provider, status)
}

/// What a provider's answer says about the key it was called with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyHealth {
    Ok,
    /// The provider wants payment: the account's balance or credits ran out.
    BalanceEmpty,
    /// The provider refused the key.
    Rejected,
}

impl KeyHealth {
    pub fn as_str(self) -> &'static str {
        match self {
            KeyHealth::Ok => "ok",
            KeyHealth::BalanceEmpty => "balance_empty",
            KeyHealth::Rejected => "rejected",
        }
    }
}

/// HTTP 402.
const PAYMENT_REQUIRED: u16 = 402;
/// HTTP 401 and 403.
const UNAUTHORIZED: u16 = 401;
const FORBIDDEN: u16 = 403;

fn out_of_credits(status: Option<u16>, lower: &str) -> bool {
    status == Some(PAYMENT_REQUIRED) || lower.contains("insufficient_quota") || lower.contains("more credits") || lower.contains("billing")
        || lower.contains("insufficient balance") || lower.contains("credit balance is too low")
}

fn key_refused(status: Option<u16>, lower: &str) -> bool {
    matches!(status, Some(UNAUTHORIZED) | Some(FORBIDDEN)) || lower.contains("invalid api key") || lower.contains("invalid_api_key")
}

fn rate_limited(status: Option<u16>, lower: &str) -> bool {
    status == Some(429) || lower.contains("rate_limit") || lower.contains("rate limit") || lower.contains("too many requests")
}

fn too_long(lower: &str) -> bool {
    lower.contains("context length")
        || lower.contains("context_length")
        || lower.contains("too many tokens")
        || lower.contains("prompt is too long")
        || lower.contains("maximum context")
        || lower.contains("token limit")
        || lower.contains("input is too long")
        || lower.contains("exceeds the model")
        || lower.contains("context window")
}

fn provider_down(status: Option<u16>, lower: &str) -> bool {
    status.is_some_and(|s| s >= 500)
        || status == Some(408)
        || lower.contains("overloaded")
        || lower.contains("server_error")
        || lower.contains("service_unavailable")
        || lower.contains("bad gateway")
        || lower.contains("temporarily unavailable")
        || lower.contains("upstream")
        || lower.contains("timed out")
        || lower.contains("timeout")
}

impl LlmError {
    /// What this failure says about the key the call was made with: its balance ran out, or the
    /// provider refused it. None for anything else (unreachable, rate limited, a bad request…),
    /// which says nothing about the key.
    pub fn key_health(&self) -> Option<KeyHealth> {
        let LlmError::ProviderError(text) = self else { return None };
        let (_, status) = provider_and_status(text);
        let lower = text.to_lowercase();
        if out_of_credits(status, &lower) {
            Some(KeyHealth::BalanceEmpty)
        } else if key_refused(status, &lower) {
            Some(KeyHealth::Rejected)
        } else {
            None
        }
    }

    /// What went wrong and what the user can do about it, in a sentence or two, in English.
    pub fn user_message(&self) -> String {
        self.user_message_in(Locale::En)
    }

    /// [`LlmError::user_message`] in the person's language.
    pub fn user_message_in(&self, locale: Locale) -> String {
        let text = match self {
            LlmError::Http(_) => return locale.t("error.llm_unreachable"),
            LlmError::QuotaExceeded => return locale.t("error.quota_used_up"),
            LlmError::BetaClosed => return locale.t("error.beta_closed"),
            LlmError::PlaygroundUsedUp => return locale.t("error.playground_used_up"),
            LlmError::ParseError(_) | LlmError::BrokenToolCall(_) => return locale.t("error.llm_unreadable"),
            LlmError::ProviderError(text) => text,
        };
        let (provider, status) = provider_and_status(text);
        let who_capital = provider.map(str::to_string).unwrap_or_else(|| locale.t("error.llm_the_provider_capital"));
        let who = provider.map(str::to_string).unwrap_or_else(|| locale.t("error.llm_the_provider"));
        let account = match provider {
            Some(p) => locale.tf("error.llm_account", &[("provider", p)]),
            None => locale.t("error.llm_any_account"),
        };
        let lower = text.to_lowercase();

        if out_of_credits(status, &lower) {
            let your_provider = provider.map(str::to_string).unwrap_or_else(|| locale.t("error.llm_your_provider"));
            return locale.tf("error.llm_no_credits", &[("account", &account), ("provider", &your_provider)]);
        }
        if key_refused(status, &lower) {
            return locale.tf("error.llm_bad_key", &[("who", &who_capital)]);
        }
        if rate_limited(status, &lower) {
            return locale.tf("error.llm_rate_limited", &[("who", &who_capital)]);
        }
        if too_long(&lower) {
            return locale.t("error.llm_too_long");
        }
        if status == Some(404) && lower.contains("model") {
            return locale.tf("error.llm_no_model", &[("who", &who_capital)]);
        }
        if provider_down(status, &lower) {
            return locale.tf("error.llm_down", &[("who", &who_capital)]);
        }
        locale.tf("error.llm_other", &[("who", &who)])
    }
}

/// Why a call to the provider failed, as the chat's error card shows it: a kind that picks the
/// card, the HTTP status and provider when the error names them, and the provider's own words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailureDetails {
    pub kind: &'static str,
    pub status: Option<u16>,
    /// The provider's id as the error names it ("deepseek", "openrouter").
    pub provider: Option<String>,
    /// What the provider said, without the secrets the error may echo.
    pub provider_message: Option<String>,
}

/// Words in a provider's answer that say it refused the request's content (OpenAI's
/// `content_filter`, Azure's content management policy, Gemini's `blockReason` / SAFETY and
/// PROHIBITED_CONTENT, Anthropic's refusals).
const CONTENT_FILTER_MARKERS: [&str; 9] = [
    "content_filter",
    "content filter",
    "content_policy",
    "content policy",
    "content management policy",
    "blockreason",
    "prohibited_content",
    "finish_reason\":\"safety",
    "violates our usage polic",
];

/// The longest provider message kept on the error card.
const PROVIDER_MESSAGE_MAX_CHARS: usize = 400;

/// A provider's error body is often `{"error":{"message":"…"}}`: the message is what to quote.
fn quoted_words(body: &str) -> String {
    let body = body.trim();
    let from_json = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| {
        v.pointer("/error/message")
            .or_else(|| v.get("message"))
            .or_else(|| v.get("error").filter(|e| e.is_string()))
            .and_then(|m| m.as_str().map(str::to_string))
    });
    let words = from_json.unwrap_or_else(|| body.to_string());
    match words.char_indices().nth(PROVIDER_MESSAGE_MAX_CHARS) {
        Some((at, _)) => format!("{}…", &words[..at]),
        None => words,
    }
}

impl LlmError {
    /// The details of this failure for the error card (see [`FailureDetails`]).
    pub fn failure_details(&self) -> FailureDetails {
        let text = match self {
            LlmError::Http(_) => return FailureDetails { kind: "unreachable", status: None, provider: None, provider_message: None },
            LlmError::QuotaExceeded => return FailureDetails { kind: "quota_used_up", status: None, provider: None, provider_message: None },
            LlmError::BetaClosed => return FailureDetails { kind: "beta_closed", status: None, provider: None, provider_message: None },
            LlmError::PlaygroundUsedUp => return FailureDetails { kind: "playground_used_up", status: None, provider: None, provider_message: None },
            LlmError::ParseError(_) | LlmError::BrokenToolCall(_) => return FailureDetails { kind: "unreadable", status: None, provider: None, provider_message: None },
            LlmError::ProviderError(text) => text,
        };
        let (_, status) = provider_and_status(text);
        let lower = text.to_lowercase();
        let provider = text.split_once(" returned ").or_else(|| text.split_once(" stream error")).map(|(name, _)| name.trim().to_string()).filter(|n| !n.is_empty() && !n.contains(' '));
        let body = text.split_once(" returned ").and_then(|(_, rest)| rest.split_once(": ")).map(|(_, body)| body).or_else(|| text.split_once(" stream error: ").map(|(_, body)| body)).unwrap_or(text);
        let kind = if CONTENT_FILTER_MARKERS.iter().any(|m| lower.contains(m)) {
            "content_filter"
        } else if out_of_credits(status, &lower) {
            "out_of_credits"
        } else if key_refused(status, &lower) {
            "bad_key"
        } else if rate_limited(status, &lower) {
            "rate_limited"
        } else if too_long(&lower) {
            "too_long"
        } else if status == Some(404) && lower.contains("model") {
            "no_model"
        } else if provider_down(status, &lower) {
            "provider_down"
        } else {
            "provider_error"
        };
        FailureDetails { kind, status, provider, provider_message: Some(quoted_words(&crate::redact::redacted(body))) }
    }
}

#[cfg(test)]
mod tests {
    use super::KeyHealth;
    use crate::LlmError;

    #[test]
    fn a_failure_says_its_kind_status_provider_and_the_providers_words() {
        let d = provider("deepseek returned 402 Payment Required: Insufficient Balance").failure_details();
        assert_eq!((d.kind, d.status, d.provider.as_deref(), d.provider_message.as_deref()), ("out_of_credits", Some(402), Some("deepseek"), Some("Insufficient Balance")));
        let d = provider(r#"openrouter returned 429 Too Many Requests: {"error":{"message":"Slow down"}}"#).failure_details();
        assert_eq!((d.kind, d.status, d.provider_message.as_deref()), ("rate_limited", Some(429), Some("Slow down")));
        assert_eq!(provider("anthropic returned 401 Unauthorized: invalid x-api-key").failure_details().kind, "bad_key");
        assert_eq!(provider("openai returned 503 Service Unavailable: busy").failure_details().kind, "provider_down");
        assert_eq!(provider("openai returned 400 Bad Request: maximum context length is 8192").failure_details().kind, "too_long");
        assert_eq!(LlmError::QuotaExceeded.failure_details().kind, "quota_used_up");
        assert_eq!(LlmError::BetaClosed.failure_details().kind, "beta_closed");
        assert_eq!(LlmError::PlaygroundUsedUp.failure_details().kind, "playground_used_up");
        assert_eq!(LlmError::ParseError("x".into()).failure_details().status, None);
    }

    #[test]
    fn a_provider_that_filtered_the_content_is_a_content_filter() {
        let openai = provider(r#"openai returned 400 Bad Request: {"error":{"code":"content_filter","message":"The response was filtered"}}"#).failure_details();
        assert_eq!((openai.kind, openai.status), ("content_filter", Some(400)));
        let gemini = provider(r#"gemini returned 400 Bad Request: {"promptFeedback":{"blockReason":"PROHIBITED_CONTENT"}}"#).failure_details();
        assert_eq!(gemini.kind, "content_filter");
    }

    #[test]
    fn the_providers_words_are_clipped_and_secrets_stay_out() {
        let long = "x".repeat(2000);
        let d = provider(&format!("openai returned 500 Internal Server Error: {long}")).failure_details();
        assert!(d.provider_message.unwrap().chars().count() <= 401);
    }

    #[test]
    fn tells_an_empty_balance_from_a_refused_key() {
        let health = |text: &str| provider(text).key_health();
        assert_eq!(health(r#"openrouter returned 402 Payment Required: {"error":{"message":"more credits"}}"#), Some(KeyHealth::BalanceEmpty));
        assert_eq!(health(r#"openai returned 429 Too Many Requests: {"error":{"code":"insufficient_quota"}}"#), Some(KeyHealth::BalanceEmpty));
        assert_eq!(health("anthropic returned 400 Bad Request: Your credit balance is too low"), Some(KeyHealth::BalanceEmpty));
        assert_eq!(health("deepseek returned 402 Payment Required: Insufficient Balance"), Some(KeyHealth::BalanceEmpty));
        assert_eq!(health("anthropic returned 401 Unauthorized: invalid x-api-key"), Some(KeyHealth::Rejected));
        assert_eq!(health("gemini returned 403 Forbidden: denied"), Some(KeyHealth::Rejected));
        assert_eq!(health("openai returned 429 Too Many Requests: slow down"), None);
        assert_eq!(health("openai returned 503 Service Unavailable: overloaded"), None);
        assert_eq!(LlmError::QuotaExceeded.key_health(), None);
        assert_eq!(KeyHealth::BalanceEmpty.as_str(), "balance_empty");
    }

    fn provider(text: &str) -> LlmError {
        LlmError::ProviderError(text.to_string())
    }

    #[test]
    fn out_of_credits_says_so_and_names_the_provider() {
        let err = provider(r#"openrouter returned 402 Payment Required: {"error":{"message":"This request requires more credits, or fewer max_tokens."}}"#);
        let message = err.user_message();
        assert!(message.contains("out of credits"), "{message}");
        assert!(message.contains("OpenRouter"), "{message}");
    }

    #[test]
    fn openai_quota_errors_count_as_out_of_credits() {
        let err = provider(r#"openai returned 429 Too Many Requests: {"error":{"code":"insufficient_quota"}}"#);
        assert!(err.user_message().contains("out of credits"));
    }

    #[test]
    fn each_common_failure_gets_its_own_explanation() {
        assert!(provider("anthropic returned 401 Unauthorized: invalid x-api-key").user_message().contains("rejected the API key"));
        assert!(provider("gemini returned 429 Too Many Requests: slow down").user_message().contains("Wait a minute"));
        assert!(provider("anthropic returned 529 <unknown status code>: overloaded").user_message().contains("having trouble"));
        assert!(provider("openai returned 400 Bad Request: maximum context length is 128000 tokens").user_message().contains("too long"));
        assert!(provider("deepseek returned 418 I'm a teapot: ?").user_message().contains("DeepSeek"));
    }

    #[test]
    fn stream_errors_without_numeric_status_and_context_variants_classify_accurately() {
        let rate = provider(r#"provider stream error: {"error":{"type":"rate_limit_exceeded","message":"Too many requests"}}"#);
        assert_eq!(rate.failure_details().kind, "rate_limited");
        assert!(rate.user_message().contains("limiting how many requests"), "{}", rate.user_message());

        let down = provider(r#"provider stream error: {"error":{"type":"server_error","message":"upstream failed"}}"#);
        assert_eq!(down.failure_details().kind, "provider_down");
        assert!(down.user_message().contains("having trouble"), "{}", down.user_message());

        let timed_out = provider(r#"provider stream error: {"error":{"message":"upstream request timed out"}}"#);
        assert_eq!(timed_out.failure_details().kind, "provider_down");
        assert!(timed_out.user_message().contains("having trouble"), "{}", timed_out.user_message());

        let long = provider(r#"provider returned 400 Bad Request: {"error":{"message":"Input exceeds the model token limit"}}"#);
        assert_eq!(long.failure_details().kind, "too_long");
        assert!(long.user_message().contains("too long"), "{}", long.user_message());
    }
}

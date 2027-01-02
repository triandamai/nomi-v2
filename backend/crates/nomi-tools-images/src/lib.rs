pub mod maker;
pub mod openrouter;

use std::collections::HashMap;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use nomi_tool::tools as tool_settings;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgConnection;

pub use maker::{key_source, make, makers, KeySource, Made, Maker, Service, Wish, OPENROUTER_ENV_API_KEY};

/// The tool's name, and its row in `tool_settings`.
pub const TOOL_NAME: &str = "generate_image";
/// The server's fallback key.
pub const ENV_API_KEY: &str = "GEMINI_API_KEY";
/// Where a saved key is kept among the tool's secrets.
pub const SECRET_NAME: &str = "api_key";
pub const BASE_URL: &str = "https://generativelanguage.googleapis.com";
/// Overrides `BASE_URL` (tests, a proxy).
pub const ENV_BASE_URL: &str = "GEMINI_BASE_URL";
pub const GOOGLE_MODEL: &str = "gemini-nano-banana-2.1";
pub const MUSE: &str = "meta/muse-image-2";
pub const NANO_BANANA: &str = "google/gemini-nano-banana-2.1";
/// What an admin can choose from, with the names they see.
pub const OFFERED_MODELS: [(&str, &str); 2] = [(MUSE, "Muse Image 2"), (NANO_BANANA, "Nano Banana 2.1")];
pub const DEFAULT_MODEL: &str = MUSE;
pub const OPENROUTER_SECRET_NAME: &str = "openrouter_api_key";
/// The sizes asked for; 1K is about 1024 px on the long side.
pub const IMAGE_SIZES: [&str; 3] = ["1K", "2K", "4K"];
/// Tool-level sizes exposed to Sora so 4K admin-only settings aren't inadvertently triggered.
pub const TOOL_IMAGE_SIZES: [&str; 2] = ["1K", "2K"];
/// Output container formats supported by `generate_image`.
pub const IMAGE_FORMATS: [&str; 2] = ["jpeg", "png"];
/// The shapes Sora may ask for.
pub const ASPECT_RATIOS: [&str; 10] = ["1:1", "4:5", "5:4", "3:4", "4:3", "2:3", "3:2", "9:16", "16:9", "21:9"];
/// What a generated image is asked to come back as.
pub const OUTPUT_MIME: &str = "image/jpeg";
const MOST_SOURCES: usize = 4;
/// How long a call may take, in seconds.
const TIMEOUT_SECS: u64 = 120;

/// The admin's choices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImageSettings {
    pub model: String,
    pub image_size: String,
}

impl Default for ImageSettings {
    fn default() -> Self {
        Self { model: DEFAULT_MODEL.to_string(), image_size: "1K".to_string() }
    }
}

impl ImageSettings {
    /// The settings with anything unknown put back to the default.
    pub fn clamped(mut self) -> Self {
        if self.model.trim().is_empty() {
            self.model = DEFAULT_MODEL.to_string();
        }
        self.model = self.model.trim().to_string();
        if !IMAGE_SIZES.contains(&self.image_size.as_str()) {
            self.image_size = Self::default().image_size;
        }
        self
    }
}

/// The admin's settings and secrets.
pub async fn settings(conn: &mut PgConnection) -> (ImageSettings, HashMap<String, String>) {
    let row = tool_settings::load_row(conn, TOOL_NAME).await.unwrap_or_default();
    let settings: ImageSettings = serde_json::from_value(row.config).unwrap_or_default();
    (settings.clamped(), tool_settings::decrypt_secrets(row.secrets_encrypted.as_deref()))
}

pub async fn settings_with(conn: &mut PgConnection, key: &[u8; 32]) -> Result<(ImageSettings, HashMap<String, String>), sqlx::Error> {
    let row = tool_settings::load_row(conn, TOOL_NAME).await?;
    let settings: ImageSettings = serde_json::from_value(row.config).unwrap_or_default();
    Ok((settings.clamped(), tool_settings::decrypt_secrets_with(key, row.secrets_encrypted.as_deref())))
}

pub fn server_key(variable: &str) -> Option<String> {
    std::env::var(variable).ok()
}

pub async fn ready_makers(conn: &mut PgConnection) -> Vec<Maker> {
    let (settings, secrets) = settings(conn).await;
    makers(&settings, &secrets, server_key)
}

/// `makers` with `model` first, when a plan has one of its own and there's a key for it.
pub async fn with_first(conn: &mut PgConnection, makers: Vec<Maker>, model: Option<&str>) -> Vec<Maker> {
    let Some(model) = model.filter(|model| makers.first().is_some_and(|maker| maker.model != *model)) else { return makers };
    let (settings, secrets) = settings(conn).await;
    let found = maker::makers(&ImageSettings { model: model.to_string(), ..settings }, &secrets, server_key);
    match found.into_iter().next().filter(|maker| maker.model == model) {
        Some(first) => std::iter::once(first).chain(makers.into_iter().filter(|maker| maker.model != model)).collect(),
        None => makers,
    }
}

pub async fn is_ready(conn: &mut PgConnection) -> bool {
    !ready_makers(conn).await.is_empty()
}

/// A shape Sora asked for, or a square when it isn't one the model takes.
pub fn aspect_ratio(asked: Option<&str>) -> &'static str {
    let asked = asked.map(str::trim).unwrap_or_default();
    ASPECT_RATIOS.iter().find(|r| **r == asked).copied().unwrap_or("1:1")
}

pub fn sides_of(shape: &str) -> (u32, u32) {
    let side = |words: &str| words.parse::<u32>().ok().filter(|side| *side > 0);
    shape.split_once(':').and_then(|(across, down)| Some((side(across)?, side(down)?))).unwrap_or((1, 1))
}

/// Maps requested `format` (`"jpeg"` | `"png"`) to its MIME type, defaulting to `image/jpeg`.
pub fn output_mime(format: Option<&str>) -> &'static str {
    match format.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("png" | "image/png") => "image/png",
        _ => OUTPUT_MIME,
    }
}

/// Resolves requested `image_size` (`"1K"` | `"2K"`), falling back to admin setting when omitted.
pub fn image_size<'a>(asked: Option<&str>, fallback: &'a str) -> &'a str {
    match asked.map(str::trim) {
        Some(s) if TOOL_IMAGE_SIZES.contains(&s) => TOOL_IMAGE_SIZES.iter().copied().find(|v| *v == s).unwrap_or(fallback),
        _ => fallback,
    }
}

/// The Interactions API request with explicit image size, output MIME type, and 0..=4 reference images.
pub fn interaction_body_with_options(
    model: &str,
    prompt: &str,
    aspect: &str,
    size: &str,
    mime: &str,
    sources: &[(&str, &[u8])],
) -> Value {
    let input = if sources.is_empty() {
        json!(prompt)
    } else {
        let mut parts = vec![json!({"type": "text", "text": prompt})];
        for (src_mime, bytes) in sources.iter().take(MOST_SOURCES) {
            parts.push(json!({"type": "image", "mime_type": src_mime, "data": BASE64.encode(bytes)}));
        }
        Value::Array(parts)
    };
    json!({
        "model": model,
        "input": input,
        "response_format": {"type": "image", "aspect_ratio": aspect, "image_size": size, "mime_type": mime}
    })
}

/// The Interactions API request: a prompt, or a prompt with the image to change.
pub fn interaction_body(settings: &ImageSettings, prompt: &str, aspect: &str, source: Option<(&str, &[u8])>) -> Value {
    let list: Vec<(&str, &[u8])> = source.into_iter().collect();
    interaction_body_with_options(&settings.model, prompt, aspect, &settings.image_size, OUTPUT_MIME, &list)
}

/// What went wrong, for the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageErrorCode {
    /// The key is missing, wrong or not allowed this model.
    Key,
    Quota,
    /// The request was refused (content policy, a bad prompt or image).
    Refused,
    /// The answer held no image.
    NoImage,
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImageError {
    pub code: ImageErrorCode,
    pub detail: String,
}

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let what = match self.code {
            ImageErrorCode::Key => "the picture service refused the key",
            ImageErrorCode::Quota => "the picture service's limit was reached; try again later",
            ImageErrorCode::Refused => "the picture service refused the request",
            ImageErrorCode::NoImage => "the picture service answered without a picture",
            ImageErrorCode::Other => "the picture service couldn't make the picture",
        };
        if self.detail.is_empty() {
            write!(f, "{what}")
        } else {
            write!(f, "{what}: {}", self.detail)
        }
    }
}

/// `bytes` as base64, the way a tool hands an image to the model.
pub fn to_base64(bytes: &[u8]) -> String {
    BASE64.encode(bytes)
}

fn decode(data: &str) -> Option<Vec<u8>> {
    BASE64.decode(data.trim()).ok().filter(|bytes| !bytes.is_empty())
}

/// The first image in an answer, as (MIME type, bytes): its `output_image`, or an image block of a
/// step. Without one, the model's own words say why.
pub fn image_from(answer: &Value) -> Result<(String, Vec<u8>), ImageError> {
    let mime = |v: &Value| v.get("mime_type").and_then(Value::as_str).unwrap_or(OUTPUT_MIME).to_string();
    match answer.get("output_image") {
        Some(Value::String(data)) => {
            if let Some(bytes) = decode(data) {
                return Ok((OUTPUT_MIME.to_string(), bytes));
            }
        }
        Some(image @ Value::Object(_)) => {
            if let Some(bytes) = image.get("data").and_then(Value::as_str).and_then(decode) {
                return Ok((mime(image), bytes));
            }
        }
        _ => {}
    }
    let blocks: Vec<&Value> =
        answer.get("steps").and_then(Value::as_array).into_iter().flatten().filter_map(|s| s.get("content")?.as_array()).flatten().collect();
    if let Some((block, bytes)) = blocks
        .iter()
        .filter(|b| b.get("type").and_then(Value::as_str) == Some("image"))
        .find_map(|b| b.get("data").and_then(Value::as_str).and_then(decode).map(|bytes| (*b, bytes)))
    {
        return Ok((mime(block), bytes));
    }
    let said: Vec<&str> = blocks.iter().filter(|b| b.get("type").and_then(Value::as_str) == Some("text")).filter_map(|b| b.get("text")?.as_str()).collect();
    Err(ImageError { code: ImageErrorCode::NoImage, detail: said.join(" ").trim().to_string() })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cost {
    pub output_tokens: i64,
    pub usd: f64,
}

struct Price {
    model: &'static str,
    size: &'static str,
    output_tokens: i64,
    usd: f64,
}

const fn price(model: &'static str, size: &'static str, output_tokens: i64, usd: f64) -> Price {
    Price { model, size, output_tokens, usd }
}

const PRICES: &[Price] = &[
    price(MUSE, "1K", 0, 0.01),
    price(MUSE, "2K", 0, 0.01),
    price(MUSE, "4K", 0, 0.01),
    price("gemini-nano-banana-2.1", "1K", 1120, 0.0336),
    price("gemini-nano-banana-2.1", "2K", 1680, 0.0504),
    price("gemini-nano-banana-2.1", "4K", 3780, 0.113),
    price("gemini-3.1-flash-lite-image", "1K", 1120, 0.0336),
    price("gemini-3.1-flash-image", "1K", 1120, 0.067),
    price("gemini-3.1-flash-image", "2K", 1680, 0.101),
    price("gemini-3.1-flash-image", "4K", 2520, 0.151),
    price("gemini-3-pro-image", "1K", 1120, 0.134),
    price("gemini-3-pro-image", "2K", 1680, 0.134),
    price("gemini-3-pro-image", "4K", 2000, 0.24),
];

/// What an image of `model` at `size` costs; a model the list doesn't know is priced at the
/// dearest, so it's never counted as free.
pub fn cost(model: &str, size: &str) -> Cost {
    let model = model.strip_prefix("google/").unwrap_or(model);
    if let Some(listed) = PRICES.iter().find(|price| price.model == model && price.size == size) {
        return Cost { output_tokens: listed.output_tokens, usd: listed.usd };
    }
    let dearest = PRICES.iter().map(|price| price.usd).fold(0.0, f64::max);
    Cost { output_tokens: 2520, usd: dearest }
}

/// Where requests go: `GEMINI_BASE_URL`, else Google.
pub fn base_url() -> String {
    std::env::var(ENV_BASE_URL).ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| BASE_URL.to_string())
}

fn failure(status: u16, body: &str) -> ImageError {
    let detail = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| v.pointer("/error/message").and_then(Value::as_str).map(str::to_string))
        .unwrap_or_else(|| body.chars().take(300).collect());
    let code = match status {
        401 | 403 => ImageErrorCode::Key,
        429 => ImageErrorCode::Quota,
        400 | 422 => ImageErrorCode::Refused,
        _ => ImageErrorCode::Other,
    };
    ImageError { code, detail }
}

fn shared_http_client() -> &'static reqwest::Client {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(TIMEOUT_SECS))
            .build()
            .expect("image reqwest client")
    })
}

/// Sends `body` to the Interactions API at `base_url` and returns the image it made.
pub async fn generate_at(base_url: &str, key: &str, body: &Value) -> Result<(String, Vec<u8>), ImageError> {
    let other = |e: reqwest::Error| ImageError { code: ImageErrorCode::Other, detail: e.to_string() };
    let client = shared_http_client();
    let response = client
        .post(format!("{}/v1beta/interactions", base_url.trim_end_matches('/')))
        .header("x-goog-api-key", key)
        .json(body)
        .send()
        .await
        .map_err(other)?;
    let status = response.status().as_u16();
    let text = response.text().await.map_err(other)?;
    if !(200..300).contains(&status) {
        return Err(failure(status, &text));
    }
    let answer: Value = serde_json::from_str(&text).map_err(|e| ImageError { code: ImageErrorCode::Other, detail: e.to_string() })?;
    image_from(&answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::HashMap;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn a_prompt_asks_for_one_image_of_the_chosen_shape_and_size() {
        let settings = ImageSettings { model: GOOGLE_MODEL.into(), ..ImageSettings::default() };
        let body = interaction_body(&settings, "Roti sobek on a wooden table, morning light", "4:5", None);
        assert_eq!(body["model"], GOOGLE_MODEL);
        assert_eq!(body["input"], "Roti sobek on a wooden table, morning light");
        assert_eq!(body["response_format"], json!({"type": "image", "aspect_ratio": "4:5", "image_size": "1K", "mime_type": "image/jpeg"}));
    }

    #[test]
    fn an_edit_sends_the_source_image_with_the_instruction() {
        let body = interaction_body(&ImageSettings::default(), "Make the background plain cream", "1:1", Some(("image/png", b"png-bytes".as_slice())));
        assert_eq!(
            body["input"],
            json!([
                {"type": "text", "text": "Make the background plain cream"},
                {"type": "image", "mime_type": "image/png", "data": "cG5nLWJ5dGVz"}
            ])
        );
    }

    #[test]
    fn only_known_shapes_and_sizes_are_asked_for() {
        assert_eq!(aspect_ratio(Some("16:9")), "16:9");
        assert_eq!(aspect_ratio(Some("7:3")), "1:1", "an unknown shape falls back to a square");
        assert_eq!(aspect_ratio(None), "1:1");
        assert_eq!((sides_of("16:9"), sides_of("4:5"), sides_of("0:3"), sides_of("wide")), ((16, 9), (4, 5), (1, 1), (1, 1)));
        let odd: ImageSettings = serde_json::from_value(json!({"model": "  ", "image_size": "9K"})).unwrap();
        let odd = odd.clamped();
        assert_eq!((odd.model.as_str(), odd.image_size.as_str()), (DEFAULT_MODEL, "1K"));
    }

    #[test]
    fn the_image_is_found_in_either_shape_of_answer() {
        let short = json!({"output_image": {"mime_type": "image/png", "data": "aGk="}});
        assert_eq!(image_from(&short).unwrap(), ("image/png".to_string(), b"hi".to_vec()));
        let bare = json!({"output_image": "aGk="});
        assert_eq!(image_from(&bare).unwrap(), ("image/jpeg".to_string(), b"hi".to_vec()), "a bare image is the jpeg asked for");
        let steps = json!({"steps": [
            {"type": "thought", "content": [{"type": "text", "text": "…"}]},
            {"type": "model_output", "content": [{"type": "text", "text": "Here it is"}, {"type": "image", "mime_type": "image/jpeg", "data": "aGk="}]}
        ]});
        assert_eq!(image_from(&steps).unwrap(), ("image/jpeg".to_string(), b"hi".to_vec()));
        let words = json!({"steps": [{"type": "model_output", "content": [{"type": "text", "text": "I can't make that."}]}]});
        assert_eq!(image_from(&words).unwrap_err().code, ImageErrorCode::NoImage);
        assert!(image_from(&words).unwrap_err().to_string().contains("I can't make that."), "the model's own words say why");
    }

    #[test]
    fn an_image_costs_what_its_model_and_size_cost() {
        assert_eq!(cost(GOOGLE_MODEL, "1K"), Cost { output_tokens: 1120, usd: 0.0336 });
        assert_eq!(cost(GOOGLE_MODEL, "2K"), Cost { output_tokens: 1680, usd: 0.0504 });
        assert_eq!(cost(NANO_BANANA, "2K"), cost(GOOGLE_MODEL, "2K"));
        assert_eq!((cost(MUSE, "1K").usd, cost(MUSE, "2K").usd), (0.01, 0.01));
        assert_eq!(cost("gemini-3-pro-image", "1K").usd, 0.134);
        assert!(cost("some-new-model", "1K").usd >= 0.134, "an unknown model is priced at the dearest, never as free");
    }

    #[test]
    fn an_empty_key_is_no_key() {
        let blank = HashMap::from([(SECRET_NAME.to_string(), "  ".to_string())]);
        assert!(makers(&ImageSettings::default(), &blank, |_| Some(" ".to_string())).is_empty());
    }

    #[tokio::test]
    async fn a_generated_image_comes_back_as_bytes() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1beta/interactions"))
            .and(header("x-goog-api-key", "k"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"output_image": {"mime_type": "image/jpeg", "data": "aGk="}})))
            .mount(&server)
            .await;
        let body = interaction_body(&ImageSettings::default(), "a cup of kopi", "1:1", None);
        assert_eq!(generate_at(&server.uri(), "k", &body).await.unwrap(), ("image/jpeg".to_string(), b"hi".to_vec()));
    }

    #[tokio::test]
    async fn a_refusal_says_whether_it_was_the_key_the_quota_or_the_request() {
        for (status, code) in [(401, ImageErrorCode::Key), (403, ImageErrorCode::Key), (429, ImageErrorCode::Quota), (400, ImageErrorCode::Refused), (503, ImageErrorCode::Other)] {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .respond_with(ResponseTemplate::new(status).set_body_json(json!({"error": {"message": "nope from google"}})))
                .mount(&server)
                .await;
            let err = generate_at(&server.uri(), "k", &json!({})).await.unwrap_err();
            assert_eq!(err.code, code, "{status}");
            assert!(err.to_string().contains("nope from google"), "{err}");
        }
    }

    #[test]
    fn output_mime_image_size_and_interaction_body_with_options_support_multi_source_and_format() {
        assert_eq!(output_mime(None), "image/jpeg");
        assert_eq!(output_mime(Some("jpeg")), "image/jpeg");
        assert_eq!(output_mime(Some("PNG")), "image/png");
        assert_eq!(output_mime(Some("image/png")), "image/png");

        assert_eq!(image_size(None, "1K"), "1K");
        assert_eq!(image_size(Some("2K"), "1K"), "2K");
        assert_eq!(image_size(Some("4K"), "1K"), "1K");

        let src1 = b"img1".as_slice();
        let src2 = b"img2".as_slice();
        let src3 = b"img3".as_slice();
        let src4 = b"img4".as_slice();
        let src5 = b"img5".as_slice();
        let body = interaction_body_with_options(
            GOOGLE_MODEL,
            "Combine references",
            "16:9",
            "2K",
            "image/png",
            &[("image/png", src1), ("image/jpeg", src2), ("image/png", src3), ("image/jpeg", src4), ("image/png", src5)],
        );
        assert_eq!(
            body["response_format"],
            json!({
                "type": "image",
                "aspect_ratio": "16:9",
                "image_size": "2K",
                "mime_type": "image/png",
            })
        );
        let parts = body["input"].as_array().unwrap();
        assert_eq!(parts.len(), 5, "1 text + up to 4 reference images");
        assert_eq!(parts[0], json!({"type": "text", "text": "Combine references"}));
        assert_eq!(parts[1]["mime_type"], "image/png");
        assert_eq!(parts[4]["mime_type"], "image/jpeg");
    }
}

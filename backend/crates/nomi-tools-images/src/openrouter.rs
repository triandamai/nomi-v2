use serde::Deserialize;
use serde_json::{json, Value};

use crate::{to_base64, ImageError, ImageErrorCode, Wish, MOST_SOURCES, OUTPUT_MIME};

pub const BASE_URL: &str = "https://openrouter.ai/api/v1";

#[derive(Deserialize, Default)]
#[serde(default)]
struct Answer {
    data: Vec<Picture>,
    usage: Option<Usage>,
    error: Option<Failure>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Picture {
    b64_json: String,
    media_type: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    cost: Option<f64>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Failure {
    code: Value,
    message: String,
    metadata: Value,
}

pub(crate) fn body(model: &str, wish: &Wish<'_>) -> Value {
    let mut body = json!({
        "model": model,
        "prompt": wish.prompt,
        "n": 1,
        "aspect_ratio": wish.aspect,
        "resolution": wish.size,
        "output_format": wish.mime.trim_start_matches("image/"),
        "provider": {"data_collection": "deny"}
    });
    if !wish.sources.is_empty() {
        let sources = wish.sources.iter().take(MOST_SOURCES);
        body["input_references"] = sources.map(|(mime, bytes)| json!({"type": "image_url", "image_url": {"url": format!("data:{mime};base64,{}", to_base64(bytes))}})).collect();
    }
    body
}

pub(crate) fn picture_from(status: u16, text: &str) -> Result<(String, Vec<u8>, Option<f64>), ImageError> {
    let answer = serde_json::from_str::<Answer>(text);
    if let Ok(Answer { error: Some(failure), .. }) = answer {
        let status = failure.code.as_u64().and_then(|code| u16::try_from(code).ok()).unwrap_or(status);
        return Err(ImageError { code: reason(status, &failure.metadata), detail: failure.message });
    }
    if !(200..300).contains(&status) {
        return Err(ImageError { code: reason(status, &Value::Null), detail: format!("status {status}") });
    }
    let answer = answer.map_err(|e| ImageError { code: ImageErrorCode::Other, detail: e.to_string() })?;
    let nothing = ImageError { code: ImageErrorCode::NoImage, detail: String::new() };
    let picture = answer.data.into_iter().next().ok_or(nothing.clone())?;
    let bytes = crate::decode(&picture.b64_json).ok_or(nothing)?;
    Ok((picture.media_type.unwrap_or_else(|| OUTPUT_MIME.to_string()), bytes, answer.usage.and_then(|usage| usage.cost)))
}

fn reason(status: u16, metadata: &Value) -> ImageErrorCode {
    match status {
        401 => ImageErrorCode::Key,
        402 | 429 => ImageErrorCode::Quota,
        403 if metadata.get("limit_source").is_some() => ImageErrorCode::Quota,
        400 | 403 | 422 => ImageErrorCode::Refused,
        _ => ImageErrorCode::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MUSE;

    fn wish<'a>(sources: &'a [(&'a str, &'a [u8])]) -> Wish<'a> {
        Wish { prompt: "Roti sobek on a wooden table, morning light", aspect: "4:5", size: "1K", mime: "image/jpeg", sources }
    }

    #[test]
    fn a_prompt_asks_for_one_picture_and_never_for_training() {
        assert_eq!(
            body(MUSE, &wish(&[])),
            json!({
                "model": "meta/muse-image-2",
                "prompt": "Roti sobek on a wooden table, morning light",
                "n": 1,
                "aspect_ratio": "4:5",
                "resolution": "1K",
                "output_format": "jpeg",
                "provider": {"data_collection": "deny"}
            })
        );
        assert_eq!(body(MUSE, &Wish { mime: "image/png", ..wish(&[]) })["output_format"], "png");
    }

    #[test]
    fn a_change_sends_the_pictures_it_starts_from() {
        let one: (&str, &[u8]) = ("image/png", b"png-bytes");
        assert_eq!(body(MUSE, &wish(&[one]))["input_references"], json!([{"type": "image_url", "image_url": {"url": "data:image/png;base64,cG5nLWJ5dGVz"}}]));
        assert_eq!(body(MUSE, &wish(&[one; 6]))["input_references"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn the_picture_comes_with_its_kind_and_its_real_price() {
        let answer = json!({"created": 1, "data": [{"b64_json": "aGk=", "media_type": "image/webp"}], "usage": {"cost": 0.0123}}).to_string();
        assert_eq!(picture_from(200, &answer).unwrap(), ("image/webp".into(), b"hi".to_vec(), Some(0.0123)));
        let bare = json!({"data": [{"b64_json": "aGk="}]}).to_string();
        assert_eq!(picture_from(200, &bare).unwrap(), ("image/jpeg".into(), b"hi".to_vec(), None));
        assert_eq!(picture_from(200, r#"{"data": []}"#).unwrap_err().code, ImageErrorCode::NoImage);
        let unpriced = json!({"data": [{"b64_json": "aGk=", "media_type": null}], "usage": null, "error": null}).to_string();
        assert_eq!(picture_from(200, &unpriced).unwrap().1, b"hi", "a paid picture isn't thrown away for a missing price");
        assert_eq!(picture_from(200, "<html>").unwrap_err().code, ImageErrorCode::Other);
        assert_eq!(picture_from(403, "blocked").unwrap_err().code, ImageErrorCode::Refused);
    }

    #[test]
    fn a_failure_says_whether_it_was_the_key_the_credit_or_the_request() {
        let said = |code: u16, metadata: Value| json!({"error": {"code": code, "message": "nope", "metadata": metadata}}).to_string();
        for (status, metadata, code) in [
            (401, json!({}), ImageErrorCode::Key),
            (402, json!({}), ImageErrorCode::Quota),
            (429, json!({}), ImageErrorCode::Quota),
            (403, json!({"reasons": ["violence"]}), ImageErrorCode::Refused),
            (403, json!({"limit_source": "openrouter_guardrail_budget"}), ImageErrorCode::Quota),
            (400, json!({}), ImageErrorCode::Refused),
            (502, json!({}), ImageErrorCode::Other),
        ] {
            let error = picture_from(status, &said(status, metadata.clone())).unwrap_err();
            assert_eq!((error.code, error.detail.as_str()), (code, "nope"), "{status} {metadata}");
            assert_eq!(picture_from(200, &said(status, metadata)).unwrap_err().code, code, "a failure can come back as a 200");
        }
    }
}

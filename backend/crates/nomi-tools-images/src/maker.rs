use std::collections::HashMap;

use serde::Serialize;

use crate::{base_url, cost, generate_at, interaction_body_with_options, openrouter, shared_http_client, Cost, ImageError, ImageErrorCode, ImageSettings};
use crate::{ENV_API_KEY, GOOGLE_MODEL, MUSE, NANO_BANANA, OPENROUTER_SECRET_NAME, SECRET_NAME};

pub const OPENROUTER_ENV_API_KEY: &str = "OPENROUTER_API_KEY";
const CHOSEN_AND_SPARE: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Google,
    OpenRouter,
}

impl Service {
    fn of(model: &str) -> Self {
        if model.contains('/') {
            Self::OpenRouter
        } else {
            Self::Google
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::OpenRouter => "openrouter",
        }
    }

    fn saved_key(self, secrets: &HashMap<String, String>) -> Option<String> {
        let name = match self {
            Self::Google => SECRET_NAME,
            Self::OpenRouter => OPENROUTER_SECRET_NAME,
        };
        secrets.get(name).and_then(|key| filled(key))
    }

    fn server_key(self, env: impl Fn(&str) -> Option<String>) -> Option<String> {
        let variable = match self {
            Self::Google => ENV_API_KEY,
            Self::OpenRouter => OPENROUTER_ENV_API_KEY,
        };
        env(variable).and_then(|key| filled(&key))
    }

    fn base_url(self) -> String {
        match self {
            Self::Google => base_url(),
            Self::OpenRouter => openrouter::BASE_URL.to_string(),
        }
    }
}

fn filled(key: &str) -> Option<String> {
    Some(key.trim().to_string()).filter(|key| !key.is_empty())
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum KeySource {
    Saved,
    Env,
    Missing,
}

pub struct Wish<'a> {
    pub prompt: &'a str,
    pub aspect: &'a str,
    pub size: &'a str,
    pub mime: &'a str,
    pub sources: &'a [(&'a str, &'a [u8])],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub mime: String,
    pub bytes: Vec<u8>,
    pub cost: Cost,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Maker {
    pub model: String,
    pub base_url: String,
    pub key: String,
}

impl Maker {
    pub fn service(&self) -> Service {
        Service::of(&self.model)
    }

    pub async fn make(&self, wish: &Wish<'_>) -> Result<Made, ImageError> {
        let listed = cost(&self.model, wish.size);
        match self.service() {
            Service::Google => {
                let body = interaction_body_with_options(&self.model, wish.prompt, wish.aspect, wish.size, wish.mime, wish.sources);
                let (mime, bytes) = generate_at(&self.base_url, &self.key, &body).await?;
                Ok(Made { mime, bytes, cost: listed })
            }
            Service::OpenRouter => {
                let lost = |e: reqwest::Error| ImageError { code: ImageErrorCode::Other, detail: e.without_url().to_string() };
                let url = format!("{}/images", self.base_url.trim_end_matches('/'));
                let response = shared_http_client().post(url).bearer_auth(&self.key).json(&openrouter::body(&self.model, wish)).send().await.map_err(lost)?;
                let status = response.status().as_u16();
                let (mime, bytes, usd) = openrouter::picture_from(status, &response.text().await.map_err(lost)?)?;
                Ok(Made { mime, bytes, cost: Cost { usd: usd.unwrap_or(listed.usd), ..listed } })
            }
        }
    }
}

pub fn makers(settings: &ImageSettings, secrets: &HashMap<String, String>, env: impl Fn(&str) -> Option<String>) -> Vec<Maker> {
    let mut found: Vec<Maker> = Vec::new();
    for model in [settings.model.as_str(), MUSE, GOOGLE_MODEL, NANO_BANANA] {
        let service = Service::of(model);
        if found.iter().any(|maker| maker.model == model) {
            continue;
        }
        if let Some(key) = service.saved_key(secrets).or_else(|| service.server_key(&env)) {
            found.push(Maker { model: model.to_string(), base_url: service.base_url(), key });
        }
    }
    found.truncate(CHOSEN_AND_SPARE);
    found
}

pub fn key_source(secrets: &HashMap<String, String>, env: impl Fn(&str) -> Option<String>) -> KeySource {
    match (Service::OpenRouter.saved_key(secrets), Service::OpenRouter.server_key(env)) {
        (Some(_), _) => KeySource::Saved,
        (None, Some(_)) => KeySource::Env,
        (None, None) => KeySource::Missing,
    }
}

pub async fn make<'m>(makers: &'m [Maker], wish: &Wish<'_>) -> Result<(&'m Maker, Made), ImageError> {
    let mut why: Option<ImageError> = None;
    for maker in makers {
        match maker.make(wish).await {
            Ok(made) => return Ok((maker, made)),
            Err(e) => {
                tracing::warn!(model = %maker.model, error = %e, "a picture couldn't be made");
                if why.as_ref().is_none_or(|first| first.code == ImageErrorCode::Key) {
                    why = Some(e);
                }
            }
        }
    }
    Err(why.unwrap_or(ImageError { code: ImageErrorCode::Key, detail: String::new() }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    const WISH: Wish<'static> = Wish { prompt: "a cup of kopi", aspect: "1:1", size: "1K", mime: "image/jpeg", sources: &[] };

    fn with(keys: &[&str], model: &str) -> Vec<String> {
        let secrets = keys.iter().map(|name| (name.to_string(), format!("{name}-value"))).collect();
        let settings = ImageSettings { model: model.into(), ..ImageSettings::default() };
        makers(&settings, &secrets, |_| None).into_iter().map(|maker| maker.model).collect()
    }

    #[test]
    fn the_chosen_model_comes_first_and_one_spare_stands_by() {
        assert_eq!(ImageSettings::default().model, MUSE);
        assert_eq!(with(&[OPENROUTER_SECRET_NAME], MUSE), [MUSE, NANO_BANANA], "one key is enough for both");
        assert_eq!(with(&[OPENROUTER_SECRET_NAME], NANO_BANANA), [NANO_BANANA, MUSE]);
        assert_eq!(with(&[OPENROUTER_SECRET_NAME, SECRET_NAME], MUSE), [MUSE, GOOGLE_MODEL], "Google's own key makes the spare independent");
        assert_eq!(with(&[SECRET_NAME], MUSE), [GOOGLE_MODEL], "a server that only has Google's key still makes pictures");
        assert_eq!(with(&[SECRET_NAME], "gemini-3-pro-image"), ["gemini-3-pro-image", GOOGLE_MODEL]);
        assert!(with(&[], MUSE).is_empty());
    }

    #[test]
    fn the_servers_own_keys_count_too() {
        let env = |name: &str| (name == "OPENROUTER_API_KEY").then(|| " from-the-server ".to_string());
        let found = makers(&ImageSettings::default(), &HashMap::new(), env);
        assert_eq!((found[0].key.as_str(), found[0].base_url.as_str()), ("from-the-server", openrouter::BASE_URL));
        let saved = HashMap::from([(OPENROUTER_SECRET_NAME.to_string(), "saved".to_string())]);
        assert_eq!(makers(&ImageSettings::default(), &saved, env)[0].key, "saved", "a key saved in Admin takes its place");
        assert_eq!([key_source(&saved, env), key_source(&HashMap::new(), env), key_source(&HashMap::new(), |_| None)], [KeySource::Saved, KeySource::Env, KeySource::Missing]);
    }

    async fn answering(route: &str, key: (&'static str, &'static str), answer: ResponseTemplate) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("POST")).and(path(route)).and(header(key.0, key.1)).respond_with(answer).mount(&server).await;
        server
    }

    fn maker(server: &MockServer, model: &str) -> Maker {
        Maker { model: model.into(), base_url: server.uri(), key: "k".into() }
    }

    #[tokio::test]
    async fn each_service_is_asked_in_its_own_way() {
        let muse = answering("/images", ("authorization", "Bearer k"), ResponseTemplate::new(200).set_body_json(json!({"data": [{"b64_json": "aGk=", "media_type": "image/jpeg"}], "usage": {"cost": 0.01}}))).await;
        let made = maker(&muse, MUSE).make(&WISH).await.unwrap();
        assert_eq!((made.bytes.as_slice(), made.cost.usd, maker(&muse, MUSE).service()), (b"hi".as_slice(), 0.01, Service::OpenRouter));
        let google = answering("/v1beta/interactions", ("x-goog-api-key", "k"), ResponseTemplate::new(200).set_body_json(json!({"output_image": "aGk="}))).await;
        let made = maker(&google, GOOGLE_MODEL).make(&WISH).await.unwrap();
        assert_eq!((made.bytes.as_slice(), made.cost.usd, maker(&google, GOOGLE_MODEL).service()), (b"hi".as_slice(), 0.0336, Service::Google));
    }

    #[tokio::test]
    async fn the_spare_steps_in_when_the_chosen_one_fails() {
        let broken = answering("/images", ("authorization", "Bearer k"), ResponseTemplate::new(502).set_body_json(json!({"error": {"code": 502, "message": "muse is down"}}))).await;
        let google = answering("/v1beta/interactions", ("x-goog-api-key", "k"), ResponseTemplate::new(200).set_body_json(json!({"output_image": "aGk="}))).await;
        let both = [maker(&broken, MUSE), maker(&google, GOOGLE_MODEL)];
        assert_eq!(make(&both, &WISH).await.unwrap().0.model, GOOGLE_MODEL, "the bill names the one that made it");
        let neither = [maker(&broken, MUSE), maker(&broken, NANO_BANANA)];
        assert!(make(&neither, &WISH).await.unwrap_err().to_string().contains("muse is down"));
        assert_eq!(make(&[], &WISH).await.unwrap_err().code, ImageErrorCode::Key, "no key at all");
        let locked = answering("/images", ("authorization", "Bearer k"), ResponseTemplate::new(401).set_body_json(json!({"error": {"code": 401, "message": "wrong key"}}))).await;
        for order in [[&locked, &broken], [&broken, &locked]] {
            let makers = order.map(|server| maker(server, MUSE));
            assert_eq!(make(&makers, &WISH).await.unwrap_err().code, ImageErrorCode::Other, "one wrong key doesn't end it while the other may recover");
        }
    }

    #[tokio::test]
    async fn a_price_the_service_leaves_out_comes_from_the_list() {
        let silent = answering("/images", ("authorization", "Bearer k"), ResponseTemplate::new(200).set_body_json(json!({"data": [{"b64_json": "aGk="}]}))).await;
        assert_eq!(maker(&silent, MUSE).make(&WISH).await.unwrap().cost.usd, 0.01);
        assert_eq!(maker(&silent, NANO_BANANA).make(&WISH).await.unwrap().cost.usd, 0.0336);
    }
}

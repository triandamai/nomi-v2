use std::time::Duration;

use serde::{Deserialize, Serialize};

const VERIFY_URL: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";
const VERIFY_TIMEOUT: Duration = Duration::from_secs(5);

pub fn secret_key() -> Option<String> {
    std::env::var("TURNSTILE_SECRET_KEY")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

#[derive(Serialize)]
struct VerifyRequest<'a> {
    secret: &'a str,
    response: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    remoteip: Option<&'a str>,
}

#[derive(Deserialize)]
struct VerifyResponse {
    success: bool,
}

pub async fn verify(client: &reqwest::Client, token: &str, remote_ip: Option<&str>) -> Result<bool, reqwest::Error> {
    let Some(secret) = secret_key() else {
        return Ok(true);
    };
    verify_with(client, VERIFY_URL, &secret, token, remote_ip).await
}

pub async fn verify_with(
    client: &reqwest::Client,
    url: &str,
    secret: &str,
    token: &str,
    remote_ip: Option<&str>,
) -> Result<bool, reqwest::Error> {
    let token = token.trim();
    if token.is_empty() {
        return Ok(false);
    }
    let body = VerifyRequest {
        secret,
        response: token,
        remoteip: remote_ip.map(str::trim).filter(|ip| !ip.is_empty()),
    };
    let response = client.post(url).timeout(VERIFY_TIMEOUT).json(&body).send().await?;
    if !response.status().is_success() {
        return Ok(false);
    }
    let parsed: VerifyResponse = response.json().await?;
    Ok(parsed.success)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn empty_token_is_rejected_without_network_call() {
        let client = reqwest::Client::new();
        let ok = verify_with(&client, "http://127.0.0.1:1/never-called", "secret", "  ", None).await.unwrap();
        assert!(!ok);
    }

    #[tokio::test]
    async fn verifies_turnstile_response_status() {
        let server = MockServer::start().await;
        let url = format!("{}/siteverify", server.uri());
        let client = reqwest::Client::builder().no_proxy().build().unwrap();

        Mock::given(method("POST"))
            .and(path("/siteverify"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({ "success": true })))
            .expect(1)
            .mount(&server)
            .await;

        assert!(verify_with(&client, &url, "secret", "good-token", Some("203.0.113.5")).await.unwrap());

        server.reset().await;
        Mock::given(method("POST"))
            .and(path("/siteverify"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({ "success": false })))
            .expect(1)
            .mount(&server)
            .await;

        assert!(!verify_with(&client, &url, "secret", "bad-token", None).await.unwrap());
    }
}

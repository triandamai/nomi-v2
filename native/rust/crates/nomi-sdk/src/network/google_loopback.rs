//! Desktop native Google Sign-In over a localhost loopback HTTP callback with PKCE (`S256`).
//!
//! Rust owns the entire protocol: ephemeral `127.0.0.1:0` listener, PKCE code verifier/challenge,
//! CSRF state, OIDC nonce, Google token exchange, and Nomi backend ID-token sign-in. The Kotlin
//! desktop host only opens `auth_url()` in the user's system browser.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine as _;
use ring::digest;
use serde::Deserialize;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use url::Url;

use super::auth::{hex_encode, prepare_google_sign_in, random_bytes, Auth, SignedInUser};
use super::http;
use crate::error::NomiError;

const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const CALLBACK_PATH: &str = "/callback";
const FLOW_TIMEOUT: Duration = Duration::from_secs(180);
const MAX_REQUEST_BYTES: usize = 16 * 1024;

const SUCCESS_HTML: &str =
    "<!doctype html><html><head><meta charset=\"utf-8\"><title>Nomi</title></head>\
<body style=\"font-family:system-ui,sans-serif;text-align:center;padding:48px 24px;\">\
<h2>Signed in to Nomi</h2><p>You can close this tab and return to Nomi.</p>\
</body></html>";

const ERROR_HTML: &str =
    "<!doctype html><html><head><meta charset=\"utf-8\"><title>Nomi</title></head>\
<body style=\"font-family:system-ui,sans-serif;text-align:center;padding:48px 24px;\">\
<h2>Google sign-in didn't finish</h2><p>You can close this tab and try again in Nomi.</p>\
</body></html>";

#[derive(Deserialize)]
struct GoogleTokenResponse {
    id_token: Option<String>,
}

struct PendingFlow {
    listener: TcpListener,
    redirect_uri: String,
    client_id: String,
    client_secret: Option<String>,
    code_verifier: String,
    expected_state: String,
    raw_nonce: String,
    token_url: String,
    cancel_rx: oneshot::Receiver<()>,
}

/// An in-flight desktop Google Sign-In flow listening on a localhost loopback port.
#[derive(uniffi::Object)]
pub struct DesktopGoogleAuthFlow {
    runtime: Handle,
    auth: Arc<Auth>,
    auth_url: String,
    pending: Mutex<Option<PendingFlow>>,
    cancel_tx: Mutex<Option<oneshot::Sender<()>>>,
}

impl DesktopGoogleAuthFlow {
    pub(crate) async fn start(
        runtime: Handle,
        auth: Arc<Auth>,
        client_id: String,
        client_secret: Option<String>,
    ) -> Result<Arc<Self>, NomiError> {
        Self::start_with_endpoints(
            runtime,
            auth,
            client_id,
            client_secret,
            GOOGLE_AUTH_URL.to_owned(),
            GOOGLE_TOKEN_URL.to_owned(),
        )
        .await
    }

    pub(crate) async fn start_with_endpoints(
        runtime: Handle,
        auth: Arc<Auth>,
        client_id: String,
        client_secret: Option<String>,
        google_auth_url: String,
        google_token_url: String,
    ) -> Result<Arc<Self>, NomiError> {
        let client_id = client_id.trim().to_owned();
        if client_id.is_empty() {
            return Err(NomiError::InvalidArgument {
                reason: "Google desktop client_id is empty".into(),
            });
        }
        let client_secret = client_secret
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(|e| NomiError::Internal {
                reason: format!("couldn't bind local sign-in port: {e}"),
            })?;
        let port = listener
            .local_addr()
            .map_err(|e| NomiError::Internal {
                reason: format!("couldn't read local sign-in port: {e}"),
            })?
            .port();
        let redirect_uri = format!("http://127.0.0.1:{port}{CALLBACK_PATH}");

        let verifier_bytes = random_bytes::<32>()?;
        let code_verifier = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(verifier_bytes);
        let challenge_digest = digest::digest(&digest::SHA256, code_verifier.as_bytes());
        let code_challenge =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(challenge_digest.as_ref());

        let state_bytes = random_bytes::<24>()?;
        let expected_state = hex_encode(&state_bytes);
        let challenge = prepare_google_sign_in()?;

        let mut url = Url::parse(&google_auth_url).map_err(|e| NomiError::InvalidConfig {
            reason: format!("invalid Google auth URL: {e}"),
        })?;
        url.query_pairs_mut()
            .append_pair("client_id", &client_id)
            .append_pair("redirect_uri", &redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", "openid email profile")
            .append_pair("code_challenge", &code_challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", &expected_state)
            .append_pair("nonce", &challenge.hashed_nonce)
            .append_pair("prompt", "select_account");

        let (cancel_tx, cancel_rx) = oneshot::channel();
        Ok(Arc::new(Self {
            runtime,
            auth,
            auth_url: url.to_string(),
            pending: Mutex::new(Some(PendingFlow {
                listener,
                redirect_uri,
                client_id,
                client_secret,
                code_verifier,
                expected_state,
                raw_nonce: challenge.raw_nonce,
                token_url: google_token_url,
                cancel_rx,
            })),
            cancel_tx: Mutex::new(Some(cancel_tx)),
        }))
    }
}

#[uniffi::export]
impl DesktopGoogleAuthFlow {
    /// The Google OAuth URL to open in the user's system browser.
    pub fn auth_url(&self) -> String {
        self.auth_url.clone()
    }

    /// Cancels waiting for the loopback redirect.
    pub fn cancel(&self) {
        if let Some(tx) = self.cancel_tx.lock().expect("cancel_tx poisoned").take() {
            let _ = tx.send(());
        }
    }

    /// Waits for Google to redirect back to the local loopback listener, exchanges the PKCE code
    /// for an ID token, and signs in with the Nomi backend.
    pub async fn await_completion(&self) -> Result<SignedInUser, NomiError> {
        let pending = self
            .pending
            .lock()
            .expect("pending flow poisoned")
            .take()
            .ok_or_else(|| NomiError::InvalidArgument {
                reason: "this Google sign-in flow has already been consumed".into(),
            })?;
        let auth = self.auth.clone();
        let handle = self.runtime.clone();
        handle
            .spawn(async move { run_flow(auth, pending).await })
            .await
            .map_err(|e| NomiError::Internal {
                reason: format!("Google sign-in task failed: {e}"),
            })?
    }
}

async fn run_flow(auth: Arc<Auth>, mut pending: PendingFlow) -> Result<SignedInUser, NomiError> {
    let callback = tokio::time::timeout(FLOW_TIMEOUT, async {
        loop {
            let accept = tokio::select! {
                _ = &mut pending.cancel_rx => {
                    return Err(NomiError::InvalidArgument {
                        reason: "Google sign-in cancelled".into(),
                    });
                }
                res = pending.listener.accept() => res,
            };
            let (mut stream, _) = accept.map_err(|e| NomiError::Network {
                reason: format!("local sign-in listener error: {e}"),
            })?;

            let mut buf = vec![0u8; MAX_REQUEST_BYTES];
            let n = stream.read(&mut buf).await.unwrap_or(0);
            if n == 0 {
                continue;
            }
            let req_text = String::from_utf8_lossy(&buf[..n]);
            let Some(request_line) = req_text.lines().next() else {
                continue;
            };
            let mut parts = request_line.split_whitespace();
            let method = parts.next().unwrap_or("");
            let target = parts.next().unwrap_or("");
            if method != "GET" || !target.starts_with(CALLBACK_PATH) {
                let _ = write_http_response(&mut stream, "404 Not Found", "Not found").await;
                continue;
            }

            let parsed = Url::parse(&format!("http://127.0.0.1{target}"));
            let Ok(url) = parsed else {
                let _ = write_http_response(&mut stream, "400 Bad Request", ERROR_HTML).await;
                return Err(NomiError::InvalidResponse {
                    reason: "Google returned an invalid callback URL".into(),
                });
            };

            let mut code: Option<String> = None;
            let mut state: Option<String> = None;
            let mut error: Option<String> = None;
            for (k, v) in url.query_pairs() {
                match k.as_ref() {
                    "code" => code = Some(v.into_owned()),
                    "state" => state = Some(v.into_owned()),
                    "error" => error = Some(v.into_owned()),
                    _ => {}
                }
            }

            if let Some(err) = error {
                let _ = write_http_response(&mut stream, "200 OK", ERROR_HTML).await;
                return Err(NomiError::InvalidArgument {
                    reason: format!("Google sign-in failed: {err}"),
                });
            }

            if state.as_deref() != Some(pending.expected_state.as_str()) {
                let _ = write_http_response(&mut stream, "400 Bad Request", ERROR_HTML).await;
                return Err(NomiError::InvalidResponse {
                    reason: "Google sign-in state mismatch".into(),
                });
            }

            let Some(code) = code.filter(|c| !c.is_empty()) else {
                let _ = write_http_response(&mut stream, "400 Bad Request", ERROR_HTML).await;
                return Err(NomiError::InvalidResponse {
                    reason: "Google sign-in returned no authorization code".into(),
                });
            };

            let _ = write_http_response(&mut stream, "200 OK", SUCCESS_HTML).await;
            return Ok(code);
        }
    })
    .await
    .map_err(|_| NomiError::Network {
        reason: "Google sign-in timed out waiting for browser callback".into(),
    })??;

    let form_body = {
        let mut encoded = url::form_urlencoded::Serializer::new(String::new());
        encoded
            .append_pair("code", &callback)
            .append_pair("client_id", &pending.client_id)
            .append_pair("code_verifier", &pending.code_verifier)
            .append_pair("redirect_uri", &pending.redirect_uri)
            .append_pair("grant_type", "authorization_code");
        if let Some(secret) = pending.client_secret.as_deref() {
            encoded.append_pair("client_secret", secret);
        }
        encoded.finish()
    };

    let response = auth
        .http_client()
        .post(&pending.token_url)
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(form_body)
        .send()
        .await
        .map_err(http::transport_error)?;
    let tokens: GoogleTokenResponse = http::json(response).await?;
    let id_token = tokens
        .id_token
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| NomiError::InvalidResponse {
            reason: "Google token exchange returned no id_token".into(),
        })?;

    auth.sign_in_with_google_id_token(&id_token, Some(&pending.raw_nonce))
        .await
}

async fn write_http_response(
    stream: &mut tokio::net::TcpStream,
    status: &str,
    body: &str,
) -> std::io::Result<()> {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(resp.as_bytes()).await?;
    stream.shutdown().await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::EventBus;
    use crate::network::auth::{CredentialStore, Credentials};
    use crate::network::tls;
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    struct MemCreds(Mutex<Option<Credentials>>);
    impl CredentialStore for MemCreds {
        fn load(&self) -> Option<Credentials> {
            self.0.lock().unwrap().clone()
        }
        fn save(&self, credentials: Credentials) {
            *self.0.lock().unwrap() = Some(credentials);
        }
        fn clear(&self) {
            *self.0.lock().unwrap() = None;
        }
    }

    fn fake_jwt(sub: &str) -> String {
        let header = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(r#"{"alg":"HS256","typ":"JWT"}"#);
        let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(format!(r#"{{"sub":"{sub}"}}"#));
        format!("{header}.{payload}.sig")
    }

    #[tokio::test]
    async fn desktop_loopback_exchanges_pkce_code_and_signs_in_with_id_token() {
        let server = MockServer::start().await;
        let access = fake_jwt("user-desktop-1");

        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains("code=auth-code-123"))
            .and(body_string_contains("code_verifier="))
            .and(body_string_contains("grant_type=authorization_code"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id_token": "google-id-token-xyz",
                "access_token": "google-access"
            })))
            .mount(&server)
            .await;

        Mock::given(method("POST"))
            .and(path("/api/auth/google/id-token"))
            .and(body_string_contains("google-id-token-xyz"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "email": "desktop@example.com",
                "is_new": false,
                "linked": false,
                "access_token": access,
                "refresh_token": "refresh-1"
            })))
            .mount(&server)
            .await;

        let http = http::Http::new(
            Url::parse(&server.uri()).unwrap(),
            tls::client_config().unwrap(),
            "device-1",
        )
        .unwrap();
        let bus = Arc::new(EventBus::new(32));
        let auth = Arc::new(Auth::new(http, Box::new(MemCreds(Mutex::new(None))), bus));

        let flow = DesktopGoogleAuthFlow::start_with_endpoints(
            Handle::current(),
            auth.clone(),
            "desktop-client-id".into(),
            Some("desktop-secret".into()),
            format!("{}/o/oauth2/v2/auth", server.uri()),
            format!("{}/token", server.uri()),
        )
        .await
        .unwrap();

        let auth_url = Url::parse(&flow.auth_url()).unwrap();
        let redirect_uri = auth_url
            .query_pairs()
            .find(|(k, _)| k == "redirect_uri")
            .unwrap()
            .1
            .into_owned();
        let state = auth_url
            .query_pairs()
            .find(|(k, _)| k == "state")
            .unwrap()
            .1
            .into_owned();
        assert!(auth_url
            .query_pairs()
            .any(|(k, v)| k == "code_challenge_method" && v == "S256"));

        let flow_clone = flow.clone();
        let wait = tokio::spawn(async move { flow_clone.await_completion().await });

        let cb_url = format!("{redirect_uri}?code=auth-code-123&state={state}");
        let cb_resp = auth.http_client().get(&cb_url).send().await.unwrap();
        assert_eq!(cb_resp.status(), reqwest::StatusCode::OK);

        let user = wait.await.unwrap().unwrap();
        assert_eq!(user.user_id, "user-desktop-1");
        assert_eq!(
            auth.user().map(|u| u.user_id).as_deref(),
            Some("user-desktop-1")
        );
    }

    #[tokio::test]
    async fn desktop_loopback_can_be_cancelled() {
        let server = MockServer::start().await;
        let http = http::Http::new(
            Url::parse(&server.uri()).unwrap(),
            tls::client_config().unwrap(),
            "device-1",
        )
        .unwrap();
        let bus = Arc::new(EventBus::new(32));
        let auth = Arc::new(Auth::new(http, Box::new(MemCreds(Mutex::new(None))), bus));

        let flow = DesktopGoogleAuthFlow::start_with_endpoints(
            Handle::current(),
            auth,
            "desktop-client-id".into(),
            None,
            format!("{}/o/oauth2/v2/auth", server.uri()),
            format!("{}/token", server.uri()),
        )
        .await
        .unwrap();

        flow.cancel();
        let err = flow.await_completion().await.unwrap_err();
        assert!(matches!(err, NomiError::InvalidArgument { .. }));
    }
}

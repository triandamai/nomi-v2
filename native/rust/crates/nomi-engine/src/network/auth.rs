//! The signed-in session: credentials, sign-in, refresh, sign-out, and authorized requests.
//!
//! Tokens live in the platform's secure store, reached through the [`CredentialStore`] the host
//! implements (Keychain, Keystore, the desktop keyring). The SDK caches them in memory and never
//! logs them.

use std::sync::{Arc, Mutex};

use base64::Engine as _;
use reqwest::{Client, RequestBuilder, Response, StatusCode};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use url::Url;

use super::http::{self, Http};
use crate::error::{EmailCodeError, NomiError};
use crate::event::{EventBus, SdkEvent};

use ring::digest;
use ring::rand::{SecureRandom as _, SystemRandom};

const LOGIN_PATH: &str = "/api/auth/login";
const VERIFY_PATH: &str = "/api/auth/verify";
const RESEND_PATH: &str = "/api/auth/resend";
const REFRESH_PATH: &str = "/api/auth/refresh";
const LOGOUT_PATH: &str = "/api/auth/logout";
const PROFILE_PATH: &str = "/api/profile";
const FORGOT_PATH: &str = "/api/auth/forgot";
const GOOGLE_CALLBACK_PATH: &str = "/api/auth/google/callback";
const GOOGLE_ID_TOKEN_PATH: &str = "/api/auth/google/id-token";
const ACTIVE_ORG_PATH: &str = "/api/auth/active-org";
const API_ROOT: &str = "/api";
const JWT_SEGMENTS: usize = 3;

/// Nonce pair generated in Rust for native Google Sign-In. Pass `hashed_nonce` to the platform's
/// Google Sign-In API and pass `raw_nonce` back to `NomiSdk::sign_in_with_google_id_token`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleSignInChallenge {
    pub raw_nonce: String,
    pub hashed_nonce: String,
}

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub(crate) fn random_bytes<const N: usize>() -> Result<[u8; N], NomiError> {
    let rng = SystemRandom::new();
    let mut buf = [0u8; N];
    rng.fill(&mut buf).map_err(|_| NomiError::Internal {
        reason: "system RNG unavailable".into(),
    })?;
    Ok(buf)
}

pub(crate) fn sha256_hex(input: &[u8]) -> String {
    let hash = digest::digest(&digest::SHA256, input);
    hex_encode(hash.as_ref())
}

/// Generates a fresh cryptographic nonce pair for native Google Sign-In.
pub fn prepare_google_sign_in() -> Result<GoogleSignInChallenge, NomiError> {
    let raw = random_bytes::<32>()?;
    let raw_nonce = hex_encode(&raw);
    let hashed_nonce = sha256_hex(raw_nonce.as_bytes());
    Ok(GoogleSignInChallenge {
        raw_nonce,
        hashed_nonce,
    })
}

/// The session's tokens, as the host stores them.
#[derive(Clone, PartialEq, Eq)]
pub struct Credentials {
    pub access_token: String,
    pub refresh_token: String,
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Credentials { .. }")
    }
}

/// Secure, platform-specific persistence of the session, implemented by the host. Calls come from
/// SDK threads, so implementations must be thread-safe, and should be quick.
pub trait CredentialStore: Send + Sync {
    fn load(&self) -> Option<Credentials>;
    fn save(&self, credentials: Credentials);
    fn clear(&self);
}

/// Who is signed in. `user_id` is also the id to open the account's local store with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedInUser {
    pub user_id: String,
}

/// Where an emailed sign-in code went (`VerificationInfo` in the backend's `routes/auth.rs`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct VerificationInfo {
    pub challenge_id: String,
    pub purpose: String,
    pub email: String,
    pub expires_in: i64,
    pub resend_in: i64,
    pub sends_left: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInResult {
    SignedIn {
        user: SignedInUser,
    },
    /// The backend emailed a code; finish with `verify_email_code`.
    EmailCodeRequired {
        verification: VerificationInfo,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignOutReason {
    /// The host called `sign_out`.
    Requested,
    /// The backend refused the refresh token.
    SessionExpired,
    /// The backend still refused the session right after a successful refresh.
    AccessRevoked,
    /// The person signed this device out from another of their devices.
    SignedOutElsewhere,
}

/// `ProfileResponse` in the backend's `routes/profile.rs`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct Profile {
    pub display_name: Option<String>,
    pub username: Option<String>,
    pub email: String,
    pub avatar_url: Option<String>,
    /// When the account was made (RFC 3339), as the backend writes it.
    #[serde(default)]
    pub joined_at: Option<String>,
    /// The person's numbers; all zero when the backend sends none.
    #[serde(default)]
    pub stats: ProfileStats,
    /// Tokens per day (`YYYY-MM-DD`, in the person's zone), only the days with any.
    #[serde(default)]
    pub activity: Vec<ProfileDayActivity>,
}

/// `ProfileStats` in the backend's `routes/profile.rs`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct ProfileStats {
    pub lifetime_tokens: i64,
    pub peak_day_tokens: i64,
    pub peak_day_date: Option<String>,
    pub longest_task_secs: Option<i64>,
    pub longest_task_name: Option<String>,
    pub longest_streak_days: i32,
    pub longest_streak_range: Option<String>,
    pub current_streak_days: i32,
    pub best_streak_target: i32,
}

/// `ProfileDayActivity` in the backend's `routes/profile.rs`: one day's tokens.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct ProfileDayActivity {
    pub date: String,
    pub tokens: i64,
}

#[derive(Serialize)]
struct LoginRequest<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(Serialize)]
struct VerifyRequest<'a> {
    challenge_id: &'a str,
    code: &'a str,
}

#[derive(Serialize)]
struct ChallengeRequest<'a> {
    challenge_id: &'a str,
}

#[derive(Serialize)]
struct ForgotRequest<'a> {
    email: &'a str,
    language: &'a str,
}

#[derive(Serialize)]
struct GoogleCallbackRequest<'a> {
    code: &'a str,
    state: &'a str,
}

#[derive(Serialize)]
struct GoogleIdTokenRequest<'a> {
    id_token: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    nonce: Option<&'a str>,
}

/// `/api/auth/google/callback`: a sign-in brings tokens; linking Google to a signed-in account doesn't.
#[derive(Deserialize, serde::Serialize)]
struct GoogleCallbackResponse {
    access_token: Option<String>,
    refresh_token: Option<String>,
}

#[derive(Serialize)]
struct RefreshRequest<'a> {
    refresh_token: &'a str,
}

#[derive(Deserialize, serde::Serialize)]
struct TokenPair {
    access_token: String,
    refresh_token: String,
}

#[derive(Serialize)]
struct ActiveOrgRequest<'a> {
    org_id: &'a str,
}

#[derive(Deserialize, serde::Serialize)]
struct AccessToken {
    access_token: String,
}

/// The untagged `SignInResponse`: tokens, or `{ "verification": { .. } }`.
#[derive(Deserialize, serde::Serialize)]
#[serde(untagged)]
enum SignInResponse {
    Verification { verification: VerificationInfo },
    Tokens(TokenPair),
}

#[derive(Deserialize, serde::Serialize)]
struct CodeErrorBody {
    error: String,
    attempts_left: Option<u32>,
    seconds: Option<u32>,
}

#[derive(Deserialize, serde::Serialize)]
struct JwtClaims {
    sub: String,
    #[serde(default)]
    org_id: Option<String>,
}

/// What a refresh attempt came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refresh {
    /// There is a fresh access token (this call's, or a concurrent one's).
    Refreshed,
    /// The backend refused the refresh token; the session has ended.
    Rejected,
    /// There is no session to refresh.
    NotSignedIn,
}

const LOGOUT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

pub(crate) struct Auth {
    http: Http,
    store: Box<dyn CredentialStore>,
    cache: Mutex<Option<Credentials>>,
    /// One refresh at a time; callers that waited reuse its result.
    refreshing: tokio::sync::Mutex<()>,
    session: watch::Sender<Option<SignedInUser>>,
    identity: watch::Sender<Option<(String, Option<String>)>>,
    bus: Arc<EventBus>,
}

impl Auth {
    pub fn new(http: Http, store: Box<dyn CredentialStore>, bus: Arc<EventBus>) -> Self {
        let stored = store.load();
        let id_pair = stored
            .as_ref()
            .and_then(|credentials| identity_from_token(&credentials.access_token));
        let user = id_pair.as_ref().map(|(user_id, _)| SignedInUser {
            user_id: user_id.clone(),
        });
        if stored.is_some() && user.is_none() {
            tracing::warn!(
                "the stored session's access token is unreadable; treating it as signed out"
            );
        }
        let cache = if user.is_some() { stored } else { None };
        Self {
            http,
            store,
            cache: Mutex::new(cache),
            refreshing: tokio::sync::Mutex::new(()),
            session: watch::Sender::new(user),
            identity: watch::Sender::new(id_pair),
            bus,
        }
    }

    pub fn credentials(&self) -> Option<Credentials> {
        self.cache.lock().expect("credentials poisoned").clone()
    }

    pub fn user(&self) -> Option<SignedInUser> {
        self.session.borrow().clone()
    }

    pub fn active_org_id(&self) -> Option<String> {
        self.identity
            .borrow()
            .as_ref()
            .and_then(|(_, org)| org.clone())
    }

    pub fn watch_session(&self) -> watch::Receiver<Option<SignedInUser>> {
        self.session.subscribe()
    }

    pub fn watch_identity(&self) -> watch::Receiver<Option<(String, Option<String>)>> {
        self.identity.subscribe()
    }

    pub async fn sign_in(&self, email: &str, password: &str) -> Result<SignInResult, NomiError> {
        let response = self
            .post_public(LOGIN_PATH, &LoginRequest { email, password })
            .await?;
        if response.status() == StatusCode::UNAUTHORIZED {
            return Err(NomiError::Unauthorized);
        }
        match http::json::<SignInResponse>(response).await? {
            SignInResponse::Verification { verification } => {
                Ok(SignInResult::EmailCodeRequired { verification })
            }
            SignInResponse::Tokens(pair) => Ok(SignInResult::SignedIn {
                user: self.begin_session(pair)?,
            }),
        }
    }

    pub async fn verify_email_code(
        &self,
        challenge_id: &str,
        code: &str,
    ) -> Result<SignedInUser, NomiError> {
        let response = self
            .post_public(VERIFY_PATH, &VerifyRequest { challenge_id, code })
            .await?;
        let pair = http::json::<TokenPair>(code_checked(response).await?).await?;
        self.begin_session(pair)
    }

    pub async fn resend_email_code(
        &self,
        challenge_id: &str,
    ) -> Result<VerificationInfo, NomiError> {
        let response = self
            .post_public(RESEND_PATH, &ChallengeRequest { challenge_id })
            .await?;
        http::json(code_checked(response).await?).await
    }

    /// Emails a link for choosing a new password. The backend answers the same whether or not
    /// the address has an account.
    pub async fn forgot_password(&self, email: &str, language: &str) -> Result<(), NomiError> {
        let response = self
            .post_public(FORGOT_PATH, &ForgotRequest { email, language })
            .await?;
        http::success(response).await.map(|_| ())
    }

    /// Finishes "Continue with Google": trades the code Google sent back (with its `state`) for a
    /// session.
    pub async fn finish_google_sign_in(
        &self,
        code: &str,
        state: &str,
    ) -> Result<SignedInUser, NomiError> {
        let response = self
            .post_public(GOOGLE_CALLBACK_PATH, &GoogleCallbackRequest { code, state })
            .await?;
        let body = http::json::<GoogleCallbackResponse>(response).await?;
        match (body.access_token, body.refresh_token) {
            (Some(access_token), Some(refresh_token)) => self.begin_session(TokenPair {
                access_token,
                refresh_token,
            }),
            _ => Err(NomiError::InvalidResponse {
                reason: "Google sign-in brought no session".into(),
            }),
        }
    }

    /// Finishes native Google Sign-In by sending a Google-issued OIDC ID token (and optional raw
    /// nonce) to `/api/auth/google/id-token`.
    pub async fn sign_in_with_google_id_token(
        &self,
        id_token: &str,
        nonce: Option<&str>,
    ) -> Result<SignedInUser, NomiError> {
        let response = self
            .post_public(
                GOOGLE_ID_TOKEN_PATH,
                &GoogleIdTokenRequest {
                    id_token,
                    nonce: nonce.map(str::trim).filter(|s| !s.is_empty()),
                },
            )
            .await?;
        let body = http::json::<GoogleCallbackResponse>(response).await?;
        match (body.access_token, body.refresh_token) {
            (Some(access_token), Some(refresh_token)) => self.begin_session(TokenPair {
                access_token,
                refresh_token,
            }),
            _ => Err(NomiError::InvalidResponse {
                reason: "Google sign-in brought no session".into(),
            }),
        }
    }

    pub(crate) fn http_client(&self) -> &Client {
        self.http.client()
    }

    /// Exchanges the refresh token for a new access token. With `stale_access`, a refresh that
    /// already replaced that token meanwhile counts, and no second request is made.
    pub async fn refresh(&self, stale_access: Option<&str>) -> Result<Refresh, NomiError> {
        let _one_at_a_time = self.refreshing.lock().await;
        let Some(current) = self.credentials() else {
            return Ok(Refresh::NotSignedIn);
        };
        if stale_access.is_some_and(|stale| stale != current.access_token) {
            return Ok(Refresh::Refreshed);
        }
        let response = self
            .post_public(
                REFRESH_PATH,
                &RefreshRequest {
                    refresh_token: &current.refresh_token,
                },
            )
            .await?;
        // A sign-in or sign-out replaced the session while this request was out: its verdict is
        // about tokens nobody holds any more, so it must neither overwrite nor end anything.
        let latest = self.credentials();
        if latest.as_ref().map(|c| &c.refresh_token) != Some(&current.refresh_token) {
            return Ok(if latest.is_some() {
                Refresh::Refreshed
            } else {
                Refresh::NotSignedIn
            });
        }
        if response.status() == StatusCode::UNAUTHORIZED {
            self.end_session(SignOutReason::SessionExpired);
            return Ok(Refresh::Rejected);
        }
        let access = http::json::<AccessToken>(response).await?.access_token;
        self.save(Credentials {
            access_token: access,
            refresh_token: current.refresh_token,
        });
        Ok(Refresh::Refreshed)
    }

    pub(crate) async fn revoke_refresh_token(&self, refresh_token: &str) {
        let revoke = tokio::time::timeout(
            LOGOUT_TIMEOUT,
            self.post_public(LOGOUT_PATH, &RefreshRequest { refresh_token }),
        )
        .await;
        match revoke {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => {
                tracing::info!(%error, "revoking the session on the backend failed; it is gone locally");
            }
            Err(_) => {
                tracing::info!("revoking the session on the backend timed out; it is gone locally");
            }
        }
    }

    /// Ends the session for `reason`: clears the store and tells subscribers. A no-op without one.
    pub fn end_session(&self, reason: SignOutReason) {
        let had_session = self
            .cache
            .lock()
            .expect("credentials poisoned")
            .take()
            .is_some();
        if !had_session {
            return;
        }
        self.store.clear();
        self.session.send_replace(None);
        self.identity.send_replace(None);
        tracing::info!(?reason, "signed out");
        self.bus.emit(SdkEvent::SignedOut { reason });
    }

    /// Sends the request `build` makes with the session's bearer token. A 401 refreshes the token
    /// once and retries; a refused refresh or post-refresh 401 ends the session.
    pub async fn send(
        &self,
        build: impl Fn(&Client) -> RequestBuilder,
    ) -> Result<Response, NomiError> {
        let credentials = self.credentials().ok_or(NomiError::NotSignedIn)?;
        let response = self.attempt(&build, &credentials.access_token).await?;
        if response.status() != StatusCode::UNAUTHORIZED {
            return Ok(response);
        }
        match self.refresh(Some(&credentials.access_token)).await? {
            Refresh::Refreshed => {
                let fresh = self.credentials().ok_or(NomiError::NotSignedIn)?;
                let retried = self.attempt(&build, &fresh.access_token).await?;
                if retried.status() == StatusCode::UNAUTHORIZED {
                    self.end_session(SignOutReason::AccessRevoked);
                    return Err(NomiError::Unauthorized);
                }
                Ok(retried)
            }
            Refresh::Rejected => Err(NomiError::Unauthorized),
            Refresh::NotSignedIn => Err(NomiError::NotSignedIn),
        }
    }

    /// `/api/<segments...>` under the base URL, each segment percent-encoded.
    pub fn api_url(&self, segments: &[&str]) -> Url {
        let mut url = self.http.url(API_ROOT);
        url.path_segments_mut()
            .expect("an http(s) base URL has a path")
            .extend(segments);
        url
    }

    /// `PUT /api/auth/active-org`: makes `org_id` the active workspace and keeps the access token
    /// the backend issues for it; the refresh token stays. A sign-in or sign-out while the request
    /// was out means the token is for a session nobody holds any more: it isn't kept, and the
    /// switch fails ([`NomiError::Unauthorized`], or [`NomiError::NotSignedIn`] once signed out).
    pub async fn switch_active_org(&self, org_id: &str) -> Result<(), NomiError> {
        let asked = self.credentials().ok_or(NomiError::NotSignedIn)?;
        let url = self.http.url(ACTIVE_ORG_PATH);
        let body = ActiveOrgRequest { org_id };
        let response = self
            .send(|client| client.put(url.clone()).json(&body))
            .await?;
        let access_token = http::json::<AccessToken>(response).await?.access_token;
        let latest = self.credentials().ok_or(NomiError::NotSignedIn)?;
        if latest.refresh_token != asked.refresh_token {
            return Err(NomiError::Unauthorized);
        }
        let next_identity = identity_from_token(&access_token).or_else(|| {
            self.user()
                .map(|user| (user.user_id, Some(org_id.to_owned())))
        });
        self.save(Credentials {
            access_token,
            refresh_token: latest.refresh_token,
        });
        if let Some(id_pair) = next_identity {
            self.identity.send_if_modified(|current| {
                let changed = current.as_ref() != Some(&id_pair);
                *current = Some(id_pair);
                changed
            });
        }
        Ok(())
    }

    pub async fn profile(&self) -> Result<Profile, NomiError> {
        let url = self.http.url(PROFILE_PATH);
        http::json(self.send(|client| client.get(url.clone())).await?).await
    }

    async fn attempt(
        &self,
        build: &impl Fn(&Client) -> RequestBuilder,
        access: &str,
    ) -> Result<Response, NomiError> {
        build(self.http.client())
            .bearer_auth(access)
            .send()
            .await
            .map_err(http::transport_error)
    }

    async fn post_public(&self, path: &str, body: &impl Serialize) -> Result<Response, NomiError> {
        self.http
            .client()
            .post(self.http.url(path))
            .json(body)
            .send()
            .await
            .map_err(http::transport_error)
    }

    fn begin_session(&self, pair: TokenPair) -> Result<SignedInUser, NomiError> {
        let id_pair =
            identity_from_token(&pair.access_token).ok_or_else(|| NomiError::InvalidResponse {
                reason: "the access token names no user".into(),
            })?;
        let user = SignedInUser {
            user_id: id_pair.0.clone(),
        };
        self.save(Credentials {
            access_token: pair.access_token,
            refresh_token: pair.refresh_token,
        });
        self.identity.send_if_modified(|current| {
            let changed = current.as_ref() != Some(&id_pair);
            *current = Some(id_pair);
            changed
        });
        let changed = self.session.send_if_modified(|current| {
            let changed = current.as_ref() != Some(&user);
            *current = Some(user.clone());
            changed
        });
        if changed {
            tracing::info!(user_id = %user.user_id, "signed in");
            self.bus.emit(SdkEvent::SignedIn {
                user_id: user.user_id.clone(),
            });
        }
        Ok(user)
    }

    fn save(&self, credentials: Credentials) {
        self.store.save(credentials.clone());
        *self.cache.lock().expect("credentials poisoned") = Some(credentials);
    }
}

/// The `(sub, org_id)` claims a backend access token carries. The SDK only reads the claims; the
/// backend is what verifies the token signature.
pub(crate) fn identity_from_token(token: &str) -> Option<(String, Option<String>)> {
    let segments: Vec<&str> = token.split('.').collect();
    if segments.len() != JWT_SEGMENTS {
        return None;
    }
    let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(segments[1].trim_end_matches('='))
        .ok()?;
    let claims: JwtClaims = serde_json::from_slice(&payload).ok()?;
    (!claims.sub.is_empty()).then_some((claims.sub, claims.org_id))
}

#[cfg(test)]
pub(crate) fn user_from_token(token: &str) -> Option<SignedInUser> {
    identity_from_token(token).map(|(user_id, _)| SignedInUser { user_id })
}

/// The response when it is 2xx, else its `code_error` as `NomiError::EmailCode` when it has one.
async fn code_checked(response: Response) -> Result<Response, NomiError> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let body = response.text().await.unwrap_or_default();
    let code_error = serde_json::from_str::<CodeErrorBody>(&body)
        .ok()
        .and_then(|body| match body.error.as_str() {
            "wrong_code" => body
                .attempts_left
                .map(|attempts_left| EmailCodeError::WrongCode { attempts_left }),
            "expired" => Some(EmailCodeError::Expired),
            "too_many_attempts" => Some(EmailCodeError::TooManyAttempts),
            "wait" => body.seconds.map(|seconds| EmailCodeError::Wait { seconds }),
            "too_many_codes" => Some(EmailCodeError::TooManyCodes),
            _ => None,
        });
    Err(match code_error {
        Some(error) => NomiError::EmailCode { error },
        None => NomiError::Http {
            status: status.as_u16(),
            reason: body,
        },
    })
}

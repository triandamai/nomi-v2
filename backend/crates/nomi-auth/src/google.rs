//! Sign in with Google: create an account, sign in, or add Google to an account that already has
//! a password. Uses the server's OAuth client (shared with the Workspace agent) (identity scopes only:
//! signing in never grants Workspace access; that is a separate, per-user connection).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::password::hash_password;
use crate::registration::{place_in_org, OrgMode};

/// The server's Google OAuth client, as far as signing in needs it. The server builds this from
/// the same client the Workspace agent uses.
#[derive(Debug, Clone)]
pub struct GoogleSignInConfig {
    pub client_id: String,
    pub client_secret: String,
    /// All OAuth client IDs accepted as `aud` when verifying native Google ID tokens.
    /// Defaults to `[client_id]` when empty.
    pub allowed_client_ids: Vec<String>,
    /// The app's sign-in callback page, registered with the OAuth client: the one Google is sent
    /// to on `start` (and kept with the state for `finish`).
    pub redirect_uri: String,
    pub auth_url: String,
    pub token_url: String,
    pub userinfo_url: String,
    pub jwks_url: String,
}

impl GoogleSignInConfig {
    fn accepted_audiences(&self) -> Vec<String> {
        if self.allowed_client_ids.is_empty() {
            vec![self.client_id.clone()]
        } else {
            self.allowed_client_ids.clone()
        }
    }
}

/// What a finished Google sign-in did.
#[derive(Debug, Clone, PartialEq)]
pub enum Finished {
    /// Signed in as `user_id`; `is_new` when this sign-in created the account.
    SignedIn { user_id: Uuid, email: String, is_new: bool },
    /// Google was added to the already signed-in user.
    Linked { user_id: Uuid, email: String },
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SignInError {
    #[error("This Google sign-in has expired. Try again.")]
    Expired,
    #[error("Google didn't accept the sign-in. Try again.")]
    GoogleRejected,
    #[error("Your Google email isn't verified yet. Verify it with Google, then try again.")]
    EmailNotVerified,
    #[error("That Google account already signs in to a different Nomi account.")]
    LinkedElsewhere,
    #[error("That invite code isn't valid any more.")]
    InvalidInvite,
    #[error("Nomi's public beta is closed to new accounts until launch on 7 Feb 2027.")]
    BetaClosed,
    #[error("New account registration is currently disabled for this email domain.")]
    RegistrationDisabled,
    #[error("Sign-in is currently disabled for this email domain.")]
    LoginDisabled,
    #[error("Sign-in and registration are currently restricted to approved email domains.")]
    AuthRestricted,
    #[error("{0}")]
    Other(String),
}

impl From<sqlx::Error> for SignInError {
    fn from(e: sqlx::Error) -> Self {
        SignInError::Other(e.to_string())
    }
}

pub enum Purpose {
    /// Not signed in yet. `invite_code` joins that organization when the account is new.
    SignIn { invite_code: Option<String>, attribution: crate::onboarding::Attribution },
    /// Add Google to this signed-in user.
    Link { user_id: Uuid },
}

/// The Google page to send the person to.
pub async fn start(pool: &PgPool, config: &GoogleSignInConfig, purpose: Purpose) -> Result<String, SignInError> {
    let state = {
        use rand::RngCore;
        let mut bytes = [0u8; 24];
        rand::thread_rng().fill_bytes(&mut bytes);
        hex::encode(bytes)
    };
    let (kind, user_id, invite_code, attribution) = match purpose {
        Purpose::SignIn { invite_code, attribution } => {
            ("sign_in", None, invite_code.filter(|c| !c.trim().is_empty()), Some(attribution.cleaned()).filter(|a| !a.is_empty()))
        }
        Purpose::Link { user_id } => ("link", Some(user_id), None, None),
    };
    sqlx::query("DELETE FROM google_sign_in_states WHERE created_at < now() - interval '10 minutes'").execute(pool).await?;
    // Kept with the state: the code is traded with the address Google was sent to.
    sqlx::query("INSERT INTO google_sign_in_states (state, purpose, user_id, invite_code, redirect_uri, attribution) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(&state)
        .bind(kind)
        .bind(user_id)
        .bind(&invite_code)
        .bind(&config.redirect_uri)
        .bind(attribution.map(sqlx::types::Json))
        .execute(pool)
        .await?;

    let mut url = reqwest::Url::parse(&config.auth_url).map_err(|e| SignInError::Other(e.to_string()))?;
    url.query_pairs_mut()
        .append_pair("client_id", &config.client_id)
        .append_pair("redirect_uri", &config.redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", "openid email profile")
        .append_pair("prompt", "select_account")
        .append_pair("state", &state);
    Ok(url.to_string())
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct UserInfo {
    pub sub: String,
    pub email: String,
    #[serde(default)]
    pub email_verified: bool,
    pub name: Option<String>,
    pub given_name: Option<String>,
}

/// Finishes a Google sign-in: checks the state, asks Google who this is, then signs in, creates
/// the account, or links Google, as the state's purpose says.
pub async fn finish(pool: &PgPool, http: &reqwest::Client, config: &GoogleSignInConfig, code: &str, state: &str) -> Result<Finished, SignInError> {
    finish_with_policy(pool, http, config, code, state, &crate::access::AuthAccessPolicy::open()).await
}

/// Finishes a Google sign-in while enforcing `policy` for `Purpose::SignIn` (never `Purpose::Link`).
pub async fn finish_with_policy(
    pool: &PgPool,
    http: &reqwest::Client,
    config: &GoogleSignInConfig,
    code: &str,
    state: &str,
    policy: &crate::access::AuthAccessPolicy,
) -> Result<Finished, SignInError> {
    type Pending = (String, Option<Uuid>, Option<String>, Option<String>, Option<sqlx::types::Json<crate::onboarding::Attribution>>);
    let pending: Option<Pending> = sqlx::query_as(
        "DELETE FROM google_sign_in_states WHERE state = $1 AND created_at > now() - interval '10 minutes' \
         RETURNING purpose, user_id, invite_code, redirect_uri, attribution",
    )
    .bind(state)
    .fetch_optional(pool)
    .await?;
    let (purpose, link_user, invite_code, sent_to, attribution) = pending.ok_or(SignInError::Expired)?;
    let attribution = attribution.map(|a| a.0).unwrap_or_default();
    let redirect_uri = sent_to.unwrap_or_else(|| config.redirect_uri.clone());

    let response = http
        .post(&config.token_url)
        .form(&[
            ("code", code),
            ("client_id", &config.client_id),
            ("client_secret", &config.client_secret),
            ("redirect_uri", &redirect_uri),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| SignInError::Other(e.to_string()))?;
    if !response.status().is_success() {
        tracing::warn!(status = %response.status(), "google sign-in: code exchange failed");
        return Err(SignInError::GoogleRejected);
    }
    let tokens: TokenResponse = response.json().await.map_err(|_| SignInError::GoogleRejected)?;
    let info: UserInfo = http
        .get(&config.userinfo_url)
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| SignInError::GoogleRejected)?
        .json()
        .await
        .map_err(|_| SignInError::GoogleRejected)?;

    let resolved_purpose = if purpose == "link" {
        Purpose::Link { user_id: link_user.ok_or(SignInError::Expired)? }
    } else {
        Purpose::SignIn { invite_code, attribution }
    };
    finish_with_identity(pool, info, resolved_purpose, policy).await
}

/// Finishes a native Google sign-in using a Google-signed OpenID Connect ID token
/// (from Android Credential Manager, iOS GoogleSignIn, or Desktop OAuth).
pub async fn finish_id_token(
    pool: &PgPool,
    http: &reqwest::Client,
    config: &GoogleSignInConfig,
    id_token: &str,
    nonce: Option<&str>,
    invite_code: Option<String>,
    attribution: crate::onboarding::Attribution,
) -> Result<Finished, SignInError> {
    finish_id_token_with_policy(pool, http, config, id_token, nonce, invite_code, attribution, &crate::access::AuthAccessPolicy::open()).await
}

/// Finishes a native Google sign-in while enforcing `policy` for `Purpose::SignIn`.
pub async fn finish_id_token_with_policy(
    pool: &PgPool,
    http: &reqwest::Client,
    config: &GoogleSignInConfig,
    id_token: &str,
    nonce: Option<&str>,
    invite_code: Option<String>,
    attribution: crate::onboarding::Attribution,
    policy: &crate::access::AuthAccessPolicy,
) -> Result<Finished, SignInError> {
    let audiences = config.accepted_audiences();
    let info = verify_id_token(http, &config.jwks_url, &audiences, id_token, nonce).await?;
    let invite_code = invite_code.filter(|c| !c.trim().is_empty());
    finish_with_identity(pool, info, Purpose::SignIn { invite_code, attribution: attribution.cleaned() }, policy).await
}

#[derive(Debug, Clone, Deserialize)]
struct JwkSet {
    keys: Vec<JwkKey>,
}

#[derive(Debug, Clone, Deserialize)]
struct JwkKey {
    kid: Option<String>,
    kty: String,
    n: Option<String>,
    e: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GoogleIdClaims {
    sub: String,
    email: String,
    #[serde(default)]
    email_verified: bool,
    name: Option<String>,
    given_name: Option<String>,
    nonce: Option<String>,
}

struct CachedJwks {
    keys: Vec<JwkKey>,
    fetched_at: Instant,
}

const JWKS_TTL: Duration = Duration::from_secs(300);

fn jwks_cache() -> &'static Mutex<HashMap<String, CachedJwks>> {
    static CACHE: OnceLock<Mutex<HashMap<String, CachedJwks>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

async fn load_jwk(http: &reqwest::Client, jwks_url: &str, kid: &str) -> Result<JwkKey, SignInError> {
    if let Some(found) = find_cached_jwk(jwks_url, kid) {
        return Ok(found);
    }
    let set: JwkSet = http
        .get(jwks_url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| SignInError::GoogleRejected)?
        .json()
        .await
        .map_err(|_| SignInError::GoogleRejected)?;
    let found = set.keys.iter().find(|k| k.kty == "RSA" && k.kid.as_deref() == Some(kid)).cloned();
    if let Ok(mut cache) = jwks_cache().lock() {
        cache.insert(jwks_url.to_string(), CachedJwks { keys: set.keys, fetched_at: Instant::now() });
    }
    found.ok_or(SignInError::GoogleRejected)
}

fn find_cached_jwk(jwks_url: &str, kid: &str) -> Option<JwkKey> {
    let cache = jwks_cache().lock().ok()?;
    let entry = cache.get(jwks_url)?;
    if entry.fetched_at.elapsed() >= JWKS_TTL {
        return None;
    }
    entry.keys.iter().find(|k| k.kty == "RSA" && k.kid.as_deref() == Some(kid)).cloned()
}

/// Verifies a Google OIDC ID token against `jwks_url` and `allowed_audiences`.
pub async fn verify_id_token(
    http: &reqwest::Client,
    jwks_url: &str,
    allowed_audiences: &[String],
    id_token: &str,
    expected_nonce: Option<&str>,
) -> Result<UserInfo, SignInError> {
    if id_token.trim().is_empty() || allowed_audiences.is_empty() {
        return Err(SignInError::GoogleRejected);
    }
    let header = jsonwebtoken::decode_header(id_token).map_err(|_| SignInError::GoogleRejected)?;
    if header.alg != Algorithm::RS256 {
        return Err(SignInError::GoogleRejected);
    }
    let kid = header.kid.as_deref().ok_or(SignInError::GoogleRejected)?;
    let jwk = load_jwk(http, jwks_url, kid).await?;
    let (Some(n), Some(e)) = (jwk.n.as_deref(), jwk.e.as_deref()) else {
        return Err(SignInError::GoogleRejected);
    };
    let decoding_key = DecodingKey::from_rsa_components(n, e).map_err(|_| SignInError::GoogleRejected)?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_issuer(&["https://accounts.google.com", "accounts.google.com"]);
    validation.set_audience(allowed_audiences);
    validation.validate_exp = true;

    let claims = jsonwebtoken::decode::<GoogleIdClaims>(id_token, &decoding_key, &validation)
        .map_err(|_| SignInError::GoogleRejected)?
        .claims;

    if let Some(raw_nonce) = expected_nonce.map(str::trim).filter(|s| !s.is_empty()) {
        let hashed = hex::encode(Sha256::digest(raw_nonce.as_bytes()));
        let token_nonce = claims.nonce.as_deref().ok_or(SignInError::GoogleRejected)?;
        if token_nonce != raw_nonce && token_nonce != hashed {
            return Err(SignInError::GoogleRejected);
        }
    }

    Ok(UserInfo {
        sub: claims.sub,
        email: claims.email,
        email_verified: claims.email_verified,
        name: claims.name,
        given_name: claims.given_name,
    })
}

async fn finish_with_identity(
    pool: &PgPool,
    info: UserInfo,
    purpose: Purpose,
    policy: &crate::access::AuthAccessPolicy,
) -> Result<Finished, SignInError> {
    let email = info.email.trim().to_lowercase();
    let is_link = matches!(purpose, Purpose::Link { .. });
    if !is_link && policy.blocks_both(&email) {
        return Err(SignInError::AuthRestricted);
    }
    // A Google account or address held by an account closed past its grace is free again.
    if !is_link {
        let mut conn = pool.acquire().await?;
        crate::closed_account::release_expired(&mut conn, &email, Some(&info.sub)).await?;
    }

    let owner: Option<Uuid> = sqlx::query_scalar("SELECT user_id FROM google_identities WHERE google_sub = $1")
        .bind(&info.sub)
        .fetch_optional(pool)
        .await?;

    if let Purpose::Link { user_id } = purpose {
        if owner.is_some_and(|o| o != user_id) {
            return Err(SignInError::LinkedElsewhere);
        }
        save_identity(pool, user_id, &info.sub, &email).await?;
        return Ok(Finished::Linked { user_id, email });
    }

    let Purpose::SignIn { invite_code, attribution } = purpose else {
        unreachable!();
    };

    // A returning Google user.
    if let Some(user_id) = owner {
        if policy.blocks_login(&email) {
            return Err(SignInError::LoginDisabled);
        }
        sqlx::query("UPDATE google_identities SET email = $2 WHERE user_id = $1").bind(user_id).bind(&email).execute(pool).await?;
        return Ok(Finished::SignedIn { user_id, email, is_new: false });
    }

    if !info.email_verified {
        return Err(SignInError::EmailNotVerified);
    }

    // Someone who signed up with a password using this same (verified) address: Google now signs
    // in to that account too.
    let by_email: Option<Uuid> = sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE lower(email) = $1")
        .bind(&email)
        .fetch_optional(pool)
        .await?;
    if let Some(user_id) = by_email {
        if policy.blocks_login(&email) {
            return Err(SignInError::LoginDisabled);
        }
        save_identity(pool, user_id, &info.sub, &email).await?;
        return Ok(Finished::SignedIn { user_id, email, is_new: false });
    }

    if policy.blocks_registration(&email) {
        return Err(SignInError::RegistrationDisabled);
    }

    let first_name = info
        .given_name
        .clone()
        .or_else(|| info.name.as_deref().and_then(|n| n.split_whitespace().next()).map(str::to_string))
        .unwrap_or_else(|| email.split('@').next().unwrap_or("My").to_string());
    let user_id = create_account(pool, &email, &info.sub, info.name.as_deref(), &first_name, invite_code.as_deref(), &attribution).await?;
    Ok(Finished::SignedIn { user_id, email, is_new: true })
}

async fn save_identity(pool: &PgPool, user_id: Uuid, sub: &str, email: &str) -> Result<(), SignInError> {
    sqlx::query(
        "INSERT INTO google_identities (user_id, google_sub, email) VALUES ($1, $2, $3) \
         ON CONFLICT (user_id) DO UPDATE SET google_sub = EXCLUDED.google_sub, email = EXCLUDED.email",
    )
    .bind(user_id)
    .bind(sub)
    .bind(email)
    .execute(pool)
    .await?;
    Ok(())
}

/// A new account from a Google sign-in: the user, their email record (with a password nobody
/// knows, so password sign-in stays off until they set one), their own space or the invite's
/// organization, and their name.
async fn create_account(
    pool: &PgPool,
    email: &str,
    sub: &str,
    name: Option<&str>,
    first_name: &str,
    invite_code: Option<&str>,
    attribution: &crate::onboarding::Attribution,
) -> Result<Uuid, SignInError> {
    let unusable_password = {
        use rand::RngCore;
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        hash_password(&hex::encode(bytes)).map_err(|e| SignInError::Other(e.to_string()))?
    };

    let mut tx = pool.begin().await?;
    if !crate::beta::signup_open(&mut tx, email).await? {
        return Err(SignInError::BetaClosed);
    }
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&mut *tx).await?;
    sqlx::query("INSERT INTO web_credentials (user_id, email, password_hash, password_login) VALUES ($1, $2, $3, false)")
        .bind(user_id)
        .bind(email)
        .bind(&unusable_password)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO google_identities (user_id, google_sub, email) VALUES ($1, $2, $3)")
        .bind(user_id)
        .bind(sub)
        .bind(email)
        .execute(&mut *tx)
        .await?;

    let org = match invite_code {
        Some(code) => OrgMode::Join { invite_code: code.to_string() },
        None => OrgMode::Create { name: format!("{first_name}'s space") },
    };
    if !place_in_org(&mut tx, user_id, org).await? {
        return Err(SignInError::InvalidInvite);
    }
    crate::beta::note_signup(&mut tx, user_id, email).await?;
    crate::onboarding::open(&mut tx, user_id, attribution).await?;

    if let Some(name) = name.map(str::trim).filter(|n| !n.is_empty()) {
        sqlx::query("INSERT INTO user_profiles (user_id, display_name) VALUES ($1, $2) ON CONFLICT (user_id) DO NOTHING")
            .bind(user_id)
            .bind(name)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(user_id)
}

/// The user's sign-in methods, for Account settings.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct SignInMethods {
    pub password: bool,
    pub google_email: Option<String>,
}

pub async fn methods(pool: &PgPool, user_id: Uuid) -> Result<SignInMethods, sqlx::Error> {
    let password: bool = sqlx::query_scalar("SELECT password_login FROM web_credentials WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?
        .unwrap_or(false);
    let google_email: Option<String> =
        sqlx::query_scalar("SELECT email FROM google_identities WHERE user_id = $1").bind(user_id).fetch_optional(pool).await?;
    Ok(SignInMethods { password, google_email })
}

/// Removes Google sign-in, unless it's the only way this user can sign in.
pub async fn unlink(pool: &PgPool, user_id: Uuid) -> Result<bool, SignInError> {
    let current = methods(pool, user_id).await?;
    if !current.password {
        return Ok(false);
    }
    sqlx::query("DELETE FROM google_identities WHERE user_id = $1").bind(user_id).execute(pool).await?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{EncodingKey, Header};
    use serde::Serialize;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const TEST_KID: &str = "test-google-kid-1";
    const TEST_N: &str = "yqmrAamHJRmfHc7-uRekJkSl9ohhR8s0gMtl4jlvK0vhk6HR2DY2_YbmZw7IDIJofqnmyYox6VTOqsmbpf2KWzxs9nH8E8WWkYfUxMAwbn9BLtz4LkU2_lDHcstRxJqJY3fZpupaCH_aiKPTTRX-SesLVVYZU4AA1q-3T6fT4k8syfwSDs9Yqk2AE7HK0osmUieuRPwvvqdhjMmeN1HPJSDwzRjtZkMh06JFdebeJgelZBf0E37_0IHlvNWYaGId_4-WxXl88yfRCbnDD9aBSOsAFFtD-MI-z0c6WaAJZaPoATJtaImDmQ8zHTHvI0Os-4cyhSxj-hJBQ64AlwcYPw";
    const TEST_E: &str = "AQAB";
    const TEST_PRIVATE_PEM: &str = "-----BEGIN PRIVATE KEY-----\n\
MIIEvwIBADANBgkqhkiG9w0BAQEFAASCBKkwggSlAgEAAoIBAQDKqasBqYclGZ8d\n\
zv65F6QmRKX2iGFHyzSAy2XiOW8rS+GTodHYNjb9huZnDsgMgmh+qebJijHpVM6q\n\
yZul/YpbPGz2cfwTxZaRh9TEwDBuf0Eu3PguRTb+UMdyy1HEmoljd9mm6loIf9qI\n\
o9NNFf5J6wtVVhlTgADWr7dPp9PiTyzJ/BIOz1iqTYATscrSiyZSJ65E/C++p2GM\n\
yZ43Uc8lIPDNGO1mQyHTokV15t4mB6VkF/QTfv/QgeW81ZhoYh3/j5bFeXzzJ9EJ\n\
ucMP1oFI6wAUW0P4wj7PRzpZoAllo+gBMm1oiYOZDzMdMe8jQ6z7hzKFLGP6EkFD\n\
rgCXBxg/AgMBAAECggEAFBywvP+odZzsfAZR+WdoYb3X+eErRPcxv4MFROVDQY43\n\
FYdubku5uwDwtj3ddNRaRLuyt2yGAIHAksANjh8HudSDfGpFGbyMRpFZeFRvBKrk\n\
pUnGPWf0CbAAOHBcrdX87XNJlSAruC02sERl0KrD620D2RUBesEOFEAoQSOcH5i4\n\
/Lpt75XZBt/7nFe4/hLRzXqFQRkuFpti4Q5mMPbagVtc5rGt8j6bLL9VLIDYuX3i\n\
7e3bZZXmRvLKJZ11Z/uhcucL3kD+gKgbZp/1n31kV9nuJQ8hVCEzInJ/O3dtH+iD\n\
vHhRBbs2aI/AvTjuAm65HzgekMB1aRgJaQ9Lqga7zQKBgQDr33skKbOCJEbCkwXm\n\
TVpdS0TccYXPQt4FZwePjitxis7oak8Qc3ljd/BYMtkYXpAWYaCXZoBcSDAtAgYP\n\
6jytqela10YKgWvrGocJSwG2pw+Cg1SsAMk3MQh5SpE7nDiIqAG9GCjezM2gq+jY\n\
ZZi8kT+Zw9MB/3oMxNgHVvaaDQKBgQDb9LpOIF6Ju9pIOBUct3nAyDW+tG9iBTzS\n\
E5aeaEsrdGT0l2etVlMNbYnfhKRoABw669eEAbIAQReWbhWnmN1YMrq7EbDQ7pPV\n\
Iznuoht4tH2lgXDhYWu8+FM4uAsPmVjcP9HXVsO1/O7rwtXvOjsZHfsxCwUGXPei\n\
+PkEIlZkewKBgQDWV+CMTUTt989Bk99hmFuMuhCajqL9ZJNjr2vEfXpnFK/ProOo\n\
vHbL+Ds1uwdjSNOBMzh/PMtakNMOo28k2URIwEXpogTpGREbtaCOxlWJSSkj/fpc\n\
z94KRImhxyxRUjZhoOLrll/Vj6Ew5+eRdkmk2g1EyxoeD642mk6B5Pn1pQKBgQDM\n\
ZmHzVDVGPWGdlzBXXVExi1wWekq/hip89mMTlcu0+BcRDNn1xLCtW8uyAOtfEisp\n\
vhyquYCWp+apjmdlNbML0SihytDLd8m9WVzum4p34xKYCO/DIesi0olTvgPZXSGs\n\
m0n/mMuKhR/py0dPZoeg0bGqY5kpzp75vfB6nQY3nQKBgQCLTwZle8Tf1hdLz64c\n\
6w/tK9CT9ZX3me2ZKYWy3wuM1RXmimRkESQCBXUQ1hheggDvh/AI/YGR+5R06C4q\n\
D3yLX8wvBFug3s40mXH+jxk2g00aaKoK40vZe0Tvx2fZE1jVlRzk0L7ccDsmDR1v\n\
BtmD3KwI3HVooXmzo0kvIparGA==\n\
-----END PRIVATE KEY-----";

    #[derive(Serialize)]
    struct TestClaims<'a> {
        iss: &'a str,
        aud: &'a str,
        sub: &'a str,
        email: &'a str,
        email_verified: bool,
        name: Option<&'a str>,
        given_name: Option<&'a str>,
        nonce: Option<&'a str>,
        exp: usize,
    }

    fn sign_token(claims: &TestClaims<'_>) -> String {
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(TEST_KID.to_string());
        let key = EncodingKey::from_rsa_pem(TEST_PRIVATE_PEM.as_bytes()).unwrap();
        jsonwebtoken::encode(&header, claims, &key).unwrap()
    }

    async fn mount_jwks(server: &MockServer) {
        Mock::given(method("GET"))
            .and(path("/oauth2/v3/certs"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "keys": [{
                    "kid": TEST_KID,
                    "kty": "RSA",
                    "alg": "RS256",
                    "use": "sig",
                    "n": TEST_N,
                    "e": TEST_E,
                }]
            })))
            .mount(server)
            .await;
    }

    fn future_exp() -> usize {
        (chrono::Utc::now().timestamp() + 3600) as usize
    }

    #[tokio::test]
    async fn verifies_valid_google_id_token_with_hashed_nonce() {
        let server = MockServer::start().await;
        mount_jwks(&server).await;
        let raw_nonce = "random-raw-nonce-123";
        let hashed = hex::encode(Sha256::digest(raw_nonce.as_bytes()));
        let token = sign_token(&TestClaims {
            iss: "https://accounts.google.com",
            aud: "ios-client-id",
            sub: "g-sub-1",
            email: "ana@example.com",
            email_verified: true,
            name: Some("Ana Putri"),
            given_name: Some("Ana"),
            nonce: Some(&hashed),
            exp: future_exp(),
        });

        let info = verify_id_token(
            &reqwest::Client::new(),
            &format!("{}/oauth2/v3/certs", server.uri()),
            &["web-client-id".into(), "ios-client-id".into()],
            &token,
            Some(raw_nonce),
        )
        .await
        .unwrap();

        assert_eq!(info.sub, "g-sub-1");
        assert_eq!(info.email, "ana@example.com");
        assert!(info.email_verified);
        assert_eq!(info.given_name.as_deref(), Some("Ana"));
    }

    #[tokio::test]
    async fn rejects_wrong_audience_wrong_nonce_and_expired_token() {
        let server = MockServer::start().await;
        mount_jwks(&server).await;
        let http = reqwest::Client::new();
        let jwks = format!("{}/oauth2/v3/certs", server.uri());
        let audiences = vec!["web-client-id".to_string()];

        let wrong_aud = sign_token(&TestClaims {
            iss: "https://accounts.google.com",
            aud: "other-client-id",
            sub: "g-1",
            email: "a@b.com",
            email_verified: true,
            name: None,
            given_name: None,
            nonce: None,
            exp: future_exp(),
        });
        assert_eq!(verify_id_token(&http, &jwks, &audiences, &wrong_aud, None).await, Err(SignInError::GoogleRejected));

        let wrong_nonce = sign_token(&TestClaims {
            iss: "accounts.google.com",
            aud: "web-client-id",
            sub: "g-1",
            email: "a@b.com",
            email_verified: true,
            name: None,
            given_name: None,
            nonce: Some("different-nonce"),
            exp: future_exp(),
        });
        assert_eq!(verify_id_token(&http, &jwks, &audiences, &wrong_nonce, Some("expected-nonce")).await, Err(SignInError::GoogleRejected));

        let expired = sign_token(&TestClaims {
            iss: "https://accounts.google.com",
            aud: "web-client-id",
            sub: "g-1",
            email: "a@b.com",
            email_verified: true,
            name: None,
            given_name: None,
            nonce: None,
            exp: 1_000_000,
        });
        assert_eq!(verify_id_token(&http, &jwks, &audiences, &expired, None).await, Err(SignInError::GoogleRejected));
    }
}

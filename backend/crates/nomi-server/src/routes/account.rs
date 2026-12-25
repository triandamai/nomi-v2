//! Settings › General's account rows: moving the account to a new email address (confirmed with a
//! code sent to the new address) and closing the account (with the password or a fresh code).
//!
//! A closed account is kept as a row, as an admin removing someone keeps their membership row:
//! chats, projects and usage other people share point at it. Its sign-in, sign-ins on every
//! device, memberships and personal data (profile, memories, connections, keys, reminders) are
//! removed. A workspace only they are in closes with it; one they're the only owner of, with
//! other people in it, has to be handed over (or closed) first.

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nomi_auth::closed_account;
use nomi_auth::email_code::{self, CodeError, Purpose};
use nomi_auth::extractor::AuthClaims;

use super::auth::{
    account_mailer, code_error, email_the_code, json_error, JsonError, VerificationInfo,
};
use crate::account_notices::{self, AccountNotice, Recipient};
use crate::app::AppState;

async fn locale_of(state: &AppState, user_id: Uuid) -> nomi_i18n::Locale {
    match state.pool.acquire().await {
        Ok(mut conn) => nomi_agent_core::locale::user_locale(&mut conn, user_id).await,
        Err(_) => nomi_i18n::Locale::default(),
    }
}

fn db_error(e: sqlx::Error) -> JsonError {
    code_error(CodeError::Db(e))
}

/// Sends a code for `purpose` (to `email`, or the account's own address) and says where it went.
async fn send_account_code(
    state: &AppState,
    user_id: Uuid,
    purpose: Purpose,
    email: Option<&str>,
) -> Result<Json<VerificationInfo>, JsonError> {
    let (challenge, code) = email_code::start_for_account(&state.pool, user_id, purpose, email)
        .await
        .map_err(code_error)?;
    let locale = locale_of(state, user_id).await;
    email_the_code(account_mailer(state).as_ref(), &challenge, &code, locale).await?;
    Ok(Json(VerificationInfo::from(&challenge)))
}

#[derive(Deserialize)]
pub struct Proof {
    pub password: Option<String>,
    pub challenge_id: Option<Uuid>,
    pub code: Option<String>,
}

impl Proof {
    async fn check(
        &self,
        state: &AppState,
        user_id: Uuid,
        purpose: Purpose,
    ) -> Result<bool, JsonError> {
        match (
            self.password.as_deref().filter(|p| !p.is_empty()),
            self.challenge_id,
            self.code.as_deref(),
        ) {
            (Some(password), _, _) => {
                if !check_password(state, user_id, password).await? {
                    return Err(json_error(StatusCode::FORBIDDEN, "wrong_password"));
                }
                Ok(true)
            }
            (None, Some(challenge_id), Some(code)) => {
                email_code::verify_for_account(&state.pool, challenge_id, user_id, purpose, code)
                    .await
                    .map_err(code_error)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

#[derive(Deserialize)]
pub struct ChangeEmailRequest {
    pub email: String,
    #[serde(flatten)]
    pub proof: Proof,
}

/// `POST /api/account/email`: sends a code to the new address. Nothing changes until it's entered
/// (`POST /api/account/email/verify`).
pub async fn start_email_change(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<ChangeEmailRequest>,
) -> Result<Json<VerificationInfo>, JsonError> {
    let email = req.email.trim().to_lowercase();
    if !super::orgs::valid_email(&email) {
        return Err(json_error(StatusCode::BAD_REQUEST, "invalid_email"));
    }
    let current: Option<String> =
        sqlx::query_scalar("SELECT lower(email) FROM web_credentials WHERE user_id = $1")
            .bind(claims.sub)
            .fetch_optional(&state.pool)
            .await
            .map_err(db_error)?;
    let Some(current) = current else {
        return Err(json_error(StatusCode::NOT_FOUND, "no_email_account"));
    };
    if current == email {
        return Err(json_error(StatusCode::BAD_REQUEST, "same_email"));
    }
    if email_taken(&state, &email).await? {
        return Err(json_error(StatusCode::CONFLICT, "email_taken"));
    }
    if !req.proof.check(&state, claims.sub, Purpose::ConfirmIdentity).await? {
        tracing::warn!(user_id = %claims.sub, "an email change started without a password or code");
    }
    send_account_code(&state, claims.sub, Purpose::ChangeEmail, Some(&email)).await
}

async fn email_taken(state: &AppState, email: &str) -> Result<bool, JsonError> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM web_credentials WHERE lower(email) = $1)")
        .bind(email)
        .fetch_one(&state.pool)
        .await
        .map_err(db_error)
}

#[derive(Deserialize)]
pub struct CodeRequest {
    pub challenge_id: Uuid,
    pub code: String,
}

#[derive(Serialize)]
pub struct EmailChanged {
    pub email: String,
}

/// `POST /api/account/email/verify`: the code from the new address moves the account to it (it
/// counts as confirmed). Sign-in with the old address stops working.
pub async fn verify_email_change(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<CodeRequest>,
) -> Result<Json<EmailChanged>, JsonError> {
    let email = email_code::verify_for_account(
        &state.pool,
        req.challenge_id,
        claims.sub,
        Purpose::ChangeEmail,
        &req.code,
    )
    .await
    .map_err(code_error)?
    .to_lowercase();
    // Someone may have taken it while the code was on its way.
    if email_taken(&state, &email).await? {
        return Err(json_error(StatusCode::CONFLICT, "email_taken"));
    }
    let old_address = Recipient::of(&state.pool, claims.sub).await;
    let updated = sqlx::query(
        "UPDATE web_credentials SET email = $2, email_verified_at = now() WHERE user_id = $1",
    )
    .bind(claims.sub)
    .bind(&email)
    .execute(&state.pool)
    .await;
    match updated {
        Ok(_) => {
            account_notices::tell(
                account_mailer(&state),
                old_address,
                AccountNotice::EmailChanged {
                    new_email: email.clone(),
                },
            );
            Ok(Json(EmailChanged { email }))
        }
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            Err(json_error(StatusCode::CONFLICT, "email_taken"))
        }
        Err(e) => Err(db_error(e)),
    }
}

/// `POST /api/account/delete/code`: sends a code to the account's address, to close it without
/// the password (an account made with Google or a code has none).
pub async fn start_delete(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<VerificationInfo>, JsonError> {
    send_code_to_own_address(&state, claims.sub, Purpose::DeleteAccount).await
}

pub async fn start_confirm(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<VerificationInfo>, JsonError> {
    send_code_to_own_address(&state, claims.sub, Purpose::ConfirmIdentity).await
}

async fn send_code_to_own_address(
    state: &AppState,
    user_id: Uuid,
    purpose: Purpose,
) -> Result<Json<VerificationInfo>, JsonError> {
    let has_email: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM web_credentials WHERE user_id = $1)")
            .bind(user_id)
            .fetch_one(&state.pool)
            .await
            .map_err(db_error)?;
    if !has_email {
        return Err(json_error(StatusCode::NOT_FOUND, "no_email_account"));
    }
    send_account_code(state, user_id, purpose, None).await
}

#[derive(Serialize, sqlx::FromRow)]
pub struct OrgToHandOver {
    pub id: Uuid,
    pub name: String,
}

/// Workspaces the person is the only owner of while other people are in them.
async fn orgs_to_hand_over(
    state: &AppState,
    user_id: Uuid,
) -> Result<Vec<OrgToHandOver>, sqlx::Error> {
    sqlx::query_as(
        "SELECT o.id, o.name FROM memberships m JOIN organizations o ON o.id = m.org_id AND o.deleted_at IS NULL \
         WHERE m.user_id = $1 AND m.status = 'active' AND m.role = 'owner' \
           AND NOT EXISTS (SELECT 1 FROM memberships x WHERE x.org_id = m.org_id AND x.user_id <> $1 AND x.status = 'active' AND x.role = 'owner') \
           AND EXISTS (SELECT 1 FROM memberships x WHERE x.org_id = m.org_id AND x.user_id <> $1 AND x.status = 'active') \
         ORDER BY o.name",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await
}

async fn check_password(
    state: &AppState,
    user_id: Uuid,
    password: &str,
) -> Result<bool, JsonError> {
    let hash: Option<String> = sqlx::query_scalar(
        "SELECT password_hash FROM web_credentials WHERE user_id = $1 AND password_login",
    )
    .bind(user_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(db_error)?;
    Ok(hash
        .is_some_and(|hash| nomi_auth::password::verify_password(password, &hash).unwrap_or(false)))
}

/// Workspaces only the person is in: they close with the account.
async fn orgs_to_close(state: &AppState, user_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT m.org_id FROM memberships m JOIN organizations o ON o.id = m.org_id AND o.deleted_at IS NULL \
         WHERE m.user_id = $1 AND m.status = 'active' \
           AND NOT EXISTS (SELECT 1 FROM memberships x WHERE x.org_id = m.org_id AND x.user_id <> $1 AND x.status = 'active')",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await
}

/// How a workspace that closes with the account is closed (as `DELETE /api/orgs/:id` does);
/// `$1` is the workspaces' ids. [`MARK_ORGS_CLOSED`] then closes them, recording the account so
/// restoring it reopens them.
const CLOSE_ORGS: &[&str] = &[
    "DELETE FROM org_invites WHERE used_at IS NULL AND org_id = ANY($1)",
    "UPDATE user_preferences SET project_org_id = NULL WHERE project_org_id = ANY($1)",
    "UPDATE user_preferences SET open_org_id = NULL WHERE open_org_id = ANY($1)",
];

/// `$1` is the workspaces' ids, `$2` the account they close with.
const MARK_ORGS_CLOSED: &str = "UPDATE organizations SET deleted_at = now(), closed_with_account = $2 WHERE id = ANY($1)";

/// What closing an account ends, in order; `$1` is the account. Closing can be undone for 30 days
/// by signing in again (nomi_auth::closed_account), so the person's content, sign-in methods,
/// memory, reminders, connections and settings all stay until the hourly erasure removes them
/// (nomi-worker's account_erasure). Meanwhile nothing acts for a closed account: every sign-in
/// ends, pushes have nowhere to go, and reminders, scheduled jobs, emails, renewals and share
/// links skip accounts with `deleted_at` set. Memberships that were active are marked, to come
/// back on restore.
const CLOSE_ACCOUNT: &[&str] = &[
    "DELETE FROM org_invites WHERE used_at IS NULL AND invited_by = $1",
    "UPDATE memberships SET removed_with_account = (status = 'active'), status = 'removed' WHERE user_id = $1 AND status <> 'removed'",
    "DELETE FROM project_presence WHERE user_id = $1",
    "UPDATE refresh_tokens SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL",
    "DELETE FROM devices WHERE user_id = $1",
    "DELETE FROM web_push_subscriptions WHERE user_id = $1",
    "DELETE FROM sign_in_challenges WHERE user_id = $1",
    "DELETE FROM password_resets WHERE user_id = $1",
    "UPDATE users SET deleted_at = now(), active_org_id = NULL, recent_activity = NULL, recent_activity_at = NULL WHERE id = $1",
];

/// `DELETE /api/account`: closes the signed-in person's account, with their password or a fresh
/// code. Every device is signed out; signing in within 30 days restores it. `409 sole_owner` lists the workspaces to hand over first.
pub async fn delete_account(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(proof): Json<Proof>,
) -> Result<StatusCode, JsonError> {
    let user_id = claims.sub;
    // Check what's wrong before using up a code, so a refused delete can be tried again.
    let blocking = orgs_to_hand_over(&state, user_id).await.map_err(db_error)?;
    if !blocking.is_empty() {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "sole_owner", "orgs": blocking })),
        ));
    }
    if !proof.check(&state, user_id, Purpose::DeleteAccount).await? {
        return Err(json_error(
            StatusCode::BAD_REQUEST,
            "password_or_code_required",
        ));
    }

    let person = Recipient::of(&state.pool, user_id).await;
    let devices: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM devices WHERE user_id = $1")
        .bind(user_id)
        .fetch_all(&state.pool)
        .await
        .map_err(db_error)?;
    let closing = orgs_to_close(&state, user_id).await.map_err(db_error)?;
    let mut tx = state.pool.begin().await.map_err(db_error)?;
    if !closing.is_empty() {
        for statement in CLOSE_ORGS {
            sqlx::query(statement).bind(&closing).execute(&mut *tx).await.map_err(|e| {
                tracing::error!(error = %e, statement, "closing an account's workspaces failed");
                db_error(e)
            })?;
        }
        sqlx::query(MARK_ORGS_CLOSED).bind(&closing).bind(user_id).execute(&mut *tx).await.map_err(|e| {
            tracing::error!(error = %e, "closing an account's workspaces failed");
            db_error(e)
        })?;
    }
    for statement in CLOSE_ACCOUNT {
        sqlx::query(statement)
            .bind(user_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, statement, "closing an account failed");
                db_error(e)
            })?;
    }
    tx.commit().await.map_err(db_error)?;
    for device_id in devices {
        crate::presence::announce(
            user_id,
            &nomi_realtime::UserEnvelope::DeviceSignedOut { device_id },
        );
    }
    tracing::info!(%user_id, "account closed");
    match closed_account::last_day_to_restore(&state.pool, user_id).await {
        Ok(last_day) => account_notices::tell(
            account_mailer(&state),
            person,
            AccountNotice::Closed { last_day },
        ),
        Err(e) => {
            tracing::error!(error = %e, %user_id, "couldn't tell someone their account closed")
        }
    }
    Ok(StatusCode::NO_CONTENT)
}

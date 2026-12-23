use rand::RngCore;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use super::{claims::Claims, permissions::compute_permissions};

const REFRESH_TOKEN_TTL_DAYS: &str = "30 days";
const ACCESS_TOKEN_TTL_SECONDS: i64 = 30 * 60;

#[derive(Debug, thiserror::Error)]
pub enum RefreshError {
    #[error("refresh token invalid, revoked, or expired")]
    Invalid,
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    #[error(transparent)]
    Claims(#[from] super::claims::ClaimsError),
}

pub fn hash_token(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn generate_raw_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub async fn issue_refresh_token(pool: &PgPool, user_id: Uuid) -> Result<String, sqlx::Error> {
    let raw = generate_raw_token();
    let token_hash = hash_token(&raw);
    sqlx::query(&format!(
        "INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, now() + interval '{REFRESH_TOKEN_TTL_DAYS}')"
    ))
    .bind(user_id)
    .bind(&token_hash)
    .execute(pool)
    .await?;
    Ok(raw)
}

pub async fn refresh_access_token(
    pool: &PgPool,
    raw_refresh_token: &str,
    jwt_secret: &str,
) -> Result<String, RefreshError> {
    let token_hash = hash_token(raw_refresh_token);

    let user_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT user_id FROM refresh_tokens WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > now()",
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?;

    let user_id = user_id.ok_or(RefreshError::Invalid)?;

    // Someone who keeps coming back stays signed in: each use pushes the expiry out again.
    sqlx::query(&format!("UPDATE refresh_tokens SET expires_at = now() + interval '{REFRESH_TOKEN_TTL_DAYS}' WHERE token_hash = $1"))
        .bind(&token_hash)
        .execute(pool)
        .await?;

    let permissions = compute_permissions(pool, user_id).await?;
    let active_org_id = super::login::active_org(pool, user_id).await?;

    let claims = Claims::new(user_id, active_org_id, permissions, ACCESS_TOKEN_TTL_SECONDS);
    Ok(claims.encode(jwt_secret)?)
}

/// Notes the device a sign-in belongs to, so signing that device out ends it. An older sign-in is
/// tagged the first time its device refreshes with it.
pub async fn tag_device(pool: &PgPool, raw_refresh_token: &str, device_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE refresh_tokens SET device_id = $2 WHERE token_hash = $1")
        .bind(hash_token(raw_refresh_token))
        .bind(device_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Ends every sign-in made on `device_id`; returns how many there were.
pub async fn revoke_device(pool: &PgPool, user_id: Uuid, device_id: Uuid) -> Result<u64, sqlx::Error> {
    let revoked = sqlx::query("UPDATE refresh_tokens SET revoked_at = now() WHERE user_id = $1 AND device_id = $2 AND revoked_at IS NULL")
        .bind(user_id)
        .bind(device_id)
        .execute(pool)
        .await?;
    Ok(revoked.rows_affected())
}

pub async fn end_other_sign_ins(
    pool: &PgPool,
    user_id: Uuid,
    raw_refresh_token: &str,
    this_device: Option<Uuid>,
) -> Result<Option<Vec<Uuid>>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let kept: Option<(Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT id, device_id FROM refresh_tokens WHERE token_hash = $1 AND user_id = $2 AND revoked_at IS NULL AND expires_at > now() FOR UPDATE",
    )
    .bind(hash_token(raw_refresh_token))
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((kept, noted_device)) = kept else { return Ok(None) };
    sqlx::query("UPDATE refresh_tokens SET revoked_at = now() WHERE user_id = $1 AND id <> $2 AND revoked_at IS NULL")
        .bind(user_id)
        .bind(kept)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM web_push_subscriptions WHERE user_id = $1").bind(user_id).execute(&mut *tx).await?;
    let signed_out = match noted_device.or(this_device) {
        Some(kept_device) => {
            sqlx::query_scalar("DELETE FROM devices WHERE user_id = $1 AND id <> $2 RETURNING id")
                .bind(user_id)
                .bind(kept_device)
                .fetch_all(&mut *tx)
                .await?
        }
        None => Vec::new(),
    };
    tx.commit().await?;
    Ok(Some(signed_out))
}

pub async fn revoke_refresh_token(pool: &PgPool, raw_refresh_token: &str) -> Result<(), sqlx::Error> {
    let token_hash = hash_token(raw_refresh_token);
    sqlx::query("UPDATE refresh_tokens SET revoked_at = now() WHERE token_hash = $1")
        .bind(&token_hash)
        .execute(pool)
        .await?;
    Ok(())
}

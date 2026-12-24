//! A closed account (`users.deleted_at`) can be restored for 30 days: signing in again by any
//! path puts it back as it was, with the workspaces that closed with it. After that it can't sign
//! in, its address and Google account are free for a new account, and the hourly erasure
//! (nomi-worker's `account_erasure`) removes its content.

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// Days a closed account can still be restored.
pub const GRACE_DAYS: i32 = 30;

/// Where an account stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Open (or no such account).
    Open,
    /// Closed less than [`GRACE_DAYS`] ago: signing in restores it.
    Restorable,
    /// Closed longer ago: it can't sign in, and is erased or about to be.
    Expired,
}

pub async fn standing(pool: &PgPool, user_id: Uuid) -> Result<Standing, sqlx::Error> {
    let row: Option<Option<bool>> = sqlx::query_scalar(
        "SELECT CASE WHEN deleted_at IS NULL THEN NULL ELSE deleted_at > now() - make_interval(days => $2) END FROM users WHERE id = $1",
    )
    .bind(user_id)
    .bind(GRACE_DAYS)
    .fetch_optional(pool)
    .await?;
    Ok(match row.flatten() {
        None => Standing::Open,
        Some(true) => Standing::Restorable,
        Some(false) => Standing::Expired,
    })
}

pub async fn last_day_to_restore(pool: &PgPool, user_id: Uuid) -> Result<chrono::NaiveDate, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT ((u.deleted_at + make_interval(days => $2)) AT TIME ZONE COALESCE(tz.name, 'UTC'))::date \
         FROM users u LEFT JOIN user_preferences p ON p.user_id = u.id LEFT JOIN pg_timezone_names tz ON tz.name = p.timezone \
         WHERE u.id = $1 AND u.deleted_at IS NOT NULL",
    )
    .bind(user_id)
    .bind(GRACE_DAYS)
    .fetch_one(pool)
    .await
}

/// The closed account `email` signs in to, while it can still be restored.
pub async fn restorable_by_email(pool: &PgPool, email: &str) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT u.id FROM web_credentials w JOIN users u ON u.id = w.user_id \
         WHERE lower(w.email) = lower($1) AND u.deleted_at > now() - make_interval(days => $2)",
    )
    .bind(email)
    .bind(GRACE_DAYS)
    .fetch_optional(pool)
    .await
}

/// Puts a closed account back while it's within its grace: open again, back in the workspaces it
/// was active in, and the workspaces that closed with it reopened. `false` when there was nothing
/// to restore (open, or past its grace).
pub async fn restore(pool: &PgPool, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let restored = sqlx::query("UPDATE users SET deleted_at = NULL WHERE id = $1 AND deleted_at > now() - make_interval(days => $2)")
        .bind(user_id)
        .bind(GRACE_DAYS)
        .execute(&mut *tx)
        .await?
        .rows_affected()
        > 0;
    if restored {
        sqlx::query("UPDATE organizations SET deleted_at = NULL, closed_with_account = NULL WHERE closed_with_account = $1")
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE memberships SET status = 'active', removed_with_account = false WHERE user_id = $1 AND removed_with_account")
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    if restored {
        tracing::info!(%user_id, "closed account restored by signing in");
    }
    Ok(restored)
}

/// Lets go of `email` (and the Google account `google_sub`) where they still belong to accounts
/// closed longer ago than the grace, so they can make a new account; the rest of those accounts
/// goes with the hourly erasure. Returns how many sign-in records were let go.
pub async fn release_expired(conn: &mut PgConnection, email: &str, google_sub: Option<&str>) -> Result<u64, sqlx::Error> {
    let credentials = sqlx::query(
        "DELETE FROM web_credentials w USING users u WHERE u.id = w.user_id AND lower(w.email) = lower($1) \
           AND u.deleted_at <= now() - make_interval(days => $2)",
    )
    .bind(email)
    .bind(GRACE_DAYS)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    let google = sqlx::query(
        "DELETE FROM google_identities g USING users u WHERE u.id = g.user_id AND (lower(g.email) = lower($1) OR g.google_sub = $2) \
           AND u.deleted_at <= now() - make_interval(days => $3)",
    )
    .bind(email)
    .bind(google_sub)
    .bind(GRACE_DAYS)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    Ok(credentials + google)
}

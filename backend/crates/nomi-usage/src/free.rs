use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use sqlx::PgConnection;
use uuid::Uuid;

pub const FREE_FIXES_A_DAY: i64 = 10;

tokio::task_local! {
    static FREE: Arc<AtomicBool>;
}

pub async fn not_charged<F: Future>(work: F) -> F::Output {
    FREE.scope(Arc::new(AtomicBool::new(true)), work).await
}

pub fn charge_from_here() {
    let _ = FREE.try_with(|free| free.store(false, Ordering::Relaxed));
}

pub(crate) fn is_free() -> bool {
    FREE.try_with(|free| free.load(Ordering::Relaxed)).unwrap_or(false)
}

pub async fn free_fixes_left(conn: &mut PgConnection, user_id: Uuid) -> Result<i64, sqlx::Error> {
    let (timezone, _) = crate::timezone_and_current_month_in(&mut *conn, user_id).await?;
    let today: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM turn_jobs j JOIN channel_identities c ON c.id = j.sender_channel_identity_id \
         WHERE c.user_id = $1 AND j.free AND j.created_at >= date_trunc('day', now() AT TIME ZONE $2) AT TIME ZONE $2",
    )
    .bind(user_id)
    .bind(timezone)
    .fetch_one(conn)
    .await?;
    Ok((FREE_FIXES_A_DAY - today).max(0))
}

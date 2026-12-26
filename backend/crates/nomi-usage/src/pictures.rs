use sqlx::PgConnection;
use uuid::Uuid;

use crate::{timezone_and_current_month_in, IN_MONTH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct PicturesThisMonth {
    pub limit: i32,
    pub used: i64,
}

impl PicturesThisMonth {
    pub fn left(&self) -> i64 {
        (i64::from(self.limit) - self.used).max(0)
    }
}

pub async fn this_month(conn: &mut PgConnection, user_id: Uuid) -> Result<PicturesThisMonth, sqlx::Error> {
    let limit = if crate::playground::is_visitor_in(conn, user_id).await? { 0 } else { crate::plans::subscription_in(conn, user_id).await?.plan.monthly_pictures };
    let (tz, month) = timezone_and_current_month_in(conn, user_id).await?;
    let used: i64 = sqlx::query_scalar(&format!(
        "SELECT (SELECT COALESCE(SUM(pictures), 0) FROM llm_usage WHERE {IN_MONTH} AND source = 'nomi' AND NOT not_charged)::bigint \
              + (SELECT count(*) FROM app_pictures WHERE paid_by = $1 AND state IN ('waiting', 'making'))"
    ))
    .bind(user_id)
    .bind(&tz)
    .bind(&month)
    .fetch_one(conn)
    .await?;
    Ok(PicturesThisMonth { limit, used })
}

use std::time::Duration;

use sqlx::PgPool;
use tokio::task::JoinHandle;
use uuid::Uuid;

use nomi_agent_core::TurnError;

const VALID_FOR: Duration = Duration::from_secs(60);
const RENEW_EVERY: Duration = Duration::from_secs(15);
const FIRST_LOOK_AGAIN: Duration = Duration::from_millis(50);
const SLOWEST_LOOK_AGAIN: Duration = Duration::from_millis(500);

pub struct ChatLease {
    pool: PgPool,
    session_id: Uuid,
    holder: Uuid,
    renewing: JoinHandle<()>,
    given_back: bool,
}

impl ChatLease {
    pub async fn acquire(pool: &PgPool, session_id: Uuid) -> Result<Self, TurnError> {
        let holder = Uuid::new_v4();
        let mut look_again = FIRST_LOOK_AGAIN;
        while !take(pool, session_id, holder).await? {
            tokio::time::sleep(look_again).await;
            look_again = (look_again * 2).min(SLOWEST_LOOK_AGAIN);
        }
        let renewing = tokio::spawn(keep_renewing(pool.clone(), session_id, holder));
        Ok(Self { pool: pool.clone(), session_id, holder, renewing, given_back: false })
    }

    pub async fn release(mut self) {
        self.given_back = true;
        self.renewing.abort();
        give_back(&self.pool, self.session_id, self.holder).await;
    }
}

impl Drop for ChatLease {
    fn drop(&mut self) {
        self.renewing.abort();
        if self.given_back {
            return;
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let (pool, session_id, holder) = (self.pool.clone(), self.session_id, self.holder);
            runtime.spawn(async move { give_back(&pool, session_id, holder).await });
        }
    }
}

async fn take(pool: &PgPool, session_id: Uuid, holder: Uuid) -> Result<bool, sqlx::Error> {
    let taken = sqlx::query(
        "INSERT INTO chat_leases (session_id, holder, until) VALUES ($1, $2, now() + make_interval(secs => $3)) \
         ON CONFLICT (session_id) DO UPDATE SET holder = EXCLUDED.holder, until = EXCLUDED.until \
         WHERE chat_leases.until < now()",
    )
    .bind(session_id)
    .bind(holder)
    .bind(VALID_FOR.as_secs_f64())
    .execute(pool)
    .await?;
    Ok(taken.rows_affected() == 1)
}

async fn keep_renewing(pool: PgPool, session_id: Uuid, holder: Uuid) {
    loop {
        tokio::time::sleep(RENEW_EVERY).await;
        let renewed = sqlx::query("UPDATE chat_leases SET until = now() + make_interval(secs => $3) WHERE session_id = $1 AND holder = $2")
            .bind(session_id)
            .bind(holder)
            .bind(VALID_FOR.as_secs_f64())
            .execute(&pool)
            .await;
        match renewed {
            Ok(done) if done.rows_affected() == 0 => {
                tracing::error!(%session_id, "a chat's lease went to another turn while this one still runs");
                return;
            }
            Ok(_) => {}
            Err(e) => tracing::warn!(%session_id, error = %e, "couldn't renew a chat's lease; trying again"),
        }
    }
}

async fn give_back(pool: &PgPool, session_id: Uuid, holder: Uuid) {
    let freed = sqlx::query("DELETE FROM chat_leases WHERE session_id = $1 AND holder = $2").bind(session_id).bind(holder).execute(pool).await;
    if let Err(e) = freed {
        tracing::warn!(%session_id, error = %e, "couldn't free a chat's lease; it runs out by itself");
    }
}

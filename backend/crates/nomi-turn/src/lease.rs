use std::future::Future;
use std::time::Duration;

use sqlx::PgPool;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use uuid::Uuid;

use nomi_agent_core::TurnError;

const VALID_FOR: Duration = Duration::from_secs(60);
const RENEW_EVERY: Duration = Duration::from_secs(15);
const FIRST_LOOK_AGAIN: Duration = Duration::from_millis(50);
const SLOWEST_LOOK_AGAIN: Duration = Duration::from_millis(500);

pub(crate) struct Renewing {
    task: JoinHandle<()>,
    lost: watch::Receiver<bool>,
}

impl Renewing {
    pub(crate) fn start<R, Renewed>(valid_for: Duration, every: Duration, renew: R) -> Self
    where
        R: Fn() -> Renewed + Send + 'static,
        Renewed: Future<Output = Result<bool, sqlx::Error>> + Send,
    {
        let (tell, lost) = watch::channel(false);
        let task = tokio::spawn(async move {
            let mut ours_until = Instant::now() + valid_for;
            loop {
                tokio::time::sleep_until(ours_until.min(Instant::now() + every)).await;
                let asked = Instant::now();
                match tokio::time::timeout_at(ours_until, renew()).await {
                    Ok(Ok(true)) => ours_until = asked + valid_for,
                    Ok(Err(e)) if Instant::now() < ours_until => tracing::warn!(error = %e, "couldn't renew a lease; trying again"),
                    _ => break,
                }
            }
            tell.send_replace(true);
        });
        Self { task, lost }
    }

    pub(crate) async fn while_held<T>(&self, work: impl Future<Output = T> + Unpin) -> Option<T> {
        let mut lost = self.lost.clone();
        tokio::select! {
            biased;
            _ = lost.wait_for(|lost| *lost) => None,
            done = work => Some(done),
        }
    }
}

impl Drop for Renewing {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub struct ChatLease {
    pool: PgPool,
    session_id: Uuid,
    holder: Uuid,
    renewing: Renewing,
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
        let renewing = Renewing::start(VALID_FOR, RENEW_EVERY, {
            let pool = pool.clone();
            move || renew(pool.clone(), session_id, holder)
        });
        Ok(Self { pool: pool.clone(), session_id, holder, renewing, given_back: false })
    }

    pub async fn while_held<T>(&self, work: impl Future<Output = Result<T, TurnError>> + Unpin) -> Result<T, TurnError> {
        self.renewing.while_held(work).await.unwrap_or_else(|| {
            tracing::warn!(session_id = %self.session_id, "a chat went to another turn while this one ran: stopping this one");
            Err(TurnError::HandedOver)
        })
    }

    pub async fn release(mut self) {
        self.given_back = true;
        self.renewing.task.abort();
        give_back(&self.pool, self.session_id, self.holder).await;
    }
}

impl Drop for ChatLease {
    fn drop(&mut self) {
        self.renewing.task.abort();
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

async fn renew(pool: PgPool, session_id: Uuid, holder: Uuid) -> Result<bool, sqlx::Error> {
    let renewed = sqlx::query("UPDATE chat_leases SET until = now() + make_interval(secs => $3) WHERE session_id = $1 AND holder = $2")
        .bind(session_id)
        .bind(holder)
        .bind(VALID_FOR.as_secs_f64())
        .execute(&pool)
        .await?;
    Ok(renewed.rows_affected() == 1)
}

async fn give_back(pool: &PgPool, session_id: Uuid, holder: Uuid) {
    let freed = sqlx::query("DELETE FROM chat_leases WHERE session_id = $1 AND holder = $2").bind(session_id).bind(holder).execute(pool).await;
    if let Err(e) = freed {
        tracing::warn!(%session_id, error = %e, "couldn't free a chat's lease; it runs out by itself");
    }
}

#[cfg(test)]
mod tests {
    use std::future::pending;

    use super::*;

    const VALID: Duration = Duration::from_millis(200);
    const EVERY: Duration = Duration::from_millis(40);

    #[tokio::test]
    async fn work_goes_on_as_long_as_the_lease_is_renewed() {
        let lease = Renewing::start(VALID, EVERY, || async { Ok(true) });
        let work = Box::pin(async {
            tokio::time::sleep(VALID * 3).await;
            "done"
        });
        assert_eq!(lease.while_held(work).await, Some("done"));
    }

    #[tokio::test]
    async fn work_stops_once_the_lease_belongs_to_another_server() {
        let lease = Renewing::start(Duration::from_secs(60), EVERY, || async { Ok(false) });
        let stopped = tokio::time::timeout(Duration::from_secs(2), lease.while_held(pending::<()>())).await;
        assert_eq!(stopped, Ok(None));
    }

    #[tokio::test]
    async fn work_stops_when_the_database_stays_away_longer_than_the_lease() {
        let started = Instant::now();
        let lease = Renewing::start(VALID, EVERY, || async { Err(sqlx::Error::PoolTimedOut) });
        let stopped = tokio::time::timeout(Duration::from_secs(2), lease.while_held(pending::<()>())).await;
        assert_eq!(stopped, Ok(None));
        assert!(started.elapsed() >= VALID, "it was still ours until then");
    }
}

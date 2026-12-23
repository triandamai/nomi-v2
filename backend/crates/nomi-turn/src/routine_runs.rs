use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

const SUMMARY_LENGTH: usize = 280;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    Done,
    Quiet,
    Failed,
    Stopped,
}

impl Ended {
    pub fn as_str(self) -> &'static str {
        match self {
            Ended::Done => "done",
            Ended::Quiet => "quiet",
            Ended::Failed => "failed",
            Ended::Stopped => "stopped",
        }
    }
}

pub fn summary(text: &str) -> String {
    let plain = text.replace(['*', '#', '`'], "");
    let words = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= SUMMARY_LENGTH {
        return words;
    }
    format!("{}…", words.chars().take(SUMMARY_LENGTH).collect::<String>().trim_end())
}

pub async fn finish(conn: &mut PoolConnection<Postgres>, run_id: Uuid, ended: Ended, said: Option<&str>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE routine_runs SET status = $2, summary = $3, finished_at = now() WHERE id = $1")
        .bind(run_id)
        .bind(ended.as_str())
        .bind(said.map(summary))
        .execute(&mut **conn)
        .await
        .map(|_| ())
}

pub async fn wait_for(conn: &mut PoolConnection<Postgres>, run_id: Uuid, approval_message_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE routine_runs SET status = 'waiting', approval_message_id = $2 WHERE id = $1")
        .bind(run_id)
        .bind(approval_message_id)
        .execute(&mut **conn)
        .await
        .map(|_| ())
}

pub(crate) async fn settle_after_approval(
    conn: &mut PoolConnection<Postgres>,
    session_id: Uuid,
    approval_message_id: Uuid,
    resumed: Result<(&str, Option<Uuid>), ()>,
) -> Result<(), sqlx::Error> {
    let run: Option<Uuid> = sqlx::query_scalar("SELECT id FROM routine_runs WHERE approval_message_id = $1 AND status = 'waiting'")
        .bind(approval_message_id)
        .fetch_optional(&mut **conn)
        .await?;
    let Some(run) = run else { return Ok(()) };
    match resumed {
        Err(()) => finish(conn, run, Ended::Failed, None).await,
        Ok((reply, Some(_))) => finish(conn, run, Ended::Done, Some(reply)).await,
        Ok((_, None)) => {
            let next: Option<Uuid> = sqlx::query_scalar(
                "SELECT (state->>'pending_approval_message_id')::uuid FROM agent_sessions \
                 WHERE session_id = $1 AND (state->>'paused_for_approval')::boolean = true ORDER BY started_at DESC LIMIT 1",
            )
            .bind(session_id)
            .fetch_optional(&mut **conn)
            .await?
            .flatten();
            match next {
                Some(next) => wait_for(conn, run, next).await,
                None => finish(conn, run, Ended::Stopped, None).await,
            }
        }
    }
}

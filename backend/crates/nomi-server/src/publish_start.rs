//! Starting a publish without keeping the person waiting. Waking the app's backend, updating its
//! database and deploying its functions can take minutes, longer than a browser's request lives
//! (Cloudflare ends it with a 524). So the work runs on its own: a quick answer is still the
//! answer, a slow one says it's being prepared, and what goes wrong afterwards becomes a failed
//! publish with its reason. `publish_preparations` holds the ones that have no row yet.

use std::time::Duration;

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use tokio::sync::oneshot;
use uuid::Uuid;

use crate::app::AppState;
use crate::fly_deploy::{deploy_failure, record_failure};
pub use crate::routes::deploy::Started;
use crate::routes::deploy::{begin_publish, internal, ApiError};
use crate::shipyard::{announce_publish_outcome, PublishFailure};

/// How long a person waits for the publish to start; well under the 100 seconds Cloudflare allows.
pub const ANSWER_WITHIN: Duration = Duration::from_secs(20);

const STILL_ALIVE_EVERY: Duration = Duration::from_secs(15);
const CUT_OFF_AFTER_SECS: f64 = 120.0;
const GOING_ON: &str = "Getting the app's data and backend ready first. Publishing goes on by itself.";
const INTERRUPTED: &str = "interrupted";
const CUT_OFF: &str = "the publish was cut off before it finished; publish again";

struct Preparation {
    id: Uuid,
    project_id: Uuid,
    environment: String,
    user_id: Uuid,
    started_at: DateTime<Utc>,
}

/// `begin_publish` for a person, answering within `wait` whatever happens.
pub async fn begin_within(state: &AppState, project_id: Uuid, user_id: Uuid, environment: &str, data_tables: &[String], wait: Duration) -> Result<Started, ApiError> {
    let preparation = claim(&state.pool, project_id, user_id, environment).await?;
    let (answer, answered) = oneshot::channel();
    let (state, data_tables) = (state.clone(), data_tables.to_vec());
    tokio::spawn(async move {
        let begun = begin_alive(&state, &preparation, &data_tables).await;
        release(&state.pool, preparation.id).await;
        if let Err(late) = answer.send(begun) {
            settle(&state.pool, &preparation, late).await;
        }
    });
    match tokio::time::timeout(wait, answered).await {
        Ok(Ok(begun)) => begun,
        Ok(Err(_)) => Err((StatusCode::INTERNAL_SERVER_ERROR, "the publish stopped unexpectedly".to_string())),
        Err(_) => Ok(Started::Preparing(GOING_ON.to_string())),
    }
}

/// When the publish being prepared for this environment started, if one is.
pub(crate) async fn going_on(pool: &PgPool, project_id: Uuid, environment: &str) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar("SELECT started_at FROM publish_preparations WHERE project_id = $1 AND environment = $2 AND seen_at > now() - make_interval(secs => $3)")
        .bind(project_id)
        .bind(environment)
        .bind(CUT_OFF_AFTER_SECS)
        .fetch_optional(pool)
        .await
}

pub(crate) fn already_running() -> ApiError {
    (StatusCode::CONFLICT, "a publish is already running".to_string())
}

/// Closes the preparations a restart cut off, as failed publishes.
pub(crate) async fn close_cut_off(pool: &PgPool) -> Result<usize, sqlx::Error> {
    let cut_off: Vec<(Uuid, Uuid, String, Option<Uuid>, DateTime<Utc>)> = sqlx::query_as(
        "DELETE FROM publish_preparations WHERE seen_at <= now() - make_interval(secs => $1) RETURNING id, project_id, environment, created_by, started_at",
    )
    .bind(CUT_OFF_AFTER_SECS)
    .fetch_all(pool)
    .await?;
    for (_, project_id, environment, user_id, started_at) in &cut_off {
        tracing::warn!(%project_id, "closing a publish that was cut off while it was being prepared");
        record(pool, *project_id, environment, *user_id, *started_at, INTERRUPTED, CUT_OFF).await;
    }
    Ok(cut_off.len())
}

async fn claim(pool: &PgPool, project_id: Uuid, user_id: Uuid, environment: &str) -> Result<Preparation, ApiError> {
    let claimed: Option<(Uuid, DateTime<Utc>)> = sqlx::query_as(
        "INSERT INTO publish_preparations (project_id, environment, created_by) VALUES ($1, $2, $3) \
         ON CONFLICT (project_id, environment) DO UPDATE SET id = gen_random_uuid(), created_by = EXCLUDED.created_by, started_at = now(), seen_at = now() \
         WHERE publish_preparations.seen_at <= now() - make_interval(secs => $4) RETURNING id, started_at",
    )
    .bind(project_id)
    .bind(environment)
    .bind(user_id)
    .bind(CUT_OFF_AFTER_SECS)
    .fetch_optional(pool)
    .await
    .map_err(internal("failed to start the publish"))?;
    let (id, started_at) = claimed.ok_or_else(already_running)?;
    Ok(Preparation { id, project_id, environment: environment.to_string(), user_id, started_at })
}

async fn begin_alive(state: &AppState, preparation: &Preparation, data_tables: &[String]) -> Result<Started, ApiError> {
    let work = begin_publish(state, preparation.project_id, preparation.user_id, &preparation.environment, None, data_tables);
    tokio::pin!(work);
    loop {
        tokio::select! {
            begun = &mut work => return begun,
            _ = tokio::time::sleep(STILL_ALIVE_EVERY) => {
                if let Err(e) = sqlx::query("UPDATE publish_preparations SET seen_at = now() WHERE id = $1").bind(preparation.id).execute(&state.pool).await {
                    tracing::warn!(error = %e, project_id = %preparation.project_id, "couldn't note that a publish is still being prepared");
                }
            }
        }
    }
}

async fn release(pool: &PgPool, id: Uuid) {
    if let Err(e) = sqlx::query("DELETE FROM publish_preparations WHERE id = $1").bind(id).execute(pool).await {
        tracing::warn!(error = %e, "couldn't close a publish's preparation");
    }
}

/// What came of a publish nobody waits for any more.
async fn settle(pool: &PgPool, preparation: &Preparation, begun: Result<Started, ApiError>) {
    let why = match begun {
        Ok(Started::Publishing(_)) => return crate::project_events::changed(preparation.project_id, "publish.started"),
        Ok(Started::Preparing(_)) => return crate::project_events::changed(preparation.project_id, "publish.updated"),
        Ok(Started::NotSafe(not_ready)) => not_ready.check.said(),
        Err((_, why)) => why,
    };
    tracing::warn!(project_id = %preparation.project_id, %why, "a publish failed after its answer was sent");
    record(pool, preparation.project_id, &preparation.environment, Some(preparation.user_id), preparation.started_at, "preparing", &why).await;
}

/// Keeps the failure on the publish's own row when it got one, or on a new one.
async fn record(pool: &PgPool, project_id: Uuid, environment: &str, user_id: Option<Uuid>, started_at: DateTime<Utc>, step: &str, why: &str) {
    let own: Result<Option<(Uuid, String)>, sqlx::Error> = sqlx::query_as(
        "SELECT id, status FROM project_publishes WHERE project_id = $1 AND environment = $2 AND created_at >= $3 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(project_id)
    .bind(environment)
    .bind(started_at)
    .fetch_optional(pool)
    .await;
    let id = match own {
        Ok(Some((id, status))) if status == "failed" => {
            return announce_publish_outcome(pool, project_id, environment, None, Some(why), Some(&deploy_failure(id, step, why))).await;
        }
        Ok(Some((_, status))) if status != "running" || step == INTERRUPTED => return,
        Ok(Some((id, _))) => id,
        Ok(None) => match new_row(pool, project_id, environment, user_id).await {
            Ok(id) => id,
            Err(e) => return tracing::error!(error = %e, %project_id, %why, "couldn't record a publish that failed"),
        },
        Err(e) => return tracing::error!(error = %e, %project_id, %why, "couldn't record a publish that failed"),
    };
    record_failure(pool, id, project_id, environment, why, &deploy_failure(id, step, why)).await;
}

/// A publish that ended before the host got it, for the list of deployments: what to tell the
/// person, and what really happened as its log. Nothing when it got a row of its own since `since`.
/// Telling the admins is the caller's.
pub(crate) async fn keep_stopped(pool: &PgPool, stopped: Stopped<'_>) {
    let Stopped { project_id, environment, user_id, agent, since, step, why, log } = stopped;
    let id = Uuid::new_v4();
    let failure = PublishFailure { tail: log.lines().map(str::to_string).collect(), ..deploy_failure(id, step, why) };
    let kept = sqlx::query(
        "INSERT INTO project_publishes (id, project_id, environment, manifest, files_version, version, created_by, started_by_agent, deploy_provider, status, error, failure, finished_at) \
         SELECT $1, id, $3, '{}', files_version, version, $4, $5, deploy_provider, 'failed', $6, $7, now() FROM projects \
         WHERE id = $2 AND NOT EXISTS (SELECT 1 FROM project_publishes WHERE project_id = $2 AND environment = $3 AND created_at >= $8)",
    )
    .bind(id)
    .bind(project_id)
    .bind(environment)
    .bind(user_id)
    .bind(agent)
    .bind(why)
    .bind(serde_json::to_value(&failure).unwrap_or_default())
    .bind(since)
    .execute(pool)
    .await;
    match kept {
        Ok(_) => crate::project_events::changed(project_id, "publish.failed"),
        Err(e) => tracing::error!(error = %e, %project_id, %log, "couldn't record a publish that was stopped"),
    }
}

pub(crate) struct Stopped<'a> {
    pub project_id: Uuid,
    pub environment: &'a str,
    pub user_id: Uuid,
    pub agent: Option<&'a str>,
    pub since: DateTime<Utc>,
    pub step: &'a str,
    pub why: &'a str,
    pub log: &'a str,
}

async fn new_row(pool: &PgPool, project_id: Uuid, environment: &str, user_id: Option<Uuid>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO project_publishes (project_id, environment, manifest, files_version, version, created_by, deploy_provider) \
         SELECT id, $2, '{}', files_version, version, $3, deploy_provider FROM projects WHERE id = $1 RETURNING id",
    )
    .bind(project_id)
    .bind(environment)
    .bind(user_id)
    .fetch_one(pool)
    .await
}

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use sqlx::pool::PoolConnection;
use sqlx::postgres::PgListener;
use sqlx::{PgPool, Postgres};
use uuid::Uuid;

use nomi_agent_core::schedule::{next_run, Repeat};
use nomi_agent_core::{AgentRegistry, LoopOutcome, NotificationDelivery};
use nomi_llm::{ContentBlock, LlmMessage, LlmRole};
use nomi_realtime::{MqttPublisher, StreamEnvelope};

use nomi_server::bootstrap::build_embedding_provider_from_settings_or_env;
use nomi_server::notifications::{Kind, Notice};
use nomi_turn::routine_runs::{self, Ended};

const POLL_INTERVAL: Duration = Duration::from_secs(30);
/// Room for an agent's reply (thinking gets its own budget on top). A ceiling, not a target:
/// plans, drafts and tables need far more than a chat line.
const REMINDER_MAX_TOKENS: u32 = 8192;

const RUN_REQUESTED_CHANNEL: &str = "routine_runs_channel";
const NOTHING_TO_REPORT: &str = "NOTHING_TO_REPORT";
const ONLY_WHEN_IT_MATTERS: &str = "Only write to the person if something needs their attention. If nothing does, reply with exactly NOTHING_TO_REPORT and nothing else.";

const JOB_COLUMNS: &str = "j.id, j.session_id, j.user_id, j.target_agent_type, j.label, j.prompt, j.quiet, \
     j.recurrence, j.recurrence_weekday, j.recurrence_day_of_month, j.run_at";
const LIVING_OWNER: &str = "NOT EXISTS (SELECT 1 FROM users u WHERE u.id = j.user_id AND u.deleted_at IS NOT NULL)";

#[derive(sqlx::FromRow)]
pub struct ClaimedJob {
    pub id: Uuid,
    pub session_id: Uuid,
    pub user_id: Uuid,
    pub target_agent_type: String,
    pub label: String,
    pub prompt: String,
    pub quiet: bool,
    pub recurrence: Option<String>,
    pub recurrence_weekday: Option<i16>,
    pub recurrence_day_of_month: Option<i16>,
    pub run_at: DateTime<Utc>,
    #[sqlx(default)]
    pub test_run: Option<Uuid>,
}

pub async fn claim_next(pool: &PgPool) -> Result<Option<ClaimedJob>, sqlx::Error> {
    sqlx::query_as(&format!(
        "UPDATE scheduled_jobs j SET claimed_at = now() WHERE j.id = ( \
             SELECT j.id FROM scheduled_jobs j \
             WHERE j.status = 'active' AND j.run_at <= now() AND j.claimed_at IS NULL AND {LIVING_OWNER} \
             ORDER BY j.run_at FOR UPDATE SKIP LOCKED LIMIT 1 \
         ) RETURNING {JOB_COLUMNS}"
    ))
    .fetch_optional(pool)
    .await
}

pub async fn claim_test_run(pool: &PgPool) -> Result<Option<ClaimedJob>, sqlx::Error> {
    sqlx::query_as(&format!(
        "UPDATE routine_runs r SET status = 'running', started_at = now() FROM scheduled_jobs j \
         WHERE j.id = r.job_id AND r.id = ( \
             SELECT r.id FROM routine_runs r JOIN scheduled_jobs j ON j.id = r.job_id \
             WHERE r.status = 'queued' AND {LIVING_OWNER} ORDER BY r.created_at FOR UPDATE OF r SKIP LOCKED LIMIT 1 \
         ) RETURNING {JOB_COLUMNS}, r.id AS test_run"
    ))
    .fetch_optional(pool)
    .await
}

pub async fn release_interrupted(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE routine_runs SET status = 'failed', finished_at = now() WHERE status = 'running' AND started_at < now() - interval '1 hour'")
        .execute(pool)
        .await?;
    let cut_off: Vec<ClaimedJob> = sqlx::query_as(&format!(
        "SELECT {JOB_COLUMNS} FROM scheduled_jobs j WHERE j.status = 'active' AND j.claimed_at < now() - interval '1 hour'"
    ))
    .fetch_all(pool)
    .await?;
    for job in cut_off {
        let mut conn = pool.acquire().await?;
        finish_one_time_or_advance_recurring(&mut conn, &job).await?;
    }
    Ok(())
}

async fn owner_zone(conn: &mut PoolConnection<Postgres>, user_id: Uuid) -> Tz {
    nomi_agent_core::scheduled_jobs::get_user_timezone(conn, user_id).await.parse().unwrap_or(Tz::UTC)
}

async fn finish_one_time_or_advance_recurring(conn: &mut PoolConnection<Postgres>, job: &ClaimedJob) -> Result<(), sqlx::Error> {
    let zone = owner_zone(conn, job.user_id).await;
    let planned = job.run_at.with_timezone(&zone);
    let repeat = job.recurrence.as_deref().and_then(|every| Repeat::parse(every, job.recurrence_weekday, job.recurrence_day_of_month, planned.date_naive()));
    let Some(repeat) = repeat else {
        return sqlx::query("UPDATE scheduled_jobs SET status = 'completed', last_fired_at = now() WHERE id = $1").bind(job.id).execute(&mut **conn).await.map(|_| ());
    };
    let next = next_run(job.run_at.max(Utc::now()), planned.time(), repeat, zone);
    sqlx::query("UPDATE scheduled_jobs SET run_at = CASE WHEN run_at = $3 THEN $2 ELSE run_at END, claimed_at = NULL, last_fired_at = now() WHERE id = $1")
        .bind(job.id)
        .bind(next)
        .bind(job.run_at)
        .execute(&mut **conn)
        .await
        .map(|_| ())
}

async fn start_run(conn: &mut PoolConnection<Postgres>, job: &ClaimedJob) -> Result<Uuid, sqlx::Error> {
    if let Some(run) = job.test_run {
        return Ok(run);
    }
    sqlx::query_scalar("INSERT INTO routine_runs (job_id, trigger, status, started_at) VALUES ($1, 'schedule', 'running', now()) RETURNING id")
        .bind(job.id)
        .fetch_one(&mut **conn)
        .await
}

async fn say_in_chat(conn: &mut PoolConnection<Postgres>, mqtt: Option<&MqttPublisher>, session_id: Uuid, author: &str, text: &str) {
    let posted: Result<Uuid, sqlx::Error> =
        sqlx::query_scalar("INSERT INTO messages (session_id, sender_channel_identity_id, content, agent_display_name) VALUES ($1, NULL, $2, $3) RETURNING id")
            .bind(session_id)
            .bind(text)
            .bind(author)
            .fetch_one(&mut **conn)
            .await;
    match (posted, mqtt) {
        (Ok(message_id), Some(publisher)) => {
            let _ = publisher.publish(session_id, &StreamEnvelope::MessageCreated { message_id }).await;
        }
        (Err(e), _) => tracing::error!(error = %e, %session_id, "scheduler worker: couldn't post a routine's result"),
        _ => {}
    }
}

async fn tell_inbox(pool: &PgPool, job: &ClaimedJob, title: String, body: String) {
    let notice = Notice { kind: Kind::Routine, title, body, link: Some(format!("/chat/{}", job.session_id)) };
    if let Err(e) = nomi_server::notifications::send(pool, job.user_id, notice).await {
        tracing::warn!(error = %e, job_id = %job.id, "scheduler worker: couldn't send a routine's result to the inbox");
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn process_claimed_job(
    pool: &PgPool,
    mqtt: Option<&MqttPublisher>,
    s3: Option<&nomi_storage::S3Config>,
    provider: &dyn nomi_llm::LlmProvider,
    embedding_provider: &dyn nomi_embedding::EmbeddingProvider,
    registry: &AgentRegistry,
    notification: &dyn NotificationDelivery,
    job: ClaimedJob,
) {
    let Some(agent) = registry.find(&job.target_agent_type) else {
        tracing::warn!(job_id = %job.id, target = %job.target_agent_type, "scheduler worker: unknown target agent, cancelling job");
        let _ = sqlx::query("UPDATE scheduled_jobs SET status = 'cancelled', cancelled_at = now() WHERE id = $1").bind(job.id).execute(pool).await;
        return;
    };

    let started = async {
        let mut conn = pool.acquire().await?;
        let run = start_run(&mut conn, &job).await?;
        Ok::<_, sqlx::Error>(run)
    };
    let run = match started.await {
        Ok(run) => run,
        Err(e) => {
            tracing::warn!(job_id = %job.id, error = %e, "scheduler worker: couldn't start a run");
            return;
        }
    };

    let task = if job.quiet { format!("{}\n\n{ONLY_WHEN_IT_MATTERS}", job.prompt) } else { job.prompt.clone() };
    let messages = vec![LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: task }] }];
    let outcome = nomi_agent_core::run_agent_turn(
        &mut nomi_agent_core::Db::new(pool),
        mqtt.map(|m| (m, job.id)),
        s3,
        provider,
        embedding_provider,
        registry,
        agent.as_ref(),
        job.session_id,
        job.session_id,
        job.user_id,
        messages,
        REMINDER_MAX_TOKENS,
    )
    .await;

    let mut conn = match pool.acquire().await {
        Ok(conn) => conn,
        Err(e) => return tracing::error!(error = %e, job_id = %job.id, "scheduler worker: no database to record how a run ended"),
    };

    let recorded = match outcome {
        Ok(LoopOutcome::Reply { text, .. }) if job.quiet && text.contains(NOTHING_TO_REPORT) => routine_runs::finish(&mut conn, run, Ended::Quiet, None).await,
        Ok(LoopOutcome::Reply { text, .. }) | Ok(LoopOutcome::Completed { summary: text, .. }) => {
            say_in_chat(&mut conn, mqtt, job.session_id, agent.display_name().as_ref(), &text).await;
            let _ = notification.deliver(job.user_id, &text).await;
            tell_inbox(pool, &job, job.label.clone(), routine_runs::summary(&text)).await;
            routine_runs::finish(&mut conn, run, Ended::Done, Some(&text)).await
        }
        Ok(LoopOutcome::Posted { text, .. }) | Ok(LoopOutcome::AwaitingAnswer { text, .. }) => {
            let _ = notification.deliver(job.user_id, &text).await;
            tell_inbox(pool, &job, job.label.clone(), routine_runs::summary(&text)).await;
            routine_runs::finish(&mut conn, run, Ended::Done, Some(&text)).await
        }
        Ok(LoopOutcome::HandOff { target_agent, task }) => {
            let _ = nomi_agent_core::delegation::create_delegation(&mut conn, mqtt.map(|p| (p, job.id)), job.session_id, &job.target_agent_type, &target_agent, &task, job.user_id)
                .await;
            routine_runs::finish(&mut conn, run, Ended::Done, None).await
        }
        Ok(LoopOutcome::Cancelled) => routine_runs::finish(&mut conn, run, Ended::Stopped, None).await,
        Ok(LoopOutcome::AwaitingApproval { message_id }) => routine_runs::wait_for(&mut conn, run, message_id).await,
        Err(e) => {
            tracing::warn!(job_id = %job.id, error = %e, "scheduler worker: a routine's run failed");
            let locale = nomi_agent_core::user_locale(&mut conn, job.user_id).await;
            let sorry = locale.tf("turn.scheduled_failed", &[("reason", &e.user_message_in(locale))]);
            say_in_chat(&mut conn, mqtt, job.session_id, agent.display_name().as_ref(), &sorry).await;
            tell_inbox(pool, &job, locale.tf("routine.failed_title", &[("name", &job.label)]), locale.t("routine.failed_body")).await;
            routine_runs::finish(&mut conn, run, Ended::Failed, Some(&sorry)).await
        }
    };
    if let Err(e) = recorded {
        tracing::error!(error = %e, job_id = %job.id, "scheduler worker: couldn't record how a run ended");
    }
    if job.test_run.is_none() {
        if let Err(e) = finish_one_time_or_advance_recurring(&mut conn, &job).await {
            tracing::error!(error = %e, job_id = %job.id, "scheduler worker: couldn't plan the next run");
        }
    }

    if let Some(publisher) = mqtt {
        let _ = publisher.publish(job.session_id, &StreamEnvelope::TurnCompleted { turn_job_id: job.id, message_id: Uuid::nil() }).await;
    }
}

async fn claim_any(pool: &PgPool) -> Result<Option<ClaimedJob>, sqlx::Error> {
    if nomi_agent_core::handover::requested() {
        return Ok(None);
    }
    match claim_test_run(pool).await? {
        Some(job) => Ok(Some(job)),
        None => claim_next(pool).await,
    }
}

async fn until_due_or_asked(listener: &mut Option<PgListener>) {
    let Some(asked) = listener else { return tokio::time::sleep(POLL_INTERVAL).await };
    let _ = tokio::time::timeout(POLL_INTERVAL, asked.recv()).await;
}

pub async fn run(
    pool: PgPool,
    mqtt: MqttPublisher,
    s3: Option<nomi_storage::S3Config>,
    settings_key: [u8; 32],
    http_client: reqwest::Client,
    project_storage: nomi_storage::ProjectStore,
    notification: Arc<dyn NotificationDelivery>,
) {
    tracing::info!("scheduler worker: polling for due reminders every {:?}", POLL_INTERVAL);
    let registry = nomi_server::build_agent_registry(&pool, project_storage.clone(), nomi_server::build_tool_catalog(project_storage));

    let mut asked = PgListener::connect_with(&pool).await.ok();
    if let Some(listener) = asked.as_mut() {
        if let Err(e) = listener.listen(RUN_REQUESTED_CHANNEL).await {
            tracing::warn!(error = %e, "scheduler worker: test runs wait for the next poll");
        }
    }

    loop {
        until_due_or_asked(&mut asked).await;
        if let Err(e) = release_interrupted(&pool).await {
            tracing::error!(error = %e, "scheduler worker: couldn't release runs a restart cut off");
        }

        nomi_server::routes::custom_domains::recheck_due(&pool).await;
        nomi_server::routes::site_visits::probe_due(&pool, &http_client).await;

        loop {
            let _working = nomi_agent_core::handover::working();
            let claimed = match claim_any(&pool).await {
                Ok(Some(job)) => job,
                Ok(None) => break,
                Err(e) => {
                    tracing::error!(error = %e, "scheduler worker: failed to claim next job");
                    break;
                }
            };

            let purpose = nomi_server::bootstrap::purpose_for_agent(&claimed.target_agent_type);
            let provider = nomi_server::bootstrap::build_llm_provider_in_session(&pool, claimed.user_id, claimed.session_id, &settings_key, http_client.clone(), purpose).await;
            let embedding_provider = build_embedding_provider_from_settings_or_env(&pool, &settings_key, http_client.clone(), Some(claimed.user_id)).await;

            process_claimed_job(&pool, Some(&mqtt), s3.as_ref(), provider.as_ref(), embedding_provider.as_ref(), &registry, notification.as_ref(), claimed).await;
        }
    }
}

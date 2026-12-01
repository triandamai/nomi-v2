use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_core::{AgentRegistry, LoopOutcome, NotificationDelivery};
use nomi_llm::{ContentBlock, LlmMessage, LlmRole};
use nomi_realtime::{MqttPublisher, StreamEnvelope};

use nomi_server::bootstrap::build_embedding_provider_from_settings_or_env;

const POLL_INTERVAL: Duration = Duration::from_secs(30);
/// Room for an agent's reply (thinking gets its own budget on top). A ceiling, not a target:
/// plans, drafts and tables need far more than a chat line.
const REMINDER_MAX_TOKENS: u32 = 8192;

// pub, not pub(crate): backend/crates/nomi-server/tests/scheduler_worker.rs is a separate
// integration-test crate and needs to call claim_next/process_claimed_job and construct/read
// ClaimedJob directly to test the claim loop and job processing without spinning the infinite
// polling loop in `run`.
pub struct ClaimedJob {
    pub id: Uuid,
    pub session_id: Uuid,
    pub user_id: Uuid,
    pub target_agent_type: String,
    pub prompt: String,
    pub recurrence: Option<String>,
    pub recurrence_weekday: Option<i16>,
    pub recurrence_day_of_month: Option<i16>,
    pub run_at: DateTime<Utc>,
}

pub async fn claim_next(pool: &PgPool) -> Result<Option<ClaimedJob>, sqlx::Error> {
    let row: Option<(Uuid, Uuid, Uuid, String, String, Option<String>, Option<i16>, Option<i16>, DateTime<Utc>)> =
        sqlx::query_as(
            "WITH claimed AS ( \
                 SELECT id FROM scheduled_jobs \
                 WHERE status = 'active' AND run_at <= now() AND claimed_at IS NULL \
                   AND NOT EXISTS (SELECT 1 FROM users u WHERE u.id = scheduled_jobs.user_id AND u.deleted_at IS NOT NULL) \
                 ORDER BY run_at \
                 FOR UPDATE SKIP LOCKED \
                 LIMIT 1 \
             ) \
             UPDATE scheduled_jobs SET claimed_at = now() \
             WHERE id IN (SELECT id FROM claimed) \
             RETURNING id, session_id, user_id, target_agent_type, prompt, recurrence, \
                       recurrence_weekday, recurrence_day_of_month, run_at",
        )
        .fetch_optional(pool)
        .await?;

    Ok(row.map(
        |(id, session_id, user_id, target_agent_type, prompt, recurrence, recurrence_weekday, recurrence_day_of_month, run_at)| ClaimedJob {
            id,
            session_id,
            user_id,
            target_agent_type,
            prompt,
            recurrence,
            recurrence_weekday,
            recurrence_day_of_month,
            run_at,
        },
    ))
}

pub(crate) use nomi_agent_core::scheduled_jobs::next_occurrence;

async fn finish_one_time_or_advance_recurring(pool: &PgPool, job: &ClaimedJob) {
    match &job.recurrence {
        Some(recurrence) => {
            let next_run_at = next_occurrence(job.run_at, recurrence, job.recurrence_weekday, job.recurrence_day_of_month);
            let _ = sqlx::query("UPDATE scheduled_jobs SET run_at = $2, claimed_at = NULL, last_fired_at = now() WHERE id = $1")
                .bind(job.id)
                .bind(next_run_at)
                .execute(pool)
                .await;
        }
        None => {
            let _ = sqlx::query("UPDATE scheduled_jobs SET status = 'completed', last_fired_at = now() WHERE id = $1")
                .bind(job.id)
                .execute(pool)
                .await;
        }
    }
}

/// Runs one claimed job to completion: looks up its target agent, runs a real agent turn with
/// `job.prompt` as the task, posts the result as a chat message authored by the target agent
/// itself (not "Supervisor" — a fired reminder is the literal deliverable the user asked for, not
/// a background status report), calls `notification.deliver` best-effort, then either completes
/// (one-time) or advances `run_at` (recurring). Exposed as a standalone function (rather than
/// inlined into `run`'s loop) so it's directly testable without spinning the infinite polling loop.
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
        let _ = sqlx::query("UPDATE scheduled_jobs SET status = 'cancelled', cancelled_at = now() WHERE id = $1")
            .bind(job.id)
            .execute(pool)
            .await;
        return;
    };

    let mut conn = match pool.acquire().await {
        Ok(conn) => conn,
        Err(e) => {
            tracing::warn!(job_id = %job.id, error = %e, "scheduler worker: failed to acquire connection");
            return;
        }
    };

    let messages = vec![LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: job.prompt.clone() }] }];

    let outcome = nomi_agent_core::run_agent_turn(
        &mut conn,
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

    match outcome {
        // Said out loud or shown as a view: it's already in the chat; the notification carries its words.
        Ok(LoopOutcome::Posted { text, .. }) => {
            let _ = notification.deliver(job.user_id, &text).await;
            finish_one_time_or_advance_recurring(pool, &job).await;
        }
        Ok(LoopOutcome::Reply { text, .. }) | Ok(LoopOutcome::Completed { summary: text, .. }) => {
            let message_id: Option<Uuid> = sqlx::query_scalar(
                "INSERT INTO messages (session_id, sender_channel_identity_id, content, agent_display_name) VALUES ($1, NULL, $2, $3) RETURNING id",
            )
            .bind(job.session_id)
            .bind(&text)
            .bind(agent.display_name().as_ref())
            .fetch_one(&mut *conn)
            .await
            .ok();
            if let (Some(message_id), Some(publisher)) = (message_id, mqtt) {
                let _ = publisher.publish(job.session_id, &StreamEnvelope::MessageCreated { message_id }).await;
            }
            let _ = notification.deliver(job.user_id, &text).await;
            finish_one_time_or_advance_recurring(pool, &job).await;
        }
        // A fired reminder whose agent hands the work to a specialist: queue it in the background.
        Ok(LoopOutcome::HandOff { target_agent, task }) => {
            let _ = nomi_agent_core::delegation::create_delegation(&mut conn, mqtt.map(|p| (p, job.id)), job.session_id, &job.target_agent_type, &target_agent, &task, job.user_id)
                .await;
            finish_one_time_or_advance_recurring(pool, &job).await;
        }
        // The user stopped their agents while this run was in flight. Only this run ends; a
        // recurring reminder still fires next time.
        Ok(LoopOutcome::Cancelled) => {
            tracing::info!(job_id = %job.id, "scheduler worker: fired reminder was stopped by the user");
            finish_one_time_or_advance_recurring(pool, &job).await;
        }
        // The agent asked the person something; the card is already in the chat.
        Ok(LoopOutcome::AwaitingAnswer { text, .. }) => {
            let _ = notification.deliver(job.user_id, &text).await;
            finish_one_time_or_advance_recurring(pool, &job).await;
        }
        Ok(LoopOutcome::AwaitingApproval { .. }) => {
            tracing::info!(job_id = %job.id, "scheduler worker: fired reminder needed a tool approval it can't get unattended");
            let notice = "Your reminder needed a tool approval it can't get automatically, so it didn't complete.";
            let _ = sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content, agent_display_name) VALUES ($1, NULL, $2, $3)")
                .bind(job.session_id)
                .bind(notice)
                .bind(agent.display_name().as_ref())
                .execute(&mut *conn)
                .await;
            finish_one_time_or_advance_recurring(pool, &job).await;
        }
        Err(e) => {
            tracing::warn!(job_id = %job.id, error = %e, "scheduler worker: fired reminder failed");
            let locale = nomi_agent_core::user_locale(&mut conn, job.user_id).await;
            let sorry = locale.tf("turn.scheduled_failed", &[("reason", &e.user_message_in(locale))]);
            let _ = sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content, agent_display_name) VALUES ($1, NULL, $2, $3)")
                .bind(job.session_id)
                .bind(&sorry)
                .bind(agent.display_name().as_ref())
                .execute(&mut *conn)
                .await;
            finish_one_time_or_advance_recurring(pool, &job).await;
        }
    }

    // This run streamed its progress into the chat under its own turn id; close it so the chat
    // stops showing it as working.
    if let Some(publisher) = mqtt {
        let _ = publisher.publish(job.session_id, &StreamEnvelope::TurnCompleted { turn_job_id: job.id, message_id: Uuid::nil() }).await;
    }
}

/// Runs the scheduler-worker loop forever: every `POLL_INTERVAL`, claims and fires every due
/// `scheduled_jobs` row. Poll-only, unlike `delegation_worker.rs`'s LISTEN/NOTIFY — the trigger
/// here is elapsed time, not a row insert, so there's nothing useful for a notify to wake early.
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

    loop {
        tokio::time::sleep(POLL_INTERVAL).await;

        // Projects' own domains and live apps' addresses, each looked at every few minutes.
        nomi_server::routes::custom_domains::recheck_due(&pool).await;
        nomi_server::routes::site_visits::probe_due(&pool, &http_client).await;

        loop {
            let claimed = match claim_next(&pool).await {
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn daily_advances_by_exactly_24_hours() {
        let from = Utc.with_ymd_and_hms(2026, 9, 20, 11, 0, 0).unwrap();
        let next = next_occurrence(from, "daily", None, None);
        assert_eq!(next, Utc.with_ymd_and_hms(2026, 9, 21, 11, 0, 0).unwrap());
    }

    #[test]
    fn weekly_advances_to_the_next_matching_weekday() {
        // 2026-09-20 is a Sunday (weekday 0). Target weekday 3 = Wednesday.
        let from = Utc.with_ymd_and_hms(2026, 9, 20, 11, 0, 0).unwrap();
        let next = next_occurrence(from, "weekly", Some(3), None);
        assert_eq!(next, Utc.with_ymd_and_hms(2026, 9, 23, 11, 0, 0).unwrap());
    }

    #[test]
    fn weekly_rolls_a_full_week_when_today_already_matches() {
        // 2026-09-20 is a Sunday (weekday 0). Target weekday 0 = Sunday.
        let from = Utc.with_ymd_and_hms(2026, 9, 20, 11, 0, 0).unwrap();
        let next = next_occurrence(from, "weekly", Some(0), None);
        assert_eq!(next, Utc.with_ymd_and_hms(2026, 9, 27, 11, 0, 0).unwrap());
    }

    #[test]
    fn monthly_advances_to_the_next_month_same_day() {
        let from = Utc.with_ymd_and_hms(2026, 9, 15, 11, 0, 0).unwrap();
        let next = next_occurrence(from, "monthly", None, Some(15));
        assert_eq!(next, Utc.with_ymd_and_hms(2026, 10, 15, 11, 0, 0).unwrap());
    }

    #[test]
    fn monthly_clamps_to_the_target_months_last_day() {
        // day_of_month = 31 scheduled from January lands on February's last valid day (28, 2026
        // is not a leap year), not an invalid date and not rolling into March.
        let from = Utc.with_ymd_and_hms(2026, 1, 31, 11, 0, 0).unwrap();
        let next = next_occurrence(from, "monthly", None, Some(31));
        assert_eq!(next, Utc.with_ymd_and_hms(2026, 2, 28, 11, 0, 0).unwrap());
    }

    #[test]
    fn monthly_wraps_from_december_into_january_of_the_next_year() {
        let from = Utc.with_ymd_and_hms(2026, 12, 10, 11, 0, 0).unwrap();
        let next = next_occurrence(from, "monthly", None, Some(10));
        assert_eq!(next, Utc.with_ymd_and_hms(2027, 1, 10, 11, 0, 0).unwrap());
    }
}

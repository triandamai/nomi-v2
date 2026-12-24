//! Worker that executes `background_tasks` asynchronously and spawns Nomi (`turn_jobs` wakeup)
//! when each background task finishes.

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_core::background::{
    execute_shell_command, format_wakeup_marker, BackgroundCommandOutcome, BackgroundWakeup,
    BACKGROUND_NOTIFY_CHANNEL,
};
use nomi_realtime::{MqttPublisher, StreamEnvelope};

const POLL_FALLBACK_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimedBackgroundTask {
    pub id: Uuid,
    pub session_id: Uuid,
    pub user_id: Uuid,
    pub agent_type: String,
    pub label: String,
    pub command: String,
    pub project_id: Option<Uuid>,
    pub timeout_seconds: i32,
}

pub async fn claim_next(pool: &PgPool) -> Result<Option<ClaimedBackgroundTask>, sqlx::Error> {
    if nomi_agent_core::handover::requested() {
        return Ok(None);
    }
    let row: Option<(Uuid, Uuid, Uuid, String, String, String, Option<Uuid>, i32)> = sqlx::query_as(
        "WITH claimed AS ( \
             SELECT id FROM background_tasks \
             WHERE status = 'pending' \
             ORDER BY created_at \
             FOR UPDATE SKIP LOCKED \
             LIMIT 1 \
         ) \
         UPDATE background_tasks SET status = 'running', claimed_at = now() \
         WHERE id IN (SELECT id FROM claimed) \
         RETURNING id, session_id, user_id, agent_type, label, command, project_id, timeout_seconds",
    )
    .fetch_optional(pool)
    .await?;

    Ok(row.map(
        |(id, session_id, user_id, agent_type, label, command, project_id, timeout_seconds)| ClaimedBackgroundTask {
            id,
            session_id,
            user_id,
            agent_type,
            label,
            command,
            project_id,
            timeout_seconds,
        },
    ))
}

async fn resolve_sender_identity(pool: &PgPool, session_id: Uuid, user_id: Uuid) -> Result<Uuid, String> {
    let from_session: Option<Uuid> = sqlx::query_scalar(
        "SELECT sender_channel_identity_id FROM messages \
         WHERE session_id = $1 AND sender_channel_identity_id IS NOT NULL \
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?;

    if let Some(id) = from_session {
        return Ok(id);
    }

    let from_user: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM channel_identities WHERE user_id = $1 ORDER BY created_at ASC LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?;

    if let Some(id) = from_user {
        return Ok(id);
    }

    nomi_turn::bootstrap::ensure_web_channel_identity(pool, user_id)
        .await
        .map_err(|e| e.to_string())
}

/// Where a background task's command runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskRoute {
    /// Through the project's runtime: its sandbox (woken if need be), or the open browser page.
    Project,
    /// On the Nomi host's shell.
    HostShell,
}

/// Where a task's command runs. A project that runs in a sandbox always goes through the project
/// runtime and never falls back to the host shell, whether or not a page is open: the sandbox
/// executor runs it, or Koda is told why it couldn't. A browser project goes through its open
/// page, and to the host shell only when no page is open (the existing behaviour).
pub fn task_route(project_runtime: Option<&str>, runner_online: bool) -> TaskRoute {
    match project_runtime {
        Some(nomi_server::routes::project_sandbox::RUNTIME_SANDBOX) => TaskRoute::Project,
        Some(_) if runner_online => TaskRoute::Project,
        _ => TaskRoute::HostShell,
    }
}

async fn project_route(pool: &PgPool, project_id: Uuid) -> Result<TaskRoute, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    let runtime: String = sqlx::query_scalar("SELECT runtime FROM projects WHERE id = $1").bind(project_id).fetch_one(&mut *conn).await?;
    let online = nomi_agent_coding::runtime::runner_online(&mut conn, project_id).await?;
    Ok(task_route(Some(&runtime), online))
}

async fn run_task_command(pool: &PgPool, claimed: &ClaimedBackgroundTask) -> BackgroundCommandOutcome {
    let timeout = Duration::from_secs(claimed.timeout_seconds.max(1) as u64);

    if let Some(project_id) = claimed.project_id {
        let route = match project_route(pool, project_id).await {
            Ok(route) => route,
            Err(e) => {
                tracing::error!(task_id = %claimed.id, error = %e, "background worker: couldn't read where a project's command runs");
                let why = "the project couldn't be read, so its command wasn't run".to_string();
                return BackgroundCommandOutcome { status: "failed", exit_code: None, output: why.clone(), error: Some(why) };
            }
        };
        if route == TaskRoute::Project {
            let input = json!({
                "project_id": project_id.to_string(),
                "command": claimed.command,
                "timeout_seconds": claimed.timeout_seconds,
            });
            let sandbox = nomi_server::sandbox_ops::ServerSandboxOps::new(pool.clone());
            return match nomi_agent_coding::runtime::run_command_with(&mut nomi_agent_core::Db::new(pool), &sandbox, claimed.user_id, input).await {
                Ok(output) => parse_project_runner_output(output),
                Err(err) => BackgroundCommandOutcome { status: "failed", exit_code: None, output: err.clone(), error: Some(err) },
            };
        }
    }

    execute_shell_command(&claimed.command, timeout).await
}

/// A project command's output as a task outcome. Anything without `exit code 0` failed: a
/// non-zero exit, a timeout, or a command that never ran (the sandbox couldn't start, no page).
pub fn parse_project_runner_output(output: String) -> BackgroundCommandOutcome {
    let exit_code = output
        .lines()
        .nth(1)
        .and_then(|line| line.strip_prefix("exit code "))
        .and_then(|c| c.trim().parse::<i32>().ok());
    let failed = exit_code != Some(0);
    BackgroundCommandOutcome {
        status: if failed { "failed" } else { "completed" },
        exit_code,
        output,
        error: if failed { Some("project command failed".to_string()) } else { None },
    }
}

pub fn build_wakeup_marker_for_outcome(
    claimed: &ClaimedBackgroundTask,
    outcome: &BackgroundCommandOutcome,
) -> String {
    let wakeup = BackgroundWakeup {
        task_id: claimed.id,
        agent_type: claimed.agent_type.clone(),
        label: claimed.label.clone(),
        command: claimed.command.clone(),
        status: outcome.status.to_string(),
        exit_code: outcome.exit_code,
        output: outcome.output.clone(),
    };
    format_wakeup_marker(&wakeup)
}

/// Executes one claimed background task, updates its row in `background_tasks`, and enqueues a
/// wakeup turn job to spawn Nomi with the result (unless the task was cancelled while running).
pub async fn process_claimed_task(
    pool: &PgPool,
    mqtt: Option<&MqttPublisher>,
    claimed: ClaimedBackgroundTask,
) -> Result<Option<Uuid>, String> {
    tracing::info!(
        task_id = %claimed.id,
        session_id = %claimed.session_id,
        agent = %claimed.agent_type,
        label = %claimed.label,
        command = %claimed.command,
        "background worker: executing background task"
    );
    let outcome = run_task_command(pool, &claimed).await;
    tracing::info!(
        task_id = %claimed.id,
        session_id = %claimed.session_id,
        status = %outcome.status,
        exit_code = ?outcome.exit_code,
        "background worker: task finished"
    );

    let updated = sqlx::query(
        "UPDATE background_tasks \
         SET status = $2, exit_code = $3, output = $4, error = $5, completed_at = now() \
         WHERE id = $1 AND status = 'running'",
    )
    .bind(claimed.id)
    .bind(outcome.status)
    .bind(outcome.exit_code)
    .bind(&outcome.output)
    .bind(&outcome.error)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?
    .rows_affected();

    if let Some(publisher) = mqtt {
        let _ = publisher
            .publish(claimed.session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id: claimed.id })
            .await;
    }
    if updated > 0 {
        if let Ok(mut conn) = pool.acquire().await {
            nomi_agent_core::background::settle_task_cards(&mut conn, mqtt, claimed.session_id, claimed.id, outcome.status).await;
        }
    }

    // If the task was cancelled while running, do not spawn Nomi.
    if updated == 0 {
        return Ok(None);
    }

    let sender_channel_identity_id = resolve_sender_identity(pool, claimed.session_id, claimed.user_id).await?;
    let marker = build_wakeup_marker_for_outcome(&claimed, &outcome);

    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    let turn_job_id = nomi_turn::queue::enqueue(&mut tx, claimed.session_id, sender_channel_identity_id, &marker, None)
        .await
        .map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())?;

    Ok(Some(turn_job_id))
}

fn background_concurrency() -> usize {
    std::env::var("BACKGROUND_TASK_CONCURRENCY")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(8)
}

pub async fn run(pool: PgPool, mqtt: MqttPublisher, database_url: String) {
    let mut listener = match sqlx::postgres::PgListener::connect(&database_url).await {
        Ok(listener) => listener,
        Err(e) => {
            tracing::error!(error = %e, "background worker: failed to connect LISTEN client; not started");
            return;
        }
    };
    if let Err(e) = listener.listen(BACKGROUND_NOTIFY_CHANNEL).await {
        tracing::error!(error = %e, "background worker: failed to LISTEN on background_tasks_channel; not started");
        return;
    }
    tracing::info!("background worker: listening for background tasks");

    let slots = Arc::new(tokio::sync::Semaphore::new(background_concurrency()));
    let finished = Arc::new(tokio::sync::Notify::new());

    loop {
        tokio::select! {
            _ = tokio::time::timeout(POLL_FALLBACK_INTERVAL, listener.recv()) => {}
            _ = finished.notified() => {}
        }

        loop {
            let Ok(slot) = slots.clone().try_acquire_owned() else {
                break;
            };
            let claimed = match claim_next(&pool).await {
                Ok(Some(task)) => task,
                Ok(None) => break,
                Err(e) => {
                    tracing::error!(error = %e, "background worker: failed to claim next background task");
                    break;
                }
            };
            let pool = pool.clone();
            let mqtt = mqtt.clone();
            let finished = finished.clone();
            tokio::spawn(async move {
                let _slot = slot;
                if let Err(e) = process_claimed_task(&pool, Some(&mqtt), claimed).await {
                    tracing::warn!(error = %e, "background worker: failed to process background task");
                }
                finished.notify_one();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_agent_core::background::parse_wakeup_marker;

    #[test]
    fn parse_project_runner_output_distinguishes_success_failure_and_timeout() {
        let ok = parse_project_runner_output("$ npm test\nexit code 0\n\nall pass".to_string());
        assert_eq!(ok.status, "completed");
        assert_eq!(ok.exit_code, Some(0));
        assert!(ok.error.is_none());

        let failed = parse_project_runner_output("$ npm test\nexit code 1\n\n1 failing".to_string());
        assert_eq!(failed.status, "failed");
        assert_eq!(failed.exit_code, Some(1));
        assert!(failed.error.is_some());

        let timed_out = parse_project_runner_output("$ sleep 99\nstopped waiting after 10s\n\n".to_string());
        assert_eq!(timed_out.status, "failed");
        assert_eq!(timed_out.exit_code, None);
        assert!(timed_out.error.is_some());
    }

    #[test]
    fn sandbox_project_tasks_never_fall_back_to_the_host_shell() {
        assert_eq!(task_route(Some("sandbox"), false), TaskRoute::Project);
        assert_eq!(task_route(Some("sandbox"), true), TaskRoute::Project);
        // Browser projects keep their existing behaviour.
        assert_eq!(task_route(Some("browser"), true), TaskRoute::Project);
        assert_eq!(task_route(Some("browser"), false), TaskRoute::HostShell);
        assert_eq!(task_route(None, false), TaskRoute::HostShell);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_command_whose_project_cannot_be_read_never_runs_on_the_host(pool: PgPool) {
        let ran_here = std::env::temp_dir().join(format!("nomi-{}", Uuid::new_v4()));
        let task = ClaimedBackgroundTask {
            id: Uuid::new_v4(),
            session_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            agent_type: "coding".to_string(),
            label: "check".to_string(),
            command: format!("touch {}", ran_here.display()),
            project_id: Some(Uuid::new_v4()),
            timeout_seconds: 5,
        };
        assert_eq!(run_task_command(&pool, &task).await.status, "failed", "the project is gone");
        pool.close().await;
        assert_eq!(run_task_command(&pool, &task).await.status, "failed", "the database can't be reached");
        assert!(!ran_here.exists());
    }

    #[test]
    fn a_project_command_that_never_ran_is_a_failed_task() {
        let never_ran = parse_project_runner_output(nomi_agent_core::prompts::SANDBOX_STARTING.to_string());
        assert_eq!(never_ran.status, "failed");
        assert_eq!(never_ran.exit_code, None);
    }

    #[test]
    fn build_wakeup_marker_for_outcome_round_trips_for_nomi_spawn() {
        let claimed = ClaimedBackgroundTask {
            id: Uuid::nil(),
            session_id: Uuid::nil(),
            user_id: Uuid::nil(),
            agent_type: "money".to_string(),
            label: "monthly-ledger-reconcile".to_string(),
            command: "echo reconciled".to_string(),
            project_id: None,
            timeout_seconds: 120,
        };
        let outcome = BackgroundCommandOutcome {
            status: "completed",
            exit_code: Some(0),
            output: "$ echo reconciled\nexit code 0\n\nreconciled".to_string(),
            error: None,
        };

        let marker = build_wakeup_marker_for_outcome(&claimed, &outcome);
        let parsed = parse_wakeup_marker(&marker).expect("valid wakeup marker");
        assert_eq!(parsed.task_id, claimed.id);
        assert_eq!(parsed.agent_type, "money");
        assert_eq!(parsed.label, "monthly-ledger-reconcile");
        assert_eq!(parsed.status, "completed");
        assert!(parsed.prompt_note().contains("You are Nomi, spawned because this background task finished"));
    }
}

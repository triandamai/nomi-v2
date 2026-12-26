//! Runs Koda's queued commands inside a project's sandbox. For a browser project the open page
//! claims them from `project_runs`; for a sandbox project this does, one at a time in the order
//! they were queued, in the project directory, and finishes each with its exit code and output.
//!
//! A run claimed by a worker that then died is left `running`. After `RUN_LEASE` it is queued
//! again once (the marker `REQUEUED_NOTE` in its otherwise empty `output` records that, so no
//! column is needed); abandoned a second time it is `timed_out`, so a command that kills the
//! worker cannot loop forever.

use std::time::{Duration, Instant};

use nomi_agent_coding::runtime::{
    finish_run, parse_command, ClaimedRun, APP_LOG_COMMAND, CODE_CHECK_COMMAND, OUTPUT_KEPT, WORKSPACE_CHECKPOINT_COMMAND,
};
use nomi_sandbox::{ExecOutput, ProcessHandle, SandboxId};
use uuid::Uuid;

use crate::code_check;
use crate::sandbox_devserver::{needs_forced_install, preview_env};
use crate::sandbox_steps::ServerSteps;
use crate::sandbox_sync::{shell_quote, PROJECT_DIR};
use crate::sandbox_store as store;

/// How long a run may stay `running` before its worker is presumed dead.
pub const RUN_LEASE: Duration = Duration::from_secs(15 * 60);
/// The longest one `exec` may run on the provider; a longer run goes the detached way.
pub const MAX_EXEC: Duration = Duration::from_secs(600);
/// How long a run gets when the request carried no timeout (the same as the tool's own wait).
pub const DEFAULT_RUN_TIMEOUT: Duration = Duration::from_secs(nomi_agent_coding::runtime::DEFAULT_TIMEOUT_SECS);
/// How recent the browser runtime's check-in must be for its page to count as open: the same
/// freshness `runtime::runner_online` uses.
pub const BROWSER_ONLINE_SECS: f64 = nomi_agent_coding::runtime::RUNNER_FRESH_SECS as f64;
/// Left in the output of a run that was queued again after its worker died.
pub const REQUEUED_NOTE: &str = "(queued again: the worker running it stopped)";
/// Left in the output of a run that was abandoned twice.
const ABANDONED_NOTE: &str = "(gave up: the worker running it stopped twice)";
/// Added to the output of a command that ran out of time.
const STOPPED_NOTE: &str = "\n(stopped: took too long)";

/// The command line for the sandbox shell: into the project directory, with the preview
/// environment, then the program and its quoted arguments.
fn command_line(words: &[String], env: &[(&str, String)]) -> String {
    let vars: Vec<String> = env.iter().map(|(k, v)| format!("{k}={}", shell_quote(v))).collect();
    let args: Vec<String> = words[1..].iter().map(|w| shell_quote(w)).collect();
    format!("cd {PROJECT_DIR} && env {} {} {}", vars.join(" "), words[0], args.join(" "))
}

fn words_of(run: &ClaimedRun) -> Result<Vec<String>, String> {
    if run.command == CODE_CHECK_COMMAND { Ok(code_check::command()) } else { validate(run) }
}

/// Check the stored words against the allow-list again, as a line the page's rules accept. The
/// queue is written by Nomi's own tool, but whatever is in it is checked before it reaches a shell.
fn validate(run: &ClaimedRun) -> Result<Vec<String>, String> {
    let mut words = vec![run.command.clone()];
    words.extend(run.args.iter().cloned());
    let mut quoted = Vec::with_capacity(words.len());
    for w in &words {
        quoted.push(match (w.contains('\''), w.contains('"')) {
            (true, true) => return Err("an argument with both kinds of quote isn't run".to_string()),
            (true, false) => format!("\"{w}\""),
            (false, _) if w.is_empty() || w.contains(char::is_whitespace) => format!("'{w}'"),
            _ => w.clone(),
        });
    }
    let parsed = parse_command(&quoted.join(" "))?;
    if parsed != words {
        return Err("the command doesn't survive being read back, so it isn't run".to_string());
    }
    Ok(words)
}

/// Move the project's oldest pending run to `running` and return it; only that one, so the runs
/// behind it stay `pending` (and are never taken for abandoned). Returns `None` when nothing waits,
/// or when a run of the project started within `RUN_LEASE` is still going (another worker has it).
/// Serialised per project by an advisory lock, so two workers can't both pass the check.
///
/// A run also waits while its sandbox is behind the project's files or a walk holds its row
/// (syncing, installing): the reconciler brings it up to date first, so a command never runs on
/// stale files nor beside an install. Nothing is claimed while the browser runtime is open on the
/// project (its check-in keeps `runner_seen_at` fresh; the sandbox page's never touches it): that
/// page claims Koda's commands, as `ServerSandboxOps::uses_sandbox` decided when queueing them.
/// A claimed run is marked `ran_in_sandbox`, so only the sandbox's own commands keep it from
/// idling out. The sandbox row is locked for the check, which orders this
/// against `sandbox_store::claim_due_in` (that one skips locked rows and won't take a row whose
/// command is running).
pub async fn claim_next(conn: &mut sqlx::PgConnection, project_id: Uuid) -> Result<Option<ClaimedRun>, sqlx::Error> {
    let mut tx = sqlx::Connection::begin(&mut *conn).await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))").bind(project_id.to_string()).execute(&mut *tx).await?;
    let held_back: Option<bool> = sqlx::query_scalar(
        "SELECT (s.leased_until IS NOT NULL AND s.leased_until > now()) OR s.synced_version < p.files_version \
             OR COALESCE(p.runner_seen_at > now() - make_interval(secs => $2), false) \
         FROM project_sandboxes s JOIN projects p ON p.id = s.project_id WHERE s.project_id = $1 FOR UPDATE OF s",
    )
    .bind(project_id)
    .bind(BROWSER_ONLINE_SECS)
    .fetch_optional(&mut *tx)
    .await?;
    if held_back == Some(true) {
        tx.commit().await?;
        return Ok(None);
    }
    let row: Option<(Uuid, String, serde_json::Value)> = sqlx::query_as(
        "UPDATE project_runs SET status = 'running', started_at = now(), ran_in_sandbox = true WHERE id = ( \
             SELECT id FROM project_runs WHERE project_id = $1 AND status = 'pending' \
             AND NOT EXISTS (SELECT 1 FROM project_runs WHERE project_id = $1 AND status = 'running' AND started_at >= now() - make_interval(secs => $2)) \
             ORDER BY created_at LIMIT 1 FOR UPDATE SKIP LOCKED) \
         RETURNING id, command, args",
    )
    .bind(project_id)
    .bind(RUN_LEASE.as_secs() as f64)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.map(|(id, command, args)| ClaimedRun { id, command, args: args.as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default() }))
}

fn combined(out: &ExecOutput) -> String {
    format!("{}{}", out.stdout, out.stderr)
}

impl ServerSteps {
    /// Run the project's waiting commands in its sandbox, oldest first, until none are left.
    pub async fn execute_pending(&self, project_id: Uuid, sandbox: &SandboxId) {
        if let Err(e) = self.settle_abandoned(project_id).await {
            tracing::warn!(%project_id, error = %e, "sandbox runs: looking for abandoned runs failed");
            return;
        }
        loop {
            let run = {
                let Ok(mut conn) = self.pool.acquire().await else { return };
                match claim_next(&mut conn, project_id).await {
                    Ok(Some(run)) => run,
                    Ok(None) => return,
                    Err(e) => {
                        tracing::warn!(%project_id, error = %e, "sandbox runs: claiming a run failed");
                        return;
                    }
                }
            };
            let env = self.run_env(project_id).await;
            let (exit_code, output) = self.run_one(project_id, sandbox, &run, &env).await;
            let output = self.without_database_login(project_id, output).await;
            match self.pool.acquire().await {
                Ok(mut conn) => {
                    if let Err(e) = finish_run(&mut conn, project_id, run.id, exit_code, &output).await {
                        tracing::warn!(%project_id, run = %run.id, error = %e, "sandbox runs: saving the result failed");
                    }
                }
                Err(e) => tracing::warn!(%project_id, run = %run.id, error = %e, "sandbox runs: saving the result failed"),
            }
        }
    }

    /// Commands aren't given the development database's address, but they run beside the app that
    /// has it, so it's taken out of what they print before Koda reads it.
    async fn without_database_login(&self, project_id: Uuid, output: String) -> String {
        let Some(key) = self.settings_key.as_ref().filter(|_| self.development_databases) else { return output };
        match crate::workspace_database::current(&self.pool, key, project_id).await {
            Ok(Some(database)) => database.scrub(&output),
            Ok(None) => output,
            Err(why) => format!("(the output isn't shown: {why})"),
        }
    }

    /// Queue again the runs left `running` past the lease, once; time out those already queued again.
    async fn settle_abandoned(&self, project_id: Uuid) -> Result<(), sqlx::Error> {
        let lease = RUN_LEASE.as_secs() as f64;
        sqlx::query("UPDATE project_runs SET status = 'timed_out', finished_at = now(), output = $3 WHERE project_id = $1 AND status = 'running' AND output IS NOT NULL AND started_at < now() - make_interval(secs => $2)")
            .bind(project_id)
            .bind(lease)
            .bind(ABANDONED_NOTE)
            .execute(&self.pool)
            .await?;
        sqlx::query("UPDATE project_runs SET status = 'pending', started_at = NULL, output = $3, ran_in_sandbox = false WHERE project_id = $1 AND status = 'running' AND output IS NULL AND started_at < now() - make_interval(secs => $2)")
            .bind(project_id)
            .bind(lease)
            .bind(REQUEUED_NOTE)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// What the browser runtime passes to the commands it runs: the preview variables, plus the
    /// Relay ones when the project has a backend that answers (a sleeping one is not woken here).
    async fn run_env(&self, project_id: Uuid) -> Vec<(&'static str, String)> {
        let found: Option<(bool, Uuid)> = sqlx::query_as("SELECT backend = 'relay', user_id FROM projects WHERE id = $1").bind(project_id).fetch_optional(&self.pool).await.ok().flatten();
        let access = match found {
            Some((true, owner)) => self.relay_access(project_id, owner).await.map_err(|e| tracing::debug!(%project_id, error = %e, "sandbox runs: no backend keys for the command")).ok(),
            _ => None,
        };
        preview_env(access.as_ref())
    }

    /// Run one command to its end. The exit code is `None` when it never got one.
    async fn run_one(
        &self,
        project_id: Uuid,
        sandbox: &SandboxId,
        run: &ClaimedRun,
        env: &[(&'static str, String)],
    ) -> (Option<i32>, String) {
        if run.command == WORKSPACE_CHECKPOINT_COMMAND {
            return self
                .run_workspace_checkpoint(project_id, sandbox, run)
                .await;
        }
        if run.command == APP_LOG_COMMAND {
            return match self.what_the_app_printed(project_id, sandbox).await {
                Ok(printed) => (Some(0), printed),
                Err(why) => (None, why),
            };
        }
        let mut words = match words_of(run) {
            Ok(words) => words,
            Err(why) => return (None, why),
        };
        let done = self.exec_words(sandbox, &words, env).await;
        if let Ok((exit_code, output)) = &done {
            if is_unforced_npm_install(&words) && needs_forced_install(*exit_code, output) {
                words.push("--force".to_string());
                return match self.exec_words(sandbox, &words, env).await {
                    Ok((None, out)) => (None, format!("{out}{STOPPED_NOTE}")),
                    Ok(retried) => retried,
                    Err(e) => (None, format!("the sandbox couldn't run it: {e}")),
                };
            }
        }
        match done {
            Ok((None, output)) => (None, format!("{output}{STOPPED_NOTE}")),
            Ok(done) => done,
            Err(e) => (None, format!("the sandbox couldn't run it: {e}")),
        }
    }

    async fn what_the_app_printed(&self, project_id: Uuid, sandbox: &SandboxId) -> Result<String, String> {
        let process = {
            let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
            store::dev_server_process(&mut conn, project_id, &sandbox.0).await.map_err(|e| e.to_string())?
        };
        let process_id = process.ok_or("the app was never started")?;
        let app = self.provider.process_status(sandbox, &ProcessHandle { process_id }, 0, 0).await.map_err(|e| e.to_string())?;
        let mut printed = format!("{}{}", app.stdout, app.stderr);
        keep_end(&mut printed);
        Ok(printed)
    }

    async fn run_workspace_checkpoint(
        &self,
        project_id: Uuid,
        sandbox: &SandboxId,
        run: &ClaimedRun,
    ) -> (Option<i32>, String) {
        let Some(action) = run.args.first().map(String::as_str) else {
            return (None, "workspace checkpoint action is missing".to_string());
        };
        let Some(checkpoint_id) = run.args.get(1).map(String::as_str) else {
            return (None, "workspace checkpoint ID is missing".to_string());
        };

        match action {
            "create" if run.args.len() <= 3 => {
                let comment = run.args.get(2).map(String::as_str);
                match self
                    .provider
                    .create_checkpoint(sandbox, checkpoint_id, comment)
                    .await
                {
                    Ok(checkpoint) => {
                        tracing::info!(%project_id, checkpoint_id = %checkpoint.id, action = "checkpoint.created", "workspace checkpoint confirmed");
                        (Some(0), format!("checkpoint created: {}", checkpoint.id))
                    }
                    Err(error) => (
                        None,
                        format!("workspace checkpoint creation failed: {error}"),
                    ),
                }
            }
            "restore" if run.args.len() == 2 => {
                if let Err(error) = self
                    .provider
                    .restore_checkpoint(sandbox, checkpoint_id)
                    .await
                {
                    return (
                        None,
                        format!("workspace checkpoint restore failed: {error}"),
                    );
                }
                let resynced = match self.pool.acquire().await {
                    Ok(mut conn) => store::request_resync(&mut conn, project_id, &sandbox.0).await,
                    Err(error) => Err(error),
                };
                match resynced {
                    Ok(true) => {
                        tracing::info!(%project_id, %checkpoint_id, action = "checkpoint.restored", "workspace checkpoint restore confirmed");
                        (Some(0), format!("checkpoint restored: {checkpoint_id}; canonical project files will be synchronized before the next command"))
                    }
                    Ok(false) => (None, "checkpoint was restored, but the workspace changed before canonical files could be queued for synchronization".to_string()),
                    Err(error) => (None, format!("checkpoint was restored, but canonical file synchronization could not be queued: {error}")),
                }
            }
            _ => (
                None,
                "workspace checkpoint action or arguments are invalid".to_string(),
            ),
        }
    }

    async fn exec_words(&self, sandbox: &SandboxId, words: &[String], env: &[(&'static str, String)]) -> Result<(Option<i32>, String), nomi_sandbox::SandboxError> {
        let line = command_line(words, env);
        if self.run_timeout <= MAX_EXEC {
            self.provider.exec(sandbox, &line, self.run_timeout).await.map(|out| (out.exit_code, combined(&out)))
        } else {
            self.run_detached(sandbox, &line).await
        }
    }

    /// Start the command in the background and poll it until it exits or runs out of time.
    async fn run_detached(&self, sandbox: &SandboxId, line: &str) -> Result<(Option<i32>, String), nomi_sandbox::SandboxError> {
        let handle = self.provider.exec_detached(sandbox, line).await?;
        let started = Instant::now();
        let (mut stdout_next, mut stderr_next) = (0, 0);
        let (mut stdout, mut stderr) = (String::new(), String::new());
        loop {
            let status = self.provider.process_status(sandbox, &handle, stdout_next, stderr_next).await?;
            stdout.push_str(&status.stdout);
            stderr.push_str(&status.stderr);
            stdout_next = status.stdout_next;
            stderr_next = status.stderr_next;
            keep_end(&mut stdout);
            keep_end(&mut stderr);
            if !status.running {
                return Ok((status.exit_code, format!("{stdout}{stderr}")));
            }
            if started.elapsed() >= self.run_timeout {
                if let Err(e) = self.provider.kill_process(sandbox, &handle).await {
                    tracing::debug!(error = %e, "sandbox runs: the timed-out process was already gone");
                }
                return Ok((None, format!("{stdout}{stderr}")));
            }
            tokio::time::sleep(self.devserver_timing.poll_interval).await;
        }
    }
}

/// Keep only the end of a growing output, so a chatty command can't fill memory.
fn keep_end(text: &mut String) {
    if text.len() > OUTPUT_KEPT {
        let mut cut = text.len() - OUTPUT_KEPT;
        while !text.is_char_boundary(cut) {
            cut += 1;
        }
        text.drain(..cut);
    }
}

fn is_unforced_npm_install(words: &[String]) -> bool {
    words.first().is_some_and(|w| w == "npm")
        && words.get(1).is_some_and(|w| w == "install" || w == "i")
        && !words.iter().any(|w| w == "--force" || w == "-f")
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_sandbox::{CreateSpec, FakeProvider, SandboxProvider, Size, Ttl};
    use sqlx::postgres::PgPoolOptions;
    use std::sync::Arc;

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn recognizes_unforced_npm_install_commands() {
        assert!(is_unforced_npm_install(&words(&["npm", "install"])));
        assert!(is_unforced_npm_install(&words(&["npm", "i", "zod"])));
        assert!(!is_unforced_npm_install(&words(&["npm", "install", "--force"])));
        assert!(!is_unforced_npm_install(&words(&["npm", "install", "-f"])));
        assert!(!is_unforced_npm_install(&words(&["npm", "run", "build"])));
    }

    #[tokio::test]
    async fn internal_checkpoint_run_calls_the_provider_without_running_a_shell_command() {
        let provider = Arc::new(FakeProvider::new());
        let sandbox = provider
            .create(CreateSpec {
                size: Size::Small,
                ttl: Ttl::ProviderDefault,
                from_snapshot: None,
                idempotency_key: "workspace-checkpoint-test".to_string(),
                labels: Default::default(),
            })
            .await
            .unwrap()
            .id;
        let pool = PgPoolOptions::new()
            .connect_lazy("postgres://localhost/unused")
            .unwrap();
        let steps = ServerSteps::new(
            pool,
            nomi_storage::ProjectStore::at(std::env::temp_dir()),
            provider.clone(),
        );
        let run = ClaimedRun {
            id: Uuid::new_v4(),
            command: WORKSPACE_CHECKPOINT_COMMAND.to_string(),
            args: vec!["create".to_string(), "stable-checkpoint".to_string()],
        };

        let (exit_code, output) = steps.run_one(Uuid::new_v4(), &sandbox, &run, &[]).await;

        assert_eq!(exit_code, Some(0));
        assert_eq!(output, "checkpoint created: stable-checkpoint");
        let calls = provider.calls();
        assert!(calls
            .iter()
            .any(|call| call.contains("create_checkpoint") && call.contains("stable-checkpoint")));
        assert!(!calls.iter().any(|call| call.starts_with("exec ")));
    }
}

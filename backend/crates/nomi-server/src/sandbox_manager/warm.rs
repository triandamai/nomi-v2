use std::collections::BTreeMap;
use std::time::Instant;

use futures_util::stream::{self, StreamExt};
use nomi_sandbox::plan::build_archive;
use nomi_sandbox::{CreateSpec, SandboxId, SandboxState};
use uuid::Uuid;

use super::{create_provider_sandbox, SandboxManager, READY_POLL_INTERVAL, RESUME_READY_TIMEOUT};
use crate::sandbox_devserver::install;
use crate::sandbox_store::SandboxRow;
use crate::sandbox_sync::PROJECT_DIR;
use crate::warm_sandboxes::{take, throw_all_away, throw_away, Starter, WARM_LABEL};

const NEW_PROJECTS_PER_WARM: i64 = 4;
const MADE_AT_ONCE: usize = 2;
const HOLDS_THE_COUNT: &str = "warm_sandboxes";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Made {
    pub ready: usize,
    pub failed: usize,
}

impl SandboxManager {
    fn machine(&self) -> String {
        format!("{:?}", self.cfg.backend)
    }

    pub(super) async fn with_a_warm_one(&self, row: SandboxRow) -> SandboxRow {
        match self.take_warm(&row).await {
            Ok(Some(id)) => {
                tracing::info!(project_id = %row.project_id, sandbox_id = %id.0, "sandbox: started from a ready-made one");
                SandboxRow { sandbox_id: Some(id.0), synced_version: 0, ..row }
            }
            Ok(None) => row,
            Err(e) => {
                tracing::warn!(project_id = %row.project_id, error = %e, "sandbox: looking for a ready-made one failed");
                row
            }
        }
    }

    async fn take_warm(&self, row: &SandboxRow) -> Result<Option<SandboxId>, sqlx::Error> {
        if row.sandbox_id.is_some() || self.size_for(row.project_id).await != self.cfg.size {
            return Ok(None);
        }
        let mut conn = self.pool.acquire().await?;
        let starter = Starter::of_an_untouched_project(&mut conn, row.project_id, self.cfg.size, &self.machine()).await?;
        drop(conn);
        match starter {
            Some(starter) => take(&self.pool, self.provider_name(), &starter, row.project_id).await,
            None => Ok(None),
        }
    }

    pub async fn keep_warm(&self) -> Result<Made, sqlx::Error> {
        if self.cfg.warm_min == 0 || !nomi_settings::config::build_first_is_on().await {
            throw_all_away(&self.pool).await?;
            return Ok(Made::default());
        }
        let mut tx = self.pool.begin().await?;
        let Some(starter) = Starter::of_a_new_project(&mut tx, self.cfg.size, &self.machine()).await? else { return Ok(Made::default()) };
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))").bind(HOLDS_THE_COUNT).execute(&mut *tx).await?;
        let old: Vec<Uuid> = sqlx::query_scalar(
            "SELECT id FROM warm_sandboxes WHERE provider <> $1 OR starter_hash <> $2 OR created_at < now() - interval '1 day' \
             OR state = 'making' AND created_at < now() - interval '20 minutes'",
        )
        .bind(self.provider_name())
        .bind(&starter.hash)
        .fetch_all(&mut *tx)
        .await?;
        throw_away(&mut tx, &old).await?;
        let missing: i64 = sqlx::query_scalar(
            "SELECT GREATEST($1, (SELECT count(*) FROM projects WHERE build_order = 'build_first' AND runtime = 'sandbox' AND created_at > now() - interval '1 hour') / $2) \
             - (SELECT count(*) FROM warm_sandboxes)",
        )
        .bind(i64::from(self.cfg.warm_min))
        .bind(NEW_PROJECTS_PER_WARM)
        .fetch_one(&mut *tx)
        .await?;
        let wanted: Vec<Uuid> = sqlx::query_scalar("INSERT INTO warm_sandboxes (provider, starter_hash) SELECT $1, $2 FROM generate_series(1, $3) RETURNING id")
            .bind(self.provider_name())
            .bind(&starter.hash)
            .bind(missing.max(0))
            .fetch_all(&mut *tx)
            .await?;
        tx.commit().await?;
        let starter = &starter;
        let made: Vec<bool> = stream::iter(wanted).map(|id| self.make_or_drop(id, starter)).buffer_unordered(MADE_AT_ONCE).collect().await;
        let ready = made.iter().filter(|made| **made).count();
        Ok(Made { ready, failed: made.len() - ready })
    }

    async fn make_or_drop(&self, id: Uuid, starter: &Starter) -> bool {
        let Err(why) = self.make_warm(id, starter).await else { return true };
        if why == "the starts left are kept for projects" {
            tracing::debug!(warm = %id, why = %why, "sandbox: making one ahead deferred");
        } else {
            tracing::warn!(warm = %id, why = %self.redact(&why), "sandbox: making one ahead failed");
        }
        let dropped = async {
            let mut conn = self.pool.acquire().await?;
            throw_away(&mut conn, &[id]).await
        };
        if let Err(e) = dropped.await {
            tracing::warn!(warm = %id, error = %e, "sandbox: dropping one that failed to be made failed");
        }
        false
    }

    async fn make_warm(&self, id: Uuid, starter: &Starter) -> Result<(), String> {
        if !self.limiter.lock().unwrap_or_else(|e| e.into_inner()).try_acquire_spare(Instant::now()) {
            return Err("the starts left are kept for projects".to_string());
        }
        let spec = CreateSpec {
            size: self.cfg.size,
            ttl: self.ttl(),
            from_snapshot: None,
            idempotency_key: format!("{WARM_LABEL}-{id}"),
            labels: BTreeMap::from([(WARM_LABEL.to_string(), id.to_string())]),
        };
        let policy = self.network_policy().map_err(|e| e.to_string())?;
        let sandbox = create_provider_sandbox(self.provider.as_ref(), spec, policy).await.map_err(|e| e.to_string())?.id;
        sqlx::query("UPDATE warm_sandboxes SET sandbox_id = $2 WHERE id = $1").bind(id).bind(&sandbox.0).execute(&self.pool).await.map_err(|e| e.to_string())?;
        self.wait_for(&sandbox, SandboxState::Running).await?;
        let files = build_archive(&starter.rendered()).map_err(|e| e.to_string())?;
        self.provider.upload_archive(&sandbox, PROJECT_DIR, files).await.map_err(|e| e.to_string())?;
        install(self.provider.as_ref(), &sandbox).await.map_err(|e| e.to_string())?;
        self.provider.stop(&sandbox, false).await.map_err(|e| e.to_string())?;
        self.wait_for(&sandbox, SandboxState::Stopped).await?;
        sqlx::query("UPDATE warm_sandboxes SET state = 'ready' WHERE id = $1").bind(id).execute(&self.pool).await.map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn wait_for(&self, id: &SandboxId, wanted: SandboxState) -> Result<(), String> {
        let started = Instant::now();
        while started.elapsed() < RESUME_READY_TIMEOUT {
            match self.provider.get(id).await.map_err(|e| e.to_string())?.state {
                state if state == wanted => return Ok(()),
                SandboxState::Gone | SandboxState::Error => return Err("it went away".to_string()),
                _ => tokio::time::sleep(READY_POLL_INTERVAL).await,
            }
        }
        Err(format!("it was not {wanted:?} in time"))
    }
}

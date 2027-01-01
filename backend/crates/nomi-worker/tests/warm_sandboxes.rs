#[path = "../../nomi-server/tests/support/mod.rs"]
mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use nomi_sandbox::{FakeProvider, PreviewUrl, SandboxError, SandboxId, SandboxProvider, SandboxState, Size};
use nomi_server::configuration::{ReaperMode, Rollout, SandboxConfig};
use nomi_server::sandbox_manager::{ProjectSteps, SandboxManager, StepError};
use nomi_server::sandbox_store::{self as store, State};
use nomi_worker::sandbox_worker::SandboxWorker;
use sqlx::PgPool;
use support::App;
use tokio::sync::Notify;
use uuid::Uuid;

const PLENTY: u32 = 1000;
const A_MOMENT: Duration = Duration::from_secs(5);

fn config(warm_min: u32) -> SandboxConfig {
    SandboxConfig {
        backend: Default::default(),
        api_base: String::new(),
        api_key: String::new(),
        network_policy: None,
        size: Size::Small,
        idle_stop_secs: 600,
        auto_stop_secs: 6 * 60 * 60,
        rollout: Rollout::All,
        starts_per_minute: PLENTY,
        starts_per_hour: PLENTY,
        monthly_minutes_per_user: PLENTY,
        reaper_mode: ReaperMode::Delete,
        lanes: 4,
        warm_min,
    }
}

#[derive(Default)]
struct Steps {
    slow: std::sync::Mutex<Option<Uuid>>,
    go_on: Notify,
}

#[async_trait]
impl ProjectSteps for Steps {
    async fn sync(&self, project: Uuid, _: &SandboxId) -> Result<i64, String> {
        if *self.slow.lock().unwrap() == Some(project) {
            self.go_on.notified().await;
        }
        Ok(1)
    }

    async fn start_preview(&self, _: Uuid, _: &SandboxId) -> Result<PreviewUrl, StepError> {
        Ok(PreviewUrl { url: "https://preview.example.test".into() })
    }
}

struct Machines {
    pool: PgPool,
    app: App,
    provider: Arc<FakeProvider>,
    steps: Arc<Steps>,
    worker: SandboxWorker,
}

impl Machines {
    fn new(pool: PgPool, warm_min: u32) -> Machines {
        Machines::with(pool, config(warm_min))
    }

    fn with(pool: PgPool, config: SandboxConfig) -> Machines {
        std::env::set_var("NEW_PROJECT_BUILD_ORDER", "build_first");
        let provider = Arc::new(FakeProvider::new());
        let steps = Arc::new(Steps::default());
        let manager = Arc::new(SandboxManager::new(provider.clone(), steps.clone(), pool.clone(), config));
        let worker = SandboxWorker::new(pool.clone(), manager, 600).with_lanes(4).with_reaper_mode(ReaperMode::Delete);
        Machines { app: App::new(pool.clone()), pool, provider, steps, worker }
    }

    async fn opened(&self, name: &str) -> Uuid {
        let owner = self.app.person(&format!("{name}@warm.test")).await;
        let (project, _) = self.app.build_first(&owner, name).await;
        sqlx::query("UPDATE projects SET runtime = 'sandbox' WHERE id = $1").bind(project).execute(&self.pool).await.unwrap();
        store::want_running(&mut self.pool.acquire().await.unwrap(), project, "boat").await.unwrap();
        project
    }

    async fn row(&self, project: Uuid) -> store::SandboxRow {
        store::get(&mut self.pool.acquire().await.unwrap(), project).await.unwrap().unwrap()
    }

    async fn ready(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT sandbox_id FROM warm_sandboxes WHERE state = 'ready'").fetch_all(&self.pool).await.unwrap()
    }

    fn created(&self) -> Vec<String> {
        self.provider.calls().iter().filter_map(|call| call.strip_prefix("create ").map(str::to_string)).collect()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_ready_made_sandbox_sleeps_with_the_starter_installed(pool: PgPool) {
    let machines = Machines::new(pool, 1);
    assert_eq!(machines.worker.keep_warm().await, 1);
    let id = SandboxId(machines.ready().await.pop().unwrap());
    assert_eq!(machines.provider.get(&id).await.unwrap().state, SandboxState::Stopped);
    let calls = machines.provider.calls();
    let at = |what: &str| calls.iter().position(|call| call.contains(what)).unwrap_or_else(|| panic!("{what}: {calls:?}"));
    assert!(at("upload_archive") < at("npm install") && at("npm install") < at("stop "));
    assert_eq!(machines.worker.keep_warm().await, 0, "enough are waiting");
}

#[sqlx::test(migrations = "../../migrations")]
async fn making_some_ahead_leaves_starts_for_projects(pool: PgPool) {
    let machines = Machines::with(pool, SandboxConfig { starts_per_hour: 4, ..config(4) });
    machines.worker.keep_warm().await;
    assert_eq!(machines.created().len(), 2, "half of the hour's starts stay free");
    machines.worker.keep_warm().await;
    assert_eq!(machines.created().len(), 2, "trying again uses none of them");
}

#[sqlx::test(migrations = "../../migrations")]
async fn keeping_none_makes_none_and_throws_the_waiting_ones_away(pool: PgPool) {
    let some = Machines::new(pool.clone(), 1);
    assert_eq!(some.worker.keep_warm().await, 1);
    let none = Machines::new(pool, 0);
    for name in ["ana", "budi", "citra", "dewi"] {
        none.opened(name).await;
    }
    assert_eq!(none.worker.keep_warm().await, 0);
    assert!(none.ready().await.is_empty());
    assert!(none.created().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn two_projects_never_get_the_same_warm_sandbox(pool: PgPool) {
    let machines = Machines::new(pool, 1);
    machines.worker.keep_warm().await;
    let warm = machines.ready().await.pop().unwrap();
    let (budi, sari) = (machines.opened("budi").await, machines.opened("sari").await);
    assert_eq!(machines.worker.tick().await, 2);
    let (first, second) = (machines.row(budi).await, machines.row(sari).await);
    assert_eq!((first.state, second.state), (State::Running, State::Running));
    assert_ne!(first.sandbox_id, second.sandbox_id);
    assert!([first.sandbox_id, second.sandbox_id].contains(&Some(warm)), "one of them had a head start");
    assert_eq!(machines.created().len(), 2, "one ahead, one the normal way: {:?}", machines.created());
    assert!(machines.ready().await.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_a_warm_sandbox_it_starts_the_normal_way(pool: PgPool) {
    let machines = Machines::new(pool, 1);
    let project = machines.opened("budi").await;
    machines.worker.tick().await;
    assert_eq!(machines.row(project).await.state, State::Running);
    assert_eq!(machines.created(), [format!("nomi-project-{project}-0")]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_project_that_is_already_built_takes_none(pool: PgPool) {
    let machines = Machines::new(pool.clone(), 1);
    machines.worker.keep_warm().await;
    let project = machines.opened("budi").await;
    sqlx::query("UPDATE projects SET version = 3 WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    machines.worker.tick().await;
    assert_eq!(machines.ready().await.len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_that_is_gone_at_the_provider_costs_only_a_moment(pool: PgPool) {
    let machines = Machines::new(pool, 1);
    machines.worker.keep_warm().await;
    machines.provider.delete(&SandboxId(machines.ready().await.pop().unwrap())).await.unwrap();
    let project = machines.opened("budi").await;
    let began = Instant::now();
    while machines.row(project).await.state != State::Running {
        assert!(began.elapsed() < A_MOMENT, "still {:?}", machines.row(project).await);
        machines.worker.tick().await;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_old_or_failed_one_is_thrown_away(pool: PgPool) {
    let machines = Machines::new(pool.clone(), 1);
    machines.worker.keep_warm().await;
    let old = machines.ready().await.pop().unwrap();
    sqlx::query("UPDATE warm_sandboxes SET created_at = now() - interval '25 hours'").execute(&pool).await.unwrap();
    assert_eq!(machines.worker.keep_warm().await, 1);
    assert_ne!(machines.ready().await, [old.clone()]);
    let queued: Vec<String> = sqlx::query_scalar("SELECT sandbox_id FROM sandbox_deletions").fetch_all(&pool).await.unwrap();
    assert_eq!(queued, [old]);

    sqlx::query("UPDATE warm_sandboxes SET starter_hash = 'last week'").execute(&pool).await.unwrap();
    machines.provider.fail_next(SandboxError::Unavailable("down".into()));
    assert_eq!(machines.worker.keep_warm().await, 0);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM warm_sandboxes").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0, "neither the old starter nor the one that failed stays");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_sweep_for_lost_sandboxes_leaves_the_waiting_ones(pool: PgPool) {
    let machines = Machines::new(pool.clone(), 1);
    machines.worker.keep_warm().await;
    assert_eq!(machines.worker.reap_orphans().await, 0);
    sqlx::query("DELETE FROM warm_sandboxes").execute(&pool).await.unwrap();
    assert_eq!(machines.worker.reap_orphans().await, 1, "one nobody remembers is deleted");
}

#[sqlx::test(migrations = "../../migrations")]
async fn switching_sandboxes_off_throws_them_all_away(pool: PgPool) {
    let machines = Machines::new(pool.clone(), 2);
    assert_eq!(machines.worker.keep_warm().await, 2);
    machines.worker.wind_down().await;
    assert!(machines.ready().await.is_empty());
    assert_eq!(machines.worker.drain_deletions().await, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_slow_command_does_not_hold_up_another_project(pool: PgPool) {
    let machines = Machines::new(pool, 1);
    let (slow, quick) = (machines.opened("slow").await, machines.opened("quick").await);
    *machines.steps.slow.lock().unwrap() = Some(slow);
    assert_eq!(machines.worker.start_due().await, 2);
    let later = machines.opened("later").await;
    assert_eq!(machines.worker.start_due().await, 1, "a third one starts while the first is still busy");
    for project in [quick, later] {
        wait_until(|| async { machines.row(project).await.state == State::Running }).await;
    }
    assert_ne!(machines.row(slow).await.state, State::Running);
    machines.steps.go_on.notify_one();
    wait_until(|| async { machines.row(slow).await.state == State::Running }).await;
}

async fn wait_until<F: std::future::Future<Output = bool>>(done: impl Fn() -> F) {
    for _ in 0..200 {
        if done().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("it never happened");
}

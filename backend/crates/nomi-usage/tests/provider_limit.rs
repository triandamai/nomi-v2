use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::StreamExt;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_llm::{LlmError, LlmEventStream, LlmProvider, LlmRequest, StopReason, StreamEvent};
use nomi_usage::{MeteredProvider, ModelTag};

#[derive(Default)]
struct Counting {
    running: AtomicUsize,
    most: AtomicUsize,
}

struct Running(Arc<Counting>);

impl Counting {
    async fn wait_for_company(&self, calls: usize) {
        let gathered = async {
            while self.most.load(Ordering::SeqCst) < calls {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        };
        let _ = tokio::time::timeout(Duration::from_secs(2), gathered).await;
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.running.fetch_sub(1, Ordering::SeqCst);
    }
}

struct Slow {
    counting: Arc<Counting>,
    company: usize,
}

#[async_trait]
impl LlmProvider for Slow {
    async fn complete_stream(&self, _request: LlmRequest) -> Result<LlmEventStream, LlmError> {
        let now = self.counting.running.fetch_add(1, Ordering::SeqCst) + 1;
        self.counting.most.fetch_max(now, Ordering::SeqCst);
        let running = Running(self.counting.clone());
        let (counting, company) = (self.counting.clone(), self.company);
        Ok(Box::pin(async_stream::stream! {
            let _running = running;
            counting.wait_for_company(company).await;
            tokio::time::sleep(Duration::from_millis(40)).await;
            yield Ok(StreamEvent::TextDelta { index: 0, text: "hi".into() });
            yield Ok(StreamEvent::Done { stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 });
        }))
    }
}

struct Refusing(&'static str);

#[async_trait]
impl LlmProvider for Refusing {
    async fn complete_stream(&self, _request: LlmRequest) -> Result<LlmEventStream, LlmError> {
        Err(LlmError::ProviderError(self.0.into()))
    }
}

fn two_at_once() {
    std::env::set_var("MODEL_REQUESTS_AT_ONCE", "2");
}

async fn person(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap()
}

fn tag(provider: &str, own_key: bool) -> ModelTag {
    ModelTag { admin_model_id: None, own_key, label: "Nomi Standard".into(), provider: provider.into(), model_id: "x".into(), connection_id: None }
}

fn request() -> LlmRequest {
    LlmRequest { system: None, messages: vec![], tools: vec![], max_tokens: 100, enable_reasoning: false, reasoning_effort: Default::default() }
}

async fn six_at_the_same_time(pool: &PgPool, tag: ModelTag, company: usize) -> usize {
    let ana = person(pool).await;
    let counting = Arc::new(Counting::default());
    let provider = MeteredProvider::new(Arc::new(Slow { counting: counting.clone(), company }), pool.clone(), ana, tag);
    futures_util::future::join_all((0..6).map(|_| async { provider.complete_stream(request()).await.unwrap().collect::<Vec<_>>().await })).await;
    counting.most.load(Ordering::SeqCst)
}

async fn refused(pool: &PgPool, provider: &str) -> i64 {
    sqlx::query_scalar("SELECT COALESCE(SUM(refused), 0)::bigint FROM provider_refusals WHERE provider = $1").bind(provider).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_provider_never_gets_more_calls_at_once_than_its_limit(pool: PgPool) {
    two_at_once();
    assert_eq!(six_at_the_same_time(&pool, tag("limited", false), 2).await, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_persons_own_key_never_waits_for_nomis_calls(pool: PgPool) {
    two_at_once();
    assert_eq!(six_at_the_same_time(&pool, tag("own", true), 6).await, 6);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_call_nobody_reads_any_more_gives_its_place_back(pool: PgPool) {
    two_at_once();
    let ana = person(&pool).await;
    let provider = MeteredProvider::new(Arc::new(Slow { counting: Default::default(), company: 1 }), pool.clone(), ana, tag("dropped", false));
    let first = provider.complete_stream(request()).await.unwrap();
    let second = provider.complete_stream(request()).await.unwrap();
    assert!(tokio::time::timeout(Duration::from_millis(80), provider.complete_stream(request())).await.is_err(), "both places are taken");
    drop((first, second));
    assert!(tokio::time::timeout(Duration::from_millis(500), provider.complete_stream(request())).await.is_ok());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_provider_that_is_too_busy_is_counted_and_a_wrong_request_is_not(pool: PgPool) {
    two_at_once();
    let ana = person(&pool).await;
    for (answer, own_key) in [
        ("busy returned 429 Too Many Requests: slow down", false),
        ("busy returned 503 Service Unavailable: overloaded", false),
        ("busy returned 400 Bad Request: no such model", false),
        ("busy returned 429 Too Many Requests: slow down", true),
    ] {
        let provider = MeteredProvider::new(Arc::new(Refusing(answer)), pool.clone(), ana, tag("busy", own_key));
        assert!(provider.complete_stream(request()).await.is_err());
    }
    assert_eq!(refused(&pool, "busy").await, 2);
}

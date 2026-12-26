use std::borrow::Cow;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use sqlx::pool::PoolConnection;
use sqlx::{PgPool, Postgres};
use tokio::sync::Notify;
use uuid::Uuid;

use nomi_agent_core::{AgentRegistry, SubAgent, ToolCatalog, ToolOutcome, TurnError};
use nomi_llm::{ContentBlock, LlmError, LlmEventStream, LlmProvider, LlmRequest, LlmResponse, StopReason, ToolDefinition};
use nomi_realtime::MqttPublisher;
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider, FakeLlmProvider};
use nomi_turn::ingest::{ingest_inbound_message, IngestResult};
use nomi_turn::queue::{self, Jobs, Lane};
use nomi_turn::{process_turn, TurnOutcome};

#[derive(Clone, Default)]
struct Saw {
    times: Arc<AtomicU32>,
    slow: bool,
    cutting: Arc<Notify>,
}

#[async_trait::async_trait]
impl SubAgent for Saw {
    fn agent_type(&self) -> Cow<'static, str> {
        "carpenter".into()
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        "You cut wood.".into()
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![ToolDefinition { name: "cut".into(), description: "Cuts one plank".into(), input_schema: serde_json::json!({"type": "object"}) }]
    }
    fn intent_label(&self) -> Cow<'static, str> {
        "carpenter".into()
    }
    fn intent_description(&self) -> Cow<'static, str> {
        "cuts wood".into()
    }
    fn is_default(&self) -> bool {
        true
    }
    fn tool_needs_approval(&self, _: &str) -> bool {
        false
    }
    async fn execute_tool(&self, _: &mut PoolConnection<Postgres>, _: Uuid, _: Uuid, _: Uuid, _: &str, _: serde_json::Value) -> Result<ToolOutcome, String> {
        let plank = self.times.fetch_add(1, Ordering::SeqCst) + 1;
        self.cutting.notify_one();
        if self.slow {
            std::future::pending::<()>().await;
        }
        Ok(ToolOutcome::text(format!("plank {plank} cut")))
    }
}

struct DiesAfter {
    answers: FakeLlmProvider,
    left: AtomicU32,
    stuck: Arc<Notify>,
}

#[async_trait::async_trait]
impl LlmProvider for DiesAfter {
    async fn complete_stream(&self, request: LlmRequest) -> Result<LlmEventStream, LlmError> {
        if self.left.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1)).is_err() {
            self.stuck.notify_one();
            std::future::pending::<()>().await;
        }
        self.answers.complete_stream(request).await
    }
}

fn cut(n: u32) -> LlmResponse {
    LlmResponse {
        content: vec![ContentBlock::ToolUse { id: format!("cut-{n}"), name: "cut".into(), input: serde_json::json!({ "plank": n }), thought_signature: None }],
        stop_reason: StopReason::ToolUse,
        input_tokens: 1,
        output_tokens: 1,
    }
}

fn says(text: &str) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::Text { text: text.into() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 }
}

fn tool_results(request: &LlmRequest) -> Vec<String> {
    let blocks = request.messages.iter().flat_map(|m| &m.content);
    blocks.filter_map(|b| if let ContentBlock::ToolResult { content, .. } = b { Some(content.clone()) } else { None }).collect()
}

async fn asked(pool: &PgPool) -> IngestResult {
    ingest_inbound_message(pool, "telegram", "dm", "chat-1", "tg-1", "please cut three planks for the table", None).await.unwrap()
}

async fn run(pool: PgPool, job: Uuid, provider: Arc<dyn LlmProvider>, saw: Saw) -> Result<TurnOutcome, TurnError> {
    let (session_id, sender, text): (Uuid, Uuid, String) =
        sqlx::query_as("SELECT session_id, sender_channel_identity_id, text FROM turn_jobs WHERE id = $1").bind(job).fetch_one(&pool).await.unwrap();
    let user_id: Uuid = sqlx::query_scalar("SELECT user_id FROM channel_identities WHERE id = $1").bind(sender).fetch_one(&pool).await.unwrap();
    let mqtt = MqttPublisher::connect("localhost", 1883, &format!("test-recovery-{}", Uuid::new_v4()));
    let registry = AgentRegistry::new(vec![Box::new(saw)]);
    let catalog = Arc::new(ToolCatalog::empty());
    let embedder = FakeEmbeddingProvider::success(dummy_embedding());
    process_turn(&pool, &mqtt, None, provider.as_ref(), &embedder, &registry, &catalog, job, session_id, sender, user_id, &text).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_build_killed_after_step_three_goes_on_at_step_four(pool: PgPool) {
    let job = asked(&pool).await.turn_job_id;
    let saw = Saw::default();
    let stuck = Arc::new(Notify::new());
    let dying = DiesAfter { answers: FakeLlmProvider::sequence(vec![says("carpenter"), cut(1), cut(2), cut(3)]), left: AtomicU32::new(4), stuck: stuck.clone() };
    let first = tokio::spawn(run(pool.clone(), job, Arc::new(dying), saw.clone()));
    stuck.notified().await;
    first.abort();
    let _ = first.await;

    let next = Arc::new(FakeLlmProvider::success(says("Three planks are ready.")));
    let outcome = run(pool.clone(), job, next.clone(), saw.clone()).await.unwrap();

    assert_eq!(outcome.reply, "Three planks are ready.");
    assert_eq!(saw.times.load(Ordering::SeqCst), 3, "no plank is cut twice");
    let requests = next.received_requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(tool_results(&requests[0]), ["plank 1 cut", "plank 2 cut", "plank 3 cut"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_interrupted_tool_is_not_run_again_by_itself(pool: PgPool) {
    let job = asked(&pool).await.turn_job_id;
    let saw = Saw { slow: true, ..Default::default() };
    let first = tokio::spawn(run(pool.clone(), job, Arc::new(FakeLlmProvider::success(cut(1))), saw.clone()));
    saw.cutting.notified().await;
    first.abort();
    let _ = first.await;

    let next = Arc::new(FakeLlmProvider::success(says("I'll check the plank first.")));
    run(pool.clone(), job, next.clone(), saw.clone()).await.unwrap();

    assert_eq!(saw.times.load(Ordering::SeqCst), 1);
    let requests = next.received_requests.lock().unwrap();
    assert_eq!(tool_results(&requests[0]), ["Interrupted: the server restarted. Check whether this already happened before doing it again."]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_turn_that_died_after_its_reply_does_not_answer_twice(pool: PgPool) {
    let asked = asked(&pool).await;
    let first = run(pool.clone(), asked.turn_job_id, Arc::new(FakeLlmProvider::success(says("Done."))), Saw::default()).await.unwrap();

    let again = Arc::new(FakeLlmProvider::success(says("Done, again.")));
    let second = run(pool.clone(), asked.turn_job_id, again.clone(), Saw::default()).await.unwrap();

    assert_eq!((second.reply.as_str(), second.message_id), ("Done.", first.message_id));
    assert!(again.received_requests.lock().unwrap().is_empty());
    let said: i64 = sqlx::query_scalar("SELECT count(*) FROM messages WHERE session_id = $1").bind(asked.session_id).fetch_one(&pool).await.unwrap();
    assert_eq!(said, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_that_works_twice_in_one_turn_starts_fresh_the_second_time(pool: PgPool) {
    let job = asked(&pool).await.turn_job_id;
    run(pool.clone(), job, Arc::new(FakeLlmProvider::sequence(vec![says("carpenter"), cut(1), says("One.")])), Saw::default()).await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_steps WHERE starts_run").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0, "a finished run is never picked up again");
}

async fn server_dies(pool: &PgPool) {
    sqlx::query("UPDATE turn_jobs SET lease_until = now() - interval '1 second' WHERE status = 'processing'").execute(pool).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_fourth_attempt_fails_with_a_message_instead_of_looping(pool: PgPool) {
    let asked = asked(&pool).await;
    for _ in 0..3 {
        assert_eq!(queue::claim_next(&pool, Lane::Chat).await.unwrap().unwrap().id, asked.turn_job_id);
        assert_eq!(queue::reclaim_lost(&pool, Jobs::Turns).await.unwrap().again, 0, "its server is still alive");
        server_dies(&pool).await;
        let lost = queue::reclaim_lost(&pool, Jobs::Turns).await.unwrap();
        if let Some(given_up) = lost.gave_up.first() {
            let mqtt = MqttPublisher::connect("localhost", 1883, &format!("test-give-up-{}", Uuid::new_v4()));
            nomi_turn::give_up_turn(&pool, &mqtt, given_up.id, given_up.session_id).await;
        }
    }
    assert!(queue::claim_next(&pool, Lane::Chat).await.unwrap().is_none());
    let status: String = sqlx::query_scalar("SELECT status FROM turn_jobs WHERE id = $1").bind(asked.turn_job_id).fetch_one(&pool).await.unwrap();
    assert_eq!(status, "failed");
    let notice: String = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 AND is_notice").bind(asked.session_id).fetch_one(&pool).await.unwrap();
    assert!(notice.contains("restarted"), "{notice}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_turn_is_explained_in_the_language_the_app_is_set_to(pool: PgPool) {
    let asked = ingest_inbound_message(&pool, "telegram", "dm", "chat-1", "tg-1", "tolong potong tiga papan untuk meja ini", None).await.unwrap();
    let failed = run(pool.clone(), asked.turn_job_id, Arc::new(FakeLlmProvider::failure("simulated")), Saw::default()).await;
    assert!(failed.is_err());
    let notice: String = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 AND is_notice").bind(asked.session_id).fetch_one(&pool).await.unwrap();
    assert!(notice.starts_with("Something went wrong talking to"), "{notice}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_background_build_waiting_for_a_yes_is_never_taken_for_lost(pool: PgPool) {
    let asked = asked(&pool).await;
    let build = |lease: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, Uuid>(&format!(
                "INSERT INTO agent_delegations (session_id, user_id, requesting_agent_type, target_agent_type, task, status, attempts, lease_until) \
                 SELECT $1, ci.user_id, 'planning', 'coding', 'build', 'processing', 1, {lease} FROM channel_identities ci WHERE ci.id = $2 RETURNING id"
            ))
            .bind(asked.session_id)
            .bind(asked.sender_channel_identity_id)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    let waiting = build("NULL").await;
    let lost = build("now() - interval '1 second'").await;
    assert_eq!(queue::reclaim_lost(&pool, Jobs::Delegations).await.unwrap().again, 1);
    let status = |id: Uuid| sqlx::query_scalar::<_, String>("SELECT status FROM agent_delegations WHERE id = $1").bind(id).fetch_one(&pool);
    assert_eq!(status(waiting).await.unwrap(), "processing");
    assert_eq!(status(lost).await.unwrap(), "pending");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_turn_left_by_a_server_without_leases_stops_holding_up_its_chat(pool: PgPool) {
    let stuck = asked(&pool).await;
    let next = ingest_inbound_message(&pool, "telegram", "dm", "chat-1", "tg-1", "are you there?", None).await.unwrap();
    let claimed_by_the_old_server = |minutes: i32| {
        sqlx::query("UPDATE turn_jobs SET status = 'processing', attempts = 0, lease_until = NULL, claimed_at = now() - make_interval(mins => $2) WHERE id = $1")
            .bind(stuck.turn_job_id)
            .bind(minutes)
            .execute(&pool)
    };

    claimed_by_the_old_server(5).await.unwrap();
    assert!(queue::reclaim_lost(&pool, Jobs::Turns).await.unwrap().gave_up.is_empty(), "the old server may still be answering");

    claimed_by_the_old_server(13).await.unwrap();
    let lost = queue::reclaim_lost(&pool, Jobs::Turns).await.unwrap();
    assert_eq!(lost.gave_up.iter().map(|job| job.id).collect::<Vec<_>>(), [stuck.turn_job_id]);
    assert_eq!(queue::claim_next(&pool, Lane::Chat).await.unwrap().unwrap().id, next.turn_job_id);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_turn_whose_chat_went_to_another_server_stops(pool: PgPool) {
    let job = asked(&pool).await.turn_job_id;
    let saw = Saw { slow: true, ..Default::default() };
    let first = tokio::spawn(run(pool.clone(), job, Arc::new(FakeLlmProvider::success(cut(1))), saw.clone()));
    saw.cutting.notified().await;
    sqlx::query("UPDATE chat_leases SET holder = gen_random_uuid()").execute(&pool).await.unwrap();

    let ended = tokio::time::timeout(std::time::Duration::from_secs(20), first).await.expect("it stops by itself").unwrap();
    assert!(matches!(ended, Err(TurnError::HandedOver)));
}

struct AnsweredElsewhere {
    answers: FakeLlmProvider,
    pool: PgPool,
}

#[async_trait::async_trait]
impl LlmProvider for AnsweredElsewhere {
    async fn complete_stream(&self, request: LlmRequest) -> Result<LlmEventStream, LlmError> {
        sqlx::query(
            "WITH reply AS (INSERT INTO messages (session_id, content) SELECT session_id, 'Three planks, from the other server.' FROM turn_jobs WHERE reply_message_id IS NULL RETURNING id) \
             UPDATE turn_jobs SET reply_message_id = reply.id FROM reply",
        )
        .execute(&self.pool)
        .await
        .unwrap();
        self.answers.complete_stream(request).await
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_turn_another_server_answered_meanwhile_adds_no_second_reply(pool: PgPool) {
    let asked = asked(&pool).await;
    let provider = AnsweredElsewhere { answers: FakeLlmProvider::success(says("Three planks.")), pool: pool.clone() };
    let ended = run(pool.clone(), asked.turn_job_id, Arc::new(provider), Saw::default()).await;

    assert!(matches!(ended, Err(TurnError::HandedOver)), "{ended:?}");
    let replies: Vec<String> = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NULL")
        .bind(asked.session_id)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(replies, ["Three planks, from the other server."]);
}

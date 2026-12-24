use std::borrow::Cow;
use std::sync::Arc;

use sqlx::pool::PoolConnection;
use sqlx::{PgPool, Postgres};
use uuid::Uuid;

use nomi_agent_core::{handover, AgentRegistry, SubAgent, ToolCatalog, ToolOutcome, TurnError};
use nomi_llm::{ContentBlock, LlmResponse, StopReason, ToolDefinition};
use nomi_realtime::MqttPublisher;
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider, FakeLlmProvider};
use nomi_turn::ingest::ingest_inbound_message;
use nomi_turn::process_turn;
use nomi_turn::queue::{self, Jobs, Lane};

struct ServerStopsWhileCutting;

#[async_trait::async_trait]
impl SubAgent for ServerStopsWhileCutting {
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
        handover::request();
        Ok(ToolOutcome::text("plank 1 cut"))
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn on_a_stop_signal_the_build_is_handed_over_at_the_next_step(pool: PgPool) {
    let asked = ingest_inbound_message(&pool, "telegram", "dm", "chat-1", "tg-1", "please cut three planks for the table", None).await.unwrap();
    ingest_inbound_message(&pool, "telegram", "dm", "chat-2", "tg-2", "hello", None).await.unwrap();
    let job = queue::claim_next(&pool, Lane::Chat).await.unwrap().unwrap();
    assert_eq!(job.id, asked.turn_job_id);

    let cut = ContentBlock::ToolUse { id: "cut-1".into(), name: "cut".into(), input: serde_json::json!({}), thought_signature: None };
    let answer = |content, stop_reason| LlmResponse { content: vec![content], stop_reason, input_tokens: 1, output_tokens: 1 };
    let picks = answer(ContentBlock::Text { text: "carpenter".into() }, StopReason::EndTurn);
    let provider = FakeLlmProvider::sequence(vec![picks, answer(cut, StopReason::ToolUse)]);
    let mqtt = MqttPublisher::connect("localhost", 1883, &format!("test-handover-{}", Uuid::new_v4()));
    let user_id: Uuid = sqlx::query_scalar("SELECT user_id FROM channel_identities WHERE id = $1").bind(asked.sender_channel_identity_id).fetch_one(&pool).await.unwrap();
    let result = process_turn(
        &pool,
        &mqtt,
        None,
        &provider,
        &FakeEmbeddingProvider::success(dummy_embedding()),
        &AgentRegistry::new(vec![Box::new(ServerStopsWhileCutting)]),
        &Arc::new(ToolCatalog::empty()),
        job.id,
        job.session_id,
        job.sender_channel_identity_id,
        user_id,
        &job.text,
    )
    .await;

    assert!(matches!(result, Err(TurnError::HandedOver)), "{result:?}");
    let said: i64 = sqlx::query_scalar("SELECT count(*) FROM messages WHERE session_id = $1").bind(asked.session_id).fetch_one(&pool).await.unwrap();
    assert_eq!(said, 1, "the person sees no error");
    let mut conn = pool.acquire().await.unwrap();
    assert!(nomi_agent_core::worklog::open_run(&mut conn, job.id).await.unwrap().is_some(), "the next server finds where it was");

    queue::give_back(&pool, Jobs::Turns, job.id, job.attempt).await.unwrap();
    let (status, attempts): (String, i32) = sqlx::query_as("SELECT status, attempts FROM turn_jobs WHERE id = $1").bind(job.id).fetch_one(&pool).await.unwrap();
    assert_eq!((status.as_str(), attempts), ("pending", 0), "handing over uses up no attempt");
    for lane in [Lane::Chat, Lane::Build] {
        assert!(queue::claim_next(&pool, lane).await.unwrap().is_none(), "a stopping server takes no new work");
    }
}

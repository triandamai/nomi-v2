use std::sync::Arc;
use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::sync::Barrier;

use nomi_agent_chitchat::ChitchatAgent;
use nomi_agent_core::{AgentRegistry, ToolCatalog};
use nomi_llm::{ContentBlock, LlmError, LlmEventStream, LlmProvider, LlmRequest, LlmResponse, StopReason};
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider};
use nomi_turn::handle_inbound_message;

const AGENTS: usize = 20;

struct AnswersOnceEveryoneIsThinking(Barrier);

#[async_trait::async_trait]
impl LlmProvider for AnswersOnceEveryoneIsThinking {
    async fn complete_stream(&self, _: LlmRequest) -> Result<LlmEventStream, LlmError> {
        self.0.wait().await;
        Ok(nomi_llm::response_to_stream(LlmResponse {
            content: vec![ContentBlock::Text { text: "Siap.".to_string() }],
            stop_reason: StopReason::EndTurn,
            input_tokens: 1,
            output_tokens: 1,
        }))
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn twenty_agents_think_at_once_on_a_pool_of_five(_: PgPoolOptions, database: PgConnectOptions) {
    let pool = PgPoolOptions::new().max_connections(5).acquire_timeout(Duration::from_secs(10)).connect_with(database).await.unwrap();
    let provider = Arc::new(AnswersOnceEveryoneIsThinking(Barrier::new(AGENTS)));

    let turns: Vec<_> = (0..AGENTS)
        .map(|i| {
            let (pool, provider) = (pool.clone(), provider.clone());
            tokio::spawn(async move {
                let registry = AgentRegistry::new(vec![Box::new(ChitchatAgent)]);
                let catalog = Arc::new(ToolCatalog::empty());
                let embedder = FakeEmbeddingProvider::success(dummy_embedding());
                let (chat, sender) = (format!("chat-{i}"), format!("tg-{i}"));
                handle_inbound_message(&pool, None, provider.as_ref(), &embedder, &registry, &catalog, "telegram", "dm", &chat, &sender, "halo", None).await
            })
        })
        .collect();
    let everyone = async {
        for turn in turns {
            assert_eq!(turn.await.unwrap().unwrap().reply, "Siap.");
        }
    };
    tokio::time::timeout(Duration::from_secs(30), everyone).await.expect("a thinking agent holds a connection, so the others never start");
}

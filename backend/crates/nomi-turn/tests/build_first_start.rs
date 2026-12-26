use std::sync::Arc;

use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_chitchat::ChitchatAgent;
use nomi_agent_coding::CodingAgent;
use nomi_agent_core::{AgentRegistry, ToolCatalog};
use nomi_agent_planning::PlanningAgent;
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider, FakeLlmProvider};
use nomi_turn::handle_inbound_message;

#[sqlx::test(migrations = "../../migrations")]
async fn a_request_from_a_normal_chat_goes_straight_to_koda_in_a_new_project(pool: PgPool) {
    std::env::set_var("NEW_PROJECT_BUILD_ORDER", "build_first");
    let storage = nomi_storage::ProjectStore::at(std::env::temp_dir().join(format!("nomi-start-{}", Uuid::new_v4())));
    let registry = AgentRegistry::new(vec![Box::new(PlanningAgent::new()), Box::new(CodingAgent::new(storage)), Box::new(ChitchatAgent)]);
    let provider = FakeLlmProvider::sequence(vec![]);
    let embedder = FakeEmbeddingProvider::success(dummy_embedding());
    let catalog: Arc<ToolCatalog> = Arc::new(ToolCatalog::empty());
    let words = "Bikin aplikasi kasir buat warung kopi aku";
    let outcome = handle_inbound_message(&pool, None, &provider, &embedder, &registry, &catalog, "web", "dm", "home", "budi", words, None).await.unwrap();
    assert_eq!(outcome.reply, "Proyeknya sudah aku buat. Koda sedang mengerjakannya.");
    let (order, asked, mode): (String, String, String) =
        sqlx::query_as("SELECT p.build_order, j.text, j.mode FROM projects p JOIN turn_jobs j ON j.session_id = p.session_id").fetch_one(&pool).await.unwrap();
    assert_eq!((order.as_str(), asked.as_str(), mode.as_str()), ("build_first", words, "build"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn asking_for_a_plan_first_starts_with_rena(pool: PgPool) {
    std::env::set_var("NEW_PROJECT_BUILD_ORDER", "build_first");
    let storage = nomi_storage::ProjectStore::at(std::env::temp_dir().join(format!("nomi-start-{}", Uuid::new_v4())));
    let registry = AgentRegistry::new(vec![Box::new(PlanningAgent::new()), Box::new(CodingAgent::new(storage)), Box::new(ChitchatAgent)]);
    let provider = FakeLlmProvider::sequence(vec![]);
    let embedder = FakeEmbeddingProvider::success(dummy_embedding());
    let catalog: Arc<ToolCatalog> = Arc::new(ToolCatalog::empty());
    let words = "Bikin aplikasi kasir buat warung kopi aku, tapi buat rencananya dulu";
    let outcome = handle_inbound_message(&pool, None, &provider, &embedder, &registry, &catalog, "web", "dm", "home", "budi", words, None).await.unwrap();
    assert_eq!(outcome.reply, "Proyeknya sudah aku buat. Rena sedang menyusun rencananya.");
    let modes: (String, String) = sqlx::query_as("SELECT p.chat_mode, j.mode FROM projects p JOIN turn_jobs j ON j.session_id = p.session_id").fetch_one(&pool).await.unwrap();
    assert_eq!(modes, ("plan".to_string(), "plan".to_string()));
}

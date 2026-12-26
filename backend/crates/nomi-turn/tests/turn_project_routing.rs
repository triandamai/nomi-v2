use std::sync::Arc;

use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_chitchat::ChitchatAgent;
use nomi_agent_core::{AgentRegistry, ToolCatalog};
use nomi_agent_money::MoneyAgent;
use nomi_agent_planning::PlanningAgent;
use nomi_llm::{ContentBlock, LlmResponse, StopReason};
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider, FakeLlmProvider};
use nomi_turn::handle_inbound_message;

fn reply(text: &str) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::Text { text: text.to_string() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 }
}

fn registry() -> AgentRegistry {
    AgentRegistry::new(vec![Box::new(MoneyAgent), Box::new(PlanningAgent::new()), Box::new(ChitchatAgent)])
}

#[sqlx::test(migrations = "../../migrations")]
async fn asking_to_build_an_app_in_a_web_chat_starts_a_project_chat(pool: PgPool) {
    // The model would answer "money" if asked: the build check must win without asking it.
    let provider = FakeLlmProvider::success(reply("money"));
    let embedder = FakeEmbeddingProvider::success(dummy_embedding());
    let catalog: Arc<ToolCatalog> = Arc::new(ToolCatalog::empty());

    let outcome = handle_inbound_message(
        &pool, None, &provider, &embedder, &registry(), &catalog, "web", "dm", "chat-a", "web-user-1",
        "Create a web app to track my habits", None,
    )
    .await
    .unwrap();
    assert_eq!(outcome.reply, "I started a project for this. Rena is planning it now.");

    // A new project chat, holding the request and a queued turn for Rena.
    let (project_id, project_session, name): (Uuid, Uuid, String) =
        sqlx::query_as("SELECT id, session_id, name FROM projects").fetch_one(&pool).await.unwrap();
    assert_ne!(project_session, outcome.session_id);
    assert_eq!(name, "Create a web app to track my habits");
    let moved: String = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1").bind(project_session).fetch_one(&pool).await.unwrap();
    assert_eq!(moved, "Create a web app to track my habits");
    let queued: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM turn_jobs WHERE session_id = $1 AND status = 'pending'").bind(project_session).fetch_one(&pool).await.unwrap();
    assert_eq!(queued, 1);

    // The original chat gets a card linking to it, and no agent was started there.
    let blocks: serde_json::Value = sqlx::query_scalar("SELECT content_blocks FROM messages WHERE id = $1").bind(outcome.message_id.unwrap()).fetch_one(&pool).await.unwrap();
    assert_eq!(blocks[0]["kind"], "project_link");
    assert_eq!(blocks[0]["project_id"], project_id.to_string());
    assert_eq!(blocks[0]["session_id"], project_session.to_string());
    assert_eq!(blocks[0]["name"], "Create a web app to track my habits");
    assert_eq!(blocks[0]["project_type"], "web", "the card says what kind of project it is");
    let agents: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM agent_sessions WHERE session_id = $1").bind(outcome.session_id).fetch_one(&pool).await.unwrap();
    assert_eq!(agents, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn in_other_chats_a_build_request_goes_to_rena_even_mid_conversation(pool: PgPool) {
    let provider = FakeLlmProvider::sequence(vec![reply("money"), reply("Noted."), reply("Let's plan it.")]);
    let embedder = FakeEmbeddingProvider::success(dummy_embedding());
    let catalog: Arc<ToolCatalog> = Arc::new(ToolCatalog::empty());
    let registry = registry();

    // Talking to Finley first...
    let first = handle_inbound_message(&pool, None, &provider, &embedder, &registry, &catalog, "telegram", "dm", "chat-b", "tg-1", "I spent 20k on coffee", None)
        .await
        .unwrap();
    let money: String = sqlx::query_scalar("SELECT agent_type FROM agent_sessions WHERE session_id = $1 AND status = 'active'").bind(first.session_id).fetch_one(&pool).await.unwrap();
    assert_eq!(money, "money");

    // ...then asking for an app: Finley steps aside and Rena takes it, in this same chat.
    handle_inbound_message(&pool, None, &provider, &embedder, &registry, &catalog, "telegram", "dm", "chat-b", "tg-1", "bikinin aplikasi kasir dong", None)
        .await
        .unwrap();
    let active: Vec<String> = sqlx::query_scalar("SELECT agent_type FROM agent_sessions WHERE session_id = $1 AND status = 'active'").bind(first.session_id).fetch_all(&pool).await.unwrap();
    assert_eq!(active, ["planning"]);
    let projects: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects").fetch_one(&pool).await.unwrap();
    assert_eq!(projects, 0, "only the web has project chats");
}

#[sqlx::test(migrations = "../../migrations")]
async fn asking_to_build_over_project_limit_explains_and_starts_no_project(pool: PgPool) {
    sqlx::query("UPDATE plans SET max_projects = 0 WHERE is_default").execute(&pool).await.unwrap();
    let provider = FakeLlmProvider::success(reply("money"));
    let embedder = FakeEmbeddingProvider::success(dummy_embedding());
    let catalog: Arc<ToolCatalog> = Arc::new(ToolCatalog::empty());

    let outcome = handle_inbound_message(
        &pool, None, &provider, &embedder, &registry(), &catalog, "web", "dm", "chat-limit", "web-user-limit",
        "Create a web app to track my habits", None,
    )
    .await
    .unwrap();
    assert!(outcome.reply.contains("Upgrade your plan"), "{}", outcome.reply);
    assert!(outcome.message_id.is_some());
    let projects: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects").fetch_one(&pool).await.unwrap();
    assert_eq!(projects, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn in_a_presentation_or_video_project_sora_answers(pool: PgPool) {
    let provider = FakeLlmProvider::success(reply("Sure, which slide?"));
    let embedder = FakeEmbeddingProvider::success(dummy_embedding());
    let catalog: Arc<ToolCatalog> = Arc::new(ToolCatalog::empty());
    let registry = AgentRegistry::new(vec![Box::new(MoneyAgent), Box::new(PlanningAgent::new()), Box::new(nomi_agent_design::DesignAgent::new()), Box::new(ChitchatAgent)]);

    let first = handle_inbound_message(&pool, None, &provider, &embedder, &registry, &catalog, "web", "dm", "chat-deck", "web-user-9", "hello", None).await.unwrap();
    sqlx::query("INSERT INTO projects (user_id, session_id, name, kind) SELECT user_id, id, 'Pitch deck', 'presentation' FROM sessions WHERE id = $1")
        .bind(first.session_id)
        .execute(&pool)
        .await
        .unwrap();
    handle_inbound_message(&pool, None, &provider, &embedder, &registry, &catalog, "web", "dm", "chat-deck", "web-user-9", "Make slide 3 shorter", None).await.unwrap();
    let agent: String = sqlx::query_scalar("SELECT agent_type FROM agent_sessions WHERE session_id = $1 AND status = 'active'").bind(first.session_id).fetch_one(&pool).await.unwrap();
    assert_eq!(agent, nomi_agent_core::crew::DESIGN_AGENT_TYPE, "Sora takes a presentation's chat");
}

struct Koda;

#[async_trait::async_trait]
impl nomi_agent_core::SubAgent for Koda {
    fn agent_type(&self) -> std::borrow::Cow<'static, str> {
        "coding".into()
    }
    fn system_prompt(&self) -> std::borrow::Cow<'static, str> {
        "You build.".into()
    }
    fn tools(&self) -> Vec<nomi_llm::ToolDefinition> {
        vec![]
    }
    fn intent_label(&self) -> std::borrow::Cow<'static, str> {
        "coding".into()
    }
    fn intent_description(&self) -> std::borrow::Cow<'static, str> {
        "builds".into()
    }
    async fn execute_tool(&self, _: &mut sqlx::pool::PoolConnection<sqlx::Postgres>, _: Uuid, _: Uuid, _: Uuid, _: &str, _: serde_json::Value) -> Result<nomi_agent_core::ToolOutcome, String> {
        Err("no tools".into())
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_project_message_is_routed_without_a_model_call(pool: PgPool) {
    let registry = AgentRegistry::new(vec![Box::new(MoneyAgent), Box::new(PlanningAgent::new()), Box::new(Koda), Box::new(ChitchatAgent)]);
    let embedder = FakeEmbeddingProvider::success(dummy_embedding());
    let catalog: Arc<ToolCatalog> = Arc::new(ToolCatalog::empty());
    for (chat, built, expected) in [("chat-new", false, "planning"), ("chat-built", true, "coding")] {
        let person = format!("web-{chat}");
        let first = nomi_turn::ingest::ingest_inbound_message(&pool, "web", "dm", chat, &person, "hi", None).await.unwrap();
        sqlx::query("INSERT INTO projects (user_id, session_id, name) SELECT user_id, $2, 'Kasir' FROM channel_identities WHERE id = $1")
            .bind(first.sender_channel_identity_id)
            .bind(first.session_id)
            .execute(&pool)
            .await
            .unwrap();
        if built {
            sqlx::query(
                "INSERT INTO agent_delegations (session_id, user_id, requesting_agent_type, target_agent_type, task, status) \
                 SELECT $2, user_id, 'planning', 'coding', 'build it', 'completed' FROM channel_identities WHERE id = $1",
            )
            .bind(first.sender_channel_identity_id)
            .bind(first.session_id)
            .execute(&pool)
            .await
            .unwrap();
        }
        let provider = FakeLlmProvider::success(reply("Sure."));
        let said = "the total looks wrong on the second page";
        handle_inbound_message(&pool, None, &provider, &embedder, &registry, &catalog, "web", "dm", chat, &person, said, None).await.unwrap();
        assert_eq!(provider.received_requests.lock().unwrap().len(), 1, "only the answer asked the model");
        let agent: String = sqlx::query_scalar("SELECT agent_type FROM agent_sessions WHERE session_id = $1").bind(first.session_id).fetch_one(&pool).await.unwrap();
        assert_eq!(agent, expected);
    }
}

use std::borrow::Cow;
use std::sync::Arc;

use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_chitchat::ChitchatAgent;
use nomi_agent_core::{AgentRegistry, SubAgent, ToolCatalog, ToolOutcome};
use nomi_agent_money::MoneyAgent;
use nomi_llm::{ContentBlock, LlmResponse, StopReason, ToolDefinition};
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider, FakeLlmProvider};
use nomi_turn::handle_inbound_message;

struct Member {
    kind: &'static str,
    name: &'static str,
}

#[async_trait::async_trait]
impl SubAgent for Member {
    fn agent_type(&self) -> Cow<'static, str> {
        self.kind.into()
    }
    fn display_name(&self) -> Cow<'static, str> {
        self.name.into()
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        format!("You are {}.", self.name).into()
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }
    fn intent_label(&self) -> Cow<'static, str> {
        self.kind.into()
    }
    fn intent_description(&self) -> Cow<'static, str> {
        self.kind.into()
    }
    async fn execute_tool(&self, _: &mut sqlx::pool::PoolConnection<sqlx::Postgres>, _: Uuid, _: Uuid, _: Uuid, _: &str, _: serde_json::Value) -> Result<ToolOutcome, String> {
        Err("no tools".into())
    }
}

fn crew() -> AgentRegistry {
    AgentRegistry::new(vec![
        Box::new(MoneyAgent),
        Box::new(Member { kind: "planning", name: "Rena" }),
        Box::new(Member { kind: "design", name: "Sora" }),
        Box::new(Member { kind: "coding", name: "Koda" }),
        Box::new(ChitchatAgent),
    ])
}

fn reply(text: &str) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::Text { text: text.to_string() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 }
}

struct Chat {
    pool: PgPool,
    chat: String,
    session: Uuid,
    project: Uuid,
    registry: AgentRegistry,
}

struct Said {
    who: String,
    heard: String,
    asked: usize,
}

impl Chat {
    async fn open(pool: &PgPool, order: &str) -> Chat {
        let chat = format!("chat-{}", Uuid::new_v4());
        let first = nomi_turn::ingest::ingest_inbound_message(pool, "web", "dm", &chat, "budi", "halo", None).await.unwrap();
        sqlx::query("DELETE FROM turn_jobs WHERE session_id = $1").bind(first.session_id).execute(pool).await.unwrap();
        sqlx::query("DELETE FROM messages WHERE session_id = $1").bind(first.session_id).execute(pool).await.unwrap();
        let project = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, build_order) SELECT user_id, id, 'Kasir', $2 FROM sessions WHERE id = $1 RETURNING id")
            .bind(first.session_id)
            .bind(order)
            .fetch_one(pool)
            .await
            .unwrap();
        Chat { pool: pool.clone(), chat, session: first.session_id, project, registry: crew() }
    }

    async fn says(&self, person: &str, text: &str) -> Said {
        self.says_and_gets(person, text, vec![reply("Siap.")]).await
    }

    async fn says_and_gets(&self, person: &str, text: &str, answers: Vec<LlmResponse>) -> Said {
        let provider = FakeLlmProvider::sequence(answers);
        let embedder = FakeEmbeddingProvider::success(dummy_embedding());
        let catalog: Arc<ToolCatalog> = Arc::new(ToolCatalog::empty());
        handle_inbound_message(&self.pool, None, &provider, &embedder, &self.registry, &catalog, "web", "dm", &self.chat, person, text, None).await.unwrap();
        let who = sqlx::query_scalar("SELECT agent_display_name FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NULL ORDER BY created_at DESC LIMIT 1")
            .bind(self.session)
            .fetch_one(&self.pool)
            .await
            .unwrap();
        let requests = provider.received_requests.lock().unwrap();
        let last = requests.first().and_then(|r| r.messages.last()).map(|m| format!("{:?}", m.content)).unwrap_or_default();
        Said { who, heard: last, asked: requests.len() }
    }

    async fn seat(&self) -> Option<Uuid> {
        sqlx::query_scalar("SELECT builder_agent_session_id FROM projects WHERE id = $1").bind(self.project).fetch_one(&self.pool).await.unwrap()
    }

    async fn plan_mode(&self) {
        sqlx::query("UPDATE projects SET chat_mode = 'plan' WHERE id = $1").bind(self.project).execute(&self.pool).await.unwrap();
    }

    async fn lines(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NULL ORDER BY created_at").bind(self.session).fetch_all(&self.pool).await.unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_message_reaches_koda_with_the_persons_own_words(pool: PgPool) {
    let chat = Chat::open(&pool, "build_first").await;
    let words = "Bikin web kasir buat warung kopi aku, ada menu, keranjang, sama laporan harian";
    let said = chat.says("budi", words).await;
    assert_eq!(said.who, "Koda");
    assert_eq!(said.asked, 1, "nobody was asked who should take it");
    assert!(said.heard.contains(words), "{}", said.heard);
    assert!(!said.heard.contains("handed this to you"), "{}", said.heard);
    assert!(chat.seat().await.is_some(), "Koda has the project's seat");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_old_project_still_follows_the_old_order(pool: PgPool) {
    let chat = Chat::open(&pool, "relay").await;
    assert_eq!(chat.says("budi", "Bikin web kasir buat warung kopi aku").await.who, "Rena");
    assert_eq!(chat.seat().await, None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn after_a_guest_answers_the_next_message_goes_to_koda(pool: PgPool) {
    let chat = Chat::open(&pool, "build_first").await;
    chat.says("budi", "Bikin web kasir").await;
    let seat = chat.seat().await;
    assert_eq!(chat.says("budi", "@Sora warnanya cocok nggak?").await.who, "Sora");
    assert_eq!(chat.says("budi", "Oke, tambah halaman laporan").await.who, "Koda");
    assert_eq!(chat.seat().await, seat, "and it is the same Koda");
    assert_eq!(chat.says("budi", "@Rena menurutmu urutannya sudah pas?").await.who, "Rena");
    assert_eq!(chat.says("budi", "Sip, lanjut").await.who, "Koda");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_guest_who_asks_something_hears_the_answer(pool: PgPool) {
    let chat = Chat::open(&pool, "build_first").await;
    let question = ContentBlock::ToolUse {
        id: "q1".into(),
        name: "ask_user".into(),
        input: serde_json::json!({ "questions": [{ "question": "Gelap atau terang?", "options": [{ "label": "Gelap" }, { "label": "Terang" }] }] }),
        thought_signature: None,
    };
    let asks = LlmResponse { content: vec![question], stop_reason: StopReason::ToolUse, input_tokens: 1, output_tokens: 1 };
    assert_eq!(chat.says_and_gets("budi", "@Sora bikin lebih gelap", vec![asks]).await.who, "Sora");
    assert_eq!(chat.says("budi", "Gelap").await.who, "Sora", "the answer goes to the one who asked");
    assert_eq!(chat.says("budi", "Tambah halaman laporan").await.who, "Koda");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_expense_app_request_never_reaches_dana(pool: PgPool) {
    let chat = Chat::open(&pool, "build_first").await;
    assert_eq!(chat.says("budi", "catat pengeluaran harian, 20 ribu buat kopi").await.who, "Koda");
    let said = chat.says("budi", "@Dana catat pengeluaran harian").await;
    assert_eq!(said.who, "Koda");
    let lines = chat.lines().await;
    assert_eq!(lines.iter().filter(|l| l.contains("Dana isn't part of this project. Koda is on it.")).count(), 1, "{lines:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn two_teammates_talk_to_the_same_koda(pool: PgPool) {
    let chat = Chat::open(&pool, "build_first").await;
    chat.says("budi", "Bikin web kasir").await;
    let seat = chat.seat().await.unwrap();
    assert_eq!(chat.says("siti", "Harga pakai titik ya").await.who, "Koda");
    assert_eq!(chat.says("budi", "Tambah logo").await.who, "Koda");
    assert_eq!(chat.seat().await, Some(seat));
    let kodas: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_sessions WHERE session_id = $1 AND agent_type = 'coding'").bind(chat.session).fetch_one(&pool).await.unwrap();
    assert_eq!(kodas, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn in_plan_mode_rena_answers_and_back_in_build_koda_does(pool: PgPool) {
    let chat = Chat::open(&pool, "build_first").await;
    chat.plan_mode().await;
    assert_eq!(chat.says("budi", "Aku mau web kasir").await.who, "Rena");
    assert_eq!(chat.says("budi", "Tambah stok ya").await.who, "Rena");
    let renas: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_sessions WHERE session_id = $1 AND agent_type = 'planning'").bind(chat.session).fetch_one(&pool).await.unwrap();
    assert_eq!(renas, 1, "one plan, one Rena");
    sqlx::query("UPDATE projects SET chat_mode = 'build' WHERE id = $1").bind(chat.project).execute(&pool).await.unwrap();
    assert_eq!(chat.says("budi", "Bangun sekarang").await.who, "Koda");
}

#[sqlx::test(migrations = "../../migrations")]
async fn work_for_koda_waits_in_his_own_line_instead_of_starting_a_second_koda(pool: PgPool) {
    let chat = Chat::open(&pool, "build_first").await;
    chat.says("budi", "Bikin web kasir").await;
    let user: Uuid = sqlx::query_scalar("SELECT user_id FROM projects WHERE id = $1").bind(chat.project).fetch_one(&pool).await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let task = format!("Project {}: the preview shows an error", chat.project);
    nomi_agent_core::delegation::create_delegation(&mut conn, None, chat.session, "checks", "coding", &task, user).await.unwrap();
    nomi_agent_core::delegation::create_delegation(&mut conn, None, chat.session, "checks", "coding", &task, user).await.unwrap();
    let delegated: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_delegations").fetch_one(&pool).await.unwrap();
    let queued: Vec<(String, String)> = sqlx::query_as("SELECT origin, text FROM turn_jobs WHERE session_id = $1").bind(chat.session).fetch_all(&pool).await.unwrap();
    assert_eq!(delegated, 0);
    assert_eq!(queued, [("self_fix".to_string(), task)], "once, not twice");
}

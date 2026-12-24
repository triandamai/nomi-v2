use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;

use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_chitchat::ChitchatAgent;
use nomi_agent_core::build::{Delivery, Mode};
use nomi_agent_core::{steer, AgentRegistry, SubAgent, ToolCatalog, ToolOutcome};
use nomi_llm::{ContentBlock, LlmMessage, LlmResponse, LlmRole, StopReason, ToolDefinition};
use nomi_realtime::MqttPublisher;
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider, FakeLlmProvider};
use nomi_turn::ingest::{ingest_inbound_message_with, IngestResult, Sent};
use nomi_turn::queue::{claim_next, mark_completed, Lane};

struct Member {
    kind: &'static str,
    name: &'static str,
    pool: PgPool,
    chat: String,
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
        vec![ToolDefinition { name: "work".into(), description: "Work on the app".into(), input_schema: json!({ "type": "object" }) }]
    }
    fn intent_label(&self) -> Cow<'static, str> {
        self.kind.into()
    }
    fn intent_description(&self) -> Cow<'static, str> {
        self.kind.into()
    }
    fn tool_needs_approval(&self, _: &str) -> bool {
        false
    }
    async fn execute_tool(&self, _: &mut sqlx::pool::PoolConnection<sqlx::Postgres>, session_id: Uuid, _: Uuid, user_id: Uuid, _: &str, input: Value) -> Result<ToolOutcome, String> {
        for said in input["meanwhile"].as_array().into_iter().flatten() {
            let when = if said["when"] == "after" { Delivery::After } else { Delivery::Next };
            let mode = if said["mode"] == "plan" { Mode::Plan } else { Mode::Build };
            say(&self.pool, &self.chat, said["who"].as_str().unwrap(), said["text"].as_str().unwrap(), Sent { when, mode: Some(mode), ..Sent::default() }).await;
        }
        if input["stopped"] == true {
            sqlx::query("INSERT INTO agent_stop_requests (user_id, session_id) VALUES ($1, $2)").bind(user_id).bind(session_id).execute(&self.pool).await.unwrap();
        }
        Ok(ToolOutcome::text("Done."))
    }
}

async fn say(pool: &PgPool, chat: &str, who: &str, text: &str, sent: Sent<'_>) -> IngestResult {
    ingest_inbound_message_with(pool, "web", "dm", chat, who, text, None, sent).await.unwrap()
}

fn uses(tool: &str, input: Value) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::ToolUse { id: format!("use-{}", Uuid::new_v4()), name: tool.into(), input, thought_signature: None }], stop_reason: StopReason::ToolUse, input_tokens: 1, output_tokens: 1 }
}

fn reply(text: &str) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::Text { text: text.to_string() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 }
}

struct Chat {
    pool: PgPool,
    chat: String,
    session: Uuid,
    registry: AgentRegistry,
}

struct Ran {
    steps: Vec<Vec<LlmMessage>>,
    tools: Vec<ToolDefinition>,
}

impl Ran {
    fn heard_at(&self, step: usize) -> String {
        format!("{:?}", self.steps[step].last().unwrap().content)
    }

    fn times_heard(&self, step: usize, text: &str) -> usize {
        self.steps[step].iter().filter(|m| m.role == LlmRole::User).map(|m| format!("{:?}", m.content).matches(text).count()).sum()
    }
}

impl Chat {
    async fn open(pool: &PgPool) -> Chat {
        let chat = format!("chat-{}", Uuid::new_v4());
        let first = say(pool, &chat, "budi", "halo", Sent::default()).await;
        sqlx::query("DELETE FROM turn_jobs WHERE session_id = $1").bind(first.session_id).execute(pool).await.unwrap();
        sqlx::query("DELETE FROM messages WHERE session_id = $1").bind(first.session_id).execute(pool).await.unwrap();
        sqlx::query("INSERT INTO projects (user_id, session_id, name, build_order) SELECT user_id, id, 'Kasir', 'build_first' FROM sessions WHERE id = $1")
            .bind(first.session_id)
            .execute(pool)
            .await
            .unwrap();
        let member = |kind, name| Box::new(Member { kind, name, pool: pool.clone(), chat: chat.clone() });
        let registry = AgentRegistry::new(vec![member("planning", "Rena"), member("design", "Sora"), member("coding", "Koda"), Box::new(ChitchatAgent)]);
        Chat { pool: pool.clone(), chat, session: first.session_id, registry }
    }

    async fn says(&self, who: &str, text: &str) -> IngestResult {
        say(&self.pool, &self.chat, who, text, Sent::default()).await
    }

    async fn next_turn(&self, answers: Vec<LlmResponse>) -> Ran {
        let job = claim_next(&self.pool, Lane::Build).await.unwrap().expect("something is waiting");
        let user: Uuid = sqlx::query_scalar("SELECT user_id FROM channel_identities WHERE id = $1").bind(job.sender_channel_identity_id).fetch_one(&self.pool).await.unwrap();
        let provider = FakeLlmProvider::sequence(answers);
        let embedder = FakeEmbeddingProvider::success(dummy_embedding());
        let catalog: Arc<ToolCatalog> = Arc::new(ToolCatalog::empty());
        let mqtt = MqttPublisher::connect("localhost", 1883, &format!("test-talk-{}", Uuid::new_v4()));
        nomi_turn::process_turn(&self.pool, &mqtt, None, &provider, &embedder, &self.registry, &catalog, job.id, self.session, job.sender_channel_identity_id, user, &job.text).await.unwrap();
        mark_completed(&self.pool, job.id, job.attempt).await.unwrap();
        let requests = provider.received_requests.lock().unwrap();
        Ran { steps: requests.iter().map(|r| r.messages.clone()).collect(), tools: requests[0].tools.clone() }
    }

    async fn waiting(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT text FROM turn_jobs WHERE session_id = $1 AND status = 'pending' ORDER BY created_at").bind(self.session).fetch_all(&self.pool).await.unwrap()
    }

    async fn cards(&self) -> Vec<Value> {
        sqlx::query_scalar("SELECT content_blocks->0 FROM messages WHERE session_id = $1 AND content_blocks->0->>'kind' = 'questions' ORDER BY created_at").bind(self.session).fetch_all(&self.pool).await.unwrap()
    }
}

fn how_to_pay(recommended: bool) -> Value {
    json!({ "questions": [{ "question": "Bayar pakai apa?", "options": [{ "label": "Tunai + QRIS", "recommended": recommended }, { "label": "Tunai saja" }] }] })
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_build_goes_on_after_a_question(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let ran = chat.next_turn(vec![uses("ask_user", how_to_pay(true)), uses("work", json!({})), reply("Sudah jadi.")]).await;
    assert_eq!(ran.steps.len(), 3, "the turn doesn't end at the question");
    assert!(ran.heard_at(1).contains("Go on with your recommended answers"), "{}", ran.heard_at(1));
    let cards = chat.cards().await;
    assert_eq!(cards.len(), 1);
    assert_eq!((&cards[0]["blocking"], &cards[0]["questions"][0]["id"]), (&json!(false), &json!("q1")));
    let tool = ran.tools.iter().find(|t| t.name == "ask_user").unwrap();
    assert!(!tool.description.contains("Your turn ends here"), "{}", tool.description);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_question_needs_a_pick_and_comes_once_per_build(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let four = json!({ "questions": vec![how_to_pay(true)["questions"][0].clone(); 4] });
    let answers = vec![uses("ask_user", how_to_pay(false)), uses("ask_user", four), uses("ask_user", how_to_pay(true)), uses("ask_user", how_to_pay(true)), reply("Sudah jadi.")];
    let ran = chat.next_turn(answers).await;
    assert!(ran.heard_at(1).contains("recommended"), "{}", ran.heard_at(1));
    assert!(ran.heard_at(2).contains("at most 3"), "{}", ran.heard_at(2));
    assert!(ran.heard_at(4).contains("already asked"), "{}", ran.heard_at(4));
    assert_eq!(chat.cards().await.len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn in_plan_mode_a_question_still_waits(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    say(&pool, &chat.chat, "budi", "Bikin web kasir", Sent { mode: Some(Mode::Plan), ..Sent::default() }).await;
    let ran = chat.next_turn(vec![uses("ask_user", how_to_pay(true))]).await;
    assert_eq!(ran.steps.len(), 1);
    assert_eq!(chat.cards().await[0]["blocking"], json!(true));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_message_sent_while_koda_works_is_in_his_next_step(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let meanwhile = json!({ "meanwhile": [{ "who": "budi", "text": "tombolnya lebih besar" }] });
    let ran = chat.next_turn(vec![uses("work", meanwhile), uses("work", json!({})), reply("Sudah jadi.")]).await;
    assert!(ran.heard_at(1).contains("tombolnya lebih besar"), "{}", ran.heard_at(1));
    assert_eq!(ran.times_heard(2, "tombolnya lebih besar"), 1, "he is told once");
    assert!(chat.waiting().await.is_empty(), "it doesn't come back as a turn of its own");
}

#[sqlx::test(migrations = "../../migrations")]
async fn with_more_people_in_the_project_koda_hears_who_said_it(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    let sari = say(&pool, "sari-home", "sari", "halo", Sent::default()).await;
    let theirs: Uuid = sqlx::query_scalar("SELECT user_id FROM channel_identities WHERE id = $1").bind(sari.sender_channel_identity_id).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO user_profiles (user_id, display_name) VALUES ($1, 'Sari') ON CONFLICT (user_id) DO UPDATE SET display_name = 'Sari'").bind(theirs).execute(&pool).await.unwrap();
    sqlx::query("DELETE FROM turn_jobs WHERE session_id = $1").bind(sari.session_id).execute(&pool).await.unwrap();
    chat.says("budi", "Bikin web kasir").await;
    let sender = sari.sender_channel_identity_id;
    let message: Uuid = sqlx::query_scalar("INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, 'warnanya hijau saja') RETURNING id").bind(chat.session).bind(sender).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, lane, message_id, created_at) VALUES ($1, $2, 'warnanya hijau saja', 'build', $3, now() + interval '1 second')")
        .bind(chat.session)
        .bind(sender)
        .bind(message)
        .execute(&pool)
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let running = claim_next(&pool, Lane::Build).await.unwrap().unwrap();
    let taken = steer::take(&mut conn, chat.session, Some(running.id)).await.unwrap();
    assert_eq!(taken.iter().map(|s| (s.who.as_deref(), s.text.as_str())).collect::<Vec<_>>(), [(Some("Sari"), "warnanya hijau saja")]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn after_this_waits_until_the_build_is_done(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let meanwhile = json!({ "meanwhile": [{ "who": "budi", "text": "tambah halaman laporan", "when": "after" }] });
    let ran = chat.next_turn(vec![uses("work", meanwhile), reply("Sudah jadi.")]).await;
    assert!(!ran.heard_at(1).contains("tambah halaman laporan"), "{}", ran.heard_at(1));
    assert_eq!(chat.waiting().await, ["tambah halaman laporan"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_message_for_someone_else_or_for_a_plan_is_not_taken_by_koda(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let meanwhile = json!({ "meanwhile": [
        { "who": "budi", "text": "@Sora kasih tampilan lain" },
        { "who": "budi", "text": "rencanakan fitur stok", "mode": "plan" },
        { "who": "budi", "text": "@Koda tombolnya hijau" }
    ] });
    let ran = chat.next_turn(vec![uses("work", meanwhile), reply("Sudah jadi.")]).await;
    assert!(ran.heard_at(1).contains("tombolnya hijau"), "{}", ran.heard_at(1));
    assert_eq!(chat.waiting().await, ["@Sora kasih tampilan lain", "rencanakan fitur stok"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn two_messages_in_the_last_second_are_both_answered(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    chat.next_turn(vec![reply("Sudah jadi.")]).await;
    chat.says("budi", "tombolnya lebih besar").await;
    chat.says("budi", "warnanya hijau").await;
    let ran = chat.next_turn(vec![reply("Beres.")]).await;
    for said in ["tombolnya lebih besar", "warnanya hijau"] {
        assert_eq!(ran.times_heard(0, said), 1, "{said}");
    }
    assert!(chat.waiting().await.is_empty(), "one answer for both");
}

#[sqlx::test(migrations = "../../migrations")]
async fn two_servers_never_take_the_same_message(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    for n in 0..20 {
        chat.says("budi", &format!("pesan {n}")).await;
    }
    let servers = (0..6).map(|_| {
        let (pool, session) = (pool.clone(), chat.session);
        tokio::spawn(async move {
            let mut conn = pool.acquire().await.unwrap();
            steer::take(&mut conn, session, None).await.unwrap().into_iter().map(|s| s.job_id).collect::<Vec<_>>()
        })
    });
    let mut taken = Vec::new();
    for server in servers.collect::<Vec<_>>() {
        taken.extend(server.await.unwrap());
    }
    assert_eq!((taken.len(), taken.iter().collect::<HashSet<_>>().len()), (20, 20));
}

#[sqlx::test(migrations = "../../migrations")]
async fn stop_leaves_waiting_messages_in_the_line(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let meanwhile = json!({ "meanwhile": [{ "who": "budi", "text": "tombolnya lebih besar" }], "stopped": true });
    let ran = chat.next_turn(vec![uses("work", meanwhile)]).await;
    assert_eq!(ran.steps.len(), 1);
    assert_eq!(chat.waiting().await, ["tombolnya lebih besar"]);
}

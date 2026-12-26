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
    fn thinks_on_every_step(&self) -> bool {
        false
    }
    async fn execute_tool(&self, _: &mut sqlx::pool::PoolConnection<sqlx::Postgres>, session_id: Uuid, _: Uuid, user_id: Uuid, _: &str, input: Value) -> Result<ToolOutcome, String> {
        for said in input["meanwhile"].as_array().into_iter().flatten() {
            let when = if said["when"] == "after" { Delivery::After } else { Delivery::Next };
            let mode = if said["mode"] == "plan" { Mode::Plan } else { Mode::Build };
            say(&self.pool, &self.chat, said["who"].as_str().unwrap(), said["text"].as_str().unwrap(), Sent { when, mode: Some(mode), ..Sent::default() }).await;
        }
        if input["writes"] == true {
            let mut conn = self.pool.acquire().await.unwrap();
            let project: Uuid = sqlx::query_scalar("SELECT chat_project($1)").bind(session_id).fetch_one(&mut *conn).await.unwrap();
            nomi_agent_coding::files::bump_files_version(&mut conn, project).await.unwrap();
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
    thought: Vec<bool>,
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
        Ran { steps: requests.iter().map(|r| r.messages.clone()).collect(), thought: requests.iter().map(|r| r.enable_reasoning).collect(), tools: requests[0].tools.clone() }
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
async fn koda_thinks_about_what_he_is_told_while_he_works(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let meanwhile = json!({ "meanwhile": [{ "who": "budi", "text": "tombolnya lebih besar" }] });
    let ran = chat.next_turn(vec![uses("work", json!({})), uses("work", meanwhile), uses("work", json!({})), reply("Sudah jadi.")]).await;
    assert_eq!(ran.thought, [true, false, true, false]);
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

fn paths_of(messages: &[LlmMessage]) -> Vec<String> {
    let calls = messages.iter().flat_map(|m| &m.content);
    calls.filter_map(|block| if let ContentBlock::ToolUse { input, .. } = block { input["path"].as_str().map(str::to_string) } else { None }).collect()
}

fn reads_in_order(messages: &[LlmMessage]) {
    assert_eq!(messages[0].role, LlmRole::User);
    for (before, after) in messages.iter().zip(&messages[1..]) {
        assert_ne!(before.role, after.role, "{before:?}\n{after:?}");
        let asked: HashSet<&str> = before.content.iter().filter_map(|b| if let ContentBlock::ToolUse { id, .. } = b { Some(id.as_str()) } else { None }).collect();
        let answered: HashSet<&str> = after.content.iter().filter_map(|b| if let ContentBlock::ToolResult { tool_use_id, .. } = b { Some(tool_use_id.as_str()) } else { None }).collect();
        assert_eq!(asked, answered);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_knows_what_he_wrote_yesterday(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    chat.next_turn(vec![uses("work", json!({ "path": "/kasir" })), uses("work", json!({ "path": "/laporan" })), reply("Sudah jadi.")]).await;
    chat.says("budi", "warnanya hijau").await;
    let ran = chat.next_turn(vec![reply("Beres.")]).await;
    let heard = &ran.steps[0];
    assert_eq!(paths_of(heard), ["/kasir", "/laporan"]);
    reads_in_order(heard);
    let place = |text: &str| heard.iter().position(|m| format!("{:?}", m.content).contains(text)).unwrap_or_else(|| panic!("{text}: {heard:?}"));
    assert!(place("Bikin web kasir") < place("/kasir") && place("/laporan") < place("Sudah jadi.") && place("Sudah jadi.") < place("warnanya hijau"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn what_he_heard_while_working_is_not_told_again(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let meanwhile = json!({ "meanwhile": [{ "who": "budi", "text": "tombolnya lebih besar" }] });
    chat.next_turn(vec![uses("work", meanwhile), uses("work", json!({ "path": "/kasir" })), reply("Sudah jadi.")]).await;
    chat.says("budi", "warnanya hijau").await;
    let ran = chat.next_turn(vec![reply("Beres.")]).await;
    assert_eq!(ran.times_heard(0, "tombolnya lebih besar"), 1);
    reads_in_order(&ran.steps[0]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn work_from_before_the_latest_messages_is_still_there(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    for n in 0..8 {
        chat.says("budi", &format!("permintaan {n}")).await;
        chat.next_turn(vec![uses("work", json!({ "path": format!("/halaman-{n}") })), reply("Beres.")]).await;
    }
    chat.says("budi", "warnanya hijau").await;
    let ran = chat.next_turn(vec![reply("Beres.")]).await;
    assert_eq!(paths_of(&ran.steps[0]), (0..8).map(|n| format!("/halaman-{n}")).collect::<Vec<_>>());
    assert_eq!(ran.times_heard(0, "permintaan 0"), 1);
    reads_in_order(&ran.steps[0]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_long_history_becomes_a_summary_and_keeps_the_last_ten_steps(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let long = |n: usize| uses("work", json!({ "path": format!("/halaman-{n}"), "content": "x".repeat(8_000) }));
    chat.next_turn((0..14).map(long).chain([reply("Sudah jadi.")]).collect()).await;
    let seat: Uuid = sqlx::query_scalar("SELECT builder_agent_session_id FROM projects WHERE session_id = $1").bind(chat.session).fetch_one(&pool).await.unwrap();
    let long_ones = nomi_agent_core::work_notes::grown_long(&pool, 5).await.unwrap();
    assert_eq!(long_ones.iter().map(|one| one.agent_session_id).collect::<Vec<_>>(), [seat]);

    let unusable = FakeLlmProvider::sequence(vec![reply("Tentu, ini ringkasannya!")]);
    assert!(!nomi_agent_core::work_notes::shorten(&pool, &unusable, &long_ones[0]).await.unwrap(), "an answer without the four parts is not kept");

    let note = "DECIDED: bayar tunai dan QRIS\nFILES: /halaman-0 kasir\nOPEN: none\nDISLIKES: warna ungu";
    let provider = FakeLlmProvider::sequence(vec![reply(note)]);
    assert!(nomi_agent_core::work_notes::shorten(&pool, &provider, &long_ones[0]).await.unwrap());
    let read = format!("{:?}", provider.received_requests.lock().unwrap()[0].messages);
    assert!(read.contains("Bikin web kasir") && read.contains("/halaman-3") && !read.contains("/halaman-4"), "{read}");
    assert!(nomi_agent_core::work_notes::grown_long(&pool, 5).await.unwrap().is_empty(), "nothing is left to shorten");

    chat.says("budi", "warnanya hijau").await;
    let ran = chat.next_turn(vec![reply("Beres.")]).await;
    assert_eq!(paths_of(&ran.steps[0]), (4..14).map(|n| format!("/halaman-{n}")).collect::<Vec<_>>());
    assert_eq!(ran.times_heard(0, "warna ungu"), 1);
    reads_in_order(&ran.steps[0]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn rena_plans_without_kodas_steps(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    chat.next_turn(vec![uses("work", json!({ "path": "/kasir" })), reply("Sudah jadi.")]).await;
    say(&pool, &chat.chat, "budi", "tambah stok bahan", Sent { mode: Some(Mode::Plan), ..Sent::default() }).await;
    let ran = chat.next_turn(vec![reply("Ini rencananya.")]).await;
    assert!(paths_of(&ran.steps[0]).is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_message_kept_for_after_is_the_last_thing_he_hears(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    let meanwhile = json!({ "path": "/kasir", "meanwhile": [{ "who": "budi", "text": "tambah halaman laporan", "when": "after" }] });
    chat.next_turn(vec![uses("work", meanwhile), reply("Sudah jadi.")]).await;
    let ran = chat.next_turn(vec![reply("Beres.")]).await;
    assert_eq!(ran.steps[0].last().unwrap().role, LlmRole::User);
    assert!(ran.heard_at(0).contains("tambah halaman laporan"), "{}", ran.heard_at(0));
    reads_in_order(&ran.steps[0]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn after_a_stop_he_still_knows_how_far_he_got(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    chat.next_turn(vec![uses("work", json!({ "path": "/kasir", "stopped": true }))]).await;
    chat.says("budi", "lanjutkan").await;
    let ran = chat.next_turn(vec![reply("Beres.")]).await;
    assert_eq!(paths_of(&ran.steps[0]), ["/kasir"]);
    assert!(ran.heard_at(0).contains("lanjutkan"), "{}", ran.heard_at(0));
    reads_in_order(&ran.steps[0]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_reply_knows_its_version(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    let writes = || uses("work", json!({ "writes": true }));
    chat.says("budi", "Bikin web kasir").await;
    chat.next_turn(vec![writes(), writes(), reply("Sudah jadi.")]).await;
    chat.says("budi", "jam berapa sekarang?").await;
    chat.next_turn(vec![reply("Jam sepuluh.")]).await;
    chat.says("budi", "tambah laporan").await;
    chat.next_turn(vec![writes(), reply("Laporan siap.")]).await;
    let made: Vec<(i64, Option<String>)> = sqlx::query_as(
        "SELECT v.version, m.content FROM project_versions v JOIN projects p ON p.id = v.project_id LEFT JOIN messages m ON m.id = v.message_id WHERE p.session_id = $1 ORDER BY v.version",
    )
    .bind(chat.session)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(made, [(1, Some("Sudah jadi.".to_string())), (2, Some("Laporan siap.".to_string()))]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_is_told_after_someone_goes_back(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("budi", "Bikin web kasir").await;
    chat.next_turn(vec![uses("work", json!({ "path": "/kasir" })), reply("Sudah jadi.")]).await;
    let went_back = json!([{
        "kind": "went_back", "name": "Budi", "version": 3, "restored_from": 1, "before": 2,
        "made_for": "Bikin web kasir", "database": ["nomi/migrations/0002_stok.sql"]
    }]);
    sqlx::query("INSERT INTO messages (session_id, content, content_blocks, is_notice) VALUES ($1, 'Budi kembali ke versi 1', $2, true)").bind(chat.session).bind(went_back).execute(&pool).await.unwrap();
    chat.says("budi", "warnanya hijau").await;
    let ran = chat.next_turn(vec![reply("Beres.")]).await;
    let heard = &ran.steps[0];
    reads_in_order(heard);
    assert_eq!(ran.times_heard(0, "Budi put the app back to version 1"), 1, "{heard:?}");
    assert_eq!(ran.times_heard(0, "nomi/migrations/0002_stok.sql"), 1);
    let whole = format!("{heard:?}");
    let place = |text: &str| whole.find(text).unwrap_or_else(|| panic!("{text}: {whole}"));
    assert!(place("Sudah jadi.") < place("Budi put the app back") && place("Budi put the app back") < place("warnanya hijau"));
}

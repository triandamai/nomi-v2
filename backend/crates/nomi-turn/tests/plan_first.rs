use std::sync::Arc;

use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_chitchat::ChitchatAgent;
use nomi_agent_coding::CodingAgent;
use nomi_agent_core::build::Mode;
use nomi_agent_core::{AgentRegistry, ToolCatalog};
use nomi_agent_planning::PlanningAgent;
use nomi_llm::{ContentBlock, LlmMessage, LlmResponse, StopReason};
use nomi_realtime::MqttPublisher;
use nomi_storage::ProjectStore;
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider, FakeLlmProvider};
use nomi_turn::ingest::{ingest_inbound_message_with, IngestResult, Sent};
use nomi_turn::queue::{claim_next, mark_completed, Lane};

const CHANGES: [&str; 6] = ["write_files", "apply_migrations", "run_command", "publish_project", "delegate_to_agent", "rename_project"];

fn uses(tool: &str, input: Value) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::ToolUse { id: format!("use-{}", Uuid::new_v4()), name: tool.into(), input, thought_signature: None }], stop_reason: StopReason::ToolUse, input_tokens: 1, output_tokens: 1 }
}

fn reply(text: &str) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::Text { text: text.to_string() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 }
}

fn plan() -> Value {
    json!({ "title": "Kasir Teduh", "parts": {
        "purpose": "Mencatat pesanan dan uang masuk tiap hari",
        "pages": [{ "name": "Menu" }, { "name": "Laporan", "detail": "Uang masuk per hari" }],
        "data": "Pesanan dan menu. Hanya kamu yang bisa melihat",
        "look": { "summary": "Hangat, cokelat", "colors": ["#6B4226"], "font": "Plus Jakarta Sans" },
        "not_included": ["Stok bahan"], "assumed": ["Bayar pakai tunai dan QRIS"], "technical": "SvelteKit"
    } })
}

fn card(recommended: bool) -> Value {
    json!({ "questions": [{ "question": "Bayar pakai apa?", "options": [{ "label": "Tunai + QRIS", "recommended": recommended }, { "label": "Tunai saja" }] }] })
}

struct Ran {
    system: String,
    tools: Vec<String>,
    steps: Vec<Vec<LlmMessage>>,
}

impl Ran {
    fn heard_at(&self, step: usize) -> String {
        format!("{:?}", self.steps[step].last().unwrap().content)
    }
}

struct Chat {
    pool: PgPool,
    chat: String,
    session: Uuid,
    project: Uuid,
    storage: ProjectStore,
}

impl Chat {
    async fn open(pool: &PgPool) -> Chat {
        let chat = format!("chat-{}", Uuid::new_v4());
        let first = ingest_inbound_message_with(pool, "web", "dm", &chat, "budi", "halo", None, Sent::default()).await.unwrap();
        for table in ["turn_jobs", "messages"] {
            sqlx::query(&format!("DELETE FROM {table} WHERE session_id = $1")).bind(first.session_id).execute(pool).await.unwrap();
        }
        let project = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, build_order) SELECT user_id, id, 'Proyek baru', 'build_first' FROM sessions WHERE id = $1 RETURNING id")
            .bind(first.session_id)
            .fetch_one(pool)
            .await
            .unwrap();
        let storage = ProjectStore::at(std::env::temp_dir().join(format!("nomi-plan-{}", Uuid::new_v4())));
        Chat { pool: pool.clone(), chat, session: first.session_id, project, storage }
    }

    async fn says(&self, text: &str, mode: Option<Mode>) -> IngestResult {
        ingest_inbound_message_with(&self.pool, "web", "dm", &self.chat, "budi", text, None, Sent { mode, ..Sent::default() }).await.unwrap()
    }

    async fn next_turn(&self, answers: Vec<LlmResponse>) -> Ran {
        let job = claim_next(&self.pool, Lane::Build).await.unwrap().expect("something is waiting");
        let user: Uuid = sqlx::query_scalar("SELECT user_id FROM channel_identities WHERE id = $1").bind(job.sender_channel_identity_id).fetch_one(&self.pool).await.unwrap();
        let catalog = Arc::new(ToolCatalog::from_tools(nomi_agent_coding::catalog_tools(self.storage.clone())));
        let registry = AgentRegistry::new(vec![Box::new(PlanningAgent::new()), Box::new(CodingAgent::new(self.storage.clone())), Box::new(ChitchatAgent)]).with_tool_catalog(catalog.clone());
        let provider = FakeLlmProvider::sequence(answers);
        let embedder = FakeEmbeddingProvider::success(dummy_embedding());
        let mqtt = MqttPublisher::connect("localhost", 1883, &format!("test-plan-{}", Uuid::new_v4()));
        nomi_turn::process_turn(&self.pool, &mqtt, None, &provider, &embedder, &registry, &catalog, job.id, self.session, job.sender_channel_identity_id, user, &job.text).await.unwrap();
        mark_completed(&self.pool, job.id, job.attempt).await.unwrap();
        let requests = provider.received_requests.lock().unwrap();
        Ran {
            system: requests[0].system.clone().unwrap_or_default(),
            tools: requests[0].tools.iter().map(|t| t.name.clone()).collect(),
            steps: requests.iter().map(|r| r.messages.clone()).collect(),
        }
    }

    async fn cards(&self, kind: &str) -> Vec<Value> {
        sqlx::query_scalar("SELECT content_blocks->0 FROM messages WHERE session_id = $1 AND content_blocks->0->>'kind' = $2 ORDER BY created_at").bind(self.session).bind(kind).fetch_all(&self.pool).await.unwrap()
    }

    async fn mode(&self) -> String {
        sqlx::query_scalar("SELECT chat_mode FROM projects WHERE id = $1").bind(self.project).fetch_one(&self.pool).await.unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn nothing_in_the_project_changes_in_plan_mode(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("Bikin web kasir", Some(Mode::Plan)).await;
    let write = json!({ "files": [{ "path": "src/a.ts", "content": "x" }] });
    let mut answers: Vec<LlmResponse> = CHANGES.iter().map(|tool| uses(tool, write.clone())).collect();
    answers.push(reply("Rencananya siap."));
    let ran = chat.next_turn(answers).await;
    for (step, tool) in CHANGES.iter().enumerate() {
        assert!(!ran.tools.contains(&tool.to_string()), "{tool} is offered");
        assert!(ran.heard_at(step + 1).contains("Plan mode is on"), "{tool}: {}", ran.heard_at(step + 1));
    }
    for tool in ["ask_user", "write_plan", "read_plan", "list_files", "read_file", "search_files"] {
        assert!(ran.tools.contains(&tool.to_string()), "{tool} is missing from {:?}", ran.tools);
    }
    let left: (i64, i64, i64, String) = sqlx::query_as(
        "SELECT files_version, (SELECT count(*) FROM project_files WHERE project_id = p.id), \
                (SELECT count(*) FROM messages WHERE session_id = p.session_id AND content_blocks->0->>'kind' = 'approval_request'), name FROM projects p WHERE id = $1",
    )
    .bind(chat.project)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(left, (0, 0, 0, "Proyek baru".to_string()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn she_reads_the_app_before_she_plans_a_change(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    nomi_agent_coding::files::save_file(&mut conn, &chat.storage, chat.project, "src/routes/+page.svelte", "<h1>Kopi Teduh</h1>").await.unwrap();
    drop(conn);
    chat.says("Tambah laporan", Some(Mode::Plan)).await;
    let ran = chat.next_turn(vec![uses("read_file", json!({ "path": "src/routes/+page.svelte" })), reply("Oke.")]).await;
    assert!(ran.heard_at(1).contains("Kopi Teduh"), "{}", ran.heard_at(1));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_plan_comes_on_one_page(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("Bikin web kasir", Some(Mode::Plan)).await;
    let only_text = json!({ "title": "Kasir", "content": "# Kasir" });
    let ran = chat.next_turn(vec![uses("write_plan", only_text), uses("write_plan", plan()), reply("Rencananya siap.")]).await;
    assert!(ran.heard_at(1).contains("parts"), "{}", ran.heard_at(1));
    let cards = chat.cards("plan").await;
    assert_eq!(cards.len(), 1);
    let parts = &cards[0]["parts"];
    assert_eq!((&cards[0]["title"], &cards[0]["version"]), (&json!("Kasir Teduh"), &json!(1)));
    assert_eq!(parts["pages"], json!([
        { "id": "p1", "name": "Menu", "detail": null, "status": "todo", "why": null },
        { "id": "p2", "name": "Laporan", "detail": "Uang masuk per hari", "status": "todo", "why": null }
    ]));
    let text: String = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 AND content_blocks->0->>'kind' = 'plan'").bind(chat.session).fetch_one(&pool).await.unwrap();
    assert!(text.contains("Kasir Teduh") && text.contains("- [ ] Laporan: Uang masuk per hari") && text.contains("Stok bahan"), "{text}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_version_keeps_the_pages_it_had(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("Bikin web kasir", Some(Mode::Plan)).await;
    chat.next_turn(vec![uses("write_plan", plan()), reply("Siap.")]).await;
    chat.says("Laporannya dulu, dan tambah halaman stok", Some(Mode::Plan)).await;
    let mut second = plan();
    second["parts"]["pages"] = json!([{ "name": "laporan", "detail": "Uang masuk per hari" }, { "name": "Stok" }, { "id": "p1", "name": "Menu dan harga" }]);
    let ran = chat.next_turn(vec![uses("write_plan", second), reply("Siap.")]).await;
    assert!(ran.system.contains("Kasir Teduh") && ran.system.contains("\"id\":\"p2\""), "she sees the plan as it stands");
    let cards = chat.cards("plan").await;
    assert_eq!(cards[1]["version"], 2);
    let ids: Vec<&str> = cards[1]["parts"]["pages"].as_array().unwrap().iter().map(|page| page["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["p2", "p3", "p1"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_second_round_of_questions_is_refused(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("Bikin web kasir", Some(Mode::Plan)).await;
    let four = json!({ "questions": vec![card(true)["questions"][0].clone(); 4] });
    let ran = chat.next_turn(vec![uses("ask_user", card(false)), uses("ask_user", four), uses("ask_user", card(true))]).await;
    assert!(ran.heard_at(1).contains("recommended") && ran.heard_at(2).contains("at most 3"));
    assert_eq!(chat.cards("questions").await.len(), 1);

    chat.says("Tunai + QRIS", Some(Mode::Plan)).await;
    let ran = chat.next_turn(vec![uses("ask_user", card(true)), uses("write_plan", plan()), reply("Siap.")]).await;
    assert!(ran.heard_at(1).contains("already asked"), "{}", ran.heard_at(1));
    assert_eq!((chat.cards("questions").await.len(), chat.cards("plan").await.len()), (1, 1));

    chat.says("Tambah halaman stok", Some(Mode::Plan)).await;
    chat.next_turn(vec![uses("ask_user", card(true))]).await;
    assert_eq!(chat.cards("questions").await.len(), 2, "a change after the plan may bring one new card");
}

#[sqlx::test(migrations = "../../migrations")]
async fn plain_words_turn_plan_mode_on(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("Bikin aplikasi rencana belajar buat anakku", None).await;
    assert_eq!(chat.mode().await, "build", "that is an app about plans");
    chat.next_turn(vec![reply("Sudah.")]).await;
    chat.says("Tambah pembayaran, tapi buat rencana dulu ya", Some(Mode::Build)).await;
    assert_eq!(chat.mode().await, "plan");
    let ran = chat.next_turn(vec![reply("Siap.")]).await;
    assert!(ran.system.contains("You are Rena"), "{}", &ran.system[..200]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn turning_plan_on_during_a_build_does_not_stop_it(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("Bikin web kasir", None).await;
    let job = claim_next(&pool, Lane::Build).await.unwrap().unwrap();
    chat.says("Nanti tambah laporan", Some(Mode::Plan)).await;
    let mut conn = pool.acquire().await.unwrap();
    let part = nomi_agent_core::plan_mode::part(&mut conn, chat.session, "coding", Some(job.id)).await;
    assert_eq!(part, nomi_agent_core::plan_mode::Part::Builder);
    assert!(nomi_agent_core::steer::take(&mut conn, chat.session, Some(job.id)).await.unwrap().is_empty(), "a plan waits for its own turn");
    let running: String = sqlx::query_scalar("SELECT status FROM turn_jobs WHERE id = $1").bind(job.id).fetch_one(&pool).await.unwrap();
    assert_eq!((running.as_str(), chat.mode().await.as_str()), ("processing", "plan"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_ticks_the_pages_and_says_why_he_left_one_out(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("Bikin web kasir", Some(Mode::Plan)).await;
    chat.next_turn(vec![uses("write_plan", plan()), reply("Siap.")]).await;
    chat.says("Bangun", Some(Mode::Build)).await;
    let working = json!({ "items": [{ "id": "1", "text": "Menu", "status": "in_progress", "page_id": "p1" }] });
    let unknown = json!({ "items": [{ "id": "1", "text": "Kasir", "status": "done", "page_id": "p9" }] });
    let silent = json!({ "items": [{ "id": "1", "text": "Menu", "status": "done", "page_id": "p1" }], "left_out": [{ "page_id": "p2", "why": " " }] });
    let done = json!({ "items": [{ "id": "1", "text": "Menu", "status": "done", "page_id": "p1" }], "left_out": [{ "page_id": "p2", "why": "Butuh data dulu" }] });
    let ran = chat.next_turn(vec![uses("update_todos", working), uses("update_todos", unknown), uses("update_todos", silent), uses("update_todos", done), reply("Sudah.")]).await;
    assert!(ran.system.contains("p1") && ran.system.contains("Laporan"), "his brief has the pages with their ids");
    assert!(ran.heard_at(2).contains("p9") && ran.heard_at(2).contains("p1"), "{}", ran.heard_at(2));
    assert!(ran.heard_at(3).contains("why"), "{}", ran.heard_at(3));
    let pages = &chat.cards("plan").await[0]["parts"]["pages"];
    assert_eq!((&pages[0]["status"], &pages[1]["status"], &pages[1]["why"]), (&json!("done"), &json!("left_out"), &json!("Butuh data dulu")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_page_in_his_list_says_where_it_is_in_the_app(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("Bikin web kasir", None).await;
    let listed = json!({ "items": [
        { "id": "1", "text": "Menu", "status": "done", "path": "/menu" },
        { "id": "2", "text": "Laporan", "status": "in_progress", "path": "laporan" },
        { "id": "3", "text": "Cek semuanya", "status": "pending" },
        { "id": "4", "text": "Bantuan", "status": "pending", "path": "https://example.com" },
    ] });
    chat.next_turn(vec![uses("update_todos", listed), reply("Sudah.")]).await;
    let items = &chat.cards("todo_list").await[0]["items"];
    assert_eq!([&items[0]["path"], &items[1]["path"]], [&json!("/menu"), &json!("/laporan")]);
    assert!(items[2].get("path").is_none() && items[3].get("path").is_none(), "{items}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn she_knows_what_koda_did(pool: PgPool) {
    let chat = Chat::open(&pool).await;
    chat.says("Bikin web kasir", None).await;
    let write = json!({ "files": [{ "path": "src/routes/laporan/+page.svelte", "content": "<h1>Laporan</h1>" }] });
    chat.next_turn(vec![uses("write_files", write), reply("Halaman laporan sudah jadi.")]).await;
    chat.says("Rencanakan stok", Some(Mode::Plan)).await;
    let ran = chat.next_turn(vec![reply("Siap.")]).await;
    assert!(ran.system.contains("src/routes/laporan/+page.svelte"), "{}", ran.system);
}

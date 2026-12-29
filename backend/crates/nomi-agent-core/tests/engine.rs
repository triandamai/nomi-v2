use std::borrow::Cow;

use sqlx::pool::PoolConnection;
use sqlx::{PgPool, Postgres};
use uuid::Uuid;

use nomi_llm::{ContentBlock, LlmRequest, LlmResponse, StopReason, StreamEvent, ToolDefinition};
use nomi_agent_core::{run_agent_turn, LoopOutcome, SubAgent, ToolOutcome, COMPLETE_TASK_TOOL_NAME};
use nomi_agent_core::AgentRegistry;
use nomi_agent_core::TurnError;

use nomi_test_support::{FakeEmbeddingProvider, FakeLlmProvider};

/// The engine's generic tools (records, reminders, background tasks, the web…) come from the
/// tool catalog, as they do in the server.
fn with_engine_tools(registry: AgentRegistry) -> AgentRegistry {
    registry.with_tool_catalog(std::sync::Arc::new(nomi_agent_core::ToolCatalog::from_tools(nomi_agent_core::engine::engine_catalog_tools())))
}


struct TestAgent;

#[async_trait::async_trait]
impl SubAgent for TestAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("test prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![
            ToolDefinition {
                name: "echo".to_string(),
                description: "Echoes back its input".to_string(),
                input_schema: serde_json::json!({"type": "object"}),
            },
            ToolDefinition {
                name: "say".to_string(),
                description: "Posts a recording, like speak".to_string(),
                input_schema: serde_json::json!({"type": "object"}),
            },
        ]
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        name: &str,
        input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        match name {
            "echo" if input.get("fail") == Some(&serde_json::json!(true)) => Err("echo failed".to_string()),
            "echo" => Ok(ToolOutcome::text(format!("echoed: {input}"))),
            "say" => {
                let text = input["text"].as_str().unwrap_or_default().to_string();
                Ok(ToolOutcome {
                    display_text: format!("Said it aloud: {text}"),
                    block: Some(nomi_agent_core::ContentBlock::Voice { url: "/voice/u/1.mp3".to_string(), text, voice: None }),
                    media: Vec::new(),
                })
            }
            other => Err(format!("unknown tool: {other}")),
        }
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("test agent")
    }
    fn is_default(&self) -> bool {
        true
    }
    fn supports_todos(&self) -> bool {
        true
    }
    fn supports_plans(&self) -> bool {
        true
    }
    fn keeps_plans_in_drafts(&self) -> bool {
        true
    }
}

struct PersonalityAwareTestAgent;

#[async_trait::async_trait]
impl SubAgent for PersonalityAwareTestAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("personality-aware-test")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("test prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        name: &str,
        _input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        Err(format!("unknown tool: {name}"))
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("personality-aware-test")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("test agent")
    }
    fn uses_personality(&self) -> bool {
        true
    }
    fn is_default(&self) -> bool {
        true
    }
}

struct ReminderAwareTestAgent;

#[async_trait::async_trait]
impl SubAgent for ReminderAwareTestAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("reminder-aware-test")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("test prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        name: &str,
        _input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        Err(format!("unknown tool: {name}"))
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("reminder-aware-test")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("test agent")
    }
    fn is_default(&self) -> bool {
        true
    }
    fn supports_reminders(&self) -> bool {
        true
    }
}

async fn seed_session(pool: &PgPool) -> Uuid {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', 'chat-1') RETURNING id")
        .bind(org_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn seed_agent_session(pool: &PgPool, session_id: Uuid) -> (Uuid, Uuid) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    let identity_id: Uuid = sqlx::query_scalar(
        "INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'telegram', 'u1') RETURNING id",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let agent_session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status) VALUES ($1, $2, 'test', 'active') RETURNING id",
    )
    .bind(session_id)
    .bind(identity_id)
    .fetch_one(pool)
    .await
    .unwrap();
    (user_id, agent_session_id)
}

fn text_response(text: &str, stop_reason: StopReason) -> LlmResponse {
    LlmResponse {
        content: vec![ContentBlock::Text { text: text.to_string() }],
        stop_reason,
        input_tokens: 1,
        output_tokens: 1,
    }
}

fn tool_use_response(id: &str, name: &str, input: serde_json::Value) -> LlmResponse {
    LlmResponse {
        content: vec![ContentBlock::ToolUse { id: id.to_string(), name: name.to_string(), input, thought_signature: None }],
        stop_reason: StopReason::ToolUse,
        input_tokens: 1,
        output_tokens: 1,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn end_turn_without_any_tool_use_returns_a_plain_reply(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![text_response("Hello!", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();

    assert_eq!(
        outcome,
        LoopOutcome::Reply { text: "Hello!".to_string(), memory_ids_used: vec![], input_tokens: 1, output_tokens: 1 }
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_tool_use_is_executed_and_its_result_fed_back(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // Permission-gated by default (Task 5) — allow `echo` so this test still exercises normal
    // tool execution rather than the approval pause.
    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'echo', 'allow')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "echo", serde_json::json!({"x": 1})),
        text_response("Done!", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();

    assert_eq!(
        outcome,
        LoopOutcome::Reply { text: "Done!".to_string(), memory_ids_used: vec![], input_tokens: 1, output_tokens: 1 }
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn complete_task_terminates_the_loop_with_a_completed_outcome(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![tool_use_response(
        COMPLETE_TASK_TOOL_NAME,
        COMPLETE_TASK_TOOL_NAME,
        serde_json::json!({"status": "completed", "summary": "All done"}),
    )]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();

    assert_eq!(
        outcome,
        LoopOutcome::Completed { status: "completed".to_string(), summary: "All done".to_string() }
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_answer_written_alongside_complete_task_is_the_reply(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // The answer arrives split across two text blocks, with complete_task in the same response.
    let provider = FakeLlmProvider::sequence(vec![LlmResponse {
        content: vec![
            ContentBlock::Text { text: "Here is the itinerary.\n\n".to_string() },
            ContentBlock::Text { text: "- 08:00 Arrive".to_string() },
            ContentBlock::ToolUse {
                id: "done".to_string(),
                name: COMPLETE_TASK_TOOL_NAME.to_string(),
                input: serde_json::json!({"status": "completed", "summary": "Itinerary sent"}),
                thought_signature: None,
            },
        ],
        stop_reason: StopReason::ToolUse,
        input_tokens: 1,
        output_tokens: 1,
    }]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();

    assert_eq!(
        outcome,
        LoopOutcome::Completed { status: "completed".to_string(), summary: "Here is the itinerary.\n\n- 08:00 Arrive".to_string() }
    );
}

async fn run_test_agent(pool: &PgPool, provider: &FakeLlmProvider) -> (Uuid, LoopOutcome) {
    let session_id = seed_session(pool).await;
    let (user_id, agent_session_id) = seed_agent_session(pool, session_id).await;
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool), None, None, provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100,
    )
    .await
    .unwrap();
    (session_id, outcome)
}

fn thinking_only() -> LlmResponse {
    LlmResponse {
        content: vec![ContentBlock::Thinking { text: "I'm a bit confused about the plan...".to_string(), signature: None }],
        stop_reason: StopReason::EndTurn,
        input_tokens: 1,
        output_tokens: 1,
    }
}

fn reply_of(outcome: &LoopOutcome) -> &str {
    match outcome {
        LoopOutcome::Reply { text, .. } => text,
        other => panic!("expected a reply, got {other:?}"),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_turn_that_only_thought_is_asked_once_for_the_answer(pool: PgPool) {
    let provider = FakeLlmProvider::sequence(vec![thinking_only(), text_response("Here's the answer.", StopReason::EndTurn)]);
    let (_, outcome) = run_test_agent(&pool, &provider).await;

    assert_eq!(reply_of(&outcome), "Here's the answer.");
    let requests = provider.received_requests.lock().unwrap();
    let last = requests[1].messages.last().unwrap();
    assert!(matches!(&last.content[0], ContentBlock::Text { text } if text.contains("Write your answer")), "{last:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_turn_never_ends_silent_even_when_the_model_only_thinks(pool: PgPool) {
    let provider = FakeLlmProvider::sequence(vec![thinking_only(), thinking_only()]);
    let (_, outcome) = run_test_agent(&pool, &provider).await;
    assert_eq!(reply_of(&outcome), nomi_agent_core::Locale::En.t("engine.no_answer"));
}

struct BusyAtFirst(std::sync::atomic::AtomicU32, FakeLlmProvider);

#[async_trait::async_trait]
impl nomi_llm::LlmProvider for BusyAtFirst {
    async fn complete_stream(&self, request: LlmRequest) -> Result<nomi_llm::LlmEventStream, nomi_llm::LlmError> {
        if self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) < 2 {
            return Err(nomi_llm::LlmError::ProviderError("gemini returned 503 Service Unavailable: busy".into()));
        }
        self.1.complete_stream(request).await
    }
}

type Problem = (Option<Uuid>, String, Option<String>, String, String);

async fn problems(pool: &PgPool, session_id: Uuid) -> Vec<Problem> {
    sqlx::query_as("SELECT turn_job_id, agent_type, model, kind, detail FROM turn_problems WHERE session_id = $1 ORDER BY id").bind(session_id).fetch_all(pool).await.unwrap()
}

async fn run_for_job(pool: &PgPool, provider: &dyn nomi_llm::LlmProvider) -> (Uuid, Uuid, LoopOutcome) {
    let session_id = seed_session(pool).await;
    let (user_id, agent_session_id) = seed_agent_session(pool, session_id).await;
    let job = Uuid::new_v4();
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::for_turn(pool, job), None, None, provider, &FakeEmbeddingProvider::success(vec![0.0; 1536]), &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100,
    )
    .await
    .unwrap();
    (session_id, job, outcome)
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_apology_for_no_answer_leaves_the_reason_behind(pool: PgPool) {
    let mut last = thinking_only();
    last.stop_reason = StopReason::Other("error".to_string());
    last.output_tokens = 321;
    let (session_id, job, _) = run_for_job(&pool, &FakeLlmProvider::sequence(vec![thinking_only(), last])).await;
    let found = problems(&pool, session_id).await;
    assert_eq!(found.len(), 1, "{found:?}");
    let (of, agent, _, kind, detail) = &found[0];
    assert_eq!((*of, agent.as_str(), kind.as_str()), (Some(job), TestAgent.agent_type().as_ref(), "no_answer"));
    assert!(detail.contains("error") && detail.contains("321") && detail.contains("only thinking"), "{detail}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_answer_leaves_no_problem_behind(pool: PgPool) {
    let (session_id, _, _) = run_for_job(&pool, &FakeLlmProvider::sequence(vec![text_response("Here you go.", StopReason::EndTurn)])).await;
    assert!(problems(&pool, session_id).await.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_model_that_was_busy_at_first_is_noted_once(pool: PgPool) {
    let provider = BusyAtFirst(Default::default(), FakeLlmProvider::sequence(vec![text_response("Here you go.", StopReason::EndTurn)]));
    let (session_id, _, outcome) = run_for_job(&pool, &provider).await;
    assert_eq!(reply_of(&outcome), "Here you go.");
    let found = problems(&pool, session_id).await;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].3, "retried");
    assert!(found[0].4.contains("2 failed") && found[0].4.contains("503"), "{}", found[0].4);
}

#[sqlx::test(migrations = "../../migrations")]
async fn running_out_of_room_leaves_the_reason_behind(pool: PgPool) {
    let cut = || text_response("", StopReason::MaxTokens);
    let (session_id, _, _) = run_for_job(&pool, &FakeLlmProvider::sequence(vec![cut(), cut(), cut(), cut()])).await;
    let found = problems(&pool, session_id).await;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].3, "cut_off");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_crew_answers_in_the_persons_language(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    sqlx::query("INSERT INTO user_preferences (user_id, language) VALUES ($1, 'id')").bind(user_id).execute(&pool).await.unwrap();
    let provider = FakeLlmProvider::sequence(vec![thinking_only(), thinking_only()]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100,
    )
    .await
    .unwrap();

    // The model is told to answer in Indonesian, and Nomi's own fallback reply is Indonesian too.
    let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
    assert!(system.contains("Indonesian (Bahasa Indonesia)"), "{system}");
    assert!(system.contains("polite, warm and calm"), "the crew is told the Indonesian tone: {system}");
    assert_eq!(reply_of(&outcome), "Maaf, aku belum berhasil menyusun jawabannya. Boleh ditanyakan sekali lagi?");
}

async fn answered_in(pool: &PgPool, app_language: Option<&str>, says: &[&str]) -> (String, String) {
    let session_id = seed_session(pool).await;
    let (user_id, agent_session_id) = seed_agent_session(pool, session_id).await;
    if let Some(language) = app_language {
        sqlx::query("INSERT INTO user_preferences (user_id, language) VALUES ($1, $2)").bind(user_id).bind(language).execute(pool).await.unwrap();
    }
    for (at, text) in says.iter().enumerate() {
        sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content, created_at) VALUES ($1, (SELECT id FROM channel_identities WHERE user_id = $2), $3, now() - make_interval(mins => $4))")
            .bind(session_id)
            .bind(user_id)
            .bind(text)
            .bind((says.len() - at) as i32)
            .execute(pool)
            .await
            .unwrap();
    }
    sqlx::query("INSERT INTO messages (session_id, content, agent_display_name) VALUES ($1, 'I will make the page for you and tell you when it is there.', 'Koda')").bind(session_id).execute(pool).await.unwrap();
    let provider = FakeLlmProvider::sequence(vec![thinking_only(), thinking_only()]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(pool), None, None, &provider, &FakeEmbeddingProvider::success(vec![0.0; 1536]), &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100,
    )
    .await
    .unwrap();
    let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
    (system, reply_of(&outcome).to_string())
}

const SORRY_IN_INDONESIAN: &str = "Maaf, aku belum berhasil menyusun jawabannya. Boleh ditanyakan sekali lagi?";

#[sqlx::test(migrations = "../../migrations")]
async fn agents_and_nomi_use_the_language_the_person_writes_in(pool: PgPool) {
    let (system, reply) = answered_in(&pool, None, &["Bikin web kasir buat warung kopi aku, ada menu, keranjang, sama laporan harian"]).await;
    assert!(system.contains("Indonesian (Bahasa Indonesia)"), "{system}");
    assert_eq!(reply, SORRY_IN_INDONESIAN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_button_or_a_short_yes_does_not_change_the_language(pool: PgPool) {
    let (_, reply) = answered_in(&pool, Some("en"), &["Bikin web kasir buat warung kopi aku", "Publish it", "ok"]).await;
    assert_eq!(reply, SORRY_IN_INDONESIAN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn someone_who_changes_language_is_followed(pool: PgPool) {
    let (system, _) = answered_in(&pool, Some("id"), &["Bikin web kasir buat warung kopi aku", "can you make the buttons on this page bigger"]).await;
    assert!(system.contains("You talk with this person in English"), "{system}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn agents_see_the_chats_running_summary(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    sqlx::query("UPDATE sessions SET summary = 'Planning a Bali trip in May.' WHERE id = $1").bind(session_id).execute(&pool).await.unwrap();
    let provider = FakeLlmProvider::sequence(vec![text_response("Sure!", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
    assert!(system.contains("Earlier in this chat (summary):\nPlanning a Bali trip in May."), "{system}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn agents_see_the_chats_files_even_after_they_scroll_out(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    // A file attached long ago, its message no longer among the latest: only the ledger knows it.
    let message_id: Uuid = sqlx::query_scalar("INSERT INTO messages (session_id, content, created_at) VALUES ($1, 'kategorikan', now() - interval '3 days') RETURNING id")
        .bind(session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let file_id: Uuid = sqlx::query_scalar(
        "INSERT INTO attachments (user_id, session_id, message_id, name, mime, kind, size_bytes, storage_key, status) \
         VALUES ($1, $2, $3, 'bca-sep-2026.pdf', 'application/pdf', 'pdf', 1000, 'k', 'ready') RETURNING id",
    )
    .bind(user_id)
    .bind(session_id)
    .bind(message_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO chat_file_notes (attachment_id, session_id, message_id, ask, outcome) VALUES ($1, $2, $3, 'Kategorikan pengeluaran', 'Total Rp 12.450.000')")
        .bind(file_id)
        .bind(session_id)
        .bind(message_id)
        .execute(&pool)
        .await
        .unwrap();
    let provider = FakeLlmProvider::sequence(vec![text_response("Sure!", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
    assert!(system.contains(nomi_agent_core::prompts::CHAT_FILES_HEADING), "{system}");
    assert!(system.contains("1. bca-sep-2026.pdf · pdf · attached") && system.contains(&format!("id {file_id}")), "{system}");
    assert!(system.contains("   Asked: Kategorikan pengeluaran\n   Result: Total Rp 12.450.000"), "{system}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn agents_see_the_chats_earlier_parts_and_can_read_one_again(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    sqlx::query("INSERT INTO messages (session_id, agent_display_name, content, created_at) VALUES ($1, 'Dana', 'Total pengeluaran Rp 12.450.000.', now() - interval '3 days')")
        .bind(session_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO chat_episodes (session_id, position, starts_at, ends_at, message_count, title, summary) \
         VALUES ($1, 1, now() - interval '4 days', now() - interval '2 days', 1, 'Kategori BCA September', 'Total Rp 12.450.000.')",
    )
    .bind(session_id)
    .execute(&pool)
    .await
    .unwrap();
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "read_chat_history", serde_json::json!({ "part": 1 })),
        text_response("Di bagian 1, total pengeluaran Rp 12.450.000.", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let requests = provider.received_requests.lock().unwrap();
    let system = requests[0].system.clone().unwrap();
    assert!(system.contains(nomi_agent_core::prompts::CHAT_EPISODES_HEADING), "{system}");
    assert!(system.contains("1 message — Kategori BCA September\nTotal Rp 12.450.000."), "{system}");
    assert!(requests[0].tools.iter().any(|t| t.name == "read_chat_history"), "offered while the chat has parts");
    let result = requests[1].messages.iter().flat_map(|m| m.content.iter()).find_map(|b| match b {
        ContentBlock::ToolResult { content, .. } => Some(content.clone()),
        _ => None,
    });
    assert!(result.as_deref().is_some_and(|r| r.starts_with("Part 1, characters 0 to ") && r.contains("Dana · ") && r.contains("Total pengeluaran Rp 12.450.000.")), "{result:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_chat_without_earlier_parts_is_not_offered_its_history(pool: PgPool) {
    let provider = FakeLlmProvider::sequence(vec![text_response("Hi!", StopReason::EndTurn)]);
    run_test_agent(&pool, &provider).await;
    let requests = provider.received_requests.lock().unwrap();
    assert!(!requests[0].tools.iter().any(|t| t.name == "read_chat_history"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn agents_see_what_the_person_did_lately_across_chats(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    sqlx::query("UPDATE users SET recent_activity = 'Today: Dana logged lunch, Rp 50k' WHERE id = $1").bind(user_id).execute(&pool).await.unwrap();
    let provider = FakeLlmProvider::sequence(vec![text_response("Sure!", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
    assert!(system.contains(&format!("{}\nToday: Dana logged lunch, Rp 50k", nomi_agent_core::prompts::RECENT_ACTIVITY_HEADING)), "{system}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn agents_dont_see_other_chats_when_searching_past_chats_is_off(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    sqlx::query("UPDATE users SET recent_activity = 'Today: Dana logged lunch, Rp 50k' WHERE id = $1").bind(user_id).execute(&pool).await.unwrap();
    let off = nomi_agent_core::memory_settings::MemorySettings { search_past_chats: false, ..Default::default() };
    nomi_agent_core::memory_settings::save(&pool, user_id, &off).await.unwrap();
    let provider = FakeLlmProvider::sequence(vec![text_response("Sure!", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
    assert!(!system.contains("Dana logged lunch"), "{system}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_plan_written_out_in_chat_is_saved_as_a_plan_draft(pool: PgPool) {
    let itinerary = "## Bogor day trip\n\n### Morning\n- 08:00 Arrive in Bogor\n- 08:30 Botanical Gardens\n- 11:00 Coffee nearby\n\n### Afternoon\n- 12:30 Lunch: Nasi Timbel\n- 14:00 Zoology Museum\n- 16:00 Market walk or a tea house\n\n### Evening\n- 18:00 Dinner on Suryakencana Street\n- 20:00 Head home";
    let provider = FakeLlmProvider::sequence(vec![text_response(itinerary, StopReason::EndTurn)]);
    let (session_id, outcome) = run_test_agent(&pool, &provider).await;

    assert_eq!(reply_of(&outcome), nomi_agent_core::Locale::En.t("engine.plan_draft"));
    let (title, kind): (String, String) = sqlx::query_as(
        "SELECT p.title, m.content_blocks->0->>'kind' FROM agent_plans p JOIN messages m ON m.session_id = p.session_id WHERE p.session_id = $1",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((title.as_str(), kind.as_str()), ("Bogor day trip", "plan"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_short_answer_stays_a_chat_reply(pool: PgPool) {
    let provider = FakeLlmProvider::sequence(vec![text_response("Bogor is about an hour from Jakarta by train.", StopReason::EndTurn)]);
    let (session_id, outcome) = run_test_agent(&pool, &provider).await;
    assert_eq!(reply_of(&outcome), "Bogor is about an hour from Jakarta by train.");
    let plans: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_plans WHERE session_id = $1").bind(session_id).fetch_one(&pool).await.unwrap();
    assert_eq!(plans, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn exceeding_the_turn_cap_returns_tool_loop_exceeded(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // Permission-gated by default (Task 5) — allow `echo` so this test still exercises the
    // tool-turn cap rather than the approval pause.
    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'echo', 'allow')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let responses: Vec<LlmResponse> =
        (0..41).map(|i| tool_use_response(&format!("t{i}"), "echo", serde_json::json!({"step": i}))).collect();
    let provider = FakeLlmProvider::sequence(responses);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let result = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await;

    assert!(matches!(result, Err(TurnError::ToolLoopExceeded)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_tool_call_is_logged_as_a_tool_called_event(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // Permission-gated by default (Task 5) — allow `echo` so this test still exercises normal
    // tool execution/logging rather than the approval pause.
    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'echo', 'allow')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "echo", serde_json::json!({"x": 1})),
        tool_use_response(
            COMPLETE_TASK_TOOL_NAME,
            COMPLETE_TASK_TOOL_NAME,
            serde_json::json!({"status": "completed", "summary": "done"}),
        ),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();

    let event_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM agent_events WHERE session_id = $1 AND agent_session_id = $2 AND event_type = 'ToolCalled'",
    )
    .bind(session_id)
    .bind(agent_session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(event_count, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_llm_request_asks_for_reasoning(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![text_response("Hello!", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();

    let requests = provider.received_requests.lock().unwrap();
    assert!(requests[0].enable_reasoning);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_thinking_block_is_posted_as_activity_even_for_an_agent_that_does_not_surface_activity(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // TestAgent doesn't override `surfaces_activity` (defaults to false) — reasoning must show
    // up regardless, unlike the tool-call "💭" commentary which stays gated behind that flag.
    let provider = FakeLlmProvider::sequence(vec![LlmResponse {
        content: vec![
            ContentBlock::Thinking { text: "working through it".to_string(), signature: None },
            ContentBlock::Text { text: "Hello!".to_string() },
        ],
        stop_reason: StopReason::EndTurn,
        input_tokens: 1,
        output_tokens: 1,
    }]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();

    let (content, blocks): (String, Option<serde_json::Value>) = sqlx::query_as(
        "SELECT content, content_blocks FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NULL",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(content, "🧠 working through it");
    // The chat renders this block as a collapsed "Thought process" on the agent's reply.
    assert_eq!(blocks, Some(serde_json::json!([{"kind": "reasoning", "text": "working through it"}])));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_stored_personality_is_folded_into_the_system_prompt_when_uses_personality_is_true(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    sqlx::query("INSERT INTO user_personality (user_id, description) VALUES ($1, $2)")
        .bind(user_id)
        .bind("Be sarcastic and blunt.")
        .execute(&pool)
        .await
        .unwrap();

    let provider = FakeLlmProvider::sequence(vec![text_response("Fine.", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(PersonalityAwareTestAgent)]);

    run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &PersonalityAwareTestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();

    let requests = provider.received_requests.lock().unwrap();
    let system = requests[0].system.as_ref().unwrap();
    assert!(system.contains("Adopt this personality in your replies: Be sarcastic and blunt."));
}

struct OwnModelFor {
    chat: FakeLlmProvider,
    agent: &'static str,
    own: std::sync::Arc<FakeLlmProvider>,
}

#[async_trait::async_trait]
impl nomi_llm::LlmProvider for OwnModelFor {
    async fn complete_stream(&self, request: nomi_llm::LlmRequest) -> Result<nomi_llm::LlmEventStream, nomi_llm::LlmError> {
        self.chat.complete_stream(request).await
    }

    async fn for_agent(&self, agent_type: &str) -> Option<std::sync::Arc<dyn nomi_llm::LlmProvider>> {
        (agent_type == self.agent).then(|| self.own.clone() as std::sync::Arc<dyn nomi_llm::LlmProvider>)
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_with_a_model_of_its_own_answers_with_it(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(PersonalityAwareTestAgent)]);

    for (agent, asked) in [("personality-aware-test", (0, 1)), ("someone-else", (1, 0))] {
        let reply = || text_response("Fine.", StopReason::EndTurn);
        let own = std::sync::Arc::new(FakeLlmProvider::success(reply()));
        let provider = OwnModelFor { chat: FakeLlmProvider::success(reply()), agent, own: own.clone() };
        run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &PersonalityAwareTestAgent, session_id, agent_session_id, user_id, vec![], 100)
            .await
            .unwrap();
        let count = |p: &FakeLlmProvider| p.received_requests.lock().unwrap().len();
        assert_eq!((count(&provider.chat), count(&own)), asked, "{agent}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_stored_personality_is_not_folded_in_for_an_agent_that_does_not_opt_in(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    sqlx::query("INSERT INTO user_personality (user_id, description) VALUES ($1, $2)")
        .bind(user_id)
        .bind("Be sarcastic and blunt.")
        .execute(&pool)
        .await
        .unwrap();

    let provider = FakeLlmProvider::sequence(vec![text_response("Fine.", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();

    let requests = provider.received_requests.lock().unwrap();
    let system = requests[0].system.as_ref().unwrap();
    assert!(system.starts_with("test prompt"));
    assert!(!system.contains("Be sarcastic and blunt."));
}

#[sqlx::test(migrations = "../../migrations")]
async fn show_is_available_to_every_agent_and_posts_a_view(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response(
            "t1",
            "show",
            serde_json::json!({"view": "list", "spec": {"title": "Guests", "items": [{"title": "Alice", "detail": "vegetarian"}]}}),
        ),
        text_response("Done!", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let (content, content_blocks): (String, Option<serde_json::Value>) = sqlx::query_as(
        "SELECT content, content_blocks FROM messages WHERE session_id = $1 AND content_blocks IS NOT NULL ORDER BY created_at DESC LIMIT 1",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let blocks = content_blocks.unwrap();
    assert_eq!(blocks[0]["kind"], "view");
    assert_eq!(blocks[0]["view"], "list");
    assert_eq!(blocks[0]["items"][0]["title"], "Alice");
    // The message's text is the view as text, for anything that reads text.
    assert_eq!(content, "Guests\n- Alice — vegetarian");
    // The model hears a short receipt, not the whole list back.
    let requests = provider.received_requests.lock().unwrap();
    let second = format!("{:?}", requests[1].messages);
    assert!(second.contains("Shown in the chat"), "{second}");
}

/// What an agent posted in this chat, oldest first: (text, the first block's kind).
async fn posted(pool: &PgPool, session_id: Uuid) -> Vec<(String, Option<String>)> {
    sqlx::query_as("SELECT content, content_blocks->0->>'kind' FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NULL ORDER BY created_at, id")
        .bind(session_id)
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_view_can_be_the_whole_reply(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // Shows the answer, then has nothing to add.
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "show", serde_json::json!({"view": "answer", "spec": {"label": "Spent this month", "value": 1250000, "format": "money"}})),
        text_response("", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    // The view is the reply: not asked to write one, no "couldn't answer" message.
    let messages = posted(&pool, session_id).await;
    assert_eq!(messages, vec![("Spent this month: 1250000".to_string(), Some("view".to_string()))]);
    let view_id: Uuid = sqlx::query_scalar("SELECT id FROM messages WHERE session_id = $1").bind(session_id).fetch_one(&pool).await.unwrap();
    assert!(matches!(outcome, LoopOutcome::Posted { message_id, ref text, .. } if message_id == view_id && text == "Spent this month: 1250000"), "{outcome:?}");
    assert_eq!(provider.received_requests.lock().unwrap().len(), 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn text_around_a_view_reads_in_order_before_and_after_it(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // A line introducing the view in the same response as the call, then a line after it.
    let mut intro_and_view = tool_use_response("t1", "show", serde_json::json!({"view": "list", "spec": {"items": [{"title": "Food"}, {"title": "Transport"}]}}));
    intro_and_view.content.insert(0, ContentBlock::Text { text: "Here's where it went:".to_string() });
    let provider = FakeLlmProvider::sequence(vec![intro_and_view, text_response("Food is most of it.", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    // The intro is an ordinary message (not a "💭" thought), then the view; the closing line is
    // the reply, which the turn posts after them.
    assert_eq!(
        posted(&pool, session_id).await,
        vec![("Here's where it went:".to_string(), None), ("- Food\n- Transport".to_string(), Some("view".to_string()))]
    );
    assert!(matches!(outcome, LoopOutcome::Reply { ref text, .. } if text == "Food is most of it."), "{outcome:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_reply_without_a_view_is_plain_text_as_before(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![text_response("Just a sentence.", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    assert!(posted(&pool, session_id).await.is_empty(), "nothing posted ahead of the reply");
    assert!(matches!(outcome, LoopOutcome::Reply { ref text, .. } if text == "Just a sentence."), "{outcome:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_view_that_does_not_fit_goes_back_to_the_agent_and_posts_nothing(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "show", serde_json::json!({"view": "chart", "spec": {"labels": ["Mon", "Tue"], "series": [{"name": "Steps", "values": [4000]}]}})),
        text_response("Done!", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let posted: i64 = sqlx::query_scalar("SELECT count(*) FROM messages WHERE session_id = $1 AND content_blocks IS NOT NULL")
        .bind(session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(posted, 0);
    let requests = provider.received_requests.lock().unwrap();
    let second = format!("{:?}", requests[1].messages);
    assert!(second.contains("1 values for 2 labels"), "{second}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_todos_upserts_the_same_message_instead_of_creating_a_new_one_each_time(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let todo_input = |status: &str| {
        serde_json::json!({"items": [{"id": "1", "text": "Write index.html", "status": status}]})
    };

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "update_todos", todo_input("pending")),
        text_response("ok", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let provider2 = FakeLlmProvider::sequence(vec![
        tool_use_response("t2", "update_todos", todo_input("done")),
        text_response("ok again", StopReason::EndTurn),
    ]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider2, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let todo_message_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM messages WHERE session_id = $1 AND content_blocks IS NOT NULL AND content_blocks @> '[{\"kind\": \"todo_list\"}]'",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(todo_message_count, 1, "the second update_todos call should update the same message, not create a second one");

    let status: String = sqlx::query_scalar(
        "SELECT content_blocks->0->'items'->0->>'status' FROM messages WHERE session_id = $1 AND content_blocks @> '[{\"kind\": \"todo_list\"}]'",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(status, "done");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_unmatched_tool_call_pauses_the_turn_and_never_executes(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![tool_use_response("t1", "echo", serde_json::json!({"x": 1}))]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let message_id = match outcome {
        LoopOutcome::AwaitingApproval { message_id } => message_id,
        other => panic!("expected AwaitingApproval, got {other:?}"),
    };

    let content_blocks: serde_json::Value = sqlx::query_scalar("SELECT content_blocks FROM messages WHERE id = $1")
        .bind(message_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(content_blocks[0]["kind"], "approval_request");
    assert_eq!(content_blocks[0]["status"], "pending");
    assert_eq!(content_blocks[0]["tool_name"], "echo");

    let state: serde_json::Value = sqlx::query_scalar("SELECT state FROM agent_sessions WHERE id = $1")
        .bind(agent_session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(state["paused_for_approval"], true);
    assert_eq!(state["pending_tool_use_id"], "t1");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_pause_with_no_agent_session_row_parks_the_state_in_a_row_of_its_own(pool: PgPool) {
    // The default agent and delegated turns pass the chat's session_id as a sentinel
    // agent_session_id with no agent_sessions row behind it. Pausing must still leave a paused
    // state the approval endpoint can find — otherwise every click on the card answers
    // "this action is no longer pending".
    let session_id = seed_session(&pool).await;
    let (user_id, live_agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![tool_use_response("t1", "echo", serde_json::json!({"x": 1}))]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, session_id, user_id, vec![], 100)
        .await
        .unwrap();
    let message_id = match outcome {
        LoopOutcome::AwaitingApproval { message_id } => message_id,
        other => panic!("expected AwaitingApproval, got {other:?}"),
    };

    let (id, status, agent_type, state): (Uuid, String, String, serde_json::Value) = sqlx::query_as(
        "SELECT id, status, agent_type, state FROM agent_sessions WHERE state->>'pending_approval_message_id' = $1 AND (state->>'paused_for_approval')::boolean = true",
    )
    .bind(message_id.to_string())
    .fetch_one(&pool)
    .await
    .expect("the paused state must be findable by its approval message id");
    assert_ne!(id, live_agent_session_id, "the chat's live agent session must not be hijacked");
    assert_eq!(status, "awaiting_approval");
    assert_eq!(agent_type, "test");
    assert_eq!(state["pending_tool_use_id"], "t1");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_allow_rule_lets_the_tool_execute_without_pausing(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'echo', 'allow')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "echo", serde_json::json!({"x": 1})),
        text_response("Done!", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    assert_eq!(outcome, LoopOutcome::Reply { text: "Done!".to_string(), memory_ids_used: vec![], input_tokens: 1, output_tokens: 1 });
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_deny_rule_blocks_the_tool_but_lets_the_turn_continue(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'echo', 'deny')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "echo", serde_json::json!({"x": 1})),
        text_response("Okay, I won't.", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    assert_eq!(outcome, LoopOutcome::Reply { text: "Okay, I won't.".to_string(), memory_ids_used: vec![], input_tokens: 1, output_tokens: 1 });

    let requests = provider.received_requests.lock().unwrap();
    let second_request_text = format!("{:?}", requests[1].messages);
    assert!(second_request_text.contains("The user denied this action."));
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_todos_takes_over_the_list_of_pages_nomi_kept(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let pages = serde_json::json!([{"kind": "todo_list", "items": [{"id": "page:/menu", "text": "Menu", "status": "in_progress", "path": "/menu"}]}]);
    sqlx::query("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, 'x', $2, 'Koda')").bind(session_id).bind(pages).execute(&pool).await.unwrap();

    let todos = serde_json::json!({"items": [{"id": "1", "text": "Bikin struk", "status": "pending"}]});
    let provider = FakeLlmProvider::sequence(vec![tool_use_response("t1", "update_todos", todos), text_response("ok", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100).await.unwrap();

    let lists: Vec<String> = sqlx::query_scalar("SELECT content_blocks->0->'items'->0->>'text' FROM messages WHERE session_id = $1 AND content_blocks @> '[{\"kind\": \"todo_list\"}]'").bind(session_id).fetch_all(&pool).await.unwrap();
    assert_eq!(lists, ["Bikin struk"], "one list, not two");
}

#[sqlx::test(migrations = "../../migrations")]
async fn show_and_update_todos_are_never_gated(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // No permission rules at all — if these were gated the same way `echo` is, this would pause.
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "show", serde_json::json!({"view": "answer", "spec": {"value": "Yes"}})),
        text_response("Done!", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    assert!(matches!(outcome, LoopOutcome::Reply { .. }));
}

#[sqlx::test(migrations = "../../migrations")]
async fn write_plan_is_only_available_to_agents_that_opt_in(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // PersonalityAwareTestAgent does not override supports_plans(), so it stays false —
    // calling write_plan should come back as an unrecognized tool, same as calling any tool an
    // agent never registered.
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "write_plan", serde_json::json!({"title": "x", "content": "y"})),
        text_response("ok", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(PersonalityAwareTestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &PersonalityAwareTestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    // The fake provider only queues 2 responses and PersonalityAwareTestAgent never actually
    // calls write_plan for real (the tool was never in its `tools` list, so a well-behaved LLM
    // wouldn't call it) — this test instead asserts no `write_plan` row appears in agent_plans
    // for an agent that never opted in, proving the tool registration itself is gated correctly.
    assert!(matches!(outcome, LoopOutcome::Reply { .. }));
    let plan_count: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_plans WHERE agent_session_id = $1")
        .bind(agent_session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(plan_count, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn write_plan_creates_a_new_version_each_call_and_posts_a_message_with_the_full_body(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "write_plan", serde_json::json!({"title": "Build the login page", "content": "1. Add form\n2. Wire auth"})),
        text_response("Wrote the plan.", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let (title, version, content, content_s3_key): (String, i32, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT title, version, content, content_s3_key FROM agent_plans WHERE agent_session_id = $1",
    )
    .bind(agent_session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(title, "Build the login page");
    assert_eq!(version, 1);
    assert_eq!(content.as_deref(), Some("1. Add form\n2. Wire auth"));
    assert!(content_s3_key.is_none(), "no S3 configured in this test, so content must be stored inline");

    let (message_content, content_blocks): (String, serde_json::Value) = sqlx::query_as(
        "SELECT content, content_blocks FROM messages WHERE session_id = $1 AND content_blocks @> '[{\"kind\": \"plan\"}]'",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(message_content.contains("Build the login page"));
    assert!(message_content.contains("1. Add form\n2. Wire auth"), "the posted message's plain-text content must carry the FULL plan body, so it stays in the LLM's own context on later turns");
    assert_eq!(content_blocks[0]["kind"], "plan");
    assert_eq!(content_blocks[0]["version"], 1);
    assert_eq!(content_blocks[0]["agent_session_id"], agent_session_id.to_string());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_second_write_plan_call_creates_version_two_not_a_second_version_one(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "write_plan", serde_json::json!({"title": "v1", "content": "first draft"})),
        text_response("ok", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let provider2 = FakeLlmProvider::sequence(vec![
        tool_use_response("t2", "write_plan", serde_json::json!({"title": "v2", "content": "revised"})),
        text_response("ok", StopReason::EndTurn),
    ]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider2, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let versions: Vec<i32> = sqlx::query_scalar("SELECT version FROM agent_plans WHERE agent_session_id = $1 ORDER BY version")
        .bind(agent_session_id)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(versions, vec![1, 2]);

    let plan_message_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM messages WHERE session_id = $1 AND content_blocks @> '[{\"kind\": \"plan\"}]'",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(plan_message_count, 2, "unlike update_todos, each write_plan call posts a NEW message — history, not an upsert");
}

#[sqlx::test(migrations = "../../migrations")]
async fn run_agent_turn_sets_phase_to_thinking_then_waiting_on_a_plain_reply(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![text_response("Hello!", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let (phase, detail): (String, Option<String>) =
        sqlx::query_as("SELECT current_phase, current_phase_detail FROM agent_sessions WHERE id = $1")
            .bind(agent_session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(phase, "waiting");
    assert!(detail.is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn resolve_tool_batch_sets_phase_to_calling_tool_with_the_tool_name_as_detail(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'echo', 'allow')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let tool_use_blocks =
        vec![ContentBlock::ToolUse { id: "t1".to_string(), name: "echo".to_string(), input: serde_json::json!({"x": 1}), thought_signature: None }];

    // Called directly (not via run_agent_turn) so the phase this write leaves behind isn't
    // immediately overwritten by the next loop iteration's "thinking" update.
    nomi_agent_core::resolve_tool_batch(
        &mut nomi_agent_core::Db::new(&pool), None, None, None, None, &registry, &TestAgent, session_id, agent_session_id, user_id, &tool_use_blocks, &[], &[],
    )
    .await
    .unwrap();

    let (phase, detail): (String, Option<String>) =
        sqlx::query_as("SELECT current_phase, current_phase_detail FROM agent_sessions WHERE id = $1")
            .bind(agent_session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(phase, "calling_tool");
    assert_eq!(detail.as_deref(), Some("echo"));
}

struct SaysHowItRecalls;

#[async_trait::async_trait]
impl SubAgent for SaysHowItRecalls {
    fn agent_type(&self) -> Cow<'static, str> {
        TestAgent.agent_type()
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        TestAgent.system_prompt()
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        TestAgent.tools()
    }
    async fn execute_tool(&self, _: &mut PoolConnection<Postgres>, _: Uuid, _: Uuid, _: Uuid, _: &str, _: serde_json::Value) -> Result<ToolOutcome, String> {
        Err("runs live only".to_string())
    }
    async fn execute_tool_live(&self, _: &mut PoolConnection<Postgres>, ctx: &nomi_agent_core::ToolContext<'_>, _: &str, _: serde_json::Value) -> Result<ToolOutcome, String> {
        Ok(ToolOutcome::text(ctx.embedder.map_or("by words", |embedder| embedder.model_id())))
    }
    fn intent_label(&self) -> Cow<'static, str> {
        TestAgent.intent_label()
    }
    fn intent_description(&self) -> Cow<'static, str> {
        TestAgent.intent_description()
    }
    fn is_default(&self) -> bool {
        true
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_tool_run_after_an_approval_can_still_recall_by_meaning(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(SaysHowItRecalls)]);
    let approved = [ContentBlock::ToolUse { id: "t1".to_string(), name: "echo".to_string(), input: serde_json::json!({}), thought_signature: None }];

    let outcome = nomi_agent_core::resolve_tool_batch(
        &mut nomi_agent_core::Db::new(&pool), None, None, None, Some(&embedding_provider), &registry, &SaysHowItRecalls, session_id, agent_session_id, user_id, &approved, &[], &[("t1".to_string(), true)],
    )
    .await
    .unwrap();

    let nomi_agent_core::ToolBatchOutcome::Resolved(results) = outcome else { panic!("the approved tool runs") };
    let said = serde_json::to_string(&results).unwrap();
    assert!(said.contains("fake-model"), "{said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn create_reminder_is_only_available_to_agents_that_opt_in(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "create_reminder", serde_json::json!({"run_at": "2026-09-21T11:00:00Z", "label": "x", "prompt": "y", "target_agent": "test"})),
        text_response("ok", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = with_engine_tools(AgentRegistry::new(vec![Box::new(PersonalityAwareTestAgent)]));

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &PersonalityAwareTestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    assert!(matches!(outcome, LoopOutcome::Reply { .. }));
    let job_count: i64 = sqlx::query_scalar("SELECT count(*) FROM scheduled_jobs WHERE session_id = $1")
        .bind(session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(job_count, 0, "PersonalityAwareTestAgent never opted into supports_reminders()");
}

#[sqlx::test(migrations = "../../migrations")]
async fn create_reminder_inserts_a_job_and_returns_a_confirmation(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "create_reminder", serde_json::json!({"run_at": "2026-09-21T11:00:00Z", "label": "take a bath", "prompt": "Remind the user to take a bath.", "target_agent": "reminder-aware-test"})),
        text_response("I'll remind you tomorrow at 11!", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = with_engine_tools(AgentRegistry::new(vec![Box::new(ReminderAwareTestAgent)]));

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &ReminderAwareTestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    assert_eq!(
        outcome,
        LoopOutcome::Reply { text: "I'll remind you tomorrow at 11!".to_string(), memory_ids_used: vec![], input_tokens: 1, output_tokens: 1 }
    );
    let label: String = sqlx::query_scalar("SELECT label FROM scheduled_jobs WHERE session_id = $1")
        .bind(session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(label, "take a bath");
}

#[sqlx::test(migrations = "../../migrations")]
async fn cancel_reminder_updates_status(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    let reminder_id: Uuid = sqlx::query_scalar(
        "INSERT INTO scheduled_jobs (session_id, user_id, created_by_agent_type, target_agent_type, label, prompt, run_at) \
         VALUES ($1, $2, 'reminder-aware-test', 'reminder-aware-test', 'x', 'y', now() + interval '1 day') RETURNING id",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "cancel_reminder", serde_json::json!({"reminder_id": reminder_id.to_string()})),
        text_response("Cancelled.", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = with_engine_tools(AgentRegistry::new(vec![Box::new(ReminderAwareTestAgent)]));

    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &ReminderAwareTestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let status: String = sqlx::query_scalar("SELECT status FROM scheduled_jobs WHERE id = $1")
        .bind(reminder_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "cancelled");
}

#[sqlx::test(migrations = "../../migrations")]
async fn system_prompt_carries_current_time_and_timezone_when_reminders_are_supported(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    sqlx::query("INSERT INTO user_preferences (user_id, timezone) VALUES ($1, 'America/New_York')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let provider = FakeLlmProvider::sequence(vec![text_response("ok", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(ReminderAwareTestAgent)]);

    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &ReminderAwareTestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let received = provider.received_requests.lock().unwrap();
    let sent_system_prompt = received[0].system.as_deref().unwrap_or_default();
    assert!(sent_system_prompt.contains("America/New_York"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_stop_requested_while_the_model_is_answering_ends_the_turn_without_a_reply(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    // The model "thinks" for 500ms; the stop lands 150ms in, mid-call.
    let provider = FakeLlmProvider::sequence(vec![text_response("Too late", StopReason::EndTurn)])
        .with_delay(std::time::Duration::from_millis(500));
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let stop_pool = pool.clone();
    let stopper = tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        sqlx::query("INSERT INTO agent_stop_requests (user_id, session_id) VALUES ($1, $2)")
            .bind(user_id)
            .bind(session_id)
            .execute(&stop_pool)
            .await
            .unwrap();
    });

    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100,
    )
    .await
    .unwrap();
    stopper.await.unwrap();

    assert_eq!(outcome, LoopOutcome::Cancelled);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_old_stop_or_one_for_another_agent_does_not_stop_a_new_turn(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    // Both requests predate the turn or target someone else, so neither applies.
    sqlx::query("INSERT INTO agent_stop_requests (user_id, session_id, requested_at) VALUES ($1, $2, now() - interval '1 minute')")
        .bind(user_id)
        .bind(session_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO agent_stop_requests (user_id, agent_type, requested_at) VALUES ($1, 'money', now() + interval '1 hour')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();
    // The supervisor exempting itself: a stop it asked for never stops its own turn.
    sqlx::query("INSERT INTO agent_stop_requests (user_id, exempt_agent_type, requested_at) VALUES ($1, 'test', now() + interval '1 hour')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let provider = FakeLlmProvider::sequence(vec![text_response("Hello!", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100,
    )
    .await
    .unwrap();

    assert!(matches!(outcome, LoopOutcome::Reply { .. }), "got {outcome:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_chats_thinking_level_reaches_the_model_request(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    for (level, enabled, effort) in [
        ("low", true, nomi_llm::ReasoningEffort::Low),
        ("medium", true, nomi_llm::ReasoningEffort::Medium),
        ("high", true, nomi_llm::ReasoningEffort::High),
        ("max", true, nomi_llm::ReasoningEffort::Max),
    ] {
        sqlx::query("UPDATE sessions SET thinking_level = $1 WHERE id = $2").bind(level).bind(session_id).execute(&pool).await.unwrap();
        let provider = FakeLlmProvider::sequence(vec![text_response("ok", StopReason::EndTurn)]);
        run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
            .await
            .unwrap();
        let request = provider.received_requests.lock().unwrap()[0].clone();
        assert_eq!(request.enable_reasoning, enabled, "{level}");
        if enabled {
            assert_eq!(request.reasoning_effort, effort, "{level}");
        }
    }
}

struct RecordsAgent(&'static str);

#[async_trait::async_trait]
impl SubAgent for RecordsAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed(self.0)
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("keeps records")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        name: &str,
        _input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        Err(format!("unknown tool: {name}"))
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed(self.0)
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("records")
    }
    fn is_default(&self) -> bool {
        true
    }
    fn uses_records(&self) -> bool {
        true
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_keeps_private_records_that_other_agents_cannot_touch(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);

    let scout = RecordsAgent("travel_scout");
    let registry = with_engine_tools(AgentRegistry::new(vec![Box::new(RecordsAgent("travel_scout"))]));
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "save_record", serde_json::json!({"collection": "Trips", "data": {"place": "Bali", "nights": 5}})),
        text_response("Saved", StopReason::EndTurn),
    ]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &scout, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();
    // Offered the tools, and never asked for approval to use its own storage.
    assert!(provider.received_requests.lock().unwrap()[0].tools.iter().any(|t| t.name == "list_records"));
    let (owner, collection, place): (String, String, String) =
        sqlx::query_as("SELECT agent_type, collection, data->>'place' FROM agent_records WHERE user_id = $1").bind(user_id).fetch_one(&pool).await.unwrap();
    assert_eq!((owner.as_str(), collection.as_str(), place.as_str()), ("travel_scout", "trips", "Bali"));
    let record_id: Uuid = sqlx::query_scalar("SELECT id FROM agent_records").fetch_one(&pool).await.unwrap();

    // Another agent can neither list nor delete it.
    let other = RecordsAgent("gift_finder");
    let registry = with_engine_tools(AgentRegistry::new(vec![Box::new(RecordsAgent("gift_finder"))]));
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t2", "list_records", serde_json::json!({"collection": "trips"})),
        tool_use_response("t3", "delete_record", serde_json::json!({"id": record_id.to_string()})),
        text_response("done", StopReason::EndTurn),
    ]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &other, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();
    let requests = provider.received_requests.lock().unwrap();
    let results = format!("{:?}", requests[2].messages);
    assert!(results.contains("No records in trips yet."), "{results}");
    assert!(results.contains("no record of yours with that id"), "{results}");
    let still_there: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_records").fetch_one(&pool).await.unwrap();
    assert_eq!(still_there, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn thinking_is_asked_to_stay_short_at_every_level(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    for (level, expect_style) in [("low", true), ("max", true)] {
        sqlx::query("UPDATE sessions SET thinking_level = $1 WHERE id = $2").bind(level).bind(session_id).execute(&pool).await.unwrap();
        let provider = FakeLlmProvider::sequence(vec![text_response("Fine.", StopReason::EndTurn)]);
        let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
        let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
        run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
            .await
            .unwrap();
        let requests = provider.received_requests.lock().unwrap();
        let system = requests[0].system.as_ref().unwrap();
        assert_eq!(system.contains(nomi_agent_core::engine::REASONING_STYLE), expect_style, "level {level}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_reply_cut_off_after_thinking_says_so_instead_of_coming_back_empty(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    // Cut off every time: after the retries it says so.
    let cut_off = LlmResponse {
        content: vec![ContentBlock::Thinking { text: "Plan the trip day by day.".to_string(), signature: None }],
        stop_reason: StopReason::MaxTokens,
        input_tokens: 1,
        output_tokens: 1,
    };
    let provider = FakeLlmProvider::sequence(vec![cut_off.clone(), cut_off.clone(), cut_off.clone(), cut_off]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    assert_eq!(
        outcome,
        LoopOutcome::Reply { text: nomi_agent_core::Locale::En.t("engine.cut_off"), memory_ids_used: vec![], input_tokens: 1, output_tokens: 1 }
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_tool_call_cut_off_by_the_output_limit_is_retried_in_smaller_steps(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let provider = FakeLlmProvider::sequence(vec![
        LlmResponse {
            content: vec![ContentBlock::ToolUse {
                id: "t1".to_string(),
                name: "complete_task".to_string(),
                input: serde_json::json!({ "summary": "half" }),
                thought_signature: None,
            }],
            stop_reason: StopReason::MaxTokens,
            input_tokens: 1,
            output_tokens: 1,
        },
        LlmResponse { content: vec![ContentBlock::Text { text: "Done in pieces.".to_string() }], stop_reason: StopReason::EndTurn, input_tokens: 2, output_tokens: 2 },
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    assert_eq!(outcome, LoopOutcome::Reply { text: "Done in pieces.".to_string(), memory_ids_used: vec![], input_tokens: 2, output_tokens: 2 });
    let requests = provider.received_requests.lock().unwrap();
    let retry = &requests[1].messages;
    // The cut-off call isn't replayed (it has no result); the agent is told to go smaller instead.
    assert!(!retry.iter().any(|m| m.content.iter().any(|b| matches!(b, ContentBlock::ToolUse { .. }))));
    assert!(matches!(&retry.last().unwrap().content[0], ContentBlock::Text { text } if text.contains("smaller steps")));
}

struct BreaksItsFirstCalls {
    broken: usize,
    then: FakeLlmProvider,
}

#[async_trait::async_trait]
impl nomi_llm::LlmProvider for BreaksItsFirstCalls {
    async fn complete_stream(&self, request: LlmRequest) -> Result<nomi_llm::LlmEventStream, nomi_llm::LlmError> {
        let stream = self.then.complete_stream(request).await?;
        if self.then.received_requests.lock().unwrap().len() > self.broken {
            return Ok(stream);
        }
        let block = nomi_llm::PartialBlock::ToolUse { id: "t1".to_string(), name: "complete_task".to_string(), thought_signature: None };
        Ok(Box::pin(futures_util::stream::iter([
            Ok(StreamEvent::ContentBlockStart { index: 0, block }),
            Ok(StreamEvent::ToolInputDelta { index: 0, partial_json: "{\"files\": [".to_string() }),
            Ok(StreamEvent::ContentBlockDone { index: 0 }),
            Ok(StreamEvent::Done { stop_reason: StopReason::ToolUse, input_tokens: 1, output_tokens: 1 }),
        ])))
    }
}

async fn run_with_broken_calls(pool: &PgPool, broken: usize) -> (Result<LoopOutcome, TurnError>, Vec<LlmRequest>) {
    let session_id = seed_session(pool).await;
    let (user_id, agent_session_id) = seed_agent_session(pool, session_id).await;
    let said = LlmResponse { content: vec![ContentBlock::Text { text: "Done.".to_string() }], stop_reason: StopReason::EndTurn, input_tokens: 2, output_tokens: 2 };
    let provider = BreaksItsFirstCalls { broken, then: FakeLlmProvider::success(said) };
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100).await;
    let asked = provider.then.received_requests.lock().unwrap().clone();
    (outcome, asked)
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_tool_call_that_arrives_broken_is_asked_for_again(pool: PgPool) {
    let (outcome, asked) = run_with_broken_calls(&pool, 1).await;

    assert_eq!(outcome.unwrap(), LoopOutcome::Reply { text: "Done.".to_string(), memory_ids_used: vec![], input_tokens: 2, output_tokens: 2 });
    assert_eq!(asked.len(), 2);
    assert!(matches!(&asked[1].messages.last().unwrap().content[0], ContentBlock::Text { text } if text == nomi_agent_core::prompts::BROKEN_CALL_RETRY));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_model_that_only_sends_broken_calls_ends_the_run_with_an_error(pool: PgPool) {
    let (outcome, asked) = run_with_broken_calls(&pool, 100).await;

    assert!(matches!(outcome, Err(TurnError::LlmCallFailed(nomi_llm::LlmError::BrokenToolCall(_)))), "{outcome:?}");
    assert_eq!(asked.len(), 4);
}

/// TestAgent, but with its own advice for continuing after a cut-off.
struct PiecesTestAgent;

const PIECES_HINT: &str = "split it up";

#[async_trait::async_trait]
impl SubAgent for PiecesTestAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("test prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        TestAgent.tools()
    }
    async fn execute_tool(
        &self,
        conn: &mut PoolConnection<Postgres>,
        session_id: Uuid,
        agent_session_id: Uuid,
        user_id: Uuid,
        name: &str,
        input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        TestAgent.execute_tool(conn, session_id, agent_session_id, user_id, name, input).await
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("test agent")
    }
    fn is_default(&self) -> bool {
        true
    }
    fn cut_off_hint(&self) -> &'static str {
        PIECES_HINT
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_cut_off_retry_gives_the_agent_its_own_advice(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let provider = FakeLlmProvider::sequence(vec![
        LlmResponse {
            content: vec![ContentBlock::ToolUse { id: "t1".to_string(), name: "complete_task".to_string(), input: serde_json::json!({ "summary": "half" }), thought_signature: None }],
            stop_reason: StopReason::MaxTokens,
            input_tokens: 1,
            output_tokens: 1,
        },
        LlmResponse { content: vec![ContentBlock::Text { text: "Done.".to_string() }], stop_reason: StopReason::EndTurn, input_tokens: 2, output_tokens: 2 },
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(PiecesTestAgent)]);

    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &PiecesTestAgent, session_id, agent_session_id, user_id, vec![], 100).await.unwrap();

    let requests = provider.received_requests.lock().unwrap();
    assert!(matches!(&requests[1].messages.last().unwrap().content[0], ContentBlock::Text { text } if text == PIECES_HINT));
}

#[test]
fn the_default_cut_off_advice_is_koda_s() {
    assert_eq!(TestAgent.cut_off_hint(), nomi_agent_core::prompts::CUT_OFF_RETRY);
    assert!(nomi_agent_core::prompts::CUT_OFF_RETRY.contains("smaller steps"));
}

/// TestAgent, but it remembers things about the person.
struct RememberingTestAgent;

#[async_trait::async_trait]
impl SubAgent for RememberingTestAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("test prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        TestAgent.tools()
    }
    async fn execute_tool(
        &self,
        conn: &mut PoolConnection<Postgres>,
        session_id: Uuid,
        agent_session_id: Uuid,
        user_id: Uuid,
        name: &str,
        input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        TestAgent.execute_tool(conn, session_id, agent_session_id, user_id, name, input).await
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("test agent")
    }
    fn is_default(&self) -> bool {
        true
    }
    fn uses_memory(&self) -> bool {
        true
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_reply_after_a_tool_call_still_learns_from_what_the_person_said(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'echo', 'allow')")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();
    let identity: Uuid = sqlx::query_scalar("SELECT id FROM channel_identities WHERE user_id = $1").bind(user_id).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, 'Remind me to call my sister Rina on Sunday')")
        .bind(session_id)
        .bind(identity)
        .execute(&pool)
        .await
        .unwrap();

    // The agent calls a tool before replying, so its last user turn is a tool result, not text.
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "echo", serde_json::json!({"x": 1})),
        text_response("Done, I'll remind you Sunday.", StopReason::EndTurn),
        text_response(r#"{"action":"add","kind":"person","text":"Sister Rina"}"#, StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.5; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(RememberingTestAgent)]);
    let history = vec![nomi_llm::LlmMessage {
        role: nomi_llm::LlmRole::User,
        content: vec![ContentBlock::Text { text: "Remind me to call my sister Rina on Sunday".to_string() }],
    }];

    run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &RememberingTestAgent, session_id, agent_session_id, user_id,
        history, 100,
    )
    .await
    .unwrap();

    learn_from_the_queue(&pool, &provider, &embedding_provider).await;
    let stored: Vec<String> = sqlx::query_scalar("SELECT content FROM memory_items WHERE user_id = $1").bind(user_id).fetch_all(&pool).await.unwrap();
    assert_eq!(stored, vec!["Sister Rina".to_string()]);
    let requests = provider.received_requests.lock().unwrap();
    let extraction = requests.last().unwrap();
    let ContentBlock::Text { text } = &extraction.messages[0].content[0] else { panic!("extraction prompt is text") };
    assert!(text.contains("Remind me to call my sister Rina on Sunday"), "{text}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_that_finishes_with_complete_task_still_learns_from_the_chat(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let identity: Uuid = sqlx::query_scalar("SELECT id FROM channel_identities WHERE user_id = $1").bind(user_id).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, 'Plan my week, I work night shifts as a nurse')")
        .bind(session_id)
        .bind(identity)
        .execute(&pool)
        .await
        .unwrap();

    // Specialists usually end a request by calling complete_task, whose summary is the reply.
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", COMPLETE_TASK_TOOL_NAME, serde_json::json!({"status": "completed", "summary": "Here's your week."})),
        text_response(r#"{"action":"add","kind":"routine","text":"Works night shifts as a nurse"}"#, StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.5; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(RememberingTestAgent)]);

    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &RememberingTestAgent, session_id, agent_session_id, user_id,
        vec![], 100,
    )
    .await
    .unwrap();

    assert!(matches!(outcome, LoopOutcome::Completed { .. }), "{outcome:?}");
    learn_from_the_queue(&pool, &provider, &embedding_provider).await;
    let stored: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT content, learned_by FROM memory_items WHERE user_id = $1").bind(user_id).fetch_all(&pool).await.unwrap();
    assert_eq!(stored, vec![("Works night shifts as a nurse".to_string(), Some("test".to_string()))], "the memory says who learned it");
}

#[sqlx::test(migrations = "../../migrations")]
async fn agents_that_remember_read_the_profile_unless_it_is_turned_off(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    nomi_agent_core::memory_settings::set_profile(&pool, user_id, "Nurse on night shifts. Sister Rina.").await.unwrap();
    let registry = AgentRegistry::new(vec![Box::new(RememberingTestAgent)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.5; 1536]);
    let heading = format!("{}\nNurse on night shifts. Sister Rina.", nomi_agent_core::prompts::MEMORY_PROFILE_HEADING);

    let provider = FakeLlmProvider::sequence(vec![text_response("Hi!", StopReason::EndTurn)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &RememberingTestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();
    let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
    assert!(system.contains(&heading), "{system}");

    // Learning off too: nothing is queued from this turn.
    sqlx::query("DELETE FROM memory_jobs").execute(&pool).await.unwrap();
    let off = nomi_agent_core::memory_settings::MemorySettings { keep_profile: false, learn_from_chats: false, ..Default::default() };
    nomi_agent_core::memory_settings::save(&pool, user_id, &off).await.unwrap();
    let provider = FakeLlmProvider::sequence(vec![text_response("Hi again!", StopReason::EndTurn)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &RememberingTestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();
    let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
    assert!(!system.contains(nomi_agent_core::prompts::MEMORY_PROFILE_HEADING), "{system}");
    let queued: i64 = sqlx::query_scalar("SELECT count(*) FROM memory_jobs").fetch_one(&pool).await.unwrap();
    assert_eq!(queued, 0);
}

/// What the memory worker does with the exchanges turns queue.
async fn learn_from_the_queue(pool: &PgPool, provider: &FakeLlmProvider, embedding_provider: &FakeEmbeddingProvider) {
    let jobs = nomi_agent_core::memory::take_learning_jobs(pool, 10).await.unwrap();
    assert_eq!(jobs.len(), 1, "the turn queued its exchange");
    nomi_agent_core::memory::run_learning_job(pool, provider, embedding_provider, &jobs[0]).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_reply_goes_out_without_waiting_on_memory(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    // Only the reply is scripted: a memory call during the turn would fail it for want of a response.
    let provider = FakeLlmProvider::sequence(vec![text_response("Sure!", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.5; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(RememberingTestAgent)]);
    let history = vec![nomi_llm::LlmMessage { role: nomi_llm::LlmRole::User, content: vec![ContentBlock::Text { text: "I'm vegetarian".to_string() }] }];

    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &RememberingTestAgent, session_id, agent_session_id, user_id,
        history, 100,
    )
    .await
    .unwrap();

    assert!(matches!(outcome, LoopOutcome::Reply { ref text, .. } if text == "Sure!"), "{outcome:?}");
    assert_eq!(provider.received_requests.lock().unwrap().len(), 1);
    let queued: i64 = sqlx::query_scalar("SELECT count(*) FROM memory_jobs WHERE user_id = $1").bind(user_id).fetch_one(&pool).await.unwrap();
    assert_eq!(queued, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn any_agent_can_rename_the_chat_when_asked(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", nomi_agent_core::engine::RENAME_CHAT_TOOL_NAME, serde_json::json!({"title": "Bali trip, March"})),
        text_response("Done, it's called Bali trip, March.", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100,
    )
    .await
    .unwrap();

    assert!(matches!(outcome, LoopOutcome::Reply { .. }), "{outcome:?}");
    let title: Option<String> = sqlx::query_scalar("SELECT title FROM sessions WHERE id = $1").bind(session_id).fetch_one(&pool).await.unwrap();
    assert_eq!(title.as_deref(), Some("Bali trip, March"));
    // Every agent is offered the tool, and it never waits for approval.
    let first_request = &provider.received_requests.lock().unwrap()[0];
    assert!(first_request.tools.iter().any(|t| t.name == nomi_agent_core::engine::RENAME_CHAT_TOOL_NAME));
}

/// An agent that may ask questions and read the chat's plan (like Rena and Koda).
struct AskingAgent;

#[async_trait::async_trait]
impl SubAgent for AskingAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("test prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        name: &str,
        _input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        Err(format!("unknown tool: {name}"))
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("test agent")
    }
    fn is_default(&self) -> bool {
        true
    }
    // asks_questions is on by default for every agent.
    fn reads_plans(&self) -> bool {
        true
    }
}

fn ask_user_call(id: &str, questions: serde_json::Value) -> LlmResponse {
    LlmResponse {
        content: vec![ContentBlock::ToolUse {
            id: id.to_string(),
            name: "ask_user".to_string(),
            input: serde_json::json!({"intro": "Before I plan it:", "questions": questions}),
            thought_signature: None,
        }],
        stop_reason: StopReason::ToolUse,
        input_tokens: 1,
        output_tokens: 1,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ask_user_posts_a_questions_card_and_waits_for_the_answer(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let provider = FakeLlmProvider::sequence(vec![ask_user_call(
        "q1",
        serde_json::json!([{"question": "Which look?", "options": [{"label": "Editorial", "detail": "serif, warm paper"}, {"label": "Bold graphic"}], "multiple": true}]),
    )]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(AskingAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &AskingAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let LoopOutcome::AwaitingAnswer { message_id, text } = outcome else { panic!("expected to wait for an answer, got {outcome:?}") };
    assert!(text.contains("Which look?") && text.contains("- Editorial: serif, warm paper"), "{text}");
    let blocks: serde_json::Value = sqlx::query_scalar("SELECT content_blocks FROM messages WHERE id = $1").bind(message_id).fetch_one(&pool).await.unwrap();
    assert_eq!(blocks[0]["kind"], "questions");
    assert_eq!(blocks[0]["questions"].as_array().unwrap().len(), 1);
    assert_eq!(blocks[0]["questions"][0]["multiple"], true);
    assert_eq!(blocks[0]["questions"][0]["options"][0]["detail"], "serif, warm paper");
    // Only one model call: the turn stops at the question.
    assert_eq!(provider.received_requests.lock().unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ask_user_takes_several_questions_in_one_card(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let question = |text: &str| serde_json::json!({"question": text, "options": [{"label": "A"}, {"label": "B"}]});
    // More than a card holds is refused once, with the limit; two go out together, numbered.
    let too_many: Vec<_> = (0..=nomi_agent_core::engine::MAX_QUESTIONS_PER_CARD).map(|i| question(&format!("Question {i}?"))).collect();
    let provider = FakeLlmProvider::sequence(vec![
        ask_user_call("q1", serde_json::Value::Array(too_many)),
        ask_user_call("q2", serde_json::json!([question("Just once, or repeating?"), question("What time?")])),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(AskingAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &AskingAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let LoopOutcome::AwaitingAnswer { text, .. } = outcome else { panic!("expected to wait for an answer, got {outcome:?}") };
    assert!(text.contains("1. Just once, or repeating?") && text.contains("2. What time?"), "{text}");
    let requests = provider.received_requests.lock().unwrap();
    assert_eq!(requests.len(), 2);
    let told = serde_json::to_string(&requests[1].messages).unwrap();
    assert!(told.contains("ask at most 5 questions in one card"), "{told}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn read_plan_gives_the_latest_plan_drafted_in_the_chat(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    for (version, content) in [(1, "Old plan"), (2, "Editorial look, pages: Menu, Location")] {
        sqlx::query("INSERT INTO agent_plans (session_id, agent_session_id, user_id, title, content, version, created_at) VALUES ($1, $2, $3, 'Cafe', $4, $5, now() - make_interval(mins => 10 - $5))")
            .bind(session_id)
            .bind(agent_session_id)
            .bind(user_id)
            .bind(content)
            .bind(version)
            .execute(&pool)
            .await
            .unwrap();
    }
    let provider = FakeLlmProvider::sequence(vec![
        LlmResponse {
            content: vec![ContentBlock::ToolUse { id: "p1".to_string(), name: "read_plan".to_string(), input: serde_json::json!({}), thought_signature: None }],
            stop_reason: StopReason::ToolUse,
            input_tokens: 1,
            output_tokens: 1,
        },
        LlmResponse { content: vec![ContentBlock::Text { text: "Building it.".to_string() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 },
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(AskingAgent)]);

    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &AskingAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let requests = provider.received_requests.lock().unwrap();
    let result = requests[1].messages.iter().flat_map(|m| &m.content).find_map(|b| match b {
        ContentBlock::ToolResult { content, .. } => Some(content.clone()),
        _ => None,
    });
    let result = result.expect("read_plan result");
    assert!(result.contains("version 2") && result.contains("Editorial look"), "{result}");
}

async fn allow_say(pool: &PgPool, user_id: Uuid) {
    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'say', 'allow')")
        .bind(user_id)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_recording_with_nothing_written_after_it_is_the_whole_reply(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    allow_say(&pool, user_id).await;

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "say", serde_json::json!({"text": "Good morning!"})),
        text_response("", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    let voice_message: Uuid = sqlx::query_scalar("SELECT id FROM messages WHERE session_id = $1 AND content_blocks->0->>'kind' = 'voice'")
        .bind(session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        outcome,
        LoopOutcome::Posted { message_id: voice_message, text: "Good morning!".to_string(), memory_ids_used: vec![], input_tokens: 1, output_tokens: 1 }
    );
    assert_eq!(provider.received_requests.lock().unwrap().len(), 2, "no nudge to write an answer as well");
}

#[sqlx::test(migrations = "../../migrations")]
async fn text_written_after_a_recording_is_still_the_reply(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    allow_say(&pool, user_id).await;

    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "say", serde_json::json!({"text": "The recipe is below."})),
        text_response("https://example.com/recipe", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    assert!(matches!(outcome, LoopOutcome::Reply { ref text, .. } if text == "https://example.com/recipe"), "{outcome:?}");
}

/// An agent with extra instructions for one kind of request only (Rena's app-building playbook).
struct DomainAgent;

#[async_trait::async_trait]
impl SubAgent for DomainAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("domain")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("You plan things.")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }
    async fn execute_tool(&self, _: &mut PoolConnection<Postgres>, _: Uuid, _: Uuid, _: Uuid, _: &str, _: serde_json::Value) -> Result<ToolOutcome, String> {
        Err("no tools".to_string())
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("domain")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("plans")
    }
    fn is_default(&self) -> bool {
        true
    }
    async fn domain_context(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _s3: Option<&nomi_storage::S3Config>,
        _session_id: Uuid,
        _user_id: Uuid,
        messages: &[nomi_llm::LlmMessage],
    ) -> Option<String> {
        let asks_to_build = messages.iter().flat_map(|m| m.content.iter()).any(|b| matches!(b, ContentBlock::Text { text } if text.contains("build")));
        asks_to_build.then(|| "APP PLAYBOOK".to_string())
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_domain_context_reaches_the_prompt_only_when_the_agent_says_it_applies(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let registry = AgentRegistry::new(vec![Box::new(DomainAgent)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let user = |text: &str| vec![nomi_llm::LlmMessage { role: nomi_llm::LlmRole::User, content: vec![ContentBlock::Text { text: text.to_string() }] }];

    for (text, expect) in [("plan my trip to Bali", false), ("build me an app", true)] {
        let provider = FakeLlmProvider::sequence(vec![text_response("ok", StopReason::EndTurn)]);
        run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &DomainAgent, session_id, agent_session_id, user_id, user(text), 100).await.unwrap();
        let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
        assert_eq!(system.contains("APP PLAYBOOK"), expect, "{text}");
        assert!(system.starts_with("You plan things."), "the agent's own prompt comes first");
    }
}

/// Runs a check that keeps failing, like Koda's run_command (exit code in the output, not an error).
struct StubbornAgent {
    outputs: std::sync::Mutex<Vec<&'static str>>,
}

#[async_trait::async_trait]
impl SubAgent for StubbornAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("stubborn")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("test prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![ToolDefinition { name: "check".to_string(), description: "Runs the checks".to_string(), input_schema: serde_json::json!({"type": "object"}) }]
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        _name: &str,
        _input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        let mut outputs = self.outputs.lock().unwrap();
        let output = if outputs.len() > 1 { outputs.remove(0) } else { outputs[0] };
        Ok(ToolOutcome::text(output.to_string()))
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("stubborn")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("test agent")
    }
    fn is_default(&self) -> bool {
        true
    }
    fn max_tool_turns(&self) -> u32 {
        20
    }
    fn tool_needs_approval(&self, _tool_name: &str) -> bool {
        false
    }
    fn repeated_failure_limit(&self) -> Option<u32> {
        Some(3)
    }
    fn tool_output_is_failure(&self, _tool_name: &str, output: &str) -> bool {
        output.starts_with("exit code 1")
    }
}

fn stubborn(outputs: Vec<&'static str>) -> StubbornAgent {
    StubbornAgent { outputs: std::sync::Mutex::new(outputs) }
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_same_failure_three_times_stops_the_run_instead_of_going_around(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let agent = stubborn(vec!["exit code 1\nsrc/app.ts:3 Type error"]);
    let provider = FakeLlmProvider::sequence((0..10).map(|i| tool_use_response(&format!("t{i}"), "check", serde_json::json!({}))).collect());
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(stubborn(vec![""]))]);

    let result = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &agent, session_id, agent_session_id, user_id, vec![], 100).await;

    match result {
        Err(TurnError::RepeatedFailure { tool, attempts, output }) => {
            assert_eq!((tool.as_str(), attempts), ("check", 3));
            assert!(output.contains("src/app.ts:3 Type error"));
        }
        other => panic!("expected the run to stop on the repeated failure, got {other:?}"),
    }
    assert_eq!(provider.received_requests.lock().unwrap().len(), 3, "no fourth try");
    let message = TurnError::RepeatedFailure { tool: "check".to_string(), attempts: 3, output: "boom".to_string() }.user_message();
    assert!(message.contains("3 times") && message.contains("boom"), "{message}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn failures_that_change_or_pass_are_progress_not_a_loop(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    // A different error each time, and the same passing output: never stuck.
    let agent = stubborn(vec!["exit code 1\nerror A", "exit code 1\nerror B", "exit code 0\nok", "exit code 0\nok", "exit code 0\nok", "exit code 1\nerror C"]);
    let mut responses: Vec<LlmResponse> = (0..6).map(|i| tool_use_response(&format!("t{i}"), "check", serde_json::json!({}))).collect();
    responses.push(text_response("done", StopReason::EndTurn));
    let provider = FakeLlmProvider::sequence(responses);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(stubborn(vec![""]))]);

    let result = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &agent, session_id, agent_session_id, user_id, vec![], 100).await;
    assert!(matches!(result, Ok(LoopOutcome::Reply { .. })), "{result:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn agents_that_dont_opt_in_keep_going_as_before(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    // TestAgent has no `nope` tool: the same error every time, and no repeated-failure limit.
    let mut responses: Vec<LlmResponse> = (0..4).map(|i| tool_use_response(&format!("t{i}"), "nope", serde_json::json!({}))).collect();
    responses.push(text_response("gave up", StopReason::EndTurn));
    let provider = FakeLlmProvider::sequence(responses);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'nope', 'allow')").bind(user_id).execute(&pool).await.unwrap();

    let result = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100).await;
    assert!(matches!(result, Ok(LoopOutcome::Reply { .. })), "{result:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_delegated_run_keeps_one_todo_list_of_its_own(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, _) = seed_agent_session(&pool, session_id).await;
    let todo_input = |status: &str| serde_json::json!({"items": [{"id": "1", "text": "Write the home page", "status": status}]});
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let todo_lists = |pool: PgPool| async move {
        sqlx::query_scalar::<_, String>(
            "SELECT content_blocks->0->'items'->0->>'status' FROM messages WHERE session_id = $1 AND content_blocks @> '[{\"kind\": \"todo_list\"}]' ORDER BY created_at",
        )
        .bind(session_id)
        .fetch_all(&pool)
        .await
        .unwrap()
    };

    // Delegated runs use the chat's own id as their agent session (there's no agent_sessions row).
    let provider = FakeLlmProvider::sequence(vec![
        tool_use_response("t1", "update_todos", todo_input("in_progress")),
        tool_use_response("t2", "update_todos", todo_input("done")),
        text_response("built", StopReason::EndTurn),
    ]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, session_id, user_id, vec![], 100).await.unwrap();
    let requests = format!("{:?}", provider.received_requests.lock().unwrap()[2].messages);
    assert!(!requests.contains("no rows"), "update_todos worked: {requests}");
    assert_eq!(todo_lists(pool.clone()).await, vec!["done"], "one list, updated in place");

    // The next build starts a list of its own.
    let provider = FakeLlmProvider::sequence(vec![tool_use_response("t3", "update_todos", todo_input("pending")), text_response("again", StopReason::EndTurn)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, session_id, user_id, vec![], 100).await.unwrap();
    assert_eq!(todo_lists(pool.clone()).await, vec!["done", "pending"]);
}

/// A second crew member for the crew-talk tests.
struct HelperAgent;

#[async_trait::async_trait]
impl SubAgent for HelperAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("helper")
    }
    fn display_name(&self) -> Cow<'static, str> {
        Cow::Borrowed("Helper")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("helper prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        name: &str,
        _input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        Err(format!("unknown tool: {name}"))
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("helper")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("helper agent")
    }
}

fn tool_call(id: &str, name: &str, input: serde_json::Value) -> LlmResponse {
    LlmResponse {
        content: vec![ContentBlock::ToolUse { id: id.to_string(), name: name.to_string(), input, thought_signature: None }],
        stop_reason: StopReason::ToolUse,
        input_tokens: 1,
        output_tokens: 1,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_asks_another_crew_member_and_both_show_in_the_chat(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let provider = FakeLlmProvider::sequence(vec![
        tool_call("a1", "ask_agent", serde_json::json!({"agent": "helper", "question": "Did they pick dark mode?"})),
        // The helper's answer, a one-off call of its own.
        text_response("Yes, they asked for dark mode earlier.", StopReason::EndTurn),
        text_response("Going with dark mode.", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent), Box::new(HelperAgent)]);
    let messages = vec![nomi_llm::LlmMessage { role: nomi_llm::LlmRole::User, content: vec![ContentBlock::Text { text: "Make it dark, please".to_string() }] }];

    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, messages, 100)
        .await
        .unwrap();
    assert!(matches!(outcome, LoopOutcome::Reply { .. }), "{outcome:?}");

    let requests = provider.received_requests.lock().unwrap();
    assert!(requests[0].tools.iter().any(|t| t.name == "ask_agent" && t.input_schema.to_string().contains("helper")));
    // The helper answers as itself, from the chat, with no tools.
    assert!(requests[1].system.as_deref().unwrap().starts_with("helper prompt"));
    assert!(requests[1].tools.is_empty());
    let asked = serde_json::to_string(&requests[1].messages).unwrap();
    assert!(asked.contains("Make it dark, please") && asked.contains("Did they pick dark mode?"), "{asked}");
    // The asker gets the answer back.
    let result = serde_json::to_string(&requests[2].messages).unwrap();
    assert!(result.contains("Helper says: Yes, they asked for dark mode earlier."), "{result}");
    drop(requests);

    let posted: Vec<(String, String)> =
        sqlx::query_as("SELECT agent_display_name, content FROM messages WHERE session_id = $1 ORDER BY created_at")
            .bind(session_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(posted.iter().any(|(who, text)| who == "Helper" && text.contains("dark mode earlier")), "{posted:?}");
    assert!(posted.iter().any(|(_, text)| text == "Helper, Did they pick dark mode?"), "{posted:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn crew_notes_reach_every_agent_in_the_chat(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent), Box::new(HelperAgent)]);
    let provider = FakeLlmProvider::sequence(vec![
        tool_call("n1", "post_crew_note", serde_json::json!({"note": "Budget is 5 million rupiah"})),
        text_response("Noted.", StopReason::EndTurn),
    ]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();

    // The helper's next turn in this chat reads it.
    let provider = FakeLlmProvider::sequence(vec![text_response("Within budget.", StopReason::EndTurn)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &HelperAgent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();
    let system = provider.received_requests.lock().unwrap()[0].system.clone().unwrap();
    assert!(system.contains("Crew notes in this chat") && system.contains("- Test: Budget is 5 million rupiah"), "{system}");
}

/// An agent whose tools depend on the chat it's in: it has `project_tool` only when the chat's
/// session id is the one it was given.
struct ChatToolsAgent(Uuid);

#[async_trait::async_trait]
impl SubAgent for ChatToolsAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("builder")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("builds")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }
    async fn chat_tools(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        session_id: Uuid,
        _user_id: Uuid,
        _messages: &[nomi_llm::LlmMessage],
    ) -> Vec<ToolDefinition> {
        if session_id != self.0 {
            return vec![];
        }
        vec![ToolDefinition { name: "project_tool".into(), description: "only here".into(), input_schema: serde_json::json!({"type": "object"}) }]
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        name: &str,
        _input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        Err(format!("unknown tool: {name}"))
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("builder")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("builds")
    }
    fn is_default(&self) -> bool {
        true
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_gets_the_tools_its_chat_calls_for_and_only_there(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let offered = |agent: ChatToolsAgent| {
        let pool = pool.clone();
        let embedding_provider = &embedding_provider;
        async move {
            let registry = AgentRegistry::new(vec![Box::new(ChatToolsAgent(agent.0))]);
            let provider = FakeLlmProvider::sequence(vec![text_response("Done", StopReason::EndTurn)]);
            run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, embedding_provider, &registry, &agent, session_id, agent_session_id, user_id, vec![], 100)
                .await
                .unwrap();
            let requests = provider.received_requests.lock().unwrap();
            requests[0].tools.iter().any(|t| t.name == "project_tool")
        }
    };
    assert!(offered(ChatToolsAgent(session_id)).await);
    assert!(!offered(ChatToolsAgent(Uuid::new_v4())).await);
}

/// An agent with one tool that needs a project, recording what it was called with.
struct ProjectToolAgent(std::sync::Arc<std::sync::Mutex<Vec<serde_json::Value>>>);

#[async_trait::async_trait]
impl SubAgent for ProjectToolAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn display_name(&self) -> Cow<'static, str> {
        Cow::Borrowed("Test")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("test prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![ToolDefinition {
            name: "publish_it".to_string(),
            description: "Publish".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {"project_id": {"type": "string", "description": "The project's id."}},
                "required": ["project_id"]
            }),
        }]
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        _name: &str,
        input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        self.0.lock().unwrap().push(input);
        Ok(ToolOutcome::text("Publishing started.".to_string()))
    }
    fn tool_needs_approval(&self, _name: &str) -> bool {
        false
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("test agent")
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn in_a_projects_chat_the_crew_never_needs_its_id(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;
    let project_id: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name) VALUES ($1, $2, 'Shop') RETURNING id")
        .bind(user_id)
        .bind(session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let agent = ProjectToolAgent(calls.clone());
    let provider = FakeLlmProvider::sequence(vec![
        tool_call("p1", "publish_it", serde_json::json!({})),
        tool_call("p2", "publish_it", serde_json::json!({"project_id": "shop"})),
        text_response("It's publishing.", StopReason::EndTurn),
    ]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let outcome = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &agent, session_id, agent_session_id, user_id, vec![], 100)
        .await
        .unwrap();
    assert!(matches!(outcome, LoopOutcome::Reply { .. }), "{outcome:?}");

    // The tool no longer requires the id, and the prompt names the project.
    let requests = provider.received_requests.lock().unwrap();
    let publish = requests[0].tools.iter().find(|t| t.name == "publish_it").unwrap();
    assert_eq!(publish.input_schema["required"], serde_json::json!([]));
    let system = requests[0].system.clone().unwrap();
    assert!(system.contains(&format!("project \"Shop\" (id {project_id})")) && system.contains("Never ask the person for a project id"), "{system}");
    drop(requests);
    // Left out or made up, the id is this chat's project.
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|input| input["project_id"] == project_id.to_string()), "{calls:?}");
}

async fn run_with_echo(pool: &PgPool, responses: Vec<LlmResponse>) -> (FakeLlmProvider, Result<LoopOutcome, TurnError>) {
    let session_id = seed_session(pool).await;
    let (user_id, agent_session_id) = seed_agent_session(pool, session_id).await;
    sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, 'echo', 'allow')").bind(user_id).execute(pool).await.unwrap();
    let provider = FakeLlmProvider::sequence(responses);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    let result = run_agent_turn(&mut nomi_agent_core::Db::new(&pool), None, None, &provider, &embedding_provider, &registry, &TestAgent, session_id, agent_session_id, user_id, vec![], 100).await;
    (provider, result)
}

fn last_note(provider: &FakeLlmProvider, request: usize) -> String {
    let requests = provider.received_requests.lock().unwrap();
    match &requests[request].messages.last().unwrap().content[0] {
        ContentBlock::Text { text } => text.clone(),
        other => format!("{other:?}"),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_reply_that_only_promises_the_work_is_sent_back_once_to_do_it(pool: PgPool) {
    let (provider, result) = run_with_echo(
        &pool,
        vec![
            text_response("Siap, aku akan menyiapkan video promonya sekarang.", StopReason::EndTurn),
            tool_use_response("t1", "echo", serde_json::json!({"video": "promo"})),
            text_response("The video is ready.", StopReason::EndTurn),
        ],
    )
    .await;
    assert_eq!(reply_of(&result.unwrap()), "The video is ready.");
    assert_eq!(last_note(&provider, 1), nomi_agent_core::prompts::DO_IT_NOW);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_nudge_comes_once(pool: PgPool) {
    let (provider, result) = run_with_echo(
        &pool,
        vec![text_response("I'll make the video now.", StopReason::EndTurn), text_response("I'll make it now, really.", StopReason::EndTurn)],
    )
    .await;
    assert_eq!(reply_of(&result.unwrap()), "I'll make it now, really.");
    assert_eq!(provider.received_requests.lock().unwrap().len(), 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_question_for_the_person_is_never_nudged(pool: PgPool) {
    let (provider, result) = run_with_echo(&pool, vec![text_response("I'll make it in your colours: which logo should I use?", StopReason::EndTurn)]).await;
    assert_eq!(reply_of(&result.unwrap()), "I'll make it in your colours: which logo should I use?");
    assert_eq!(provider.received_requests.lock().unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_reply_after_the_work_is_done_is_not_nudged(pool: PgPool) {
    let (provider, result) = run_with_echo(
        &pool,
        vec![tool_use_response("t1", "echo", serde_json::json!({})), text_response("Done. I'll check back if anything changes.", StopReason::EndTurn)],
    )
    .await;
    assert_eq!(reply_of(&result.unwrap()), "Done. I'll check back if anything changes.");
    assert_eq!(provider.received_requests.lock().unwrap().len(), 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_long_task_that_keeps_making_progress_carries_on_past_the_step_limit(pool: PgPool) {
    let mut responses: Vec<LlmResponse> = (0..15).map(|i| tool_use_response(&format!("t{i}"), "echo", serde_json::json!({"scene": i}))).collect();
    responses.push(text_response("All 15 scenes are made.", StopReason::EndTurn));
    let (_, result) = run_with_echo(&pool, responses).await;
    assert_eq!(reply_of(&result.unwrap()), "All 15 scenes are made.");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_task_stuck_at_the_step_limit_stops_there(pool: PgPool) {
    let mut failing: Vec<LlmResponse> = (0..9).map(|i| tool_use_response(&format!("t{i}"), "echo", serde_json::json!({"scene": i}))).collect();
    failing.push(tool_use_response("t9", "echo", serde_json::json!({"fail": true})));
    failing.push(text_response("never reached", StopReason::EndTurn));
    let (_, result) = run_with_echo(&pool, failing).await;
    assert!(matches!(result, Err(TurnError::ToolLoopExceeded)), "a failed last round isn't progress");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_same_call_again_and_again_stops_at_the_step_limit(pool: PgPool) {
    let same: Vec<LlmResponse> = (0..11).map(|i| tool_use_response(&format!("t{i}"), "echo", serde_json::json!({"scene": 1}))).collect();
    let (_, result) = run_with_echo(&pool, same).await;
    assert!(matches!(result, Err(TurnError::ToolLoopExceeded)), "the same call again and again isn't progress");
}

#[sqlx::test(migrations = "../../migrations")]
async fn selected_gen_ui_source_is_injected_into_agent_system_prompt(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let (user_id, agent_session_id) = seed_agent_session(&pool, session_id).await;

    nomi_agent_core::gen_ui_sources::create(
        &pool,
        user_id,
        "Acme UI",
        nomi_agent_core::gen_ui_sources::GenUiSourceKind::Markdown,
        None,
        "# Acme Components\n- SuperButton",
        None,
        true,
    )
    .await
    .unwrap();

    let provider = FakeLlmProvider::sequence(vec![text_response("Ready.", StopReason::EndTurn)]);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);

    let outcome = run_agent_turn(
        &mut nomi_agent_core::Db::new(&pool),
        None,
        None,
        &provider,
        &embedding_provider,
        &registry,
        &TestAgent,
        session_id,
        agent_session_id,
        user_id,
        vec![],
        100,
    )
    .await
    .unwrap();
    assert!(matches!(outcome, LoopOutcome::Reply { .. }));
    let requests = provider.received_requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    let system = requests[0].system.as_deref().unwrap_or_default();
    assert!(system.contains("Acme UI"));
    assert!(system.contains("SuperButton"));
}

struct FilesTestAgent {
    room: usize,
    thinks_every_step: bool,
}

const LOOKING: nomi_agent_core::only_looking::OnlyLooking = nomi_agent_core::only_looking::OnlyLooking { moves: &["write_file"], after_steps: 2, reminder: "Go to the final check.", big_moves: &["write_file"], after_small_steps: 10, small_reminder: "No more small changes." };

fn menu_page() -> String {
    "<li>Kopi susu gula aren Rp 18.000</li>\n".repeat(60)
}

#[async_trait::async_trait]
impl SubAgent for FilesTestAgent {
    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Borrowed("test prompt")
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        ["read_file", "write_file"].map(|name| ToolDefinition { name: name.to_string(), description: String::new(), input_schema: serde_json::json!({"type": "object"}) }).to_vec()
    }
    async fn execute_tool(
        &self,
        _conn: &mut PoolConnection<Postgres>,
        _session_id: Uuid,
        _agent_session_id: Uuid,
        _user_id: Uuid,
        name: &str,
        input: serde_json::Value,
    ) -> Result<ToolOutcome, String> {
        if input["path"] == "missing" {
            return Err("No such file".to_string());
        }
        if input["path"] == "failing check" {
            return Ok(ToolOutcome::text("1 error".to_string()));
        }
        Ok(ToolOutcome::text(if name == "read_file" { menu_page() } else { "Wrote it".to_string() }))
    }
    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed("test")
    }
    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("test agent")
    }
    fn is_default(&self) -> bool {
        true
    }
    fn tool_needs_approval(&self, _tool_name: &str) -> bool {
        false
    }
    fn working_room_chars(&self) -> usize {
        self.room
    }
    fn thinks_on_every_step(&self) -> bool {
        self.thinks_every_step
    }
    fn tool_output_is_failure(&self, _tool_name: &str, output: &str) -> bool {
        output == "1 error"
    }
    fn when_only_looking(&self) -> Option<nomi_agent_core::only_looking::OnlyLooking> {
        Some(LOOKING)
    }
}

async fn what_the_model_was_sent(pool: &PgPool, agent: FilesTestAgent, calls: &[(&str, &str)]) -> Vec<Vec<nomi_llm::LlmMessage>> {
    requests_of_a_run(pool, agent, "medium", calls).await.into_iter().map(|request| request.messages).collect()
}

async fn requests_of_a_run(pool: &PgPool, agent: FilesTestAgent, thinking_level: &str, calls: &[(&str, &str)]) -> Vec<LlmRequest> {
    let session_id = seed_session(pool).await;
    sqlx::query("UPDATE sessions SET thinking_level = $1 WHERE id = $2").bind(thinking_level).bind(session_id).execute(pool).await.unwrap();
    let (user_id, agent_session_id) = seed_agent_session(pool, session_id).await;
    let mut answers: Vec<LlmResponse> = calls.iter().enumerate().map(|(i, (name, path))| tool_use_response(&format!("t{i}"), name, serde_json::json!({ "path": path, "content": "" }))).collect();
    answers.push(LlmResponse { content: vec![ContentBlock::Text { text: "Beres.".to_string() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 });
    let provider = FakeLlmProvider::sequence(answers);
    let embedding_provider = FakeEmbeddingProvider::success(vec![0.0; 1536]);
    let registry = AgentRegistry::new(vec![Box::new(TestAgent)]);
    run_agent_turn(&mut nomi_agent_core::Db::new(pool), None, None, &provider, &embedding_provider, &registry, &agent, session_id, agent_session_id, user_id, vec![], 100).await.unwrap();
    let requests = provider.received_requests.lock().unwrap().clone();
    requests
}

fn told(message: &nomi_llm::LlmMessage) -> String {
    message
        .content
        .iter()
        .map(|block| match block {
            ContentBlock::Text { text } => text.clone(),
            ContentBlock::ToolResult { content, .. } => content.clone(),
            other => format!("{other:?}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_file_read_twice_without_a_change_reaches_the_model_once(pool: PgPool) {
    let sent = what_the_model_was_sent(&pool, FilesTestAgent { room: 1_000_000, thinks_every_step: true }, &[("read_file", "src/menu.svelte"), ("read_file", "src/menu.svelte")]).await;
    let last = sent.last().unwrap();
    assert_eq!(told(&last[1]), menu_page());
    assert!(told(&last[3]).contains("hasn't changed"), "{}", told(&last[3]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_that_only_looks_after_its_last_change_is_sent_to_the_final_check(pool: PgPool) {
    let calls = [("read_file", "a"), ("read_file", "b"), ("write_file", "c"), ("read_file", "d"), ("read_file", "e"), ("read_file", "f")];
    let sent = what_the_model_was_sent(&pool, FilesTestAgent { room: 1_000_000, thinks_every_step: true }, &calls).await;
    let reminded: Vec<usize> = sent.iter().enumerate().filter(|(_, messages)| messages.last().is_some_and(|last| told(last).ends_with(LOOKING.reminder))).map(|(at, _)| at).collect();
    assert_eq!(reminded, [5], "once, right after the second look since the change");
}

async fn trimmed_after_eight_pages(pool: &PgPool, pages_that_fit: usize) -> usize {
    let paths: Vec<String> = (0..8).map(|i| format!("src/{i}.svelte")).collect();
    let calls: Vec<(&str, &str)> = paths.iter().map(|path| ("read_file", path.as_str())).collect();
    let sent = what_the_model_was_sent(pool, FilesTestAgent { room: pages_that_fit * menu_page().len(), thinks_every_step: true }, &calls).await;
    sent.last().unwrap().iter().filter(|message| told(message).contains("Trimmed to save room")).count()
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_with_room_for_its_work_keeps_all_of_it_in_sight(pool: PgPool) {
    assert_eq!(trimmed_after_eight_pages(&pool, 10).await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_with_less_room_keeps_its_last_steps(pool: PgPool) {
    assert_eq!(trimmed_after_eight_pages(&pool, 5).await, 4);
}

const A_BUILD: [(&str, &str); 7] =
    [("read_file", "a"), ("write_file", "b"), ("read_file", "missing"), ("write_file", "c"), ("write_file", "failing check"), ("write_file", "d"), ("read_file", "e")];

async fn steps_with_thinking(pool: &PgPool, thinks_every_step: bool, level: &str) -> Vec<usize> {
    let agent = FilesTestAgent { room: 1_000_000, thinks_every_step };
    requests_of_a_run(pool, agent, level, &A_BUILD).await.iter().enumerate().filter(|(_, request)| request.enable_reasoning).map(|(at, _)| at).collect()
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agent_that_builds_thinks_at_the_start_and_after_a_failure(pool: PgPool) {
    assert_eq!(steps_with_thinking(&pool, false, "medium").await, [0, 3, 5]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_person_who_asks_for_more_thinking_gets_it_on_every_step(pool: PgPool) {
    assert_eq!(steps_with_thinking(&pool, false, "high").await.len(), A_BUILD.len() + 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_person_who_asks_for_the_most_thinking_gets_it_on_every_step(pool: PgPool) {
    assert_eq!(steps_with_thinking(&pool, false, "max").await.len(), A_BUILD.len() + 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_other_agent_thinks_on_every_step(pool: PgPool) {
    assert_eq!(steps_with_thinking(&pool, true, "medium").await.len(), A_BUILD.len() + 1);
}

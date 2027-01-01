use std::sync::Arc;

use async_trait::async_trait;
use nomi_agent_coding::{CodingAgent, USE_CONNECTED_TOOL_NAME};
use nomi_agent_core::app_check::{AppCheck, PageCheck};
use nomi_agent_core::code_interactor::{CodeEnvironmentKind, InMemoryCodeInteractor};
use nomi_agent_core::design_system::{self, SAVE_DESIGN_SYSTEM_TOOL_NAME};
use nomi_agent_core::session_feedback::{self, SAVE_DESIGN_FEEDBACK_TOOL_NAME};
use nomi_agent_core::mcp_ops::{McpListing, McpOps, SORA_REFS};
use nomi_agent_core::taste_analysis::{self, SAVE_TASTE_ANALYSIS_TOOL_NAME};
use nomi_agent_core::{Db, SubAgent, ToolContext};
use nomi_llm::{ContentBlock as LlmBlock, LlmResponse, StopReason};
use nomi_storage::ProjectStore;
use nomi_test_support::FakeLlmProvider;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

struct RefsMcp;

#[async_trait]
impl McpOps for RefsMcp {
    async fn tools(&self, _user_id: Uuid) -> McpListing {
        McpListing::default()
    }

    async fn call(&self, _user_id: Uuid, _server: &str, _tool: &str, _arguments: serde_json::Value) -> Result<String, String> {
        Ok("ok".to_string())
    }

    fn has_references(&self) -> bool {
        true
    }
}

async fn seed_session_with_project(pool: &PgPool) -> (Uuid, Uuid, Uuid) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Roti Pagi') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid =
        sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', gen_random_uuid()::text) RETURNING id")
            .bind(org_id)
            .bind(user_id)
            .fetch_one(pool)
            .await
            .unwrap();
    let project_id: Uuid =
        sqlx::query_scalar("INSERT INTO projects (user_id, session_id, org_id, name, stack) VALUES ($1, $2, $3, 'Roti Pagi', 'sveltekit') RETURNING id")
            .bind(user_id)
            .bind(session_id)
            .bind(org_id)
            .fetch_one(pool)
            .await
            .unwrap();
    (user_id, session_id, project_id)
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_gets_refs_mcp_tools_shared_rules_and_session_taste_analysis(pool: PgPool) {
    let (user_id, session_id, _project_id) = seed_session_with_project(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let koda = CodingAgent::new(ProjectStore::at(std::env::temp_dir())).with_mcp_ops(Arc::new(RefsMcp));

    let tools = koda.chat_tools(&mut conn, session_id, user_id, &[]).await;
    assert!(tools.iter().any(|t| t.name == USE_CONNECTED_TOOL_NAME));
    assert!(tools.iter().any(|t| t.name == SAVE_TASTE_ANALYSIS_TOOL_NAME));

    let saved = koda
        .execute_tool(
            &mut conn,
            session_id,
            Uuid::new_v4(),
            user_id,
            SAVE_TASTE_ANALYSIS_TOOL_NAME,
            json!({"content": "Proportion: airy top header.\nContrast: high-ink primary CTA."}),
        )
        .await
        .unwrap();
    assert!(saved.display_text.contains("TASTE-ANALYSIS.md"));

    let loaded = taste_analysis::load(&mut *conn, session_id).await.unwrap().unwrap();
    assert!(loaded.contains("Proportion: airy top header."));

    let context = koda.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains("## Design Craft"), "{context}");
    assert!(context.contains("# Layout") && context.contains("# Motion"), "{context}");
    assert!(context.contains(SORA_REFS), "{context}");
    assert!(context.contains("## TASTE-ANALYSIS.md (saved for this session)"), "{context}");
    assert!(context.contains("Proportion: airy top header."), "{context}");
}

const MINIMALIST: &str = "# Minimalist and Clean";

async fn person_says(pool: &PgPool, session_id: Uuid, sender: Uuid, text: &str) {
    sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content, created_at) VALUES ($1, $2, $3, clock_timestamp())")
        .bind(session_id)
        .bind(sender)
        .bind(text)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_keeps_the_minimalist_style_from_the_persons_own_words_until_they_turn_it_down(pool: PgPool) {
    let (user_id, session_id, _project_id) = seed_session_with_project(&pool).await;
    let sender: Uuid = sqlx::query_scalar("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'web', gen_random_uuid()::text) RETURNING id")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let koda = CodingAgent::new(ProjectStore::at(std::env::temp_dir()));
    let uses_the_style = || async {
        let mut conn = pool.acquire().await.unwrap();
        koda.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap().contains(MINIMALIST)
    };

    person_says(&pool, session_id, sender, "Bikinin halaman produk sepatu kulit").await;
    sqlx::query("INSERT INTO messages (session_id, content, created_at) VALUES ($1, 'Siap, tampilan minimalis ya', clock_timestamp())").bind(session_id).execute(&pool).await.unwrap();
    assert!(!uses_the_style().await, "only the person's own words count");

    person_says(&pool, session_id, sender, "gayanya minimalis ya").await;
    assert!(uses_the_style().await);

    for _ in 0..8 {
        person_says(&pool, session_id, sender, "oke lanjut").await;
    }
    assert!(uses_the_style().await, "later messages must not lose it");

    person_says(&pool, session_id, sender, "terlalu minimalis, kasih warna").await;
    assert!(!uses_the_style().await);

    person_says(&pool, session_id, sender, "gayanya profesional aja").await;
    let mut conn = pool.acquire().await.unwrap();
    let context = koda.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains("# Professional\n") && !context.contains(MINIMALIST), "the newest style they named decides");
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_saves_design_system_and_runs_blind_design_critic_saving_reviews(pool: PgPool) {
    let (user_id, session_id, project_id) = seed_session_with_project(&pool).await;
    sqlx::query("UPDATE projects SET build_order = 'build_first' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO project_sandboxes (project_id, provider, state, preview_url) VALUES ($1, 'fake', 'running', 'https://preview.example.test')")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();
    let seat: Uuid = sqlx::query_scalar(
        "WITH who AS (INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($2, 'web', gen_random_uuid()::text) RETURNING id) \
         INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status) SELECT $1, id, 'coding', 'active' FROM who RETURNING id",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE projects SET builder_agent_session_id = $2 WHERE id = $1").bind(project_id).bind(seat).execute(&pool).await.unwrap();
    let sender: Uuid = sqlx::query_scalar("SELECT sender_channel_identity_id FROM agent_sessions WHERE id = $1").bind(seat).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, 'Landing page kopi specialty Rapi')").bind(session_id).bind(sender).execute(&pool).await.unwrap();
    let turn: Uuid = sqlx::query_scalar("INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, status) VALUES ($1, $2, 'Landing page kopi specialty Rapi', 'completed') RETURNING id")
        .bind(session_id)
        .bind(sender)
        .fetch_one(&pool)
        .await
        .unwrap();

    let interactor = Arc::new(InMemoryCodeInteractor::new(CodeEnvironmentKind::BoatSandbox));
    let page = || PageCheck {
        path: "/".into(),
        title: "Rapi Kopi".into(),
        text: "Biji kopi pilihan".into(),
        picture: Some(b"phone-png".to_vec()),
        picture_on_computer: Some(b"desktop-png".to_vec()),
        ..PageCheck::default()
    };
    interactor.set_app_checks([AppCheck { pages: vec![page()], code_mistakes: vec![] }, AppCheck { pages: vec![page()], code_mistakes: vec![] }]);
    let storage = ProjectStore::at(std::env::temp_dir().join(format!("nomi-craft-critic-{}", Uuid::new_v4())));
    let koda = CodingAgent::new(storage.clone()).with_code_interactor(interactor);

    let mut conn = pool.acquire().await.unwrap();
    let tools = koda.chat_tools(&mut conn, session_id, user_id, &[]).await;
    assert!(tools.iter().any(|t| t.name == SAVE_DESIGN_SYSTEM_TOOL_NAME));
    assert!(tools.iter().any(|t| t.name == SAVE_DESIGN_FEEDBACK_TOOL_NAME));

    let saved = koda
        .execute_tool(
            &mut conn,
            session_id,
            seat,
            user_id,
            SAVE_DESIGN_SYSTEM_TOOL_NAME,
            json!({
                "swatches": ["#141414", "#D9F99D", "#FFFFFF"],
                "fonts": ["Plus Jakarta Sans", "Inter"],
                "content": "Surface: #FFFFFF\nPrimary accent: #D9F99D\nComponents: shadcn-svelte Button, Card"
            }),
        )
        .await
        .unwrap();
    assert!(saved.display_text.contains("DESIGN-SYSTEM.md"));
    let ds = design_system::load(&mut *conn, session_id).await.unwrap().unwrap();
    assert_eq!(ds.swatches, vec!["#141414", "#D9F99D", "#FFFFFF"]);

    let fb_saved = koda
        .execute_tool(
            &mut conn,
            session_id,
            seat,
            user_id,
            SAVE_DESIGN_FEEDBACK_TOOL_NAME,
            json!({
                "locked": ["Header and green CTA"],
                "entries": [{
                    "quote": "bagian bawah terlalu padat",
                    "diagnosis": "nested boxes crowd cards on 390x844",
                    "scope": "sectional",
                    "fix": "flatten repeating cards onto page ground",
                    "status": "resolved"
                }]
            }),
        )
        .await
        .unwrap();
    assert!(fb_saved.display_text.contains("DESIGN-FEEDBACK.md"));
    let fb = session_feedback::load(&mut *conn, session_id).await.unwrap().unwrap();
    assert_eq!(fb.locked, vec!["Header and green CTA"]);

    let context = koda.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains("## Code-Design Pipeline") && context.contains("# Design System Standard") && context.contains("## DESIGN-SYSTEM.md (locked for this session)"), "{context}");
    assert!(context.contains("## DESIGN-FEEDBACK.md (user critique for this session)") && context.contains("# Post-Design Feedback Mental Model"), "{context}");
    nomi_agent_coding::write_files(
        &mut conn,
        &storage,
        user_id,
        json!({"project_id": project_id, "files": [{"path": "src/routes/+page.svelte", "content": "<main><h1>Rapi Kopi</h1></main>"}]}),
    )
    .await
    .unwrap();
    drop(conn);

    let not_ready = FakeLlmProvider::success(LlmResponse {
        content: vec![LlmBlock::Text {
            text: json!({
                "verdict": "not_ready",
                "biggest_problem": "Tab bar sits over cards on 390x844",
                "top_fixes": [
                    {"number": 1, "target": "Tab bar, 390x844", "problem": "Overlaps cards", "fix": "Add bottom padding"},
                    {"number": 2, "target": "Caption, 1440x900", "problem": "Low contrast grey text", "fix": "Darken caption ink"}
                ],
                "whats_working": ["Strong focal photo"],
                "could_not_check": ["Dark mode"]
            })
            .to_string(),
        }],
        stop_reason: StopReason::EndTurn,
        input_tokens: 1,
        output_tokens: 1,
    });
    let ctx_round_1 = ToolContext { provider: Some(&not_ready), ..ToolContext::new(session_id, seat, user_id, "coding", "Koda") };
    let pages_input = json!({"pages": [{"name": "Beranda", "path": "/"}]});
    let err = koda.execute_long_tool(&mut Db::for_turn(&pool, turn), &ctx_round_1, "build_ready", &pages_input).await.unwrap().unwrap_err();
    assert!(err.contains("01 [Tab bar, 390x844]") && err.contains("Keep working: Strong focal photo"), "{err}");
    let req = &not_ready.received_requests.lock().unwrap()[0];
    assert!(req.tools.is_empty(), "blind critic must hold zero tools");
    assert!(req.system.as_deref().unwrap().contains("# Design System Standard"));
    assert!(!req.system.as_deref().unwrap().contains(MINIMALIST), "nobody asked for the style yet");
    person_says(&pool, session_id, sender, "Bagus, tapi pakai gaya minimalis").await;

    let ready = FakeLlmProvider::success(LlmResponse {
        content: vec![LlmBlock::Text {
            text: json!({
                "verdict": "ready",
                "biggest_problem": null,
                "top_fixes": [],
                "whats_working": ["Strong focal photo", "Clean contrast"],
                "could_not_check": ["Dark mode"]
            })
            .to_string(),
        }],
        stop_reason: StopReason::EndTurn,
        input_tokens: 1,
        output_tokens: 1,
    });
    let ctx_round_2 = ToolContext { provider: Some(&ready), ..ToolContext::new(session_id, seat, user_id, "coding", "Koda") };
    koda.execute_long_tool(&mut Db::for_turn(&pool, turn), &ctx_round_2, "build_ready", &pages_input).await.unwrap().unwrap();
    assert!(ready.received_requests.lock().unwrap()[0].system.as_deref().unwrap().contains(MINIMALIST), "the critic judges by the style that was asked for");

    let rows: Vec<(i32, String)> = sqlx::query_as("SELECT round, verdict FROM design_critic_reviews WHERE session_id = $1 AND agent_type = 'coding' ORDER BY round")
        .bind(session_id)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(rows, vec![(1, "not_ready".to_string()), (2, "ready".to_string())]);
}

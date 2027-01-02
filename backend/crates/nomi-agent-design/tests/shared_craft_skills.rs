use std::sync::Arc;

use async_trait::async_trait;
use nomi_craft_skills::named_style::Style;
use nomi_agent_core::design_directions::{Colour, Direction, Typography};
use nomi_agent_core::design_system::{self, SAVE_DESIGN_SYSTEM_TOOL_NAME};
use nomi_agent_core::session_feedback::{self, SAVE_DESIGN_FEEDBACK_TOOL_NAME};
use nomi_agent_core::mcp_ops::{McpListing, McpOps};
use nomi_agent_core::{SubAgent, ToolContext};
use nomi_agent_design::directions_engine::{drawing_briefs, DirectionsJob, ScreenType};
use nomi_agent_design::tools::REVIEW_DESIGN;
use nomi_agent_design::DesignAgent;
use nomi_llm::{ContentBlock as LlmBlock, LlmResponse, StopReason};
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

fn sample_direction() -> Direction {
    Direction {
        id: "pagi".into(),
        name: "Pagi".into(),
        idea: Some("Warm morning bakery counter.".into()),
        summary: "Bakery storefront landing page".into(),
        rationale: "Clear focus on daily bake schedule".into(),
        trade_offs: vec!["Needs fresh photos".into()],
        palette: vec![Colour { name: "Paper".into(), hex: "#FAF7F2".into() }],
        typography: Typography { heading: "Sora".into(), body: "Inter".into() },
        layout: "Single column showcase".into(),
        ..serde_json::from_value(json!({
            "id": "pagi", "name": "Pagi", "summary": "", "rationale": "", "trade_offs": [], "palette": [],
            "typography": {"heading": "Sora", "body": "Inter"}, "layout": "", "recommended": false
        }))
        .unwrap()
    }
}

fn landing_drawn_in(style: Option<Style>) -> String {
    let directions = [sample_direction()];
    drawing_briefs(DirectionsJob {
        session_id: Uuid::nil(),
        user_id: Uuid::nil(),
        directions: &directions,
        screen_type: ScreenType::Landing,
        shared_copy: &json!({ "brand": "Roti Pagi" }),
        hero_image: None,
        photos: &[],
        inline_pens: &[],
        moodboards: &[],
        rag_memory: None,
        style,
        live: None,
    })
    .remove(0)
    .system
}

#[test]
fn sora_draws_in_the_style_they_named() {
    assert!(landing_drawn_in(Some(Style::Minimalist)).contains("# Minimalist and Clean"));
    assert!(!landing_drawn_in(None).contains("# Minimalist and Clean"));
}

#[test]
fn sora_static_drawing_gets_six_core_skills_and_landing_gets_product_showcase() {
    let landing = landing_drawn_in(None);

    for heading in ["# Layout", "# Typography", "# Colors", "# UI Surfaces & Icons", "# Art Direction & Visual Restraint", "# Design System Standard", "# Writing", "# Accessibility", "# Product Showcase"] {
        assert!(landing.contains(heading), "landing missing {heading}");
    }
    assert!(!landing.contains("# Motion"), "static .pen skips motion");
    assert!(!landing.contains("# Build from Approved Design"));
}

#[test]
fn sora_exposes_save_taste_analysis_when_refs_connected_without_approval() {
    let without_refs = DesignAgent::new();
    assert!(!without_refs.tools().iter().any(|t| t.name == "save_taste_analysis"));

    let with_refs = DesignAgent::new().with_mcp_ops(Arc::new(RefsMcp));
    assert!(with_refs.tools().iter().any(|t| t.name == "save_taste_analysis"));
    assert!(!with_refs.tool_needs_approval("save_taste_analysis"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_shares_design_system_and_runs_blind_design_critic(pool: PgPool) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Kopi Teduh') RETURNING id").fetch_one(&pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', gen_random_uuid()::text) RETURNING id")
        .bind(org_id)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let seat: Uuid = sqlx::query_scalar(
        "WITH who AS (INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($2, 'web', gen_random_uuid()::text) RETURNING id) \
         INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status) SELECT $1, id, 'design', 'active' FROM who RETURNING id",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let sora = DesignAgent::new();
    let mut conn = pool.acquire().await.unwrap();
    let dynamic_tools = sora.chat_tools(&mut conn, session_id, user_id, &[]).await;
    assert!(dynamic_tools.iter().any(|t| t.name == SAVE_DESIGN_SYSTEM_TOOL_NAME));
    assert!(dynamic_tools.iter().any(|t| t.name == SAVE_DESIGN_FEEDBACK_TOOL_NAME));
    assert!(dynamic_tools.iter().any(|t| t.name == REVIEW_DESIGN));
    assert!(!sora.tool_needs_approval(SAVE_DESIGN_SYSTEM_TOOL_NAME));
    assert!(!sora.tool_needs_approval(SAVE_DESIGN_FEEDBACK_TOOL_NAME));
    assert!(!sora.tool_needs_approval(REVIEW_DESIGN));

    let ds_outcome = sora
        .execute_tool(
            &mut conn,
            session_id,
            seat,
            user_id,
            SAVE_DESIGN_SYSTEM_TOOL_NAME,
            json!({
                "swatches": ["#FAF7F2", "#1C1917", "#B45309"],
                "fonts": ["Sora", "Inter"],
                "content": "Warm paper ground #FAF7F2 with terracotta accent #B45309."
            }),
        )
        .await
        .unwrap();
    assert!(ds_outcome.display_text.contains("DESIGN-SYSTEM.md"));
    let loaded = design_system::load(&mut *conn, session_id).await.unwrap().unwrap();
    assert_eq!(loaded.fonts, vec!["Sora", "Inter"]);

    let fb_outcome = sora
        .execute_tool(
            &mut conn,
            session_id,
            seat,
            user_id,
            SAVE_DESIGN_FEEDBACK_TOOL_NAME,
            json!({
                "locked": ["Warm paper palette #FAF7F2"],
                "entries": [{
                    "quote": "font-nya terlalu kaku",
                    "diagnosis": "geometric sans feels cold for artisan coffee",
                    "scope": "surgical",
                    "fix": "pair Newsreader serif headings with quiet sans body",
                    "status": "resolved"
                }]
            }),
        )
        .await
        .unwrap();
    assert!(fb_outcome.display_text.contains("DESIGN-FEEDBACK.md"));
    let loaded_fb = session_feedback::load(&mut *conn, session_id).await.unwrap().unwrap();
    assert_eq!(loaded_fb.locked, vec!["Warm paper palette #FAF7F2"]);

    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains("## Code-Design Pipeline"), "{context}");
    assert!(context.contains("## DESIGN-SYSTEM.md (locked for this session)"), "{context}");
    assert!(context.contains("## DESIGN-FEEDBACK.md (user critique for this session)"), "{context}");
    assert!(context.contains("# Post-Design Feedback Mental Model"), "{context}");

    let pen = json!({
        "version": "1.0",
        "variables": {},
        "children": [
            {"id": "home-desktop", "name": "Desktop", "type": "frame", "x": 0, "y": 0, "width": 1440, "height": 900, "fill": "#FAF7F2", "children": [{"id": "h1", "type": "text", "content": "Kopi Teduh", "fill": "#1C1917", "fontSize": 48}]},
            {"id": "home-mobile", "name": "Mobile", "type": "frame", "x": 1560, "y": 0, "width": 390, "height": 844, "fill": "#FAF7F2", "children": [{"id": "m1", "type": "text", "content": "Kopi Teduh", "fill": "#1C1917", "fontSize": 32}]}
        ]
    });
    sora.execute_tool(
        &mut conn,
        session_id,
        seat,
        user_id,
        "save_preview",
        json!({"title": "Kopi Teduh", "kind": "asset", "finished": true, "files": [{"path": "canvas.pen", "content": pen.to_string()}]}),
    )
    .await
    .unwrap();

    let critic_llm = FakeLlmProvider::success(LlmResponse {
        content: vec![LlmBlock::Text {
            text: json!({
                "verdict": "not_ready",
                "biggest_problem": "Caption contrast fails on desktop",
                "top_fixes": [
                    {"number": 1, "target": "Caption, 1440x900", "problem": "Grey text is too faint", "fix": "Raise contrast to 4.5:1"}
                ],
                "whats_working": ["Warm palette matches DESIGN-SYSTEM.md"],
                "could_not_check": ["Interactive hover states"]
            })
            .to_string(),
        }],
        stop_reason: StopReason::EndTurn,
        input_tokens: 1,
        output_tokens: 1,
    });
    let ctx = ToolContext { provider: Some(&critic_llm), ..ToolContext::new(session_id, seat, user_id, "design", "Sora") };
    let reviewed = sora.execute_tool_live(&mut conn, &ctx, REVIEW_DESIGN, json!({})).await.unwrap();
    assert!(reviewed.display_text.contains("Not ready") && reviewed.display_text.contains("01 [Caption, 1440x900]"), "{}", reviewed.display_text);

    let req = &critic_llm.received_requests.lock().unwrap()[0];
    assert!(req.tools.is_empty(), "Sora design critic must be strictly read-only");
    let LlmBlock::Text { text: critic_prompt } = &req.messages[0].content[0] else {
        panic!("expected critic prompt text");
    };
    assert!(critic_prompt.contains("DESIGN-FEEDBACK.md") && critic_prompt.contains("Warm paper palette #FAF7F2"), "{critic_prompt}");
    assert_eq!(req.messages[0].content.len(), 3, "prompt text + 1440 desktop + 390 mobile screenshots");

    let rows: Vec<(i32, String)> = sqlx::query_as("SELECT round, verdict FROM design_critic_reviews WHERE session_id = $1 AND agent_type = 'design' ORDER BY round")
        .bind(session_id)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(rows, vec![(1, "not_ready".to_string())]);
}

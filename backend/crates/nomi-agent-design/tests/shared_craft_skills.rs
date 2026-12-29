use std::sync::Arc;

use async_trait::async_trait;
use nomi_agent_core::design_directions::{Colour, Direction, Typography};
use nomi_agent_core::mcp_ops::{McpListing, McpOps};
use nomi_agent_core::SubAgent;
use nomi_agent_design::directions_engine::{drawing_briefs, DirectionsJob, ScreenType};
use nomi_agent_design::DesignAgent;
use serde_json::json;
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

#[test]
fn sora_static_drawing_gets_six_core_skills_and_landing_gets_product_showcase() {
    let directions = [sample_direction()];
    let landing = drawing_briefs(DirectionsJob {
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
        live: None,
    })
    .remove(0);

    for heading in ["# Layout", "# Typography", "# Colors", "# UI Surfaces & Icons", "# Art Direction & Visual Restraint", "# Writing", "# Accessibility", "# Product Showcase"] {
        assert!(landing.system.contains(heading), "landing missing {heading}");
    }
    assert!(!landing.system.contains("# Motion"), "static .pen skips motion");
    assert!(!landing.system.contains("# Build from Approved Design"));
    assert!(!landing.system.contains("# App Component Structure"));
}

#[test]
fn sora_exposes_save_taste_analysis_when_refs_connected_without_approval() {
    let without_refs = DesignAgent::new();
    assert!(!without_refs.tools().iter().any(|t| t.name == "save_taste_analysis"));

    let with_refs = DesignAgent::new().with_mcp_ops(Arc::new(RefsMcp));
    assert!(with_refs.tools().iter().any(|t| t.name == "save_taste_analysis"));
    assert!(!with_refs.tool_needs_approval("save_taste_analysis"));
}

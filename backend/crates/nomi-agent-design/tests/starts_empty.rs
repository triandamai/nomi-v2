use nomi_agent_core::design_directions::{Colour, Direction, Typography};
use nomi_agent_core::SubAgent;
use nomi_agent_design::directions_engine::{drawing_briefs, looking_prompts, measured_problems, DirectionsJob, ScreenType};
use nomi_agent_design::library::LIBRARY;
use nomi_agent_design::{stage_rules, DesignAgent};
use serde_json::json;
use uuid::Uuid;

fn direction() -> Direction {
    Direction {
        id: "pagi".into(),
        name: "Pagi".into(),
        idea: Some("The oven is the clock of the street.".into()),
        summary: "A bakery at six in the morning".into(),
        rationale: "People come before work".into(),
        trade_offs: vec!["Needs photos".into()],
        palette: vec![Colour { name: "Paper".into(), hex: "#6366f1".into() }],
        typography: Typography { heading: "Sora".into(), body: "Inter".into() },
        layout: "One long counter".into(),
        ..serde_json::from_value(json!({
            "id": "pagi", "name": "Pagi", "summary": "", "rationale": "", "trade_offs": [], "palette": [],
            "typography": {"heading": "Sora", "body": "Inter"}, "layout": "", "recommended": false
        }))
        .unwrap()
    }
}

#[test]
fn sora_has_no_design_skill_and_is_never_sent_to_read_one() {
    let sora = DesignAgent::new();
    assert_eq!(LIBRARY.len(), 0);
    assert!(sora.tools().iter().all(|tool| tool.name != "read_design_skill"));
    let mut told = vec![sora.system_prompt().into_owned()];
    told.extend(stage_rules(true, true, true, false));
    told.extend(stage_rules(false, false, false, true));
    told.extend(sora.tools().into_iter().map(|tool| tool.description));
    for text in told {
        for skill in ["read_design_skill", "pen-format", "decks-html-ppt", "video-composition", "deck or video skills"] {
            assert!(!text.contains(skill), "{skill} is still in: {text}");
        }
    }
}

#[test]
fn a_design_is_drawn_and_looked_at_without_design_rules() {
    let directions = [direction()];
    let job = DirectionsJob {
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
        style: None,
        live: None,
    };
    let brief = drawing_briefs(job).remove(0);
    let (looking, _) = looking_prompts(&directions[0], ScreenType::Landing, "{}", &[]);
    for told in [&brief.system, &brief.prompt, &looking] {
        for rule in ["Taste", "taste", "Craft Rules", "Anti-Slop", "crisp hierarchy", "marketing hero", "doesn't stand out"] {
            assert!(!told.contains(rule), "{rule:?} is still in: {told}");
        }
    }
    assert!(brief.system.contains("The canvas format") && brief.prompt.contains("The oven is the clock of the street."));
}

#[test]
fn a_look_is_never_called_wrong_only_what_is_broken() {
    let screen = |ink: &str| {
        json!({"version": "1.0", "variables": {}, "children": [{
            "id": "malam", "type": "frame", "layout": "vertical", "width": 390, "height": 300, "padding": 24, "gap": 16, "fill": "#0B1F4B",
            "children": [
                {"id": "eyebrow", "type": "text", "content": "01 PROMO MALAM", "fontSize": 14, "fill": ink},
                {"id": "beli", "type": "frame", "width": 200, "height": 180, "fill": "#6366F1", "stroke": {"align": "inside", "thickness": 1, "fill": "#A5B4FC"}, "children": []}
            ]
        }]})
        .to_string()
    };
    assert_eq!(measured_problems(&screen("#FFFFFF")), Vec::<String>::new());
    let unreadable = measured_problems(&screen("#12264F"));
    assert!(unreadable.len() == 1 && unreadable[0].starts_with("Layout (contrast)"), "{unreadable:?}");
}

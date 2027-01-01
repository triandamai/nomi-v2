use std::sync::{Arc, Mutex};

use nomi_agent_core::mcp_ops::{McpListing, McpOps, SharedMcpOps, SORA_REFS};
use nomi_agent_core::SubAgent;
use nomi_agent_design::directions_engine::{DirectionWorker, TextSoFar};
use nomi_agent_design::DesignAgent;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const FOUND: &str = "2 designs fit. Page 1 of 1. That is the last page.\n\n\
    1. Warkop Pagi (id 0421)\n   Type: Poster · Style: Loud type\n   Take: One word fills the page.\n   Skip: The grain.\n\n\
    2. Kabut (id r406)\n   Type: Website · Style: Soft gradient\n   Take: Fog hides the edges.";

struct Site;

#[async_trait::async_trait]
impl McpOps for Site {
    async fn tools(&self, _: Uuid) -> McpListing {
        McpListing::default()
    }
    async fn call(&self, _: Uuid, _: &str, _: &str, _: Value) -> Result<String, String> {
        Ok(FOUND.to_string())
    }
    fn has_references(&self) -> bool {
        true
    }
}

#[derive(Default)]
struct KeepsPrompts(Mutex<Vec<String>>);

#[async_trait::async_trait]
impl DirectionWorker for KeepsPrompts {
    async fn generate_artboard(&self, _: Uuid, _: Uuid, _: String, user: String, _: &TextSoFar) -> Result<String, String> {
        self.0.lock().unwrap().push(user);
        Err("only the prompt matters here".to_string())
    }
}

impl KeepsPrompts {
    fn of(&self, direction: &str) -> String {
        self.0.lock().unwrap().iter().find(|prompt| prompt.contains(&format!("(id: {direction})"))).cloned().unwrap()
    }
}

fn site() -> SharedMcpOps {
    Arc::new(Site)
}

async fn chat(pool: &PgPool) -> (Uuid, Uuid) {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Kopi Gayo') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    (session_id, user_id)
}

async fn log(pool: &PgPool, session_id: Uuid, payload: Value) {
    sqlx::query("INSERT INTO agent_events (session_id, agent_type, event_type, payload) VALUES ($1, 'design', 'ToolCalled', $2)").bind(session_id).bind(payload).execute(pool).await.unwrap();
}

async fn searched(pool: &PgPool, session_id: Uuid, times: usize, answer: Result<&str, &str>) {
    for _ in 0..times {
        let input = json!({"server": SORA_REFS, "tool": "search_refs", "arguments": {"styles": "type"}});
        let result = answer.unwrap_or_else(|why| why);
        log(pool, session_id, json!({"tool_name": "use_connected_tool", "input": input, "result": result, "is_error": answer.is_err()})).await;
    }
}

fn directions(references: [Value; 2]) -> Value {
    let [first, second] = references;
    let direction = |id: &str, accent: &str, font: &str, references: Value| {
        json!({
            "id": id, "name": id, "summary": "What it looks like.", "rationale": "Why it fits.", "trade_offs": ["What it costs"],
            "palette": [{"name": "Paper", "hex": "#F6EFE4"}, {"name": "Accent", "hex": accent}],
            "typography": {"heading": font, "body": "Inter"}, "layout": "One long page.", "references": references
        })
    };
    json!({
        "screen_type": "landing", "shared_copy": {"brand": "Kopi Gayo"},
        "directions": [direction("loud", "#B5532A", "Fraunces", first), direction("fog", "#1F4FFF", "Helvetica", second)]
    })
}

fn picks() -> [Value; 2] {
    [json!([{"id": "0421", "take": "One huge word"}]), json!([{"id": "r406", "take": "Edges that fade"}])]
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_searches_the_reference_site_before_she_proposes(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new().with_mcp_ops(site());

    for tool in ["propose_directions", "generate_visual_directions"] {
        let refused = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, tool, directions(picks())).await.unwrap_err();
        assert!(refused.contains("search_refs") && refused.contains(SORA_REFS), "{tool}: {refused}");
    }
    searched(&pool, session_id, 2, Ok(FOUND)).await;
    assert!(sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions(picks())).await.is_err(), "two searches are too few");
    searched(&pool, session_id, 1, Ok(FOUND)).await;
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions(picks())).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_design_still_finishes_when_the_reference_site_is_down(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    searched(&pool, session_id, 3, Err("search_refs on sora-refs didn't work: it took too long to answer.")).await;
    let sora = DesignAgent::new().with_mcp_ops(site());

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_visual_directions", directions([json!([]), Value::Null])).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn too_few_designs_to_go_round_do_not_hold_a_design_up(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    searched(&pool, session_id, 1, Ok("1 designs fit. Page 1 of 1.\n\n1. Warkop Pagi (id 0421)\n   Take: One word fills the page.")).await;
    searched(&pool, session_id, 2, Err("search_refs on sora-refs didn't work: it took too long to answer.")).await;
    let sora = DesignAgent::new().with_mcp_ops(site());

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_visual_directions", directions([json!([{"id": "0421", "take": "One huge word"}]), Value::Null])).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_a_reference_site_nothing_changes(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_visual_directions", directions([Value::Null, Value::Null])).await.unwrap();
    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(!context.contains(SORA_REFS));
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_direction_is_drawn_from_its_own_references(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    searched(&pool, session_id, 3, Ok(FOUND)).await;
    let opened = "Kabut (id r406)\nMade by: Studio Kabut\nType: Website\nTake: Fog hides the edges, so the text feels near.\nColours: #DDE3E0, #0C7544\nSource: https://kabut.example/fog";
    log(&pool, session_id, json!({"tool_name": "use_connected_tool", "input": {"server": SORA_REFS, "tool": "open_ref", "arguments": {"id": "r406"}}, "result": opened, "is_error": false})).await;
    let worker = Arc::new(KeepsPrompts::default());
    let sora = DesignAgent::new().with_mcp_ops(site()).with_direction_worker(worker.clone());

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_visual_directions", directions(picks())).await.unwrap();

    let (loud, fog) = (worker.of("loud"), worker.of("fog"));
    assert!(loud.contains("One huge word") && loud.contains("One word fills the page.") && !loud.contains("Fog"), "{loud}");
    assert!(fog.contains("Edges that fade") && fog.contains("so the text feels near") && fog.contains("#DDE3E0"), "the opened notes are fuller: {fog}");
    for prompt in [&loud, &fog] {
        assert!(prompt.contains("never the design"), "{prompt}");
        for private in ["Warkop Pagi", "Kabut", "kabut.example"] {
            assert!(!prompt.contains(private), "{private} stays out of the drawing");
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_direction_needs_references_that_are_real_and_its_own(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    searched(&pool, session_id, 3, Ok(FOUND)).await;
    let sora = DesignAgent::new().with_mcp_ops(site());
    let one = |id: &str| json!([{"id": id, "take": "Its rhythm"}]);

    for (references, why) in [
        ([one("0421"), Value::Null], "fog: name the references"),
        ([one("0421"), json!([{"id": "r406"}])], "take"),
        ([one("0421"), one("0421")], "0421"),
        ([one("0421"), one("9999")], "9999"),
    ] {
        let refused = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_visual_directions", directions(references)).await.unwrap_err();
        assert!(refused.contains(why), "{why}: {refused}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_reads_how_to_look_at_references_for_as_long_as_she_can_use_them(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new().with_mcp_ops(site());
    let rules = nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::DESIGN_REFERENCES_RULES);
    let rules = rules.as_str();

    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains(rules), "{context}");
    for said in [SORA_REFS, "list_categories", "search_refs", "open_ref", "make_moodboard", "never the style they named", "Don't search for the same again", "Search in English", "warung", "never the person's name"] {
        assert!(rules.contains(said), "the rules say {said:?}");
    }
    searched(&pool, session_id, 3, Ok(FOUND)).await;
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_visual_directions", directions(picks())).await.unwrap();
    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains(rules), "she can still search for another set, so what stays private still holds");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_style_they_name_keeps_all_three_directions_in_it(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new().with_mcp_ops(site());
    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains("across the Style Dial"), "{context}");

    for (ask, style) in [("Desain web toko perhiasan, gayanya elegan", "elegant"), ("ganti, tampilannya minimalis aja", "minimalist")] {
        sqlx::query(
            "WITH who AS (INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($2, 'web', gen_random_uuid()::text) RETURNING id) \
             INSERT INTO messages (session_id, sender_channel_identity_id, content) SELECT $1, id, $3 FROM who",
        )
        .bind(session_id)
        .bind(user_id)
        .bind(ask)
        .execute(&pool)
        .await
        .unwrap();
        let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
        assert!(context.contains(&format!("all 3 visual directions in the {style} style they asked for")) && !context.contains("across the Style Dial"), "{ask}: {context}");
        assert_eq!(context.contains("# Minimalist and Clean"), style == "minimalist", "{ask}");
    }
}

#[test]
fn sora_may_search_without_asking_the_person() {
    let sora = DesignAgent::new().with_mcp_ops(site());
    let asks = |tool: &str| sora.tool_call_needs_approval("use_connected_tool", &json!({"server": SORA_REFS, "tool": tool}));
    assert!(!asks("search_refs") && !asks("make_moodboard"));
    assert!(asks("save_ref"));
    let told = |sora: DesignAgent| sora.tools().into_iter().find(|tool| tool.name == "use_connected_tool").unwrap().description;
    assert!(told(DesignAgent::new().with_mcp_ops(site())).contains("Looking through sora-refs needs no approval"));
    assert!(!told(DesignAgent::new()).contains("sora-refs"));
}

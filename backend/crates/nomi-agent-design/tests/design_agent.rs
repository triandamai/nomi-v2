//! Sora through the engine's eyes: a tool she doesn't have is refused, and without a provider
//! nothing is connected.

use nomi_agent_core::SubAgent;
use nomi_agent_design::directions_engine::{DirectionWorker, TextSoFar};
use nomi_agent_design::DesignAgent;
use nomi_test_support::{TEST_MQTT_BROKER_HOST, TEST_MQTT_BROKER_PORT};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrations = "../../migrations")]
async fn a_tool_sora_does_not_have_is_refused_by_name(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let refused = DesignAgent::new().execute_tool(&mut conn, Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), "publish_preview", json!({})).await;
    assert_eq!(refused.err().as_deref(), Some("unknown tool: publish_preview"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_a_provider_listing_says_nothing_is_connected(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let listed = DesignAgent::new().execute_tool(&mut conn, Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), "list_connected_tools", json!({})).await.unwrap();
    assert_eq!(listed.display_text, nomi_agent_core::mcp_ops::NOTHING_CONNECTED);
    let failed = DesignAgent::new().execute_tool(&mut conn, Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), "use_connected_tool", json!({"server": "Refs", "tool": "search"})).await;
    assert!(failed.unwrap_err().contains("aren't available"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_starts_from_the_chats_newest_brief_when_there_is_one(pool: PgPool) {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(&pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(&pool)
        .await
        .unwrap();
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let before = DesignAgent::new().domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(!before.contains("# Design brief"), "no brief yet");
    assert!(before.contains("# Decks, videos and assets"), "how a deck or video is made, from the start");

    for audience in ["Neighbours", "Office workers nearby"] {
        let brief = nomi_agent_core::design_brief::DesignBrief::parse(&json!({
            "company": [{"value": "Roti Pagi", "source": "confirmed"}],
            "audience": [{"value": audience, "source": "assumed"}],
            "objectives": [{"value": "Pre-orders", "source": "confirmed"}]
        }))
        .unwrap();
        nomi_agent_core::design_brief::save(&mut conn, session_id, Uuid::new_v4(), user_id, &brief).await.unwrap();
    }
    let context = DesignAgent::new().domain_context(&mut conn, None, session_id, user_id, &[]).await.expect("a brief");
    assert!(context.contains("# Design brief (version 2)") && context.contains("Office workers nearby") && !context.contains("Neighbours"));
    assert!(!context.contains("# Building the preview"), "no directions yet, so no preview rules");
}

fn two_directions() -> serde_json::Value {
    let direction = |id: &str, name: &str, accent: &str, font: &str| {
        json!({
            "id": id, "name": name,
            "summary": "What it looks like.", "rationale": "Why it fits.", "trade_offs": ["What it costs"],
            "palette": [{"name": "Paper", "hex": "#F6EFE4"}, {"name": "Accent", "hex": accent}],
            "typography": {"heading": font, "body": "Inter"},
            "layout": "One long page."
        })
    };
    json!({"directions": [direction("editorial", "Editorial", "#B5532A", "Fraunces"), direction("swiss", "Swiss utility", "#1F4FFF", "Helvetica")]})
}

#[sqlx::test(migrations = "../../migrations")]
async fn proposing_saves_a_version_shows_a_choice_and_refuses_a_set_that_is_not_valid(pool: PgPool) {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(&pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(&pool)
        .await
        .unwrap();
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    read_skills(&pool, session_id, &EVERY_REQUIRED_SKILL).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();

    let brief = nomi_agent_core::design_brief::DesignBrief::parse(&json!({
        "company": [{"value": "Roti Pagi", "source": "confirmed"}],
        "audience": [{"value": "Neighbours", "source": "assumed"}],
        "objectives": [{"value": "Pre-orders", "source": "confirmed"}]
    }))
    .unwrap();
    nomi_agent_core::design_brief::save(&mut conn, session_id, Uuid::new_v4(), user_id, &brief).await.unwrap();

    let proposed = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", two_directions()).await.unwrap();
    assert!(proposed.display_text.starts_with("Directions saved as version 1, from design brief version 1:"));
    let Some(nomi_agent_core::ContentBlock::View(nomi_agent_core::View::Decision(choice))) = proposed.block else { panic!("a choice for the person") };
    assert_eq!(choice.options.len(), 2);

    let one = json!({"directions": [two_directions()["directions"][0].clone()]});
    let refused = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", one).await.unwrap_err();
    assert!(refused.starts_with("propose 2 to 4 directions"));
    let (version, brief_version, set) = nomi_agent_core::design_directions::latest(&mut conn, session_id).await.unwrap().unwrap();
    assert_eq!((version, brief_version, set.directions.len()), (1, Some(1), 2), "a refused set saves nothing");

    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains("# Design brief (version 1)") && context.contains("# Design directions (version 1)"));
    assert!(context.starts_with(nomi_agent_core::prompts::DESIGN_MEDIA_RULES) && context.contains(nomi_agent_core::prompts::DESIGN_PREVIEW_RULES), "{context}");
    assert!(!context.contains("# Changing the preview") && !context.contains("# Handing the design to Koda"));
}

/// A publisher that answers as a test wants and remembers what it was given.
struct FakePublisher {
    answer: Result<String, String>,
    published: std::sync::Mutex<Vec<(i32, Vec<String>)>>,
}

impl FakePublisher {
    fn answering(answer: Result<&str, &str>) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self { answer: answer.map(str::to_string).map_err(str::to_string), published: Default::default() })
    }
}

#[async_trait::async_trait]
impl nomi_agent_core::static_publish::StaticPublisher for FakePublisher {
    async fn publish(&self, request: &nomi_agent_core::static_publish::PublishRequest<'_>) -> Result<nomi_agent_core::static_publish::Published, String> {
        self.published.lock().unwrap().push((request.version, request.files.iter().map(|f| f.path.clone()).collect()));
        self.answer.clone().map(|url| nomi_agent_core::static_publish::Published { provider: "fake".into(), url })
    }
}

async fn chat(pool: &PgPool) -> (Uuid, Uuid) {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    read_skills(pool, session_id, &EVERY_REQUIRED_SKILL).await;
    (session_id, user_id)
}

/// Every skill a step asks Sora to have read (`nomi_agent_design::reading`).
const EVERY_REQUIRED_SKILL: [&str; 12] = [
    "sora-taste", "sora-craft", "sora-critique", "styles-index", "pen-format",
    "visual-assets", "decks-html-ppt", "video-composition", "video-motion-craft",
    "components-handoff", "starter-systems", "image-art-direction",
];

/// Sora read `topics` with read_design_skill in this chat, as the engine logs it.
async fn read_skills(pool: &PgPool, session_id: Uuid, topics: &[&str]) {
    for topic in topics {
        sqlx::query("INSERT INTO agent_events (session_id, agent_type, event_type, payload) VALUES ($1, 'design', 'ToolCalled', $2)")
            .bind(session_id)
            .bind(json!({"tool_name": "read_design_skill", "input": {"topic": topic}, "result": "# …", "is_error": false}))
            .execute(pool)
            .await
            .unwrap();
    }
}

async fn says(pool: &PgPool, session_id: Uuid, user_id: Uuid, text: &str) {
    sqlx::query(
        "WITH who AS (INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($2, 'web', gen_random_uuid()::text) RETURNING id) \
         INSERT INTO messages (session_id, sender_channel_identity_id, content) SELECT $1, id, $3 FROM who",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(text)
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_has_all_she_needs_for_the_first_set_in_front_of_her(pool: PgPool) {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Warung Budi') RETURNING id").fetch_one(&pool).await.unwrap();
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id").bind(org_id).bind(user_id).bind(Uuid::new_v4().to_string()).fetch_one(&pool).await.unwrap();
    says(&pool, session_id, user_id, "Bikin web kasir buat warung kopi aku, ada menu, keranjang, sama laporan harian").await;
    says(&pool, session_id, user_id, "Coba lihat 3 tampilan lain dari Sora").await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();

    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    for (topic, reference) in [("sora-taste", None), ("sora-taste", Some("moves")), ("sora-taste", Some("fonts")), ("sora-craft", None), ("taste-copywriting", None), ("styles-index", None)] {
        let mut input = json!({ "topic": topic });
        if let Some(reference) = reference {
            input["reference"] = json!(reference);
        }
        let guide = nomi_agent_design::library::read_design_skill(&input).unwrap();
        assert!(context.contains(guide.trim()), "{topic} {reference:?}");
    }
    assert!(context.contains("Bikin web kasir buat warung kopi aku"), "what they asked, so she doesn't open the chat's history");
    let cards = context.matches("# Taste Card:").count();
    assert!((3..=4).contains(&cards) && context.contains("cashier") && context.contains("coffee"), "{cards} cards");

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    let after = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(!after.contains("# Taste Card:") && !after.contains("# Styles Index"), "only while the first set is still to come");
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_reads_a_steps_skills_before_she_does_it(pool: PgPool) {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(&pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(&pool)
        .await
        .unwrap();
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.expect("the first set needs no reading: its guides are in front of her");

    let early = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap_err();
    assert!(
        early.contains("sora-taste")
            && early.contains("sora-craft")
            && early.contains("styles-index")
            && early.contains("read_design_skill"),
        "{early}"
    );

    // A read that failed, or one made in another chat, doesn't count.
    sqlx::query("INSERT INTO agent_events (session_id, agent_type, event_type, payload) VALUES ($1, 'design', 'ToolCalled', $2)")
        .bind(session_id)
        .bind(json!({"tool_name": "read_design_skill", "input": {"topic": "styles-index"}, "result": "no", "is_error": true}))
        .execute(&pool)
        .await
        .unwrap();
    let (elsewhere, _) = chat(&pool).await;
    assert_ne!(elsewhere, session_id);
    read_skills(&pool, session_id, &["Sora-Taste", "Sora-Craft"]).await;
    let half = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap_err();
    assert!(
        half.contains("styles-index") && !half.contains("sora-craft"),
        "only what's still unread, any case: {half}"
    );

    read_skills(&pool, session_id, &["styles-index"]).await;
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
}

/// The person answers the directions in the chat (their pick), which is what lets Sora build
/// the first preview.
async fn picked(pool: &PgPool, session_id: Uuid, user_id: Uuid) {
    let identity: Uuid = sqlx::query_scalar("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(user_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content, created_at) VALUES ($1, $2, 'Editorial', clock_timestamp())")
        .bind(session_id)
        .bind(identity)
        .execute(pool)
        .await
        .unwrap();
}

fn directions() -> serde_json::Value {
    let direction = |id: &str, name: &str, accent: &str, font: &str| {
        json!({
            "id": id, "name": name, "summary": "What it looks like.", "rationale": "Why it fits.", "trade_offs": ["What it costs"],
            "palette": [{"name": "Paper", "hex": "#F6EFE4"}, {"name": "Accent", "hex": accent}],
            "typography": {"heading": font, "body": "Inter"}, "layout": "One long page."
        })
    };
    json!({"directions": [direction("editorial", "Editorial", "#B5532A", "Fraunces"), direction("swiss", "Swiss utility", "#1F4FFF", "Helvetica")]})
}

fn preview(direction: &str, body: &str) -> serde_json::Value {
    let html = format!("<html><head><meta name=\"viewport\" content=\"width=device-width\"><title>Home</title></head><body>{body}</body></html>");
    json!({"direction_id": direction, "title": "A pass", "files": [{"path": "index.html", "content": html}, {"path": "styles.css", "content": "h1 { margin: 0 }"}]})
}

const HERO_AND_MENU: &str = "<h1 data-design-id=\"hero\">Hi</h1><ul data-design-id=\"menu-list\"></ul>";
const HERO_ONLY: &str = "<h1 data-design-id=\"hero\">Hello</h1>";

#[sqlx::test(migrations = "../../migrations")]
async fn a_preview_is_of_a_direction_sora_proposed(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();
    let early = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await;
    assert!(early.unwrap_err().starts_with("propose directions with propose_directions first"));

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    let waiting = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await;
    assert_eq!(waiting.unwrap_err(), nomi_agent_core::prompts::FLOW_DIRECTION_NOT_PICKED, "the first preview waits for the person's pick");
    picked(&pool, session_id, user_id).await;
    let unknown = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("brutalist", HERO_ONLY)).await;
    assert_eq!(unknown.unwrap_err(), "there is no direction \"brutalist\": the directions are editorial, swiss");
    let broken = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", "<h1>No ids</h1>")).await;
    assert!(broken.unwrap_err().starts_with("index.html has no data-design-id attributes"));
    assert_eq!(nomi_agent_core::design_artifact::latest(&mut conn, session_id).await.unwrap(), None, "nothing refused was saved");
}

#[sqlx::test(migrations = "../../migrations")]
async fn previews_are_saved_as_versions_even_when_nothing_publishes_them(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    picked(&pool, session_id, user_id).await;

    let first = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_AND_MENU)).await.unwrap();
    assert!(first.display_text.starts_with("Preview saved as version 1 of direction editorial: 1 page, 2 element ids."), "{}", first.display_text);
    assert!(first.display_text.contains("It isn't published outside Nomi"));
    assert!(first.display_text.contains(&format!("(/chat/{session_id}/design?version=1)")), "{}", first.display_text);

    let second = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await.unwrap();
    assert!(second.display_text.starts_with("Preview saved as version 2"));
    assert!(second.display_text.contains("gone: menu-list."), "{}", second.display_text);

    let other = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("swiss", HERO_ONLY)).await.unwrap();
    assert!(!other.display_text.contains("gone:"), "another direction's ids aren't compared");

    let (version, manifest) = nomi_agent_core::design_artifact::latest(&mut conn, session_id).await.unwrap().expect("a preview");
    assert_eq!((version, manifest.direction_id.as_str()), (3, "swiss"));
    let directions_version: Option<i32> = sqlx::query_scalar("SELECT directions_version FROM design_artifacts WHERE session_id = $1 AND version = 1").bind(session_id).fetch_one(&mut *conn).await.unwrap();
    assert_eq!(directions_version, Some(1));
    assert_eq!(nomi_agent_core::static_publish::latest(&mut conn, session_id, 1).await.unwrap(), None);

    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.expect("context");
    assert!(context.contains("# Design preview (version 3, direction: swiss)") && context.contains("Not published") && context.contains(&format!("/chat/{session_id}/design?version=3")));
    assert!(context.contains("# Building the preview") && context.contains("# Changing the preview"));
    assert!(!context.contains("# Handing the design to Koda"), "nothing is approved yet");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publisher_gets_the_files_and_its_address_is_kept(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let publisher = FakePublisher::answering(Ok("https://previews.example/roti"));
    let sora = DesignAgent::new().with_static_publisher(publisher.clone());
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    picked(&pool, session_id, user_id).await;

    let saved = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await.unwrap();
    assert!(saved.display_text.contains("It is also published at https://previews.example/roti"), "{}", saved.display_text);
    assert_eq!(*publisher.published.lock().unwrap(), [(1, vec!["index.html".to_string(), "styles.css".to_string()])]);
    let kept = nomi_agent_core::static_publish::latest(&mut conn, session_id, 1).await.unwrap().expect("its address");
    assert_eq!((kept.provider.as_str(), kept.url.as_str()), ("fake", "https://previews.example/roti"));
    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.expect("context");
    assert!(context.contains("Published at: https://previews.example/roti"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publisher_that_fails_or_answers_badly_doesnt_lose_the_preview(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    for (answer, said) in [(Err("the service is down"), "(the service is down)"), (Ok("http://previews.example/roti"), "(fake gave an address that can't be used)")] {
        let sora = DesignAgent::new().with_static_publisher(FakePublisher::answering(answer));
        sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
        picked(&pool, session_id, user_id).await;
    picked(&pool, session_id, user_id).await;
        let saved = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await.unwrap();
        assert!(saved.display_text.contains("It isn't published outside Nomi") && saved.display_text.contains(said), "{}", saved.display_text);
        assert!(!saved.display_text.contains("previews.example"), "a refused address is never passed on");
    }
    assert_eq!(nomi_agent_core::design_artifact::latest(&mut conn, session_id).await.unwrap().map(|(version, _)| version), Some(2));
    assert_eq!(nomi_agent_core::static_publish::latest(&mut conn, session_id, 2).await.unwrap(), None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_reads_her_preview_back_and_a_new_version_marks_the_feedback_it_dealt_with(pool: PgPool) {
    use nomi_agent_core::design_feedback::{self, NewFeedback, Status};
    let (session_id, user_id) = chat(&pool).await;
    let sora = DesignAgent::new();
    let mut conn = pool.acquire().await.unwrap();
    let nothing = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "read_preview", json!({})).await.unwrap_err();
    assert_eq!(nothing, "there is no preview in this chat yet: build one with save_preview");

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    picked(&pool, session_id, user_id).await;
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await.unwrap();
    let read = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "read_preview", json!({})).await.unwrap().display_text;
    assert!(read.starts_with("# Design preview (version 1, direction: editorial)") && read.contains("## index.html\n"), "{read}");
    let missing = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "read_preview", json!({"version": 7})).await.unwrap_err();
    assert_eq!(missing, "this chat has no preview version 7");

    let manifest = nomi_agent_core::design_artifact::version(&mut conn, session_id, 1).await.unwrap().unwrap();
    for body in ["Make it shorter", "Warmer overall"] {
        let new = NewFeedback::parse(1, &manifest, &json!({"level": "global", "body": body})).unwrap();
        design_feedback::add(&mut conn, session_id, user_id, &new).await.unwrap();
    }
    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains("- #1 (version 1, the whole design): Make it shorter") && context.contains("- #2 "), "{context}");

    let mut stray = preview("editorial", HERO_ONLY);
    stray["resolves"] = json!([{"feedback": 9, "note": "done"}]);
    let refused = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", stray).await.unwrap_err();
    assert_eq!(refused, "feedback #9 isn't waiting: the feedback still open is #1, #2");
    assert_eq!(nomi_agent_core::design_artifact::latest(&mut conn, session_id).await.unwrap().unwrap().0, 1, "nothing was saved");

    let mut refined = preview("editorial", HERO_ONLY);
    refined["resolves"] = json!([{"feedback": 1, "note": "Hero is half the height"}]);
    let saved = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", refined).await.unwrap().display_text;
    assert!(saved.contains("Feedback #1 is marked as dealt with in version 2; 1 piece of feedback is still waiting."), "{saved}");

    let kept = design_feedback::list(&mut conn, session_id).await.unwrap();
    assert_eq!((kept[0].status, kept[0].resolved_in_version, kept[0].resolution.as_deref()), (Status::Resolved, Some(2), Some("Hero is half the height")));
    assert_eq!(kept[0].body, "Make it shorter", "what was said is never changed");
    assert!(kept[0].resolved_at.is_some());
    assert_eq!((kept[1].status, kept[1].resolved_in_version), (Status::Open, None));
    assert_eq!(design_feedback::open_count(&mut conn, session_id).await.unwrap(), 1);
    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(!context.contains("Make it shorter") && context.contains("Warmer overall"), "{context}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_handoff_is_written_only_for_a_version_the_person_approved(pool: PgPool) {
    use nomi_agent_core::{design_approval, design_feedback, design_handoff};
    let (session_id, user_id) = chat(&pool).await;
    let sora = DesignAgent::new();
    let mut conn = pool.acquire().await.unwrap();
    let spec = json!({
        "design_system": {"colors": [{"name": "Accent", "value": "#B5532A"}], "typography": [{"role": "Heading", "font": "Fraunces"}]},
        "sitemap": [{"path": "index.html", "title": "Home", "purpose": "Landing"}],
        "user_flows": [{"name": "Read", "steps": ["Open Home"]}],
        "pages": [{"path": "index.html", "purpose": "Landing", "sections": ["hero"]}],
        "components": [{"id": "hero", "name": "Hero", "description": "Headline"}],
        "responsive": ["One column under 720px"],
        "accessibility": ["Contrast at least 4.5:1"],
        "decisions": [{"decision": "Serif headings", "reason": "Warmth"}]
    });
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    picked(&pool, session_id, user_id).await;
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_AND_MENU)).await.unwrap();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await.unwrap();

    let early = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "create_handoff", spec.clone()).await.unwrap_err();
    assert_eq!(early, nomi_agent_design::tools::NOT_APPROVED_YET, "her newest version isn't approved by being newest");
    assert_eq!(design_handoff::latest(&mut conn, session_id).await.unwrap(), None);

    let manifest = nomi_agent_core::design_artifact::version(&mut conn, session_id, 2).await.unwrap().unwrap();
    let said = design_feedback::NewFeedback::parse(2, &manifest, &json!({"level": "global", "body": "Warmer"})).unwrap();
    design_feedback::add(&mut conn, session_id, user_id, &said).await.unwrap();
    design_approval::approve(&mut conn, session_id, user_id, 2, None).await.unwrap();
    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains("The person approved version 2") && context.contains("It is the newest version."), "{context}");
    assert!(context.contains(nomi_agent_core::prompts::DESIGN_HANDOFF_RULES), "approved, so the handoff rules join");

    let mut wrong = spec.clone();
    wrong["components"][0]["id"] = json!("menu-list");
    let refused = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "create_handoff", wrong).await.unwrap_err();
    assert_eq!(refused, "components names \"menu-list\", which isn't a data-design-id of the approved version", "version 1 had it; the approved one doesn't");

    let saved = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "create_handoff", spec).await.unwrap().display_text;
    assert!(saved.starts_with("Handoff saved as version 1, for approved preview version 2.") && saved.contains("There is no project in this chat yet"), "{saved}");
    let (version, package) = design_handoff::latest(&mut conn, session_id).await.unwrap().unwrap();
    assert_eq!((version, package.artifact_version, package.direction_id.as_str()), (1, 2, "editorial"));
    assert_eq!(package.studio_link, format!("/chat/{session_id}/design?version=2"));
    assert_eq!(package.feedback.iter().map(|f| (f.number, f.body.as_str(), f.resolved_in_version)).collect::<Vec<_>>(), [(1, "Warmer", None)]);
    assert_eq!((package.brief, package.published_url), (None, None));
}

/// A built project as a test wants it.
struct FakeSource(Result<Vec<nomi_agent_core::design_review::SourceFile>, String>);

#[async_trait::async_trait]
impl nomi_agent_core::design_review::ProjectSource for FakeSource {
    async fn files(&self, _user_id: Uuid, _project_id: Uuid) -> Result<Vec<nomi_agent_core::design_review::SourceFile>, String> {
        self.0.clone()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_build_is_checked_against_the_handoff_it_was_built_from(pool: PgPool) {
    use nomi_agent_core::design_review::{self, SourceFile};
    use nomi_agent_core::{design_approval, design_handoff};
    let (session_id, user_id) = chat(&pool).await;
    let project_id: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, stack) VALUES ($1, $2, 'Bakery', 'sveltekit') RETURNING id")
        .bind(user_id)
        .bind(session_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let built = vec![SourceFile { path: "src/app.css".into(), content: "h1 { color: #b5532a }".into() }, SourceFile { path: "src/routes/+page.svelte".into(), content: "<h1 data-design-id=\"hero\">Hi</h1>".into() }];
    let sora = DesignAgent::new().with_project_source(std::sync::Arc::new(FakeSource(Ok(built))));
    let mut conn = pool.acquire().await.unwrap();

    let early = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "review_build", json!({})).await.unwrap_err();
    assert!(early.starts_with("there is no handoff in this chat yet"), "{early}");

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    picked(&pool, session_id, user_id).await;
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await.unwrap();
    design_approval::approve(&mut conn, session_id, user_id, 1, None).await.unwrap();
    let spec = json!({
        "design_system": {"colors": [{"name": "Accent", "value": "#B5532A"}], "typography": [{"role": "Heading", "font": "Fraunces"}]},
        "sitemap": [{"path": "index.html", "title": "Home", "purpose": "Landing"}],
        "user_flows": [{"name": "Read", "steps": ["Open Home"]}],
        "pages": [{"path": "index.html", "purpose": "Landing", "sections": ["hero"]}],
        "components": [{"id": "hero", "name": "Hero", "description": "Headline"}],
        "responsive": ["One column under 720px"],
        "accessibility": ["Contrast at least 4.5:1"],
        "decisions": [{"decision": "Serif headings", "reason": "Warmth"}]
    });
    let handed = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "create_handoff", spec).await.unwrap().display_text;
    assert!(handed.contains(&format!("\"Project {project_id}: ")), "the chat's project is named for the delegation: {handed}");
    assert_eq!(design_handoff::latest(&mut conn, session_id).await.unwrap().unwrap().0, 1);

    let said = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "review_build", json!({})).await.unwrap().display_text;
    assert!(said.starts_with("# Design check (version 1, against handoff version 1)\n2 of 3 checks match."), "{said}");
    assert!(said.contains("- Font Fraunces (Heading): not named in the project's files"), "{said}");
    assert!(said.contains(&format!("\"Project {project_id}: ")), "what differs goes back to Koda");
    let (version, handoff_version, review) = design_review::latest(&mut conn, session_id).await.unwrap().unwrap();
    assert_eq!((version, handoff_version, review.deviations().len()), (1, 1, 1));

    let unreadable = DesignAgent::new().with_project_source(std::sync::Arc::new(FakeSource(Err("no connection".into()))));
    let failed = unreadable.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "review_build", json!({})).await.unwrap_err();
    assert_eq!(failed, "the build couldn't be checked: no connection");
    assert_eq!(design_review::latest(&mut conn, session_id).await.unwrap().unwrap().0, 1, "a check that couldn't read the build isn't kept");
}

#[test]
fn sora_never_offers_to_publish_a_pen_preview() {
    let prompt = nomi_agent_core::prompts::DESIGN_PREVIEW_RULES;
    assert!(prompt.contains("lives in the Design Studio only") && prompt.contains("never offer to publish it"), "a .pen preview isn't a website");
}

fn page(body: &str) -> String {
    format!("<html><head><meta name=\"viewport\" content=\"width=device-width\"><title>Home</title></head><body>{body}</body></html>")
}

fn piece(direction: &str, files: &[(&str, &str)], extra: serde_json::Value) -> serde_json::Value {
    let files: Vec<_> = files.iter().map(|(path, content)| json!({"path": path, "content": content})).collect();
    let mut input = json!({"direction_id": direction, "title": "A pass", "files": files});
    input.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    input
}

async fn ready_to_preview(pool: &PgPool) -> (Uuid, Uuid, DesignAgent) {
    let (session_id, user_id) = chat(pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    picked(pool, session_id, user_id).await;
    (session_id, user_id, sora)
}

fn paths(files: &[nomi_agent_core::design_artifact::ArtifactFile]) -> Vec<&str> {
    let mut paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    paths.sort();
    paths
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_preview_can_be_built_in_pieces(pool: PgPool) {
    let (session_id, user_id, sora) = ready_to_preview(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let staged = sora
        .execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("editorial", &[("styles.css", "h1{}")], json!({"finished": false})))
        .await
        .unwrap();
    assert!(staged.display_text.contains("styles.css"), "{}", staged.display_text);
    assert_eq!(nomi_agent_core::design_artifact::latest(&mut conn, session_id).await.unwrap(), None, "nothing is shown yet");

    let finished = sora
        .execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("editorial", &[("index.html", &page(HERO_ONLY))], json!({"finished": true})))
        .await
        .unwrap();
    assert!(finished.display_text.starts_with("Preview saved as version 1"), "{}", finished.display_text);
    assert!(finished.display_text.contains("from the draft: styles.css"), "{}", finished.display_text);
    let files = nomi_agent_core::design_artifact::files(&mut conn, session_id, 1).await.unwrap();
    assert_eq!(paths(&files), ["index.html", "styles.css"]);
    assert_eq!(nomi_agent_core::design_draft::draft(&mut conn, session_id, "editorial").await.unwrap(), vec![], "the draft became the version");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_change_sends_only_the_changed_files(pool: PgPool) {
    let (session_id, user_id, sora) = ready_to_preview(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await.unwrap();

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("editorial", &[("index.html", &page(HERO_AND_MENU))], json!({}))).await.unwrap();
    let second = nomi_agent_core::design_artifact::files(&mut conn, session_id, 2).await.unwrap();
    assert_eq!(paths(&second), ["index.html", "styles.css"]);
    assert_eq!(second.iter().find(|f| f.path == "styles.css").unwrap().content, "h1 { margin: 0 }", "kept from version 1");
    assert!(second.iter().find(|f| f.path == "index.html").unwrap().content.contains("menu-list"));

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("editorial", &[("index.html", &page(HERO_ONLY))], json!({"remove": ["styles.css"]})))
        .await
        .unwrap();
    assert_eq!(paths(&nomi_agent_core::design_artifact::files(&mut conn, session_id, 3).await.unwrap()), ["index.html"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_finish_keeps_the_draft(pool: PgPool) {
    let (session_id, user_id, sora) = ready_to_preview(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let no_viewport = "<html><body><h1 data-design-id=\"about\">About</h1></body></html>";
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("editorial", &[("about.html", no_viewport)], json!({"finished": false})))
        .await
        .unwrap();
    let failed = sora
        .execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("editorial", &[("index.html", &page(HERO_ONLY))], json!({})))
        .await
        .unwrap_err();
    assert!(failed.contains("about.html") && failed.contains("The draft is kept"), "{failed}");
    assert_eq!(paths(&nomi_agent_core::design_draft::draft(&mut conn, session_id, "editorial").await.unwrap()), ["about.html"]);
    assert_eq!(nomi_agent_core::design_artifact::latest(&mut conn, session_id).await.unwrap(), None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_draft_past_the_file_limit_is_refused(pool: PgPool) {
    use nomi_agent_core::design_artifact::MAX_FILES;
    let (session_id, user_id, sora) = ready_to_preview(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let names: Vec<String> = (0..MAX_FILES).map(|n| format!("s{n}.css")).collect();
    let full: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "")).collect();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("editorial", &full, json!({"finished": false}))).await.unwrap();
    let refused = sora
        .execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("editorial", &[("one-more.css", "")], json!({"finished": false})))
        .await
        .unwrap_err();
    assert_eq!(refused, format!("a preview has at most {MAX_FILES} files"));
    assert_eq!(nomi_agent_core::design_draft::draft(&mut conn, session_id, "editorial").await.unwrap().len(), MAX_FILES);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_draft_stays_with_its_direction(pool: PgPool) {
    let (session_id, user_id, sora) = ready_to_preview(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("editorial", &[("editorial.css", "h1{}")], json!({"finished": false})))
        .await
        .unwrap();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", piece("swiss", &[("index.html", &page(HERO_ONLY))], json!({}))).await.unwrap();
    assert_eq!(paths(&nomi_agent_core::design_artifact::files(&mut conn, session_id, 1).await.unwrap()), ["index.html"]);
    assert_eq!(paths(&nomi_agent_core::design_draft::draft(&mut conn, session_id, "editorial").await.unwrap()), ["editorial.css"]);
}

#[test]
fn sora_is_told_to_continue_in_pieces() {
    use nomi_agent_core::prompts::{DESIGN_CUT_OFF_RETRY, DESIGN_PREVIEW_RULES};
    assert_eq!(DesignAgent::new().cut_off_hint(), DESIGN_CUT_OFF_RETRY);
    assert!(DESIGN_CUT_OFF_RETRY.contains("finished"));
    assert!(DESIGN_PREVIEW_RULES.contains("finished"));
    assert!(!DESIGN_PREVIEW_RULES.contains("send every file again"));
}


/// A Gemini that answers every image request with the bytes "img" as a jpeg.
async fn gemini() -> wiremock::MockServer {
    use wiremock::matchers::{header, method, path};
    let server = wiremock::MockServer::start().await;
    wiremock::Mock::given(method("POST"))
        .and(path("/v1beta/interactions"))
        .and(header("x-goog-api-key", "test-key"))
        .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(json!({"output_image": {"mime_type": "image/jpeg", "data": "aW1n"}})))
        .mount(&server)
        .await;
    server
}

fn google(server: &wiremock::MockServer) -> nomi_tools_images::Maker {
    nomi_tools_images::Maker { model: nomi_tools_images::GOOGLE_MODEL.into(), base_url: server.uri(), key: "test-key".into() }
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_pays_what_the_model_that_made_her_picture_costs(pool: PgPool) {
    use nomi_tools_images::{Maker, MUSE};
    use wiremock::{matchers::path, Mock, MockServer, ResponseTemplate};
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let spare = gemini().await;
    let muse = MockServer::start().await;
    Mock::given(path("/images"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [{"b64_json": "aW1n", "media_type": "image/jpeg"}], "usage": {"cost": 0.0101}})))
        .up_to_n_times(1)
        .mount(&muse)
        .await;
    Mock::given(path("/images")).respond_with(ResponseTemplate::new(502)).mount(&muse).await;
    let sora = DesignAgent::new().with_images(vec![Maker { model: MUSE.into(), base_url: muse.uri(), key: "test-key".into() }, google(&spare)]);
    for _ in 0..2 {
        sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_image", json!({"prompt": "Roti sobek"})).await.unwrap();
    }
    let bills: Vec<(String, String, f64)> =
        sqlx::query_as("SELECT provider, model_id, cost_usd::float8 FROM llm_usage WHERE user_id = $1 ORDER BY created_at").bind(user_id).fetch_all(&pool).await.unwrap();
    assert_eq!(bills, [("openrouter".into(), MUSE.into(), 0.0101), ("google".into(), nomi_tools_images::GOOGLE_MODEL.into(), 0.0336)]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_makes_an_image_keeps_it_for_the_chat_and_counts_what_it_cost(pool: PgPool) {
    let server = gemini().await;
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new().with_images(vec![google(&server)]);

    let made = sora
        .execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_image", json!({"prompt": "Roti sobek on a wooden table", "aspect_ratio": "4:5"}))
        .await
        .unwrap();
    assert_eq!(made.media.len(), 1, "Sora sees the image she made");
    assert_eq!((made.media[0].media_type.as_str(), made.media[0].data.as_str()), ("image/jpeg", "aW1n"));
    let path = made.display_text.split_whitespace().find(|w| w.starts_with("_images/")).expect("Sora is told the image's path").trim_end_matches([',', '.', ':', ')']).to_string();
    let file = nomi_agent_core::design_images::file_of(&path).expect("a plain image name").to_string();
    let kept = nomi_storage::blob::attachment_store().get_bytes(&nomi_agent_core::design_images::key(session_id, &file)).await.unwrap();
    assert_eq!(kept.as_deref(), Some(b"img".as_slice()), "the image is kept under the chat");
    match made.block.as_ref().expect("the chat shows the image") {
        nomi_agent_core::ContentBlock::Image { url, aspect, size, model, usd } => {
            assert_eq!(url, &nomi_agent_core::design_images::url(session_id, &file));
            assert_eq!((aspect.as_str(), size.as_str(), model.as_str()), ("4:5", "1K", "gemini-nano-banana-2.1"));
            assert!((usd - 0.0336).abs() < 1e-9);
        }
        other => panic!("{other:?}"),
    }

    let (model, tokens, cost): (String, i32, f64) =
        sqlx::query_as("SELECT model_id, output_tokens, cost_usd::float8 FROM llm_usage WHERE user_id = $1").bind(user_id).fetch_one(&pool).await.unwrap();
    assert_eq!((model.as_str(), tokens), ("gemini-nano-banana-2.1", 1120));
    assert!((cost - 0.0336).abs() < 1e-9);

    // Changing it starts from the kept image.
    let edited = sora
        .execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_image", json!({"prompt": "Plain cream background", "source": path}))
        .await
        .unwrap();
    assert!(edited.display_text.contains("_images/"));
    let sent = server.received_requests().await.unwrap();
    let body: serde_json::Value = serde_json::from_slice(&sent.last().unwrap().body).unwrap();
    assert_eq!(body["input"][1]["data"], "aW1n", "the edit sent the kept image");
    let unknown = sora
        .execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_image", json!({"prompt": "x", "source": "_images/00000000-0000-0000-0000-000000000000.jpg"}))
        .await
        .unwrap_err();
    assert!(unknown.contains("no image"), "{unknown}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn no_image_is_made_without_a_key_or_once_the_allowance_is_used_up(pool: PgPool) {
    let server = gemini().await;
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();

    let keyless = DesignAgent::new().with_images(Vec::new());
    let refused = keyless.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_image", json!({"prompt": "kopi"})).await.unwrap_err();
    assert!(refused.contains("aren't available") && refused.contains("never mention keys, admins"), "{refused}");

    let sora = DesignAgent::new().with_images(vec![google(&server)]);
    let limit = nomi_usage::pictures::this_month(&mut conn, user_id).await.unwrap().left();
    for _ in 1..limit {
        nomi_usage::record_image(&mut conn, user_id, None, "google", "gemini-nano-banana-2.1", 1, 1.0).await.unwrap();
    }
    let too_many = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_image", json!({"prompts": ["kopi", "teh"]})).await.unwrap_err();
    assert!(too_many.contains("you asked for 2, and the person has 1 pictures left"), "{too_many}");
    nomi_usage::record_image(&mut conn, user_id, None, "google", "gemini-nano-banana-2.1", 1, 1.0).await.unwrap();
    let spent = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_image", json!({"prompt": "kopi"})).await.unwrap_err();
    assert!(spent.contains("used up"), "{spent}");
    assert!(server.received_requests().await.unwrap().is_empty(), "nothing was sent to Google");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_no_login_demo_makes_no_pictures(pool: PgPool) {
    let server = gemini().await;
    let (session_id, user_id) = chat(&pool).await;
    sqlx::query("UPDATE users SET is_playground = true WHERE id = $1").bind(user_id).execute(&pool).await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new().with_images(vec![google(&server)]);
    let refused = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_image", json!({"prompt": "kopi"})).await.unwrap_err();
    assert!(refused.contains("demo"), "{refused}");
    assert!(server.received_requests().await.unwrap().is_empty(), "nothing was sent to Google");
}

fn deck(title: &str) -> serde_json::Value {
    let html = "<html><head><meta name=\"viewport\" content=\"width=device-width\"><title>Deck</title></head><body><div class=\"deck\"><section class=\"slide\" data-design-id=\"cover\"><h1>Warung Bu Sri</h1></section></div></body></html>";
    json!({"kind": "deck", "direction_id": "editorial", "title": title, "files": [{"path": "index.html", "content": html}]})
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_deck_made_in_a_web_chat_becomes_a_presentation_project_once(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    sqlx::query("UPDATE sessions SET channel = 'web', user_id = $2 WHERE id = $1").bind(session_id).bind(user_id).execute(&pool).await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    picked(&pool, session_id, user_id).await;

    let first = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", deck("Pitch deck for the bank")).await.unwrap();
    let (project_id, kind, chat): (Uuid, String, Uuid) = sqlx::query_as("SELECT id, kind, session_id FROM projects").fetch_one(&pool).await.unwrap();
    assert_eq!((kind.as_str(), chat), ("presentation", session_id), "the chat is the presentation's own chat");
    match first.block.expect("the person is shown the project") {
        nomi_agent_core::ContentBlock::ProjectLink { project_id: linked, session_id: linked_chat, name, project_type } => {
            assert_eq!((linked, linked_chat, name.as_str(), project_type.as_str()), (project_id, session_id, "Pitch deck for the bank", "presentation"));
        }
        other => panic!("{other:?}"),
    }
    assert!(first.display_text.contains("is a presentation project now"), "{}", first.display_text);

    let second = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", deck("Pitch deck for the bank")).await.unwrap();
    assert!(second.block.is_none(), "a chat becomes a project once");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM projects").fetch_one(&pool).await.unwrap();
    assert_eq!(count, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_page_or_a_deck_outside_the_web_app_stays_a_chat(pool: PgPool) {
    let (session_id, user_id) = chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "propose_directions", directions()).await.unwrap();
    picked(&pool, session_id, user_id).await;
    let page = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await.unwrap();
    assert!(page.block.is_none());
    let on_telegram = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", deck("Deck")).await.unwrap();
    assert!(on_telegram.block.is_none(), "project pages are on the web");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM projects").fetch_one(&pool).await.unwrap();
    assert_eq!(count, 0);
}

fn video(title: &str) -> serde_json::Value {
    let root = "<!doctype html><html><head><meta name=\"viewport\" content=\"width=1080, height=1920\"><title>Promo</title></head>\
                <body><div id=\"root\" data-composition-id=\"main\" data-start=\"0\" data-width=\"1080\" data-height=\"1920\" data-duration=\"12\">\
                <div id=\"intro\" data-composition-id=\"intro\" data-composition-src=\"compositions/intro.html\" data-start=\"0\" data-duration=\"4\"></div>\
                </div><script>window.__nomiSeek = function(t){};</script></body></html>";
    let scene = "<template id=\"intro-template\"><div data-composition-id=\"intro\" data-width=\"1080\" data-height=\"1920\"><h1 data-design-id=\"title\">Es Kopi Cekek</h1></div></template>";
    json!({"kind": "video", "title": title, "files": [{"path": "index.html", "content": root}, {"path": "compositions/intro.html", "content": scene}]})
}

async fn web_chat(pool: &PgPool) -> (Uuid, Uuid) {
    let (session_id, user_id) = chat(pool).await;
    sqlx::query("UPDATE sessions SET channel = 'web', user_id = $2 WHERE id = $1").bind(session_id).bind(user_id).execute(pool).await.unwrap();
    (session_id, user_id)
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_video_asked_for_in_a_chat_is_made_straight_away_and_becomes_a_video_project(pool: PgPool) {
    let (session_id, user_id) = web_chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let made = DesignAgent::new().execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", video("Promo Es Kopi Cekek")).await.unwrap();
    assert!(made.display_text.starts_with("Preview saved as version 1"), "{}", made.display_text);
    let (kind, chat): (String, Uuid) = sqlx::query_as("SELECT kind, session_id FROM projects").fetch_one(&pool).await.unwrap();
    assert_eq!((kind.as_str(), chat), ("video", session_id), "no directions, no plan: the video and its project");
    let manifest = nomi_agent_core::design_artifact::latest(&mut conn, session_id).await.unwrap().unwrap().1;
    assert_eq!((manifest.kind, manifest.direction_id.as_str()), (nomi_agent_core::design_artifact::Kind::Video, "video"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_deck_needs_no_directions_and_a_design_still_does(pool: PgPool) {
    let (session_id, user_id) = web_chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();
    let page = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", preview("editorial", HERO_ONLY)).await;
    assert!(page.unwrap_err().starts_with("propose directions with propose_directions first"), "a site or app still starts from directions");
    let mut slides = deck("Pitch deck");
    slides.as_object_mut().unwrap().remove("direction_id");
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", slides).await.unwrap();
    let kind: String = sqlx::query_scalar("SELECT kind FROM projects").fetch_one(&pool).await.unwrap();
    assert_eq!(kind, "presentation");
}

#[sqlx::test(migrations = "../../migrations")]
async fn in_a_presentation_project_sora_reads_that_she_owns_it_and_gets_no_handoff_rules(pool: PgPool) {
    let (session_id, user_id) = web_chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new();
    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "save_preview", deck("Pitch deck")).await.unwrap();
    nomi_agent_core::design_approval::approve(&mut conn, session_id, user_id, 1, None).await.unwrap();
    let context = sora.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains(nomi_agent_core::prompts::MEDIA_FLOW_GUIDE) && context.contains(nomi_agent_core::prompts::FLOW_MEDIA_APPROVED), "{context}");
    assert!(!context.contains("create_handoff") && !context.contains(nomi_agent_core::prompts::BUILD_FLOW_GUIDE), "{context}");
}

async fn open_studio(session_id: Uuid) -> rumqttc::EventLoop {
    let mut options = nomi_realtime::broker_options(format!("test-sub-{session_id}"), TEST_MQTT_BROKER_HOST, TEST_MQTT_BROKER_PORT);
    options.set_keep_alive(std::time::Duration::from_secs(5));
    let (client, mut events) = rumqttc::AsyncClient::new(options, 16);
    client.subscribe(format!("chat/{session_id}/stream"), rumqttc::QoS::AtMostOnce).await.unwrap();
    while !matches!(events.poll().await.unwrap(), rumqttc::Event::Incoming(rumqttc::Packet::SubAck(_))) {}
    events
}

async fn next_update(studio: &mut rumqttc::EventLoop) -> serde_json::Value {
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            if let rumqttc::Event::Incoming(rumqttc::Packet::Publish(update)) = studio.poll().await.unwrap() {
                return serde_json::from_slice(&update.payload).unwrap();
            }
        }
    })
    .await
    .expect("the studio heard nothing")
}

async fn prezip_chat(pool: &PgPool) -> (Uuid, Uuid) {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Prezip') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'web', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    (session_id, user_id)
}

struct OneAtATime {
    pool: PgPool,
}

impl OneAtATime {
    async fn wait_until_undrawn(&self, session_id: Uuid, wanted: usize) -> Result<(), String> {
        for _ in 0..200 {
            let mut conn = self.pool.acquire().await.unwrap();
            let newest = nomi_agent_core::design_artifact::latest(&mut conn, session_id).await.unwrap();
            if newest.is_some_and(|(_, manifest)| manifest.drawing.len() == wanted) {
                return Ok(());
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        Err(format!("the studio never showed a canvas with {wanted} design(s) still to come"))
    }
}

#[async_trait::async_trait]
impl DirectionWorker for OneAtATime {
    async fn generate_artboard(&self, session_id: Uuid, _user_id: Uuid, _system: String, user: String, so_far: &TextSoFar) -> Result<String, String> {
        let (wait_for, headline) = match user.contains("(id: editorial)") {
            true => (Some(1), "Kaos santai"),
            false => (None, "Belanja tenang"),
        };
        if let Some(left) = wait_for {
            self.wait_until_undrawn(session_id, left).await?;
        }
        let whole = json!({"version": "1.0", "variables": {}, "children": [{
            "id": "root", "type": "frame", "layout": "vertical", "gap": 24, "padding": 48, "justifyContent": "center", "width": 1280, "height": 900, "fill": "#FFFFFF",
            "children": [{"id": "headline", "type": "text", "content": headline, "fontFamily": "Inter", "fontSize": 60, "fill": "#111827"}]
        }]})
        .to_string();
        so_far(&whole);
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        Ok(whole)
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_design_is_in_the_studio_while_the_others_are_still_being_drawn(pool: PgPool) {
    use nomi_agent_core::design_artifact;
    let (session_id, user_id) = prezip_chat(&pool).await;
    let mut input = two_directions();
    input["screen_type"] = json!("webapp");
    input["shared_copy"] = json!({"brand": "Prezip", "headline": "Kaos santai"});
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new().with_direction_worker(std::sync::Arc::new(OneAtATime { pool: pool.clone() }));

    let mut studio = open_studio(session_id).await;
    let publisher = nomi_realtime::MqttPublisher::connect(TEST_MQTT_BROKER_HOST, TEST_MQTT_BROKER_PORT, &format!("test-pub-{session_id}"));
    let ctx = nomi_agent_core::ToolContext { mqtt: Some((&publisher, Uuid::new_v4())), ..nomi_agent_core::ToolContext::new(session_id, Uuid::new_v4(), user_id, "design", "Sora") };
    let said = sora.execute_tool_live(&mut conn, &ctx, "generate_visual_directions", input).await.unwrap();
    assert_eq!(next_update(&mut studio).await, json!({"kind": "DesignChanged", "tool": "generate_visual_directions"}), "the named artboards come first");
    let drawing = next_update(&mut studio).await;
    assert_eq!((&drawing["kind"], &drawing["version"], &drawing["step"]), (&json!("DesignDrawing"), &json!(1), &json!(1)), "{drawing}");
    assert_eq!(drawing["parts"][0]["path"], json!([]));
    assert_eq!(drawing["parts"][0]["node"]["children"][0]["content"], "Belanja tenang");
    assert_eq!(next_update(&mut studio).await["kind"], "DesignChanged", "then the first finished design");

    assert!(!said.display_text.contains("plain template"), "both designs were drawn: {}", said.display_text);
    let versions = design_artifact::list(&mut conn, session_id).await.unwrap();
    assert_eq!(versions.len(), 1, "one version fills up; it isn't one version per design");
    assert!(versions[0].manifest.drawing.is_empty(), "nothing is left to draw: {:?}", versions[0].manifest.drawing);
    let files = design_artifact::files(&mut conn, session_id, 1).await.unwrap();
    assert!(files[0].content.contains("Kaos santai") && files[0].content.contains("Belanja tenang"), "{}", files[0].content);
}

struct KnowsPrezipIsCalm;

#[async_trait::async_trait]
impl nomi_embedding::EmbeddingProvider for KnowsPrezipIsCalm {
    async fn embed(&self, text: &str) -> Result<Vec<f32>, nomi_embedding::EmbeddingError> {
        let unrelated = ["Neon Malam", "Koran Lama", "Pasar Ramai"].iter().position(|name| text.contains(name));
        let mut vector = vec![0.0; 1536];
        vector[unrelated.map_or(0, |n| n + 1)] = 1.0;
        Ok(vector)
    }

    fn provider_name(&self) -> &'static str {
        "fake"
    }

    fn model_id(&self) -> &str {
        "knows-prezip"
    }
}

struct KeepsWhatItWasTold {
    studio: OneAtATime,
    told: std::sync::Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl DirectionWorker for KeepsWhatItWasTold {
    async fn generate_artboard(&self, session_id: Uuid, user_id: Uuid, system: String, user: String, so_far: &TextSoFar) -> Result<String, String> {
        self.told.lock().unwrap().push(format!("{system}\n{user}"));
        self.studio.generate_artboard(session_id, user_id, system, user, so_far).await
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn taste_learned_on_another_subject_is_recalled_by_meaning_while_drawing(pool: PgPool) {
    use nomi_agent_core::design_memory::{record_lesson, LessonKind, Modality, PersonalLesson};
    let (session_id, user_id) = prezip_chat(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    for (vertical, name) in [("clinic", "Tenang Pagi"), ("general", "Neon Malam"), ("general", "Koran Lama"), ("general", "Pasar Ramai")] {
        let lesson = PersonalLesson {
            user_id,
            vertical: vertical.into(),
            modality: Modality::Design,
            lesson_kind: LessonKind::DirectionWin,
            summary: format!("Preferred {name} for {vertical} UI"),
            evidence: json!({}),
        };
        record_lesson(&mut conn, lesson, Some(&KnowsPrezipIsCalm)).await.unwrap();
    }
    let mut input = two_directions();
    input["screen_type"] = json!("webapp");
    input["shared_copy"] = json!({"brand": "Prezip", "headline": "Kaos santai"});
    let worker = std::sync::Arc::new(KeepsWhatItWasTold { studio: OneAtATime { pool: pool.clone() }, told: Default::default() });
    let sora = DesignAgent::new().with_direction_worker(worker.clone());

    let ctx = nomi_agent_core::ToolContext { embedder: Some(&KnowsPrezipIsCalm), ..nomi_agent_core::ToolContext::new(session_id, Uuid::new_v4(), user_id, "design", "Sora") };
    sora.execute_tool_live(&mut conn, &ctx, "generate_visual_directions", input).await.unwrap();

    let told = worker.told.lock().unwrap();
    assert!(!told.is_empty() && told.iter().all(|brief| brief.contains("Tenang Pagi")), "{told:?}");
}

struct WaitsForTheArtboards(OneAtATime);

#[async_trait::async_trait]
impl DirectionWorker for WaitsForTheArtboards {
    async fn generate_artboard(&self, session_id: Uuid, user_id: Uuid, system: String, user: String, so_far: &TextSoFar) -> Result<String, String> {
        if !user.contains("(id: editorial)") {
            self.0.wait_until_undrawn(session_id, 2).await?;
        }
        self.0.generate_artboard(session_id, user_id, system, user, so_far).await
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_named_artboards_are_in_the_studio_before_anything_is_drawn(pool: PgPool) {
    let (session_id, user_id) = prezip_chat(&pool).await;
    let mut input = two_directions();
    input["screen_type"] = json!("webapp");
    input["shared_copy"] = json!({"brand": "Prezip", "headline": "Kaos santai"});
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new().with_direction_worker(std::sync::Arc::new(WaitsForTheArtboards(OneAtATime { pool: pool.clone() })));

    let said = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_visual_directions", input).await.unwrap();

    assert!(!said.display_text.contains("plain template"), "{}", said.display_text);
}

#[derive(Clone, Copy)]
enum Interruption {
    Stop,
    Comment,
}

struct WhileDrawingEditorial {
    studio: OneAtATime,
    interruption: Interruption,
}

#[async_trait::async_trait]
impl DirectionWorker for WhileDrawingEditorial {
    async fn generate_artboard(&self, session_id: Uuid, user_id: Uuid, system: String, user: String, so_far: &TextSoFar) -> Result<String, String> {
        if user.contains("(id: editorial)") {
            self.studio.wait_until_undrawn(session_id, 1).await?;
            let said = match self.interruption {
                Interruption::Stop => "INSERT INTO agent_stop_requests (session_id, user_id, agent_type) VALUES ($1, $2, 'design')",
                Interruption::Comment => "INSERT INTO design_feedback (session_id, user_id, number, artifact_version, level, body) VALUES ($1, $2, 1, 1, 'global', 'Harganya lebih besar')",
            };
            sqlx::query(said).bind(session_id).bind(user_id).execute(&self.studio.pool).await.unwrap();
            if matches!(self.interruption, Interruption::Stop) {
                std::future::pending::<()>().await;
            }
        }
        self.studio.generate_artboard(session_id, user_id, system, user, so_far).await
    }
}

async fn draw_while(pool: &PgPool, interruption: Interruption) -> (Uuid, String) {
    let (session_id, user_id) = prezip_chat(pool).await;
    let mut input = two_directions();
    input["screen_type"] = json!("webapp");
    input["shared_copy"] = json!({"brand": "Prezip", "headline": "Kaos santai"});
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new().with_direction_worker(std::sync::Arc::new(WhileDrawingEditorial { studio: OneAtATime { pool: pool.clone() }, interruption }));
    let run = sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_visual_directions", input);
    let said = tokio::time::timeout(std::time::Duration::from_secs(15), run).await.expect("Sora kept drawing").unwrap();
    (session_id, said.display_text)
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_puts_the_pen_down_when_she_is_asked_to_stop(pool: PgPool) {
    let (session_id, said) = draw_while(&pool, Interruption::Stop).await;

    assert!(said.contains("asked you to stop") && said.contains("1 of 2"), "{said}");
    let (_, manifest) = nomi_agent_core::design_artifact::latest(&mut pool.acquire().await.unwrap(), session_id).await.unwrap().unwrap();
    assert_eq!(manifest.drawing, ["editorial"], "the finished design stays and the other one is still marked as undrawn");
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_hears_what_was_said_while_she_was_drawing(pool: PgPool) {
    let (_, said) = draw_while(&pool, Interruption::Comment).await;

    assert!(said.contains("Harganya lebih besar") && said.contains("#1"), "{said}");
}

struct WantsPhotos;

#[async_trait::async_trait]
impl DirectionWorker for WantsPhotos {
    async fn generate_artboard(&self, _session_id: Uuid, _user_id: Uuid, _system: String, prompt: String, _so_far: &TextSoFar) -> Result<String, String> {
        let photo = prompt.split('`').find(|part| part.starts_with("_images/")).ok_or("no photo to use")?;
        let picture = json!({"id": "picture", "type": "rectangle", "width": 640, "height": 480, "fill": {"type": "image", "src": photo, "scaleMode": "fill"}});
        Ok(json!({"version": "1.0", "variables": {}, "children": [{"id": "s", "type": "frame", "layout": "vertical", "fill": "#FFFFFF", "children": [picture]}]}).to_string())
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_direction_is_drawn_with_the_photos_sora_made_for_it(pool: PgPool) {
    use nomi_agent_core::design_artifact;
    let (session_id, user_id) = prezip_chat(&pool).await;
    let mut input = two_directions();
    input["screen_type"] = json!("landing");
    input["shared_copy"] = json!({"brand": "Prezip", "headline": "Kaos santai"});
    input["directions"][0]["images"] = json!(["_images/kaos-pagi.jpg"]);
    input["directions"][1]["images"] = json!(["_images/kaos-malam.jpg"]);
    let mut conn = pool.acquire().await.unwrap();
    let sora = DesignAgent::new().with_direction_worker(std::sync::Arc::new(WantsPhotos));

    sora.execute_tool(&mut conn, session_id, Uuid::new_v4(), user_id, "generate_visual_directions", input).await.unwrap();

    let files = design_artifact::files(&mut conn, session_id, 1).await.unwrap();
    assert!(files[0].content.contains("_images/kaos-pagi.jpg") && files[0].content.contains("_images/kaos-malam.jpg"), "{}", files[0].content);
}

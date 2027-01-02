mod picture_maker;

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::CodingAgent;
use nomi_agent_core::mcp_ops::{McpListing, McpOps};
use nomi_agent_core::design_library::{picture_name, DesignLibrary, DesignNote};
use nomi_agent_core::{Db, SubAgent, ToolContext, ToolMedia, ToolOutcome};
use nomi_test_support::test_project_storage;

struct Library {
    designs: Arc<Vec<DesignNote>>,
    without_picture: Vec<&'static str>,
}

#[async_trait]
impl DesignLibrary for Library {
    async fn designs(&self) -> Arc<Vec<DesignNote>> {
        self.designs.clone()
    }
    async fn picture(&self, design_id: &str, name: String) -> Option<ToolMedia> {
        (!self.without_picture.contains(&design_id)).then(|| ToolMedia { media_type: "image/jpeg".into(), data: format!("picture of {design_id}"), name })
    }
}

fn design(id: &str, uses: &str) -> DesignNote {
    DesignNote {
        id: id.into(),
        title: format!("Title of {id}"),
        kind: "app".into(),
        subject: "food".into(),
        character: "calm".into(),
        uses: vec![uses.into()],
        readable: "yes".into(),
        note: format!("Layout: {id} has its list on the left.\nType: {id} is set large.\nColour: {id} is green.\nSpace: Thin lines.\nWorth learning: {id} keeps the total in view."),
        skip: format!("the photo of {id}"),
        palette: vec!["#0a7d4f".into()],
        ..DesignNote::default()
    }
}

fn library() -> Vec<DesignNote> {
    let tills = (0..6).map(|at| design(&format!("till-{at}"), "take-orders"));
    tills.chain([design("report", "see-numbers"), design("stock", "manage-list")]).collect()
}

fn strong(id: &str) -> DesignNote {
    DesignNote { kind: "website".into(), level: 3, look: format!("{id} is one big field of red."), ..design(id, "present") }
}

fn rated_library() -> Vec<DesignNote> {
    (0..5).map(|at| strong(&format!("strong-{at}"))).chain(library()).collect()
}

fn in_style(folder: &str, id: &str) -> DesignNote {
    DesignNote { folder: folder.into(), ..strong(id) }
}

fn library_by_style() -> Vec<DesignNote> {
    let retro = (0..4).map(|at| in_style("retro", &format!("retro-{at}")));
    retro.chain((0..9).map(|at| in_style("bold", &format!("bold-{at}")))).chain(library()).collect()
}

struct ConnectedLibrary;

#[async_trait]
impl McpOps for ConnectedLibrary {
    async fn tools(&self, _: Uuid) -> McpListing {
        McpListing::default()
    }
    async fn call(&self, _: Uuid, _: &str, _: &str, _: Value) -> Result<String, String> {
        Ok("designs from the library".into())
    }
    fn has_references(&self) -> bool {
        true
    }
}

struct App {
    pool: PgPool,
    koda: CodingAgent,
    user: Uuid,
    org: Uuid,
    session: Uuid,
    project: Uuid,
}

async fn person(pool: &PgPool) -> (Uuid, Uuid) {
    let user = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Warung Budi') RETURNING id").fetch_one(pool).await.unwrap();
    (user, org)
}

impl App {
    async fn new(pool: &PgPool, designs: Vec<DesignNote>) -> App {
        let (user, org) = person(pool).await;
        Self::of(pool, designs, user, org, "build_first").await
    }

    async fn of(pool: &PgPool, designs: Vec<DesignNote>, user: Uuid, org: Uuid, order: &str) -> App {
        let session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', gen_random_uuid()::text) RETURNING id")
            .bind(org)
            .bind(user)
            .fetch_one(pool)
            .await
            .unwrap();
        let project: Uuid =
            sqlx::query_scalar("INSERT INTO projects (user_id, session_id, org_id, name, build_order) VALUES ($1, $2, $3, 'Bikin web kasir', $4) RETURNING id")
                .bind(user)
                .bind(session)
                .bind(org)
                .bind(order)
                .fetch_one(pool)
                .await
                .unwrap();
        let koda = CodingAgent::new(test_project_storage()).with_design_library(Arc::new(Library { designs: Arc::new(designs), without_picture: vec!["stock"] }));
        App { pool: pool.clone(), koda, user, org, session, project }
    }

    async fn another(&self) -> App {
        Self::of(&self.pool, library(), self.user, self.org, "build_first").await
    }

    async fn uses(&self, name: &str, input: Value) -> ToolOutcome {
        let ctx = ToolContext::new(self.session, Uuid::new_v4(), self.user, "coding", "Koda");
        self.koda.execute_long_tool(&mut Db::new(&self.pool), &ctx, name, &input).await.unwrap().unwrap()
    }

    async fn is_named(&self) -> ToolOutcome {
        self.uses(
            "rename_project",
            json!({ "name": "Kasir Kopi", "description": "Kasir warung kopi", "main_screen": "take-orders", "other_screens": ["see-numbers", "manage-list"], "subject": "food", "in_english": "coffee shop till" }),
        )
        .await
    }

    async fn named(&self) -> String {
        self.is_named().await.display_text
    }

    async fn is_asked(&self, text: &str) {
        sqlx::query(
            "WITH who AS (INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($2, 'web', gen_random_uuid()::text) RETURNING id) \
             INSERT INTO messages (session_id, sender_channel_identity_id, content) SELECT $1, id, $3 FROM who",
        )
        .bind(self.session)
        .bind(self.user)
        .bind(text)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    async fn given(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT design_id FROM project_designs WHERE project_id = $1 ORDER BY place").bind(self.project).fetch_all(&self.pool).await.unwrap()
    }

    async fn is_built(&self) {
        sqlx::query("UPDATE projects SET version = 1, status = 'ready' WHERE id = $1").bind(self.project).execute(&self.pool).await.unwrap();
    }

    async fn built_from(&self, letter: &str) {
        let mut conn = self.pool.acquire().await.unwrap();
        nomi_agent_coding::designs::built_from(&mut conn, self.project, letter).await.unwrap();
    }

    async fn reads_next_turn(&self) -> String {
        let mut conn = self.pool.acquire().await.unwrap();
        self.koda.domain_context(&mut conn, None, self.session, self.user, &[]).await.unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn naming_the_app_answers_with_three_designs_and_one_for_each_other_screen(pool: PgPool) {
    let app = App::new(&pool, library()).await;
    let said = app.named().await;

    let given = app.given().await;
    assert_eq!(given.len(), 5);
    assert!(given[..3].iter().all(|id| id.starts_with("till-")), "{given:?}");
    assert_eq!(given[3..], ["report", "stock"]);
    assert!(said.starts_with("The project") || said.contains("Kasir Kopi"), "{said}");
    assert!(["### A", "### B", "### C", "### D", "### E"].iter().all(|heading| said.contains(heading)), "{said}");
    assert!(said.contains(&format!("Colour: {} is green.", given[0])) && said.contains("Its colours: #0a7d4f"), "{said}");
    assert!(said.contains(&format!("Leave out: the photo of {}", given[0])));
    assert!(said.contains("Layout: report has") && said.contains("Worth learning: report keeps") && !said.contains("Colour: report"), "a second screen is there for its layout: {said}");
    assert!(!said.contains("Title of"), "a design's name isn't Koda's to use: {said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_look_comes_from_the_strongest_designs_and_the_layout_from_the_same_kind_of_screen(pool: PgPool) {
    let app = App::new(&pool, rated_library()).await;
    let said = app.named().await;
    let given = app.given().await;
    assert!(given[..3].iter().all(|id| id.starts_with("strong-")) && given[3].starts_with("till-"), "{given:?}");
    assert_eq!(given[4..], ["report", "stock"]);
    let (look, layout) = said.split_once("### D").unwrap();
    assert!(look.contains(&format!("### A\nLook: {} is one big field of red.", given[0])) && look.contains(&format!("Colour: {} is green.", given[0])), "{look}");
    assert!(!look.contains("Layout: strong-"), "a page that sells something says nothing about how a till is divided: {look}");
    assert!(layout.contains(&format!("Layout: {} has", given[3])) && !layout.contains("Colour:"), "{layout}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_sees_the_designs_he_learns_from(pool: PgPool) {
    let app = App::new(&pool, rated_library()).await;
    let named = app.is_named().await;
    let given = app.given().await;
    let seen: Vec<(&str, &str)> = named.media.iter().map(|picture| (picture.name.as_str(), picture.data.as_str())).collect();
    let expected: Vec<(String, String)> = "ABCDE".chars().zip(&given).map(|(letter, id)| (picture_name(letter), format!("picture of {id}"))).collect();
    assert_eq!(seen, expected.iter().map(|(name, data)| (name.as_str(), data.as_str())).collect::<Vec<_>>());
    assert!(named.display_text.contains("in this order: A, B, C, D, E."), "{}", named.display_text);
    assert!(app.is_named().await.media.is_empty(), "naming it again shows nothing twice");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_style_they_name_decides_which_looks_koda_gets(pool: PgPool) {
    let app = App::new(&pool, library_by_style()).await;
    app.is_asked("Bikin kasir warung kopi, tampilannya jadul").await;
    let said = app.named().await;
    let given = app.given().await;
    assert!(given[..3].iter().all(|id| id.starts_with("retro-")) && given[3].starts_with("till-"), "{given:?}");
    assert!(said.contains("in the retro style they asked for"), "{said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_style_the_library_does_not_have_yet_still_gets_strong_designs(pool: PgPool) {
    let app = App::new(&pool, rated_library()).await;
    app.is_asked("Bikin kasir warung kopi, tampilannya jadul").await;
    let said = app.named().await;
    assert!(app.given().await[..3].iter().all(|id| id.starts_with("strong-")), "{said}");
    assert!(!said.contains("retro style"), "these are not retro: {said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_good_screen_without_a_description_of_its_look_shows_its_notes(pool: PgPool) {
    let good = (0..3).map(|at| DesignNote { level: 2, folder: "soft".into(), ..design(&format!("good-{at}"), "present") });
    let app = App::new(&pool, good.chain(library()).collect()).await;
    app.is_asked("Bikin kasir warung kopi, warnanya pastel").await;
    let said = app.named().await;
    assert!(app.given().await[..3].iter().all(|id| id.starts_with("good-")), "{said}");
    assert!(!said.contains("Look: ") && said.contains("Colour: good-"), "{said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_workspace_brand_wins_over_a_named_style(pool: PgPool) {
    let app = App::new(&pool, library_by_style()).await;
    sqlx::query("INSERT INTO workspace_brand_kits (org_id, name, is_default) VALUES ($1, 'Warung Budi', TRUE)").bind(app.org).execute(&pool).await.unwrap();
    app.is_asked("Bikin kasir warung kopi, tampilannya jadul").await;
    app.named().await;
    assert!(app.given().await.iter().all(|id| !id.starts_with("retro-")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_is_handed_designs_when_the_library_is_connected_too(pool: PgPool) {
    let mut app = App::new(&pool, library_by_style()).await;
    app.koda = app.koda.with_mcp_ops(Arc::new(ConnectedLibrary));
    let named = app.is_named().await;
    assert!(named.display_text.contains("### A") && !named.media.is_empty(), "{}", named.display_text);
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_searches_the_library_for_the_first_version_only_when_he_was_handed_no_designs(pool: PgPool) {
    let mut app = App::new(&pool, library_by_style()).await;
    app.koda = app.koda.with_mcp_ops(Arc::new(ConnectedLibrary));
    let found = "designs from the library";
    let asks = |server: &'static str| json!({ "server": server, "tool": "search_refs", "arguments": { "folder": "bold" } });
    assert_eq!(app.uses("use_connected_tool", asks("sora-refs")).await.display_text, found);

    app.is_named().await;
    let told = app.uses("use_connected_tool", asks("sora-refs")).await;
    assert!(told.display_text.contains("already have") && told.media.is_empty(), "{}", told.display_text);
    assert_eq!(app.uses("use_connected_tool", asks("notion")).await.display_text, found, "only the design library is settled");

    app.is_built().await;
    assert_eq!(app.uses("use_connected_tool", asks("sora-refs")).await.display_text, found, "a later wish can need other designs");
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_is_told_to_ask_for_pictures_of_his_own_when_they_can_be_made(pool: PgPool) {
    assert!(!App::new(&pool, library()).await.named().await.contains("make_pictures"));
    picture_maker::is_set_up(&pool).await;
    let said = App::new(&pool, library()).await.named().await;
    assert!(said.contains("make_pictures can make them"), "{said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_keeps_the_designs_it_was_given(pool: PgPool) {
    let app = App::new(&pool, library()).await;
    app.named().await;
    let given = app.given().await;
    assert!(!app.named().await.contains("### A"), "naming it again doesn't start another look");
    assert_eq!(app.given().await, given);

    assert!(app.reads_next_turn().await.contains(&format!("### B\nLayout: {}", given[1])), "a build that stopped goes on with the same designs");
    app.built_from("b").await;
    app.is_built().await;
    let later = app.reads_next_turn().await;
    assert!(later.contains(&format!("Layout: {}", given[1])) && !later.contains(&format!("Layout: {}", given[0])), "{later}");
    assert!(later.contains("Every new screen keeps that look"), "{later}");
    app.built_from("A").await;
    assert_eq!(app.reads_next_turn().await, later, "the first answer stands");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_second_app_gets_other_designs(pool: PgPool) {
    let first = App::new(&pool, library()).await;
    first.named().await;
    let second = first.another().await;
    second.named().await;
    let (first, second) = (first.given().await, second.given().await);
    assert!(second[..3].iter().all(|id| !first.contains(id)), "{first:?} then {second:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_workspace_with_its_own_brand_only_takes_the_layout(pool: PgPool) {
    let app = App::new(&pool, library()).await;
    sqlx::query("INSERT INTO workspace_brand_kits (org_id, name, is_default) VALUES ($1, 'Warung Budi', TRUE)").bind(app.org).execute(&pool).await.unwrap();
    let said = app.named().await;
    assert!(said.contains("take only the layout") && said.contains("Layout: till-"), "{said}");
    assert!(!said.contains("Colour: till-") && !said.contains("Its colours"), "{said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_with_a_look_of_its_own_gets_no_designs(pool: PgPool) {
    let built = App::new(&pool, library()).await;
    built.is_built().await;
    assert!(!built.named().await.contains("### A") && built.given().await.is_empty());

    let (user, org) = person(&pool).await;
    let planned = App::of(&pool, library(), user, org, "relay").await;
    assert!(!planned.named().await.contains("### A") && planned.given().await.is_empty());

    let app = App::new(&pool, library()).await;
    let said = app.uses("rename_project", json!({ "name": "Kasir Kopi", "main_screen": "something-new" })).await.display_text;
    assert!(!said.contains("### A"), "a name Nomi doesn't know is not guessed: {said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_a_library_koda_gets_no_designs(pool: PgPool) {
    let app = App::new(&pool, Vec::new()).await;
    let named = app.is_named().await;
    let said = &named.display_text;
    assert!(named.media.is_empty() && !said.contains("in this order") && !said.contains("### A"), "{said}");
    assert!(app.given().await.is_empty());
}

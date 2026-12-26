mod picture_maker;

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::CodingAgent;
use nomi_agent_core::design_library::{picture_name, DesignLibrary, DesignNote, TasteCard};
use nomi_agent_core::{Db, SubAgent, ToolContext, ToolMedia, ToolOutcome};
use nomi_storage::ProjectStore;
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
    fn closest_card(&self, about: &str, _: &[String]) -> Option<TasteCard> {
        Some(TasteCard { name: "coffee-card".into(), text: format!("A card for {about}") })
    }
    fn fonts(&self) -> Vec<String> {
        vec!["Onest".into(), "Newsreader".into()]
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

struct App {
    pool: PgPool,
    koda: CodingAgent,
    storage: ProjectStore,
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
        let storage = test_project_storage();
        let koda = CodingAgent::new(storage.clone()).with_design_library(Arc::new(Library { designs: Arc::new(designs), without_picture: vec!["stock"] }));
        App { pool: pool.clone(), koda, storage, user, org, session, project }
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
    assert!(said.contains("Onest, Newsreader"), "{said}");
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
async fn koda_is_told_to_ask_for_pictures_of_his_own_when_they_can_be_made(pool: PgPool) {
    assert!(!App::new(&pool, library()).await.named().await.contains("make_pictures"));
    picture_maker::is_set_up(&pool).await;
    let said = App::new(&pool, library()).await.named().await;
    assert!(said.contains("Call make_pictures as soon as you have picked a design"), "{said}");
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
    assert!(!said.contains("Colour: till-") && !said.contains("Its colours") && !said.contains("Onest"), "{said}");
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
async fn without_a_library_the_built_in_card_helps(pool: PgPool) {
    let app = App::new(&pool, Vec::new()).await;
    let named = app.is_named().await;
    let said = &named.display_text;
    assert!(named.media.is_empty() && !said.contains("in this order"), "{said}");
    assert!(said.contains("### A\nA card for coffee shop till"), "{said}");
    assert_eq!(app.given().await, ["coffee-card"]);
    assert!(app.storage.get_object("nothing").await.unwrap().is_none());
}

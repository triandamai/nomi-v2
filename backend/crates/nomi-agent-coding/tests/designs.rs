use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::CodingAgent;
use nomi_agent_core::design_library::{DesignLibrary, DesignNote, TasteCard};
use nomi_agent_core::SubAgent;
use nomi_storage::ProjectStore;
use nomi_test_support::test_project_storage;

struct Library {
    designs: Arc<Vec<DesignNote>>,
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
        let koda = CodingAgent::new(storage.clone()).with_design_library(Arc::new(Library { designs: Arc::new(designs) }));
        App { pool: pool.clone(), koda, storage, user, org, session, project }
    }

    async fn another(&self) -> App {
        Self::of(&self.pool, library(), self.user, self.org, "build_first").await
    }

    async fn uses(&self, name: &str, input: Value) -> String {
        let mut conn = self.pool.acquire().await.unwrap();
        self.koda.execute_tool(&mut conn, self.session, Uuid::new_v4(), self.user, name, input).await.unwrap().display_text
    }

    async fn named(&self) -> String {
        self.uses(
            "rename_project",
            json!({ "name": "Kasir Kopi", "description": "Kasir warung kopi", "main_screen": "take-orders", "other_screens": ["see-numbers", "manage-list"], "subject": "food", "in_english": "coffee shop till" }),
        )
        .await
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
    let said = app.uses("rename_project", json!({ "name": "Kasir Kopi", "main_screen": "something-new" })).await;
    assert!(!said.contains("### A"), "a name Nomi doesn't know is not guessed: {said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_a_library_the_built_in_card_helps(pool: PgPool) {
    let app = App::new(&pool, Vec::new()).await;
    let said = app.named().await;
    assert!(said.contains("### A\nA card for coffee shop till"), "{said}");
    assert_eq!(app.given().await, ["coffee-card"]);
    assert!(app.storage.get_object("nothing").await.unwrap().is_none());
}

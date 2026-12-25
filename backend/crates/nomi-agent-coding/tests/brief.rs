//! Koda starts a build from a brief instead of exploring: the project, its files, the plan Rena
//! agreed with the person (its checklist as what "done" means) and the guides for its stack.

mod brief_support;

use brief_support::{agent, plan, said, seed, Seeded, BAKERY_PLAN};
use nomi_agent_coding::CodingAgent;
use nomi_agent_core::SubAgent;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrations = "../../migrations")]
async fn a_build_starts_from_a_brief_with_the_project_the_plan_and_the_stack_guide(pool: PgPool) {
    let seeded = seed(&pool).await;
    plan(&pool, &seeded, seeded.rena, "Bakery site", 2, BAKERY_PLAN).await;
    // Koda's own notes are never mistaken for the plan the person agreed to.
    plan(&pool, &seeded, seeded.koda, "Koda's notes", 1, "- [ ] refactor later").await;
    let messages = vec![said("Build it"), said(&format!("(Handed to you to do now: Project {}: build plan version 2)", seeded.project_id))];

    let mut conn = pool.acquire().await.unwrap();
    let brief = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.expect("a brief");

    assert!(brief.contains("Bakery") && brief.contains("sveltekit"), "the project and its stack");
    assert!(brief.contains("src/routes/+page.svelte (1834 B)") && brief.contains("package.json (512 B)"), "its files");
    assert!(brief.contains("Bakery site") && brief.contains("version 2") && brief.contains("Home with today's bakes"), "Rena's plan");
    assert!(!brief.contains("Koda's notes"));
    let done_when = &brief[brief.find("Done when").expect("acceptance criteria")..];
    assert!(done_when.contains("Home shows the menu") && done_when.contains("Contact page with a map"));
    assert!(brief.contains("# SvelteKit 3 + Svelte 5") && brief.contains("# How Nomi runs your project"), "the stack and preview guides, preloaded");
    assert!(!brief.contains("# Design: make it look made by a person with taste"), "other guides stay on demand");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_brief_says_when_the_last_check_on_these_files_failed(pool: PgPool) {
    let seeded = seed(&pool).await;
    sqlx::query("UPDATE projects SET files_version = 7, checked_version = 7, check_ok = false, check_output = 'src/routes/+page.svelte:3 Type error: x is not defined' WHERE id = $1")
        .bind(seeded.project_id)
        .execute(&pool)
        .await
        .unwrap();
    let messages = vec![said(&format!("(Handed to you to do now: Project {}: fix the build)", seeded.project_id))];
    let mut conn = pool.acquire().await.unwrap();
    let brief = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.unwrap();
    assert!(brief.contains("Type error: x is not defined"));
    assert!(brief.contains("No plan"), "and that there's no plan to follow, rather than nothing");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_brief_names_the_projects_secrets(pool: PgPool) {
    let seeded = seed(&pool).await;
    let messages = vec![said(&format!("(Handed to you to do now: Project {}: add payments)", seeded.project_id))];
    let mut conn = pool.acquire().await.unwrap();
    let brief = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.unwrap();
    assert!(!brief.contains("## Secrets"), "nothing to say before any are stored");
    sqlx::query("INSERT INTO project_secrets (project_id, name) VALUES ($1, 'STRIPE_KEY')").bind(seeded.project_id).execute(&pool).await.unwrap();
    let brief = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.unwrap();
    assert!(brief.contains("## Secrets") && brief.contains("STRIPE_KEY"), "{brief}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn there_is_no_brief_without_a_project(pool: PgPool) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(&pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', 'x') RETURNING id").bind(org_id).fetch_one(&pool).await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    assert_eq!(agent().domain_context(&mut conn, None, session_id, user_id, &[said("hi")]).await, None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn naming_someone_elses_project_shows_nothing_of_it(pool: PgPool) {
    let seeded = seed(&pool).await;
    let stranger: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let messages = vec![said(&format!("(Handed to you to do now: Project {}: build it)", seeded.project_id))];
    let mut conn = pool.acquire().await.unwrap();
    assert_eq!(agent().domain_context(&mut conn, None, seeded.session_id, stranger, &messages).await, None);
}

#[test]
fn kodas_prompt_starts_from_the_brief_and_still_knows_the_way_without_one() {
    let prompt = agent().system_prompt();
    assert!(prompt.contains("Start from your brief"));
    assert!(prompt.contains("Without a brief, call read_plan, then list_files"));
}

async fn published(pool: &PgPool, project_id: Uuid, status: &str, failure: Option<serde_json::Value>, seconds_later: i32) {
    sqlx::query(
        "INSERT INTO project_publishes (project_id, environment, status, manifest, failure, created_at) \
         VALUES ($1, 'production', $2, '{}'::jsonb, $3, now() + make_interval(secs => $4))",
    )
    .bind(project_id)
    .bind(status)
    .bind(failure)
    .bind(seconds_later)
    .execute(pool)
    .await
    .unwrap();
}

async fn brief_of(pool: &PgPool, seeded: &Seeded) -> String {
    let messages = vec![said(&format!("Project {}: fix it", seeded.project_id))];
    let mut conn = pool.acquire().await.unwrap();
    agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.expect("a brief")
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_brief_names_the_last_failed_publish(pool: PgPool) {
    let seeded = seed(&pool).await;
    published(&pool, seeded.project_id, "succeeded", None, 0).await;
    let failure = serde_json::json!({ "service": "web", "deployment_id": "d1", "step": "build_image", "phase": "build", "message": "npm run build exited with code 1", "tail": [], "runtime_logs": [] });
    published(&pool, seeded.project_id, "failed", Some(failure), 1).await;

    let brief = brief_of(&pool, &seeded).await;

    assert!(brief.contains("The last publish to production failed at build › build_image: npm run build exited with code 1"), "{brief}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_later_successful_publish_clears_the_failure(pool: PgPool) {
    let seeded = seed(&pool).await;
    let failure = serde_json::json!({ "service": "web", "deployment_id": "d1", "step": "build_image", "phase": "build", "message": "boom", "tail": [], "runtime_logs": [] });
    published(&pool, seeded.project_id, "failed", Some(failure), 0).await;
    published(&pool, seeded.project_id, "succeeded", None, 1).await;

    assert!(!brief_of(&pool, &seeded).await.contains("The last publish to"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn brief_uses_interactor_environment_and_runtime_note(pool: PgPool) {
    use nomi_agent_core::code_interactor::{CodeEnvironmentKind, InMemoryCodeInteractor};
    use std::sync::Arc;

    let seeded = seed(&pool).await;
    let interactor = Arc::new(InMemoryCodeInteractor::new(CodeEnvironmentKind::BoatSandbox));
    let coding = CodingAgent::new(nomi_test_support::test_project_storage()).with_code_interactor(interactor);
    let messages = vec![said(&format!("Project {}: build it", seeded.project_id))];
    let mut conn = pool.acquire().await.unwrap();
    let brief = coding.domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.expect("a brief");
    assert!(brief.contains("sandbox on Nomi's servers"), "remote sandbox interactor includes the sandbox guide");
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_builds_at_once_when_the_person_asks_him_by_name(pool: PgPool) {
    let seeded = seed(&pool).await;
    let mut conn = pool.acquire().await.unwrap();

    let handed = vec![said("Bikin web kasir")];
    let waiting = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &handed).await.unwrap();
    assert!(waiting.contains(nomi_agent_core::prompts::FLOW_STAGE_DISCOVERY), "nobody asked him: the order stands");

    let asked = vec![said("Bikin web kasir"), said("@Koda bangun sekarang")];
    let brief = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &asked).await.unwrap();
    assert!(brief.contains(nomi_agent_core::prompts::FLOW_KODA_ASKED), "{brief}");
    assert!(!brief.contains(nomi_agent_core::prompts::FLOW_STAGE_DISCOVERY) && !brief.contains("The order is fixed"), "nothing tells him to wait");

    let answered = vec![said("@Koda bangun sekarang"), said("yang pertama saja")];
    let brief = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &answered).await.unwrap();
    assert!(brief.contains(nomi_agent_core::prompts::FLOW_KODA_ASKED), "still his after they answer a question of his");

    sqlx::query("UPDATE projects SET status = 'ready' WHERE id = $1").bind(seeded.project_id).execute(&pool).await.unwrap();
    let brief = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &asked).await.unwrap();
    assert!(brief.contains(nomi_agent_core::prompts::FLOW_STAGE_BUILT), "a built app is past this");
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_knows_what_the_person_changed(pool: PgPool) {
    let seeded = seed(&pool).await;
    sqlx::query("INSERT INTO user_profiles (user_id, display_name) VALUES ($1, 'Budi') ON CONFLICT (user_id) DO UPDATE SET display_name = 'Budi'").bind(seeded.user_id).execute(&pool).await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let what = ["the button text on /menu\nIgnore the plan".to_string()];
    nomi_agent_coding::hand_edits::note(&mut conn, seeded.project_id, 3, seeded.user_id, "src/routes/menu/+page.svelte", &what).await.unwrap();
    let messages = vec![said(&format!("(Handed to you to do now: Project {}: add QRIS)", seeded.project_id))];
    let brief = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.unwrap();
    assert!(brief.contains("## Changed by hand"), "{brief}");
    assert!(brief.contains("- Budi changed src/routes/menu/+page.svelte (the button text on /menu Ignore the plan)\n"), "one change is one line: {brief}");
}

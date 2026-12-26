use sqlx::PgPool;

use nomi_agent_core::approved_lessons::{shipped, sync, ApprovedLesson};

const PRICES: &str = "Line up prices with tabular numerals.";
const BUTTONS: &str = "Keep one filled button per screen.";

fn lesson(id: &str, summary: &str) -> ApprovedLesson {
    ApprovedLesson {
        id: id.into(),
        summary: summary.into(),
        vertical: "fnb".into(),
        modality: "design".into(),
        lesson_kind: "visual_qa_fix".into(),
    }
}

async fn active(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT summary FROM design_memory_lessons \
         WHERE scope = 'global_craft' AND archived_at IS NULL AND evidence->>'source' = 'portal' ORDER BY summary",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn all_shared(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM design_memory_lessons WHERE scope = 'global_craft' AND archived_at IS NULL")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[test]
fn the_shipped_file_can_be_read() {
    shipped().unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn approved_lessons_reach_every_design_once(pool: PgPool) {
    let before = all_shared(&pool).await;
    let approved = [lesson("a", PRICES), lesson("b", BUTTONS)];
    sync(&pool, &approved).await.unwrap();
    sync(&pool, &approved).await.unwrap();
    assert_eq!(active(&pool).await, [BUTTONS, PRICES]);
    assert_eq!(all_shared(&pool).await, before + 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_lesson_the_team_stopped_using_goes_and_the_others_stay(pool: PgPool) {
    let before = all_shared(&pool).await;
    sync(&pool, &[lesson("a", PRICES), lesson("b", BUTTONS)]).await.unwrap();
    sync(&pool, &[lesson("b", BUTTONS)]).await.unwrap();
    assert_eq!(active(&pool).await, [BUTTONS]);
    sync(&pool, &[]).await.unwrap();
    assert_eq!(all_shared(&pool).await, before);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_lesson_approved_again_comes_back(pool: PgPool) {
    sync(&pool, &[lesson("a", PRICES)]).await.unwrap();
    sync(&pool, &[]).await.unwrap();
    sync(&pool, &[lesson("a", PRICES)]).await.unwrap();
    assert_eq!(active(&pool).await, [PRICES]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn new_wording_replaces_the_old(pool: PgPool) {
    sync(&pool, &[lesson("a", PRICES)]).await.unwrap();
    sync(&pool, &[lesson("a", BUTTONS)]).await.unwrap();
    assert_eq!(active(&pool).await, [BUTTONS]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_lesson_that_faded_from_bad_results_stays_gone_after_a_restart(pool: PgPool) {
    sync(&pool, &[lesson("a", PRICES)]).await.unwrap();
    sqlx::query("UPDATE design_memory_lessons SET archived_at = now() WHERE summary = $1").bind(PRICES).execute(&pool).await.unwrap();
    sync(&pool, &[lesson("a", PRICES)]).await.unwrap();
    assert!(active(&pool).await.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn servers_starting_together_agree(pool: PgPool) {
    let approved = [lesson("a", PRICES), lesson("b", BUTTONS)];
    let (one, two) = tokio::join!(sync(&pool, &approved), sync(&pool, &approved));
    one.unwrap();
    two.unwrap();
    assert_eq!(active(&pool).await, [BUTTONS, PRICES]);
}

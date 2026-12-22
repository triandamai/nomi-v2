use serde_json::{json, Value};
use sqlx::{Executor, PgPool};
use uuid::Uuid;

use nomi_agent_core::design_memory::{
    record_lesson, record_shared_fix, retrieve_for_turn, LessonKind, Modality, PersonalLesson,
};
use nomi_agent_core::memory_settings::{self, MemorySettings};

const PRIVATE_CHECK: &str = "Taste (initials avatar cliche) on `budi-santoso`: Initials monogram avatar `budi-santoso` (\"BS\") — use a real portrait.";
const PRIVATE_WORDS: [&str; 3] = ["budi", "santoso", "BS"];

async fn seed_user(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap()
}

async fn stop_learning(pool: &PgPool, user_id: Uuid) {
    let off = MemorySettings { learn_from_chats: false, ..MemorySettings::default() };
    memory_settings::save(pool, user_id, &off).await.unwrap();
}

async fn learned_shared_lessons(pool: &PgPool) -> Vec<(String, Value)> {
    sqlx::query_as(
        "SELECT summary, evidence FROM design_memory_lessons \
         WHERE scope = 'global_craft' AND archived_at IS NULL AND evidence ? 'rule'",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

fn taste(user_id: Uuid) -> PersonalLesson {
    PersonalLesson {
        user_id,
        vertical: "fnb".into(),
        modality: Modality::Design,
        lesson_kind: LessonKind::DirectionWin,
        summary: "Preferred Warm Editorial for fnb UI".into(),
        evidence: json!({}),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_shared_lesson_keeps_the_rule_and_none_of_the_design(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let saved = record_shared_fix(&mut conn, user_id, "clinic", Modality::Design, LessonKind::SelfFix, &[PRIVATE_CHECK.to_string()]).await.unwrap();
    assert!(saved.is_some());

    let lessons = learned_shared_lessons(&pool).await;
    assert_eq!(lessons.len(), 1);
    let (summary, evidence) = &lessons[0];
    assert!(summary.contains("portrait"), "{summary}");
    let stored = format!("{summary} {evidence}");
    for word in PRIVATE_WORDS {
        assert!(!stored.contains(word), "{word} leaked into {stored}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_check_without_a_rule_teaches_nobody(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let checks = ["Klinik Sehat Budi looks wrong".to_string()];
    let saved = record_shared_fix(&mut conn, user_id, "clinic", Modality::Design, LessonKind::SelfFix, &checks).await.unwrap();
    assert_eq!(saved, None);
    assert!(learned_shared_lessons(&pool).await.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_same_fix_twice_strengthens_one_shared_lesson(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let checks = [PRIVATE_CHECK.to_string()];
    let first = record_shared_fix(&mut conn, user_id, "clinic", Modality::Design, LessonKind::SelfFix, &checks).await.unwrap().unwrap();
    let second = record_shared_fix(&mut conn, user_id, "clinic", Modality::Design, LessonKind::SelfFix, &checks).await.unwrap().unwrap();
    assert_eq!(first, second);
    let weight: f64 = sqlx::query_scalar("SELECT weight FROM design_memory_lessons WHERE id = $1").bind(first).fetch_one(&pool).await.unwrap();
    assert!(weight > 1.0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_database_refuses_free_text_as_a_shared_lesson(pool: PgPool) {
    let direct = sqlx::query(
        "INSERT INTO design_memory_lessons (scope, vertical, lesson_kind, summary, evidence) \
         VALUES ('global_craft', 'clinic', 'self_fix', 'Klinik Sehat Budi', '{\"resolved_diagnostics\": []}')",
    )
    .execute(&pool)
    .await;
    assert!(direct.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn nothing_is_learned_from_someone_who_turned_learning_off(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    stop_learning(&pool, user_id).await;
    let mut conn = pool.acquire().await.unwrap();
    assert_eq!(record_lesson(&mut conn, taste(user_id), None).await.unwrap(), None);
    let shared = record_shared_fix(&mut conn, user_id, "clinic", Modality::Design, LessonKind::SelfFix, &[PRIVATE_CHECK.to_string()]).await.unwrap();
    assert_eq!(shared, None);
    let own: i64 = sqlx::query_scalar("SELECT count(*) FROM design_memory_lessons WHERE user_id = $1").bind(user_id).fetch_one(&pool).await.unwrap();
    assert_eq!(own, 0);
    assert!(learned_shared_lessons(&pool).await.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn turning_learning_off_hides_own_lessons_but_not_the_shared_craft(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    assert!(record_lesson(&mut conn, taste(user_id), None).await.unwrap().is_some());
    let before = retrieve_for_turn(&mut conn, None, user_id, "aplikasi kasir kopi", Modality::Design).await;
    assert_eq!(before.taste_lessons.len(), 1);

    stop_learning(&pool, user_id).await;
    let after = retrieve_for_turn(&mut conn, None, user_id, "aplikasi kasir kopi", Modality::Design).await;
    assert!(after.taste_lessons.is_empty());
    assert!(!after.craft_lessons.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn shared_lessons_saved_before_the_rules_are_put_away(pool: PgPool) {
    pool.execute("ALTER TABLE design_memory_lessons DROP CONSTRAINT design_memory_lessons_shared_origin_check").await.unwrap();
    let old: Uuid = sqlx::query_scalar(
        "INSERT INTO design_memory_lessons (scope, vertical, lesson_kind, summary, evidence) \
         VALUES ('global_craft', 'clinic', 'self_fix', 'On clinic screens, prevent: Klinik Sehat Budi', '{\"resolved_diagnostics\": [\"Klinik Sehat Budi\"]}') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let seeded = "SELECT count(*) FROM design_memory_lessons WHERE scope = 'global_craft' AND archived_at IS NULL AND evidence ? 'source'";
    let before: i64 = sqlx::query_scalar(seeded).fetch_one(&pool).await.unwrap();
    assert_eq!(before, 13, "ten first lessons and the three from generation 3");

    pool.execute(include_str!("../../../migrations/0209_shared_lessons_from_rules_only.sql")).await.unwrap();

    let put_away: bool = sqlx::query_scalar("SELECT archived_at IS NOT NULL FROM design_memory_lessons WHERE id = $1").bind(old).fetch_one(&pool).await.unwrap();
    assert!(put_away);
    let after: i64 = sqlx::query_scalar(seeded).fetch_one(&pool).await.unwrap();
    assert_eq!(after, before);
}

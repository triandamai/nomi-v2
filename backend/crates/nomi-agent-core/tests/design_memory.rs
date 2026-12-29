use serde_json::{json, Value};
use sqlx::{Executor, PgPool};
use uuid::Uuid;

use nomi_agent_core::design_artifact::Kind;
use nomi_agent_core::design_memory::{
    forget_taste, learn_from_pick, learn_from_resolved_comments, record_lesson, record_shared_fix, retrieve_for_turn, taste_of, DesignPick, LessonKind,
    Modality, PersonalLesson,
};
use nomi_agent_core::memory_settings::{self, MemorySettings};

const PRIVATE_CHECK: &str = "Layout (clipped) on `budi-santoso`: `BS` is clipped by `budi-santoso` (40x20)";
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
    assert_eq!(evidence["rule"], "clipped");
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
    record_shared_fix(&mut conn, user_id, "fnb", Modality::Design, LessonKind::SelfFix, &[PRIVATE_CHECK.to_string()]).await.unwrap();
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

fn pick(name: &str, ground: &str, passed_over: &[&str]) -> DesignPick {
    DesignPick {
        version: 1,
        design_title: "Kasir kedai kopi".into(),
        kind: Kind::Design,
        direction_id: name.to_lowercase().replace(' ', "-"),
        direction_name: name.into(),
        fonts: vec!["Fraunces".into(), "Inter".into()],
        ground_hex: ground.into(),
        passed_over: passed_over.iter().map(|name| name.to_string()).collect(),
    }
}

async fn weight_of(pool: &PgPool, user_id: Uuid, name: &str) -> f64 {
    sqlx::query_scalar("SELECT weight FROM design_memory_lessons WHERE user_id = $1 AND evidence->>'direction_name' = $2")
        .bind(user_id)
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_newer_pick_weakens_the_taste_it_contradicts_and_leaves_the_rest(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let someone_else = seed_user(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    learn_from_pick(&mut conn, user_id, &pick("Night Studio", "#0E0F12", &[]), None).await.unwrap();
    learn_from_pick(&mut conn, user_id, &pick("Clean Swiss", "#FFFFFF", &[]), None).await.unwrap();
    learn_from_pick(&mut conn, someone_else, &pick("Night Studio", "#0E0F12", &[]), None).await.unwrap();
    let before = weight_of(&pool, user_id, "Clean Swiss").await;

    learn_from_pick(&mut conn, user_id, &pick("Warm Editorial", "#FAF7F2", &["Playful Kiosk"]), None).await.unwrap();

    assert!(weight_of(&pool, user_id, "Night Studio").await < 1.0, "they moved from dark to light");
    assert_eq!(weight_of(&pool, user_id, "Clean Swiss").await, before, "another light design still fits");
    assert_eq!(weight_of(&pool, someone_else, "Night Studio").await, 1.0, "nobody else's taste changes");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_direction_once_liked_and_now_passed_over_counts_for_less(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    learn_from_pick(&mut conn, user_id, &pick("Clean Swiss", "#FFFFFF", &[]), None).await.unwrap();
    learn_from_pick(&mut conn, user_id, &pick("Warm Editorial", "#FAF7F2", &["Clean Swiss"]), None).await.unwrap();
    assert!(weight_of(&pool, user_id, "Clean Swiss").await < 1.0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_pick_that_reads_alike_is_kept_apart_from_the_taste_it_replaces(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let reads_alike = nomi_test_support::FakeEmbeddingProvider::success(vec![0.01; 1536]);
    let mut conn = pool.acquire().await.unwrap();
    learn_from_pick(&mut conn, user_id, &pick("Night Studio", "#0E0F12", &[]), Some(&reads_alike)).await.unwrap();
    learn_from_pick(&mut conn, user_id, &pick("Warm Editorial", "#FAF7F2", &[]), Some(&reads_alike)).await.unwrap();
    assert!(weight_of(&pool, user_id, "Night Studio").await < 1.0);
    assert_eq!(weight_of(&pool, user_id, "Warm Editorial").await, 1.0);
}

async fn chat_with_comments(pool: &PgPool, user_id: Uuid, comments: &[(&str, Option<i32>)]) -> Uuid {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Kopi Pagi') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'web', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    for (n, (body, resolved_in)) in comments.iter().enumerate() {
        sqlx::query(
            "INSERT INTO design_feedback (session_id, user_id, number, artifact_version, level, body, status, resolved_in_version, resolution) \
             VALUES ($1, $2, $3, 1, 'global', $4, CASE WHEN $5::int IS NULL THEN 'open' ELSE 'resolved' END, $5, 'done')",
        )
        .bind(session_id)
        .bind(user_id)
        .bind(n as i32 + 1)
        .bind(body)
        .bind(resolved_in)
        .execute(pool)
        .await
        .unwrap();
    }
    session_id
}

async fn learned_comments(pool: &PgPool, user_id: Uuid) -> Vec<String> {
    sqlx::query_scalar("SELECT summary FROM design_memory_lessons WHERE user_id = $1 AND lesson_kind = 'feedback_resolved' ORDER BY created_at, summary")
        .bind(user_id)
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_comment_fixed_on_the_way_to_the_approved_version_teaches_sora(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let session_id = chat_with_comments(&pool, user_id, &[("Harga lebih besar", Some(2)), ("Kurangi garis", Some(3)), ("Ganti foto", Some(5)), ("Belum dikerjakan", None)]).await;
    let mut conn = pool.acquire().await.unwrap();

    learn_from_resolved_comments(&mut conn, session_id, user_id, 4, "Kasir kedai kopi", Kind::Design, None).await.unwrap();

    let learned = learned_comments(&pool, user_id).await.join("\n");
    assert!(learned.contains("Harga lebih besar") && learned.contains("Kurangi garis"), "{learned}");
    assert!(!learned.contains("Ganti foto") && !learned.contains("Belum dikerjakan"), "{learned}");
    let own_words: Vec<Option<String>> = sqlx::query_scalar("SELECT evidence->>'comment' FROM design_memory_lessons WHERE user_id = $1 ORDER BY 1")
        .bind(user_id)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(own_words, [Some("Harga lebih besar".to_string()), Some("Kurangi garis".to_string())], "a screen shows what the person asked for, in their words");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_comment_already_learned_at_an_earlier_approval_is_not_counted_again(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let session_id = chat_with_comments(&pool, user_id, &[("Harga lebih besar", Some(2)), ("Kurangi garis", Some(4))]).await;
    let mut conn = pool.acquire().await.unwrap();
    nomi_agent_core::design_approval::approve(&mut conn, session_id, user_id, 2, None).await.unwrap();

    learn_from_resolved_comments(&mut conn, session_id, user_id, 4, "Kasir kedai kopi", Kind::Design, None).await.unwrap();

    let learned = learned_comments(&pool, user_id).await;
    assert_eq!(learned.len(), 1);
    assert!(learned[0].contains("Kurangi garis"), "{learned:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn people_can_read_what_sora_learned_about_them_and_forget_it(pool: PgPool) {
    let (user_id, someone_else) = (seed_user(&pool).await, seed_user(&pool).await);
    let mut conn = pool.acquire().await.unwrap();
    learn_from_pick(&mut conn, user_id, &pick("Warm Editorial", "#FAF7F2", &[]), None).await.unwrap();

    let taste = taste_of(&mut conn, user_id).await.unwrap();
    assert_eq!(taste.len(), 1);
    assert!(taste[0].summary.contains("Warm Editorial"));
    assert!(taste_of(&mut conn, someone_else).await.unwrap().is_empty());

    assert!(!forget_taste(&mut conn, someone_else, taste[0].id).await.unwrap(), "only the person it is about can forget it");
    assert!(forget_taste(&mut conn, user_id, taste[0].id).await.unwrap());
    assert!(taste_of(&mut conn, user_id).await.unwrap().is_empty());
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM design_memory_lessons WHERE user_id = $1").bind(user_id).fetch_one(&pool).await.unwrap();
    assert_eq!(kept, 0, "forgotten means gone, not hidden");
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_shared_lessons_of_a_rule_still_in_force_are_recalled(pool: PgPool) {
    let user_id = seed_user(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    for (summary, rule) in [("Keep one quiet accent colour", "neon"), ("Keep every part inside its frame", "clipped")] {
        sqlx::query("INSERT INTO design_memory_lessons (scope, vertical, lesson_kind, summary, evidence) VALUES ('global_craft', 'fnb', 'self_fix', $1, $2)")
            .bind(summary)
            .bind(json!({"rule": rule}))
            .execute(&pool)
            .await
            .unwrap();
    }
    let reads_alike = nomi_test_support::FakeEmbeddingProvider::success(vec![0.01; 1536]);
    for embedder in [None, Some(&reads_alike as &dyn nomi_embedding::EmbeddingProvider)] {
        let memory = retrieve_for_turn(&mut conn, embedder, user_id, "Aplikasi kasir kedai kopi", Modality::Design).await;
        let recalled: Vec<&str> = memory.craft_lessons.iter().map(|lesson| lesson.summary.as_str()).collect();
        assert_eq!(recalled, ["Keep every part inside its frame"]);
    }
}

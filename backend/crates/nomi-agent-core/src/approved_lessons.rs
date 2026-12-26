use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{PgConnection, PgPool};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovedLesson {
    pub id: String,
    pub summary: String,
    pub vertical: String,
    pub modality: String,
    pub lesson_kind: String,
}

#[derive(Deserialize)]
struct Shipped {
    lessons: Vec<ApprovedLesson>,
}

pub fn shipped() -> Result<Vec<ApprovedLesson>, serde_json::Error> {
    serde_json::from_str::<Shipped>(include_str!("approved_lessons.json")).map(|file| file.lessons)
}

pub async fn sync_shipped(pool: &PgPool) {
    let synced = match shipped() {
        Ok(lessons) => sync(pool, &lessons).await.map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    if let Err(error) = synced {
        tracing::error!(%error, "couldn't match Sora's shared lessons to the approved list");
    }
}

const ONE_SERVER_AT_A_TIME: i64 = 0x50_7a_1e_55;

pub async fn sync(pool: &PgPool, approved: &[ApprovedLesson]) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(ONE_SERVER_AT_A_TIME).execute(&mut *tx).await?;
    retire_unlisted(&mut tx, approved).await?;
    add_new(&mut tx, approved).await?;
    tx.commit().await
}

async fn retire_unlisted(conn: &mut PgConnection, approved: &[ApprovedLesson]) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE design_memory_lessons known \
         SET archived_at = COALESCE(archived_at, now()), evidence = evidence || '{\"retired\": true}' \
         WHERE scope = 'global_craft' AND evidence->>'source' = 'portal' AND NOT evidence ? 'retired' \
           AND NOT EXISTS ( \
             SELECT 1 FROM jsonb_to_recordset($1) AS listed(id text, summary text) \
             WHERE listed.id = known.evidence->>'lesson' AND listed.summary = known.summary)",
    )
    .bind(Json(approved))
    .execute(conn)
    .await?;
    Ok(())
}

async fn add_new(conn: &mut PgConnection, approved: &[ApprovedLesson]) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO design_memory_lessons (scope, vertical, modality, lesson_kind, summary, evidence) \
         SELECT 'global_craft', vertical, modality, lesson_kind, summary, jsonb_build_object('source', 'portal', 'lesson', id) \
         FROM jsonb_to_recordset($1) AS listed(id text, summary text, vertical text, modality text, lesson_kind text) \
         WHERE NOT EXISTS ( \
             SELECT 1 FROM design_memory_lessons known \
             WHERE known.scope = 'global_craft' AND known.evidence->>'lesson' = listed.id AND NOT known.evidence ? 'retired') \
         ON CONFLICT DO NOTHING",
    )
    .bind(Json(approved))
    .execute(conn)
    .await?;
    Ok(())
}

use nomi_agent_coding::files::content_sha;
use nomi_agent_coding::scaffolds::{desired_template, load_scaffold, render_file_content};
use nomi_sandbox::{SandboxId, Size};
use serde_json::{Map, Value};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

pub const WARM_LABEL: &str = "nomi-warm";
const NEW_PROJECT_STACK: &str = "sveltekit";
const NEW_PROJECT_BACKEND: &str = "drizzle";
const UNNAMED: &str = "App";

pub struct Starter {
    pub hash: String,
    files: Vec<(String, String)>,
}

impl Starter {
    pub async fn load(conn: &mut PgConnection, template: &str, size: Size, machine: &str) -> Result<Option<Starter>, sqlx::Error> {
        let Some(scaffold) = load_scaffold(conn, template).await? else { return Ok(None) };
        let files: Vec<(String, String)> = scaffold.files.into_iter().map(|file| (file.path, file.content)).collect();
        let listed: Vec<String> = files.iter().map(|(path, content)| format!("{path}\0{content}")).collect();
        let hash = content_sha(format!("{template}\0{}\0{machine}\0{}", size.as_api(), listed.join("\0")).as_bytes());
        Ok(Some(Starter { hash, files }))
    }

    pub async fn of_a_new_project(conn: &mut PgConnection, size: Size, machine: &str) -> Result<Option<Starter>, sqlx::Error> {
        Self::load(conn, &desired_template(NEW_PROJECT_STACK, NEW_PROJECT_BACKEND), size, machine).await
    }

    pub async fn of_an_untouched_project(conn: &mut PgConnection, project_id: Uuid, size: Size, machine: &str) -> Result<Option<Starter>, sqlx::Error> {
        let untouched: Option<(String, String)> =
            sqlx::query_as("SELECT stack, backend FROM projects WHERE id = $1 AND version = 0 AND build_order = 'build_first' AND NOT include_admin")
                .bind(project_id)
                .fetch_optional(&mut *conn)
                .await?;
        match untouched {
            Some((stack, backend)) => Self::load(conn, &desired_template(&stack, &backend), size, machine).await,
            None => Ok(None),
        }
    }

    pub(crate) fn rendered(&self) -> Vec<(String, Vec<u8>)> {
        self.files.iter().map(|(path, content)| (path.clone(), render_file_content(path, content, UNNAMED, None).into_bytes())).collect()
    }

    fn held(&self) -> Value {
        Value::Object(self.files.iter().map(|(path, _)| (path.clone(), Value::from(self.hash.clone()))).collect::<Map<_, _>>())
    }
}

pub async fn take(pool: &PgPool, provider: &str, starter: &Starter, project_id: Uuid) -> Result<Option<SandboxId>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let waiting: Option<Uuid> = sqlx::query_scalar("SELECT project_id FROM project_sandboxes WHERE project_id = $1 AND sandbox_id IS NULL FOR UPDATE")
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?;
    if waiting.is_none() {
        return Ok(None);
    }
    let taken: Option<String> = sqlx::query_scalar(
        "DELETE FROM warm_sandboxes WHERE id = (SELECT id FROM warm_sandboxes WHERE state = 'ready' AND provider = $1 AND starter_hash = $2 \
         ORDER BY created_at LIMIT 1 FOR UPDATE SKIP LOCKED) RETURNING sandbox_id",
    )
    .bind(provider)
    .bind(&starter.hash)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(sandbox_id) = taken else { return Ok(None) };
    sqlx::query("UPDATE project_sandboxes SET sandbox_id = $2, synced_version = 0, synced_manifest = $3, deps_hash = NULL WHERE project_id = $1")
        .bind(project_id)
        .bind(&sandbox_id)
        .bind(starter.held())
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Some(SandboxId(sandbox_id)))
}

pub async fn throw_away(conn: &mut PgConnection, ids: &[Uuid]) -> Result<u64, sqlx::Error> {
    let gone = sqlx::query(
        "WITH gone AS (DELETE FROM warm_sandboxes WHERE id = ANY($1) RETURNING provider, sandbox_id), \
         queued AS (INSERT INTO sandbox_deletions (provider, sandbox_id) SELECT provider, sandbox_id FROM gone WHERE sandbox_id IS NOT NULL ON CONFLICT (sandbox_id) DO NOTHING) \
         SELECT 1 FROM gone",
    )
    .bind(ids)
    .execute(conn)
    .await?;
    Ok(gone.rows_affected())
}

pub async fn throw_all_away(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    let all: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM warm_sandboxes").fetch_all(&mut *conn).await?;
    throw_away(&mut conn, &all).await
}

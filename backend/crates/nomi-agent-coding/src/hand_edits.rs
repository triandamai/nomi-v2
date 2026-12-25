use sqlx::{Connection, PgConnection, Postgres, Transaction};
use uuid::Uuid;

use nomi_storage::ProjectStore;

use crate::files::{
    bump_files_version_by, content_sha, guess_content_type, keep_blobs, project_file_key, record_version, save_file, validate_path,
};

pub const MAX_FILES_AT_ONCE: usize = 20;
const MAX_NOTES_PER_FILE: usize = 40;
const MAX_NOTE_CHARS: usize = 200;
const NOTES_IN_BRIEF: i64 = 20;
const SOMEONE: &str = "Someone";

pub struct HandEdit {
    pub path: String,
    pub content: String,
    pub expected: Option<String>,
    pub what: Vec<String>,
}

pub enum HandSave {
    Saved { version: i64, before: i64 },
    Changed(Vec<String>),
}

#[derive(sqlx::FromRow)]
struct Note {
    path: String,
    who: Option<String>,
    what: Vec<String>,
}

const NOTES: &str = "SELECT e.path, e.what, \
     COALESCE(NULLIF(up.display_name, ''), split_part(COALESCE(w.email, g.email, ''), '@', 1)) AS who \
     FROM project_hand_edits e \
     LEFT JOIN user_profiles up ON up.user_id = e.user_id \
     LEFT JOIN web_credentials w ON w.user_id = e.user_id \
     LEFT JOIN google_identities g ON g.user_id = e.user_id \
     WHERE e.project_id = $1";

impl Note {
    fn who(&self) -> &str {
        self.who.as_deref().filter(|who| !who.is_empty()).unwrap_or(SOMEONE)
    }

    fn what(&self) -> String {
        if self.what.is_empty() { String::new() } else { format!(" ({})", self.what.join("; ")) }
    }
}

pub async fn hold_files(conn: &mut PgConnection, project_id: Uuid) -> Result<Transaction<'_, Postgres>, String> {
    let mut held = conn.begin().await.map_err(|e| e.to_string())?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('project-files:' || $1::text))")
        .bind(project_id)
        .execute(&mut *held)
        .await
        .map_err(|e| e.to_string())?;
    Ok(held)
}

pub async fn save_by_hand(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
    user_id: Uuid,
    files: Vec<HandEdit>,
) -> Result<HandSave, String> {
    for file in &files {
        validate_path(&file.path)?;
    }
    let mut held = hold_files(conn, project_id).await?;
    let mut originals = Vec::with_capacity(files.len());
    let mut changed = Vec::new();
    for file in &files {
        let now = storage.get_bytes(&project_file_key(project_id, &file.path)).await.map_err(|e| e.to_string())?;
        if now.as_deref().map(content_sha) != file.expected {
            changed.push(file.path.clone());
        }
        originals.push(now);
    }
    if !changed.is_empty() {
        return Ok(HandSave::Changed(changed));
    }
    let before = keep_current_version(&mut held, storage, project_id).await?;
    if let Err(e) = write_all(&mut held, storage, project_id, user_id, &files, before).await {
        drop(held);
        put_back(storage, project_id, &files, originals).await;
        return Err(e);
    }
    let version = bump_files_version_by(&mut held, project_id, user_id).await.map_err(|e| e.to_string())?;
    held.commit().await.map_err(|e| e.to_string())?;
    Ok(HandSave::Saved { version, before })
}

async fn write_all(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid, user_id: Uuid, files: &[HandEdit], before: i64) -> Result<(), String> {
    for file in files {
        save_file(conn, storage, project_id, &file.path, &file.content).await?;
        note(conn, project_id, before + 1, user_id, &file.path, &file.what).await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

async fn put_back(storage: &ProjectStore, project_id: Uuid, files: &[HandEdit], originals: Vec<Option<Vec<u8>>>) {
    for (file, original) in files.iter().zip(originals) {
        let key = project_file_key(project_id, &file.path);
        let undone = match original {
            Some(bytes) => storage.put_bytes(&key, bytes, guess_content_type(&file.path)).await,
            None => storage.delete_object(&key).await,
        };
        if let Err(e) = undone {
            tracing::error!(%project_id, path = %file.path, error = %e, "couldn't put a file back after a failed save");
        }
    }
}

pub async fn keep_current_version(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid) -> Result<i64, String> {
    let (version, kept): (i64, bool) = sqlx::query_as(
        "SELECT p.version, EXISTS (SELECT 1 FROM project_versions v WHERE v.project_id = p.id AND v.version = p.version) FROM projects p WHERE p.id = $1",
    )
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    if !kept {
        keep_blobs(conn, storage, project_id).await;
        record_version(conn, project_id, version, None, None).await.map_err(|e| e.to_string())?;
    }
    Ok(version)
}

pub async fn note(conn: &mut PgConnection, project_id: Uuid, version: i64, user_id: Uuid, path: &str, what: &[String]) -> Result<(), sqlx::Error> {
    let what: Vec<String> = what.iter().take(MAX_NOTES_PER_FILE).map(|line| one_line(line)).filter(|line| !line.is_empty()).collect();
    sqlx::query("INSERT INTO project_hand_edits (project_id, version, path, user_id, what) VALUES ($1, $2, $3, $4, $5)")
        .bind(project_id)
        .bind(version)
        .bind(path)
        .bind(user_id)
        .bind(what)
        .execute(conn)
        .await?;
    Ok(())
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_NOTE_CHARS).collect()
}

pub(crate) async fn unseen(conn: &mut PgConnection, project_id: Uuid, path: &str) -> Result<Vec<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM project_hand_edits WHERE project_id = $1 AND path = $2 AND seen_at IS NULL")
        .bind(project_id)
        .bind(path)
        .fetch_all(conn)
        .await
}

pub(crate) async fn mark_seen(conn: &mut PgConnection, edits: &[i64]) -> Result<(), sqlx::Error> {
    if edits.is_empty() {
        return Ok(());
    }
    sqlx::query("UPDATE project_hand_edits SET seen_at = now() WHERE id = ANY($1)").bind(edits).execute(conn).await?;
    Ok(())
}

pub(crate) async fn refuse_unseen(conn: &mut PgConnection, project_id: Uuid, paths: &[&str]) -> Result<(), String> {
    let notes: Vec<Note> = sqlx::query_as(&format!("{NOTES} AND e.seen_at IS NULL AND e.path = ANY($2) ORDER BY e.id"))
        .bind(project_id)
        .bind(paths)
        .fetch_all(conn)
        .await
        .map_err(|e| e.to_string())?;
    if notes.is_empty() {
        return Ok(());
    }
    let changes: Vec<String> = notes.iter().map(|note| format!("{} changed {} by hand{}.", note.who(), note.path, note.what())).collect();
    Err(format!(
        "Nothing was written. {} You haven't seen it yet. Open it with read_file, keep their change, then try again.",
        changes.join(" ")
    ))
}

pub(crate) async fn brief_section(conn: &mut PgConnection, project_id: Uuid) -> Option<String> {
    let mut notes: Vec<Note> = sqlx::query_as(&format!("{NOTES} ORDER BY e.id DESC LIMIT $2"))
        .bind(project_id)
        .bind(NOTES_IN_BRIEF)
        .fetch_all(conn)
        .await
        .unwrap_or_default();
    if notes.is_empty() {
        return None;
    }
    notes.reverse();
    let lines: String = notes.iter().map(|note| format!("- {} changed {}{}\n", note.who(), note.path, note.what())).collect();
    Some(format!("## Changed by hand\nPeople made these changes themselves. Keep them, unless the person asks for something else.\n{lines}\n"))
}

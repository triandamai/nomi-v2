//! How Koda's changes to files are saved: every change of a group is made on what was read once,
//! then each file goes to the storage once, all of them at the same time, as one version.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use futures_util::future::BoxFuture;
use futures_util::stream::{self, StreamExt};
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_agent_core::code_interactor::{CodeContext, FileChange, FileEditRequest, FileWriteResult, FileWriteSpec};
use nomi_storage::ProjectStore;

use crate::files::{
    binary_note, bump_files_version, content_sha, guess_content_type, keep_blobs, lines_that_stay, note_first_page, project_file_key, read_body,
    validate_path, verify_project_access, version_blob_key, with_what_must_stay, FileBody, FILES_AT_ONCE, MAX_FILES, MAX_FILE_BYTES, REWRITE_WORTH_STOPPING_LINES,
};
use crate::hand_edits::{hold_files, refuse_unseen};

type Saved = Result<FileWriteResult, String>;

/// The project's files as a group of changes leaves them, before any of it is saved.
pub(crate) struct Draft<'a> {
    storage: &'a ProjectStore,
    project_id: Uuid,
    bodies: HashMap<String, Result<Option<FileBody>, String>>,
}

impl<'a> Draft<'a> {
    pub(crate) async fn read(storage: &'a ProjectStore, project_id: Uuid, paths: impl IntoIterator<Item = String>) -> Draft<'a> {
        let paths: HashSet<String> = paths.into_iter().collect();
        let bodies = stream::iter(paths)
            .map(|path| async move {
                let body = read_body(storage, project_id, &path).await;
                (path, body)
            })
            .buffer_unordered(FILES_AT_ONCE)
            .collect()
            .await;
        Self { storage, project_id, bodies }
    }

    pub(crate) fn text(&self, path: &str) -> Result<Option<&str>, String> {
        match self.bodies.get(path) {
            Some(Ok(Some(FileBody::Text(text)))) => Ok(Some(text)),
            Some(Err(why)) => Err(why.clone()),
            _ => Ok(None),
        }
    }

    pub(crate) async fn has(&self, path: &str) -> Result<bool, String> {
        match self.bodies.get(path) {
            Some(Ok(body)) => Ok(body.is_some()),
            Some(Err(why)) => Err(why.clone()),
            None => Ok(read_body(self.storage, self.project_id, path).await?.is_some()),
        }
    }

    /// The content to save for a whole new file: refused when an edit would do, and with what the
    /// page may not lose put back.
    pub(crate) async fn rewritten(&self, path: &str, content: String) -> Result<String, String> {
        let Some(before) = self.text(path)? else { return Ok(content) };
        refuse_rewrite(path, before, &content)?;
        with_what_must_stay(self, path, before, content).await
    }

    async fn write(&self, held: &mut PgConnection, file: &FileWriteSpec) -> Saved {
        refuse_unseen(held, self.project_id, &[&file.path]).await?;
        let content = self.rewritten(&file.path, file.content.clone()).await?;
        Ok(FileWriteResult { path: file.path.clone(), content, previous_content: self.text(&file.path)?.map(str::to_string) })
    }

    async fn edit(&self, req: &FileEditRequest) -> Saved {
        if let Some(Ok(Some(FileBody::Binary(bytes)))) = self.bodies.get(&req.path) {
            return Err(binary_note(&req.path, bytes.len()));
        }
        let Some(current) = self.text(&req.path)? else { return Err(format!("{} doesn't exist; use write_file to create it", req.path)) };
        let updated = match (current.matches(&req.old_string).count(), req.replace_all) {
            (0, _) => return Err(format!("old_string isn't in {}. Read the file and copy the text exactly, including spaces and tabs.", req.path)),
            (1, _) | (_, true) => current.replace(&req.old_string, &req.new_string),
            (n, false) => return Err(format!("old_string is in {} {n} times. Add surrounding lines to make it unique, or set replace_all.", req.path)),
        };
        let content = with_what_must_stay(self, &req.path, current, updated).await?;
        Ok(FileWriteResult { path: req.path.clone(), content, previous_content: Some(current.to_string()) })
    }

    async fn change(&mut self, held: &mut PgConnection, change: &FileChange) -> Saved {
        check(change)?;
        let made = match change {
            FileChange::Write(file) => self.write(held, file).await?,
            FileChange::Edit(req) => self.edit(req).await?,
        };
        check_size(&made.path, &made.content)?;
        self.bodies.insert(made.path.clone(), Ok(Some(FileBody::Text(made.content.clone()))));
        Ok(made)
    }
}

fn check(change: &FileChange) -> Result<(), String> {
    validate_path(change.path())?;
    match change {
        FileChange::Edit(req) if req.old_string.is_empty() => Err("old_string is empty; use write_file to write a whole file".to_string()),
        _ => Ok(()),
    }
}

fn check_size(path: &str, content: &str) -> Result<(), String> {
    if content.len() > MAX_FILE_BYTES {
        return Err(format!("{path} is {} KB; files can be at most {} KB", content.len() / 1024, MAX_FILE_BYTES / 1024));
    }
    Ok(())
}

fn refuse_rewrite(path: &str, before: &str, content: &str) -> Result<(), String> {
    let (stay, all) = lines_that_stay(before, content);
    if before == content || all < REWRITE_WORTH_STOPPING_LINES || stay * 3 < all * 2 {
        return Ok(());
    }
    Err(format!(
        "Not saved: {path} already exists, and {stay} of its {all} lines would stay the same. Change only what differs with edit_file, \
         one call for each place, all in one go. Rewriting a whole page loses details that were already right."
    ))
}

/// Puts a file's content where the project reads it and, by its hash, where its versions do.
/// Returns the hash.
pub(crate) async fn upload(storage: &ProjectStore, project_id: Uuid, path: &str, content: &[u8]) -> Result<String, String> {
    let content_type = guess_content_type(path);
    let sha = content_sha(content);
    let (key, version_key) = (project_file_key(project_id, path), version_blob_key(project_id, &sha));
    let (live, kept) = futures_util::future::join(
        storage.put_bytes(&key, content.to_vec(), content_type),
        storage.put_bytes(&version_key, content.to_vec(), content_type),
    )
    .await;
    live.and(kept).map_err(|e| {
        tracing::error!(%project_id, %path, error = %e, "failed to save file to project storage");
        format!("failed to save {path} to storage: {e}")
    })?;
    Ok(sha)
}

/// Why the plan or the project has no room for `files`, if it hasn't.
async fn no_room(held: &mut PgConnection, project_id: Uuid, files: &[(String, String)]) -> Result<Option<String>, String> {
    let paths: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    let (count, replaced, replaced_bytes): (i64, i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE path = ANY($2)), COALESCE(sum(size_bytes) FILTER (WHERE path = ANY($2)), 0)::bigint \
         FROM project_files WHERE project_id = $1",
    )
    .bind(project_id)
    .bind(&paths)
    .fetch_one(&mut *held)
    .await
    .map_err(|e| e.to_string())?;
    let bytes: i64 = files.iter().map(|(_, content)| content.len() as i64).sum();
    if let Err(hit) = nomi_usage::entitlements::check_project_storage_in(held, project_id, bytes - replaced_bytes).await.map_err(|e| e.to_string())? {
        return Ok(Some(hit.message()));
    }
    let new = files.len() as i64 - replaced;
    Ok((new > 0 && count + new > MAX_FILES).then(|| format!("the project already has {MAX_FILES} files, the most it can hold")))
}

enum Group {
    Done(Vec<Saved>),
    NoRoom(String),
}

/// Makes `changes` in order and saves them together. One answer for each, in the same order: a
/// change that can't be made, or a file the storage refuses, leaves the others saved.
pub async fn change_files_typed(conn: &mut PgConnection, storage: &ProjectStore, ctx: CodeContext, changes: Vec<FileChange>) -> Vec<Saved> {
    match change_together(conn, storage, ctx, &changes).await {
        Ok(Group::Done(saved)) => saved,
        Ok(Group::NoRoom(why)) if changes.len() == 1 => vec![Err(why)],
        // Not all of it fits, so as many as do are saved, first come first served.
        Ok(Group::NoRoom(_)) => {
            let mut saved = Vec::with_capacity(changes.len());
            for change in &changes {
                saved.push(change_one(conn, storage, ctx, change).await);
            }
            saved
        }
        Err(why) => changes.iter().map(|_| Err(why.clone())).collect(),
    }
}

pub(crate) async fn change_one(conn: &mut PgConnection, storage: &ProjectStore, ctx: CodeContext, change: &FileChange) -> Saved {
    match change_together(conn, storage, ctx, std::slice::from_ref(change)).await? {
        Group::Done(mut saved) => saved.pop().unwrap_or_else(|| Err("nothing was changed".to_string())),
        Group::NoRoom(why) => Err(why),
    }
}

/// Boxed: the storage's futures are nested so deep that holding them inline in every caller goes
/// past the compiler's limit.
fn change_together<'a>(conn: &'a mut PgConnection, storage: &'a ProjectStore, ctx: CodeContext, changes: &'a [FileChange]) -> BoxFuture<'a, Result<Group, String>> {
    Box::pin(change_at_once(conn, storage, ctx, changes))
}

async fn change_at_once(conn: &mut PgConnection, storage: &ProjectStore, ctx: CodeContext, changes: &[FileChange]) -> Result<Group, String> {
    let project_id = ctx.project_id;
    let mut time = Time::start();
    verify_project_access(conn, ctx).await?;
    let mut held = hold_files(conn, project_id).await?;
    let lock = time.lap();

    let valid: Vec<&FileChange> = changes.iter().filter(|change| check(change).is_ok()).collect();
    let known = known_files(&mut held, project_id, valid.iter().map(|change| change.path()).collect()).await?;
    let to_read = valid.iter().filter(|change| matches!(change, FileChange::Edit(_)) || known.contains(change.path())).map(|change| change.path().to_string());
    let mut draft = Draft::read(storage, project_id, to_read).await;
    let read = time.lap();

    let mut saved: Vec<Saved> = Vec::with_capacity(changes.len());
    for change in changes {
        saved.push(draft.change(&mut held, change).await);
    }
    let files = last_of_each(&saved);
    if files.is_empty() {
        return Ok(Group::Done(saved));
    }
    if let Some(why) = no_room(&mut held, project_id, &files).await? {
        return Ok(Group::NoRoom(why));
    }
    time.lap();

    let uploads: Vec<(String, usize, Result<String, String>)> = stream::iter(files)
        .map(|(path, content)| async move {
            let sha = upload(storage, project_id, &path, content.as_bytes()).await;
            (path, content.len(), sha)
        })
        .buffered(FILES_AT_ONCE)
        .collect()
        .await;
    let upload = time.lap();

    let mut rows: (Vec<&str>, Vec<&str>, Vec<i32>, Vec<&str>) = Default::default();
    for (path, size, sha) in &uploads {
        match sha {
            Ok(sha) => {
                rows.0.push(path);
                rows.1.push(guess_content_type(path));
                rows.2.push(*size as i32);
                rows.3.push(sha);
            }
            Err(why) => {
                for change in saved.iter_mut().filter(|change| change.as_ref().is_ok_and(|made| &made.path == path)) {
                    *change = Err(why.clone());
                }
            }
        }
    }
    if rows.0.is_empty() {
        return Ok(Group::Done(saved));
    }
    sqlx::query(
        "INSERT INTO project_files (project_id, path, content_type, size_bytes, blob_sha) \
         SELECT $1, * FROM UNNEST($2::text[], $3::text[], $4::int[], $5::text[]) \
         ON CONFLICT (project_id, path) DO UPDATE SET content_type = EXCLUDED.content_type, size_bytes = EXCLUDED.size_bytes, \
         blob_sha = EXCLUDED.blob_sha, updated_at = now()",
    )
    .bind(project_id)
    .bind(&rows.0)
    .bind(&rows.1)
    .bind(&rows.2)
    .bind(&rows.3)
    .execute(&mut *held)
    .await
    .map_err(|e| e.to_string())?;
    keep_blobs(&mut held, storage, project_id).await;
    bump_files_version(&mut held, project_id).await.map_err(|e| e.to_string())?;
    held.commit().await.map_err(|e| e.to_string())?;
    note_first_page(conn, project_id, &rows.0).await;
    let record = time.lap();
    tracing::info!(
        %project_id,
        changes = changes.len(),
        files = rows.0.len(),
        lock_ms = ms(lock),
        read_ms = ms(read),
        upload_ms = ms(upload),
        record_ms = ms(record),
        "saved project files"
    );
    Ok(Group::Done(saved))
}

async fn known_files(held: &mut PgConnection, project_id: Uuid, paths: Vec<&str>) -> Result<HashSet<String>, String> {
    let known: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 AND path = ANY($2)")
        .bind(project_id)
        .bind(paths)
        .fetch_all(held)
        .await
        .map_err(|e| e.to_string())?;
    Ok(known.into_iter().collect())
}

/// Each changed file once, as the last change to it left it.
fn last_of_each(saved: &[Saved]) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = Vec::new();
    for made in saved.iter().flatten() {
        match files.iter_mut().find(|(path, _)| *path == made.path) {
            Some((_, content)) => content.clone_from(&made.content),
            None => files.push((made.path.clone(), made.content.clone())),
        }
    }
    files
}

struct Time(Instant);

impl Time {
    fn start() -> Self {
        Self(Instant::now())
    }

    fn lap(&mut self) -> Duration {
        std::mem::replace(&mut self.0, Instant::now()).elapsed()
    }
}

fn ms(time: Duration) -> u64 {
    time.as_millis() as u64
}

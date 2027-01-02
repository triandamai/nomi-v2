use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use nomi_agent_core::content_block::{AppPicture, PictureState};
use nomi_agent_core::prompts::{CUT_OUT_HAS_A_GROUND, CUT_OUT_OPTION, CUT_OUT_RULES, MAKE_PICTURES_DESCRIPTION, PICTURES_BEING_MADE, PICTURES_LEFT_OUT, PICTURES_USED_UP, PICTURE_IN_SIMPLE_WORDS, PICTURE_RULES};
use nomi_agent_core::realtime::{MqttPublisher, StreamEnvelope};
use nomi_agent_core::{design_artifact, design_handoff, design_images, ContentBlock, Db, ToolOutcome};
use nomi_llm::ToolDefinition;
use nomi_storage::blob::attachment_store;
use nomi_storage::{project_media_key, ProjectStore};
use nomi_tools_images::{Cost, ImageError, ImageErrorCode, Made, Maker, Wish};
use nomi_usage::pictures::PicturesThisMonth;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::files::{bump_files_version, join_current_version, owned_project_id, project_file_key, save_bytes, validate_path};
use crate::scaffolds::{default_scaffold, STATIC_STACK};

pub const MAKE_PICTURES_TOOL_NAME: &str = "make_pictures";

const MOST_AT_ONCE: usize = 8;
const MOST_IN_THE_FIRST_VERSION: i64 = 8;
const MOST_TRIES: i32 = 2;
const LONGEST_WORDS: usize = 800;
const LONGEST_NAME_WORDS: usize = 8;
const LONGEST_SIDE: u32 = 1600;
const MOST_BYTES: usize = 250 * 1024;
const DUE_AT_ONCE: i64 = 8;
const USUAL_SHAPE: &str = "4:3";
const GIVEN_UP_AFTER_MINUTES: i32 = 5;
const LOOK_AGAIN: Duration = Duration::from_secs(1);
const COMPONENT: [&str; 2] = ["src/lib/components/ui/picture/picture.svelte", "src/lib/components/ui/picture/index.ts"];

struct Wanted {
    path: String,
    prompt: String,
    alt: String,
    shape: &'static str,
    large: bool,
    cut_out: bool,
    source_path: Option<String>,
}

#[derive(sqlx::FromRow)]
struct Due {
    id: Uuid,
    batch_id: Uuid,
    project_id: Uuid,
    session_id: Option<Uuid>,
    user_id: Uuid,
    paid_by: Uuid,
    path: String,
    prompt: String,
    alt: String,
    shape: String,
    large: bool,
    cut_out: bool,
    source_path: Option<String>,
    tries: i32,
}

pub fn make_pictures_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: MAKE_PICTURES_TOOL_NAME.to_string(),
        description: MAKE_PICTURES_DESCRIPTION.to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": { "type": "string" },
                "style": { "type": "string", "description": "One line every picture shares: the light, the colours of this app, the mood" },
                "pictures": {
                    "type": "array",
                    "maxItems": MOST_AT_ONCE,
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": { "type": "string", "description": "Its file name without an ending, like es-kopi-susu" },
                            "shows": { "type": "string", "description": "What is in the picture, seen from where, in English" },
                            "alt": { "type": "string", "description": "What it shows for someone who can't see it, in the app's language" },
                            "shape": { "type": "string", "enum": nomi_tools_images::ASPECT_RATIOS },
                            "large": { "type": "boolean", "description": "True only for the one picture that fills the width of a page" },
                            "cut_out": { "type": "boolean", "description": CUT_OUT_OPTION },
                            "change": { "type": "string", "description": "A picture already in the project to start from, by its path" }
                        },
                        "required": ["name", "shows", "alt", "shape"]
                    }
                }
            },
            "required": ["project_id", "style", "pictures"]
        }),
    }
}

pub async fn can_be_made(conn: &mut PgConnection, session_id: Uuid, user_id: Uuid) -> bool {
    if !nomi_tools_images::is_ready(conn).await {
        return false;
    }
    let paid_by = nomi_usage::billing_user_for_session_in(conn, session_id, user_id).await;
    nomi_usage::pictures::this_month(conn, paid_by).await.is_ok_and(|month| month.limit > 0)
}

pub async fn could_still_be_asked_for(conn: &mut PgConnection, project_id: Uuid, session_id: Uuid, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let asked: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM app_pictures WHERE project_id = $1)").bind(project_id).fetch_one(&mut *conn).await?;
    Ok(!asked && can_be_made(conn, session_id, user_id).await)
}

pub async fn ask(conn: &mut PgConnection, storage: &ProjectStore, session_id: Uuid, user_id: Uuid, input: &Value) -> Result<ToolOutcome, String> {
    let project_id = owned_project_id(conn, user_id, input).await?;
    let (stack, first_build): (String, bool) = sqlx::query_as(
        "SELECT p.stack, EXISTS (SELECT 1 FROM build_journeys j WHERE j.project_id = p.id AND j.first_version_at IS NULL) FROM projects p WHERE p.id = $1",
    )
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    let wanted = wanted(input, &stack)?;
    keeps_the_persons_own(conn, project_id, &wanted).await?;
    if first_build {
        let asked: i64 = sqlx::query_scalar("SELECT count(*) FROM app_pictures WHERE project_id = $1").bind(project_id).fetch_one(&mut *conn).await.map_err(|e| e.to_string())?;
        if asked + wanted.len() as i64 > MOST_IN_THE_FIRST_VERSION {
            return Err(format!("the first version has at most {MOST_IN_THE_FIRST_VERSION} pictures and {asked} were asked for already. Build the rest without one"));
        }
    }
    let paid_by = nomi_usage::billing_user_for_session_in(conn, session_id, user_id).await;
    let month = nomi_usage::pictures::this_month(conn, paid_by).await.map_err(|e| e.to_string())?;
    let left = usize::try_from(month.left()).unwrap_or_default();
    if left == 0 {
        return Err(PICTURES_USED_UP.replace("{limit}", &month.limit.to_string()));
    }
    let (made, left_out) = wanted.split_at(left.min(wanted.len()));
    let batch_id = Uuid::new_v4();
    for picture in made {
        put_in_line(conn, batch_id, project_id, Some(session_id), user_id, paid_by, picture).await.map_err(|e| e.to_string())?;
    }
    let has_component = stack != STATIC_STACK && add_component(conn, storage, project_id, &stack).await?;
    let places: Vec<String> = made.iter().map(|picture| format!("- {}", picture.tag(has_component))).collect();
    let mut told = format!("{}\n{}", PICTURES_BEING_MADE.replace("{import}", if has_component { " with `import { Picture } from '#lib/components/ui/picture/index.ts';`" } else { "" }), places.join("\n"));
    if !left_out.is_empty() {
        let names: Vec<&str> = left_out.iter().map(|picture| picture.path.as_str()).collect();
        told.push_str(&format!("\n{}", PICTURES_LEFT_OUT.replace("{paths}", &names.join(", "))));
    }
    let pictures = made.iter().map(|picture| AppPicture { path: picture.path.clone(), alt: picture.alt.clone(), shape: picture.shape.to_string(), state: PictureState::Waiting }).collect();
    Ok(ToolOutcome { display_text: told, block: Some(ContentBlock::AppPictures { project_id, batch_id, pictures }), media: Vec::new() })
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Asked {
    pub id: Uuid,
    pub path: String,
    pub alt: String,
    pub shape: String,
    pub state: String,
}

#[derive(Debug)]
pub enum Refused {
    NotSetUp,
    UsedUp,
    NoSuchPicture,
    NoWords,
    Failed(sqlx::Error),
}

impl From<sqlx::Error> for Refused {
    fn from(e: sqlx::Error) -> Self {
        Refused::Failed(e)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ByHand {
    pub shows: String,
    pub like: Option<String>,
    #[serde(default)]
    pub change: bool,
}

const ASKED: &str = "id, path, alt, shape, CASE state WHEN 'making' THEN 'waiting' ELSE state END AS state";

pub async fn asked_in(conn: &mut PgConnection, project_id: Uuid) -> Result<Vec<Asked>, sqlx::Error> {
    sqlx::query_as(&format!("SELECT {ASKED} FROM app_pictures WHERE project_id = $1 ORDER BY created_at DESC")).bind(project_id).fetch_all(conn).await
}

pub async fn month_of(conn: &mut PgConnection, project_id: Uuid, user_id: Uuid) -> Result<(Uuid, PicturesThisMonth), sqlx::Error> {
    let session_id: Option<Uuid> = sqlx::query_scalar("SELECT session_id FROM projects WHERE id = $1").bind(project_id).fetch_one(&mut *conn).await?;
    let paid_by = match session_id {
        Some(session_id) => nomi_usage::billing_user_for_session_in(conn, session_id, user_id).await,
        None => user_id,
    };
    Ok((paid_by, nomi_usage::pictures::this_month(conn, paid_by).await?))
}

pub async fn ask_by_hand(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid, user_id: Uuid, asked: ByHand) -> Result<Asked, Refused> {
    let shows: String = asked.shows.trim().chars().take(LONGEST_WORDS).collect();
    if shows.is_empty() {
        return Err(Refused::NoWords);
    }
    if !nomi_tools_images::is_ready(conn).await {
        return Err(Refused::NotSetUp);
    }
    let (paid_by, month) = month_of(conn, project_id, user_id).await?;
    if month.left() == 0 {
        return Err(Refused::UsedUp);
    }
    let stack: String = sqlx::query_scalar("SELECT stack FROM projects WHERE id = $1").bind(project_id).fetch_one(&mut *conn).await?;
    let taken: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 UNION SELECT path FROM app_pictures WHERE project_id = $1").bind(project_id).fetch_all(&mut *conn).await?;
    let there = asked.like.as_deref().and_then(|address| path_of(address, &taken));
    if asked.change && there.is_none() {
        return Err(Refused::NoSuchPicture);
    }
    let shape = match &there {
        Some(path) => storage.get_bytes(&project_file_key(project_id, path)).await.ok().flatten().and_then(|bytes| nomi_attachments::sides(&bytes)).map_or(USUAL_SHAPE, |(width, height)| nearest_shape(width, height)),
        None => USUAL_SHAPE,
    };
    let source_path = there.filter(|_| asked.change);
    let cut_out: bool = sqlx::query_scalar("SELECT COALESCE((SELECT cut_out FROM app_pictures WHERE project_id = $1 AND path = $2 ORDER BY created_at DESC LIMIT 1), false)").bind(project_id).bind(&source_path).fetch_one(&mut *conn).await?;
    let picture = Wanted {
        path: free_path(folder(&stack), &shows, ending(cut_out), &taken),
        prompt: format!("{shows}. {PICTURE_RULES}"),
        alt: shows,
        shape,
        large: false,
        cut_out,
        source_path,
    };
    let id = put_in_line(conn, Uuid::new_v4(), project_id, None, user_id, paid_by, &picture).await?;
    Ok(sqlx::query_as(&format!("SELECT {ASKED} FROM app_pictures WHERE id = $1")).bind(id).fetch_one(conn).await?)
}

fn path_of(address: &str, paths: &[String]) -> Option<String> {
    let address = address.split(['?', '#']).next()?.trim_start_matches('/');
    ["static/", "public/", ""].iter().map(|folder| format!("{folder}{address}")).find(|path| paths.contains(path))
}

fn nearest_shape(width: u32, height: u32) -> &'static str {
    let wanted = (f64::from(width.max(1)) / f64::from(height.max(1))).ln();
    let off = |shape: &str| {
        let (across, down) = shape.split_once(':').unwrap_or(("1", "1"));
        let ratio = across.parse::<f64>().unwrap_or(1.0) / down.parse::<f64>().unwrap_or(1.0);
        (ratio.ln() - wanted).abs()
    };
    nomi_tools_images::ASPECT_RATIOS.into_iter().min_by(|one, other| off(one).total_cmp(&off(other))).unwrap_or(USUAL_SHAPE)
}

fn ending(cut_out: bool) -> &'static str {
    if cut_out {
        "webp"
    } else {
        "jpg"
    }
}

fn free_path(folder: &str, words: &str, ending: &str, taken: &[String]) -> String {
    let plain = file_name(words);
    let plain = if plain.is_empty() { "gambar" } else { plain.as_str() };
    let one = format!("{folder}/{plain}.{ending}");
    let mut free = one;
    let mut count = 2;
    while taken.contains(&free) {
        free = format!("{folder}/{plain}-{count}.{ending}");
        count += 1;
    }
    free
}

fn file_name(words: &str) -> String {
    let dashed: String = words.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' }).collect();
    dashed.split_whitespace().take(LONGEST_NAME_WORDS).collect::<Vec<_>>().join("-")
}

async fn put_in_line(conn: &mut PgConnection, batch_id: Uuid, project_id: Uuid, session_id: Option<Uuid>, user_id: Uuid, paid_by: Uuid, picture: &Wanted) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO app_pictures (batch_id, project_id, session_id, user_id, paid_by, path, prompt, alt, shape, large, source_path, cut_out, by_hand) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $3 IS NULL) RETURNING id",
    )
    .bind(batch_id)
    .bind(project_id)
    .bind(session_id)
    .bind(user_id)
    .bind(paid_by)
    .bind(&picture.path)
    .bind(&picture.prompt)
    .bind(&picture.alt)
    .bind(picture.shape)
    .bind(picture.large)
    .bind(&picture.source_path)
    .bind(picture.cut_out)
    .fetch_one(conn)
    .await
}

impl Wanted {
    fn tag(&self, has_component: bool) -> String {
        let shape = self.shape.replace(':', "/");
        let alt = self.alt.replace('"', "&quot;");
        let src = address(&self.path);
        if has_component {
            let ground = if self.cut_out { " class=\"bg-transparent\"" } else { "" };
            format!("<Picture src=\"{src}\" alt=\"{alt}\" shape=\"{shape}\"{ground} />")
        } else {
            format!("<img src=\"{src}\" alt=\"{alt}\" style=\"aspect-ratio: {shape}\">")
        }
    }
}

fn folder(stack: &str) -> &'static str {
    match stack {
        STATIC_STACK => "images",
        "react" | "vue" | "astro" => "public/images",
        _ => "static/images",
    }
}

pub fn address(path: &str) -> &str {
    path.strip_prefix("static").or_else(|| path.strip_prefix("public")).unwrap_or(path)
}

fn wanted(input: &Value, stack: &str) -> Result<Vec<Wanted>, String> {
    let text = |from: &Value, field: &str| from.get(field).and_then(Value::as_str).map(|words| words.trim().chars().take(LONGEST_WORDS).collect::<String>()).filter(|words| !words.is_empty());
    let style = text(input, "style").ok_or("style is one line that every picture shares")?;
    let asked = input.get("pictures").and_then(Value::as_array).ok_or("pictures is a list of the pictures to make")?;
    if asked.is_empty() || asked.len() > MOST_AT_ONCE {
        return Err(format!("ask for 1 to {MOST_AT_ONCE} pictures at once"));
    }
    let mut pictures: Vec<Wanted> = Vec::with_capacity(asked.len());
    for picture in asked {
        let name = file_name(&text(picture, "name").ok_or("every picture needs a name")?);
        let cut_out = picture.get("cut_out").and_then(Value::as_bool).unwrap_or(false);
        let path = format!("{}/{name}.{}", folder(stack), ending(cut_out));
        validate_path(&path)?;
        if name.is_empty() || pictures.iter().any(|other| other.path == path) {
            return Err(format!("every picture needs a name of its own, not \"{name}\""));
        }
        let shows = text(picture, "shows").ok_or_else(|| format!("{path} doesn't say what it shows"))?;
        let alt = text(picture, "alt").ok_or_else(|| format!("{path} has no alt text"))?;
        pictures.push(Wanted {
            path,
            prompt: format!("{shows}. {style}. {PICTURE_RULES}"),
            alt,
            shape: nomi_tools_images::aspect_ratio(picture.get("shape").and_then(Value::as_str)),
            large: picture.get("large").and_then(Value::as_bool).unwrap_or(false),
            cut_out,
            source_path: text(picture, "change"),
        });
    }
    Ok(pictures)
}

async fn keeps_the_persons_own(conn: &mut PgConnection, project_id: Uuid, wanted: &[Wanted]) -> Result<(), String> {
    let paths: Vec<&str> = wanted.iter().map(|picture| picture.path.as_str()).collect();
    let theirs: Vec<String> = sqlx::query_scalar(
        "SELECT path FROM project_files f WHERE project_id = $1 AND path = ANY($2) \
           AND NOT EXISTS (SELECT 1 FROM app_pictures a WHERE a.project_id = f.project_id AND a.path = f.path)",
    )
    .bind(project_id)
    .bind(paths)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    if !theirs.is_empty() {
        return Err(format!("{} is already in the project and wasn't made by you. Use it as it is, or pick another name", theirs.join(", ")));
    }
    let sources: Vec<&str> = wanted.iter().filter_map(|picture| picture.source_path.as_deref()).collect();
    let there: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 AND path = ANY($2)").bind(project_id).bind(&sources).fetch_all(conn).await.map_err(|e| e.to_string())?;
    match sources.iter().find(|source| !there.iter().any(|path| path == *source)) {
        Some(missing) => Err(format!("there is no picture {missing} in the project to start from")),
        None => Ok(()),
    }
}

async fn add_component(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid, stack: &str) -> Result<bool, String> {
    let Some(starter) = default_scaffold(stack) else { return Ok(false) };
    let ours: Vec<_> = starter.files.iter().filter(|file| COMPONENT.contains(&file.path.as_str())).collect();
    if ours.len() < COMPONENT.len() {
        return Ok(false);
    }
    let there: i64 = sqlx::query_scalar("SELECT count(*) FROM project_files WHERE project_id = $1 AND path = ANY($2)").bind(project_id).bind(COMPONENT.as_slice()).fetch_one(&mut *conn).await.map_err(|e| e.to_string())?;
    if there < COMPONENT.len() as i64 {
        for file in ours {
            save_bytes(conn, storage, project_id, &file.path, file.content.as_bytes()).await?;
        }
        bump_files_version(conn, project_id).await.map_err(|e| e.to_string())?;
    }
    Ok(true)
}

impl Due {
    fn size(&self) -> &'static str {
        if self.large {
            "2K"
        } else {
            "1K"
        }
    }
}

pub async fn make_due(pool: &PgPool, storage: &ProjectStore, makers: &[Maker], mqtt: Option<&MqttPublisher>) -> Result<usize, sqlx::Error> {
    let due: Vec<Due> = sqlx::query_as(
        "UPDATE app_pictures SET state = 'making', tries = tries + 1, started_at = now() WHERE id IN ( \
             SELECT id FROM app_pictures WHERE state = 'waiting' OR (state = 'making' AND started_at < now() - make_interval(mins => $2)) \
             ORDER BY created_at LIMIT $1 FOR UPDATE SKIP LOCKED) \
         RETURNING id, batch_id, project_id, session_id, user_id, paid_by, path, prompt, alt, shape, large, cut_out, source_path, tries",
    )
    .bind(DUE_AT_ONCE)
    .bind(GIVEN_UP_AFTER_MINUTES)
    .fetch_all(pool)
    .await?;
    let settled = futures_util::future::join_all(due.iter().map(|picture| settle(pool, storage, makers, picture, mqtt))).await;
    for (picture, settled) in due.iter().zip(settled) {
        if let Err(why) = settled {
            tracing::warn!(picture = %picture.id, project_id = %picture.project_id, %why, "a picture couldn't be settled");
        }
    }
    Ok(due.len())
}

async fn settle(pool: &PgPool, storage: &ProjectStore, makers: &[Maker], picture: &Due, mqtt: Option<&MqttPublisher>) -> Result<(), String> {
    let makers = {
        let mut conn = pool.acquire().await.map_err(|e| e.to_string())?;
        let own = nomi_usage::pictures::model(&mut conn, picture.paid_by).await;
        nomi_tools_images::with_first(&mut conn, makers.to_vec(), own.as_deref()).await
    };
    let failed = match paint(storage, &makers, picture).await {
        Ok((maker, bytes, cost)) => keep(pool, storage, maker, picture, bytes, cost).await.err(),
        Err(e) if e.code == ImageErrorCode::Key => Some(e.to_string()),
        Err(e) if picture.tries < MOST_TRIES => {
            tracing::info!(picture = %picture.id, error = %e, "a picture is tried once more");
            sqlx::query("UPDATE app_pictures SET state = 'waiting', why = $2 WHERE id = $1").bind(picture.id).bind(e.to_string()).execute(pool).await.map_err(|e| e.to_string())?;
            return Ok(());
        }
        Err(e) => Some(e.to_string()),
    };
    let state = if failed.is_none() { PictureState::Made } else { PictureState::Failed };
    let mut conn = pool.acquire().await.map_err(|e| e.to_string())?;
    sqlx::query("UPDATE app_pictures SET state = $2, why = $3, done_at = now() WHERE id = $1").bind(picture.id).bind(state.as_str()).bind(&failed).execute(&mut *conn).await.map_err(|e| e.to_string())?;
    show_in_chat(&mut conn, picture, state, mqtt).await.map_err(|e| e.to_string())?;
    if let Some(publisher) = mqtt {
        let _ = publisher.try_publish_to(&format!("project/{}/stream", picture.project_id), &json!({ "kind": "PictureChanged", "id": picture.id, "path": picture.path, "state": state }));
    }
    Ok(())
}

async fn paint<'m>(storage: &ProjectStore, makers: &'m [Maker], picture: &Due) -> Result<(&'m Maker, Vec<u8>, Cost), ImageError> {
    let other = |detail: String| ImageError { code: ImageErrorCode::Other, detail };
    let source = match &picture.source_path {
        Some(path) => Some((mime_of(path), storage.get_bytes(&project_file_key(picture.project_id, path)).await.map_err(|e| other(e.to_string()))?.ok_or_else(|| other(format!("{path} is gone")))?)),
        None => None,
    };
    let simple = PICTURE_IN_SIMPLE_WORDS.replace("{alt}", &picture.alt);
    let words = if picture.tries < MOST_TRIES || source.is_some() { picture.prompt.as_str() } else { simple.as_str() };
    let prompt = if picture.cut_out { format!("{words} {CUT_OUT_RULES}") } else { words.to_string() };
    let mime = if picture.cut_out { "image/png" } else { nomi_tools_images::OUTPUT_MIME };
    let sources: Vec<(&str, &[u8])> = source.iter().map(|(mime, bytes)| (*mime, bytes.as_slice())).collect();
    let wish = Wish { prompt: &prompt, aspect: &picture.shape, size: picture.size(), mime, sources: &sources };
    let (maker, Made { bytes, cost, .. }) = nomi_tools_images::make(makers, &wish).await?;
    let (cut_out, shape) = (picture.cut_out, nomi_tools_images::sides_of(&picture.shape));
    let bytes = tokio::task::spawn_blocking(move || if cut_out { nomi_attachments::cut_out(&bytes, shape, nomi_attachments::MOST_BYTES_OF_A_CUT_OUT) } else { nomi_attachments::light_jpeg(&bytes, LONGEST_SIDE, MOST_BYTES) })
        .await
        .map_err(|e| other(e.to_string()))?
        .ok_or_else(|| ImageError { code: ImageErrorCode::NoImage, detail: if cut_out { CUT_OUT_HAS_A_GROUND } else { "it can't be opened" }.to_string() })?;
    Ok((maker, bytes, cost))
}

fn mime_of(path: &str) -> &'static str {
    match path.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        _ => "image/jpeg",
    }
}

async fn keep(pool: &PgPool, storage: &ProjectStore, maker: &Maker, picture: &Due, bytes: Vec<u8>, cost: Cost) -> Result<(), String> {
    let mut conn = pool.acquire().await.map_err(|e| e.to_string())?;
    let asked_by = (picture.user_id != picture.paid_by).then_some(picture.user_id);
    if let Err(e) = nomi_usage::record_image_for_actor(&mut conn, picture.paid_by, asked_by, picture.session_id, Some(crate::CODING_AGENT_TYPE), maker.service().as_str(), &maker.model, cost.output_tokens, cost.usd).await {
        tracing::error!(error = %e, picture = %picture.id, "a picture's usage couldn't be recorded");
    }
    save_bytes(&mut conn, storage, picture.project_id, &picture.path, &bytes).await?;
    if let Err(why) = add_to_media(&mut conn, picture, bytes).await {
        tracing::warn!(picture = %picture.id, project_id = %picture.project_id, %why, "a picture isn't in Files & Media");
    }
    join_current_version(&mut conn, picture.project_id, &picture.path).await.map_err(|e| e.to_string())
}

async fn add_to_media(conn: &mut PgConnection, picture: &Due, bytes: Vec<u8>) -> Result<(), String> {
    let name = picture.path.rsplit('/').next().unwrap_or(&picture.path);
    let id = Uuid::new_v4();
    let key = project_media_key(picture.project_id, id, name);
    let added = sqlx::query(
        "INSERT INTO project_media_files (id, project_id, name, content_type, category, size_bytes, storage_key, public_url, uploaded_by) \
         VALUES ($1, $2, $3, $8, 'image', $4, $5, $6, $7) ON CONFLICT (project_id, folder, name) DO NOTHING",
    )
    .bind(id)
    .bind(picture.project_id)
    .bind(name)
    .bind(bytes.len() as i64)
    .bind(&key)
    .bind(format!("/hooks/sites/{}/media/{id}/{name}", picture.project_id))
    .bind(picture.user_id)
    .bind(mime_of(name))
    .execute(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    if added.rows_affected() == 0 {
        return Ok(());
    }
    if let Err(e) = attachment_store().put_bytes(&key, bytes, mime_of(name)).await {
        sqlx::query("DELETE FROM project_media_files WHERE id = $1").bind(id).execute(conn).await.map_err(|e| e.to_string())?;
        return Err(e.to_string());
    }
    Ok(())
}

async fn show_in_chat(conn: &mut PgConnection, picture: &Due, state: PictureState, mqtt: Option<&MqttPublisher>) -> Result<(), sqlx::Error> {
    let Some(session_id) = picture.session_id else { return Ok(()) };
    let changed: Option<Uuid> = sqlx::query_scalar(
        "UPDATE messages SET content_blocks = (SELECT jsonb_agg(CASE WHEN block->>'batch_id' = $2 THEN jsonb_set(block, '{pictures}', \
             (SELECT jsonb_agg(CASE WHEN one->>'path' = $3 THEN one || jsonb_build_object('state', $4::text) ELSE one END ORDER BY place) FROM jsonb_array_elements(block->'pictures') WITH ORDINALITY AS p(one, place))) \
             ELSE block END ORDER BY position) FROM jsonb_array_elements(content_blocks) WITH ORDINALITY AS b(block, position)) \
         WHERE session_id = $1 AND content_blocks @> jsonb_build_array(jsonb_build_object('batch_id', $2::text)) RETURNING id",
    )
    .bind(session_id)
    .bind(picture.batch_id.to_string())
    .bind(&picture.path)
    .bind(state.as_str())
    .fetch_optional(conn)
    .await?;
    if let (Some(message_id), Some(publisher)) = (changed, mqtt) {
        let _ = publisher.publish(session_id, &StreamEnvelope::MessageUpdated { message_id }).await;
    }
    Ok(())
}

pub(crate) async fn bring_from_design(conn: &mut PgConnection, storage: &ProjectStore, session_id: Uuid, user_id: Uuid, project_id: Uuid, brief: String) -> Result<String, String> {
    let Some((_, package)) = design_handoff::for_builder(conn, session_id, user_id).await else { return Ok(brief) };
    let files = design_artifact::files(conn, session_id, package.artifact_version).await.map_err(|e| e.to_string())?;
    let named: BTreeSet<String> = files.iter().flat_map(|file| images_named_in(&file.content)).collect();
    if named.is_empty() {
        return Ok(brief);
    }
    let stack: String = sqlx::query_scalar("SELECT stack FROM projects WHERE id = $1").bind(project_id).fetch_one(&mut *conn).await.map_err(|e| e.to_string())?;
    let there: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 AND path LIKE $2")
        .bind(project_id)
        .bind(format!("{}/%", folder(&stack)))
        .fetch_all(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
    let mut told = brief;
    for file in named {
        let path = format!("{}/{file}", folder(&stack));
        if !there.contains(&path) {
            let kept = nomi_storage::blob::attachment_store().get_bytes(&design_images::key(session_id, &file)).await.map_err(|e| e.to_string())?;
            let Some(bytes) = kept else { continue };
            save_bytes(conn, storage, project_id, &path, &light(&file, bytes).await).await?;
            join_current_version(conn, project_id, &path).await.map_err(|e| e.to_string())?;
        }
        told = told.replace(&design_images::path_in_version(&file), address(&path));
    }
    Ok(told)
}

fn images_named_in(content: &str) -> impl Iterator<Item = String> + '_ {
    content.match_indices(design_images::PREFIX).filter_map(|(at, prefix)| {
        let rest = &content[at..];
        let end = rest[prefix.len()..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '.')).map_or(rest.len(), |length| prefix.len() + length);
        design_images::file_of(&rest[..end]).map(str::to_string)
    })
}

async fn light(file: &str, bytes: Vec<u8>) -> Vec<u8> {
    if !file.ends_with(".jpg") {
        return bytes;
    }
    let bytes = Arc::new(bytes);
    let theirs = bytes.clone();
    let smaller = tokio::task::spawn_blocking(move || nomi_attachments::light_jpeg(&theirs, LONGEST_SIDE, MOST_BYTES)).await.ok().flatten();
    smaller.unwrap_or_else(|| bytes.to_vec())
}

pub async fn wait_for(db: &mut Db, project_id: Uuid, at_most: Duration) {
    let until = tokio::time::Instant::now() + at_most;
    loop {
        let being_made = match db.conn().await {
            Ok(conn) => sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM app_pictures WHERE project_id = $1 AND state IN ('waiting', 'making'))").bind(project_id).fetch_one(&mut **conn).await.map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        let being_made = being_made.unwrap_or_else(|why| {
            tracing::warn!(%project_id, %why, "the pictures being made couldn't be looked up");
            false
        });
        db.rest();
        let left = until.saturating_duration_since(tokio::time::Instant::now());
        if !being_made || left.is_zero() {
            return;
        }
        tokio::time::sleep(left.min(LOOK_AGAIN)).await;
    }
}

use std::collections::HashMap;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::pictures::address;
use nomi_agent_core::build::BuiltPage;
use nomi_agent_core::code_interactor::CodeContext;
use nomi_agent_core::user_locale;
use nomi_auth::extractor::AuthClaims;
use nomi_i18n::Locale;
use nomi_render::pages::PageLook;

use crate::app::AppState;
use crate::app_check::AppPages;
use crate::project_ops::ShipyardAccess;
use crate::publish_data::{self, DataTable, TestData};
use crate::routes::deploy::{internal, project_files, require_admin, ApiError};

pub mod browser_code;
pub mod tables;

use tables::{meant_for_everyone, open_tables, OpenTable};

const MOST_SAID: usize = 5;
const SHORT_PAGE: usize = 400;
const ASKS_TO_SIGN_IN: [&str; 5] = ["masuk", "login", "log in", "sign in", "daftar dulu"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemId {
    TablesLocked,
    NoSecretInCode,
    PrivatePages,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    pub id: ItemId,
    pub ok: bool,
    pub detail: Option<String>,
    #[serde(skip)]
    pub to_fix: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Data {
    pub first_publish: bool,
    pub tables: Vec<DataTable>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PublishCheck {
    pub ready: bool,
    pub items: Vec<Item>,
    pub data: Data,
    pub example_pictures: usize,
}

impl PublishCheck {
    pub fn said(&self) -> String {
        self.items.iter().filter(|item| !item.ok).filter_map(|item| item.detail.as_deref()).collect::<Vec<_>>().join("\n")
    }

    pub fn for_builder(&self) -> String {
        let found = self.items.iter().flat_map(|item| item.to_fix.iter().map(|line| format!("- {line}"))).collect::<Vec<_>>().join("\n");
        format!("{NOT_SAFE_YET}\n{found}\n{HOW_TO_FIX}")
    }
}

const NOT_SAFE_YET: &str = "The app can't be published yet, because this isn't safe:";
const HOW_TO_FIX: &str = "Fix the cause of each. Rules for a table go into a new file in nomi/migrations (an applied one is never edited): turn row level security on, drop the open policy, and write one that says who may reach which row, with nomi.uid() for a person's own rows and a check of their role where staff need them all. \
    A key belongs in the project's Secrets and in server code or a function, never in a file a browser receives; tell the person to make a new key, because the old one may have been seen. A private page sends someone who isn't signed in to the sign-in page. \
    Then say in one line that it's fixed and they can publish again.";

impl Item {
    fn of(id: ItemId, said: Vec<String>, to_fix: Vec<String>) -> Self {
        let mut said: Vec<String> = said.into_iter().fold(Vec::new(), |mut all, line| {
            if !all.contains(&line) {
                all.push(line);
            }
            all
        });
        said.truncate(MOST_SAID);
        Item { id, ok: to_fix.is_empty(), detail: (!said.is_empty()).then(|| said.join("\n")), to_fix }
    }
}

#[derive(sqlx::FromRow)]
struct Project {
    session_id: Uuid,
    guarded: bool,
}

async fn project(pool: &PgPool, project_id: Uuid) -> Result<Project, ApiError> {
    let found: Option<Project> = sqlx::query_as("SELECT session_id, build_order = 'build_first' AND kind = 'web' AS guarded FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_optional(pool)
        .await
        .map_err(internal("failed to read the project"))?;
    found.ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))
}

pub(crate) async fn check(state: &impl ShipyardAccess, project_id: Uuid, user_id: Uuid) -> Result<PublishCheck, ApiError> {
    let pool = state.pool();
    let Project { session_id, guarded } = project(pool, project_id).await?;
    let first_publish = publish_data::nothing_live_yet(pool, project_id).await?;
    let test_data = match TestData::of(state, project_id).await {
        Err((_, why)) if !guarded => {
            tracing::info!(%project_id, %why, "an older project's data wasn't looked at");
            None
        }
        other => other?,
    };
    let tables = match &test_data {
        Some(data) if first_publish => data.tables().await?,
        _ => Vec::new(),
    };
    let mut items = Vec::new();
    let mut example_pictures = 0;
    if guarded {
        let locale = user_locale(&mut *pool.acquire().await.map_err(internal("failed to reach the database"))?, user_id).await;
        let files = project_files(state, project_id).await?;
        example_pictures = still_examples(pool, project_id, &files).await?;
        items.push(tables_locked(test_data.as_ref(), &files, locale));
        items.push(no_secret_in_code(state, project_id, &files, locale).await?);
        items.extend(private_pages(&AppPages::new(pool.clone()), pool, CodeContext::new(project_id, user_id), session_id, locale).await?);
    }
    Ok(PublishCheck { ready: items.iter().all(|item| item.ok), items, data: Data { first_publish, tables }, example_pictures })
}

async fn still_examples(pool: &PgPool, project_id: Uuid, files: &[(String, Vec<u8>)]) -> Result<usize, ApiError> {
    let made: Vec<String> = sqlx::query_scalar("SELECT DISTINCT path FROM app_pictures WHERE project_id = $1 AND state = 'made' AND NOT by_hand")
        .bind(project_id)
        .fetch_all(pool)
        .await
        .map_err(internal("failed to read the app's pictures"))?;
    let texts: Vec<&str> = files.iter().filter_map(|(_, bytes)| std::str::from_utf8(bytes).ok()).collect();
    Ok(made.iter().filter(|path| texts.iter().any(|text| text.contains(address(path)))).count())
}

fn tables_locked(data: Option<&TestData>, files: &[(String, Vec<u8>)], locale: Locale) -> Item {
    let migrations = files.iter().filter(|(path, _)| path.starts_with("nomi/migrations/")).filter_map(|(_, bytes)| std::str::from_utf8(bytes).ok());
    let open = data.map_or_else(Vec::new, |data| open_tables(&data.described, &meant_for_everyone(migrations)));
    Item::of(ItemId::TablesLocked, open.iter().map(|table| table.for_person(locale)).collect(), open.iter().map(OpenTable::for_builder).collect())
}

async fn no_secret_in_code(state: &impl ShipyardAccess, project_id: Uuid, files: &[(String, Vec<u8>)], locale: Locale) -> Result<Item, ApiError> {
    let saved: Vec<(String, String)> = sqlx::query_as("SELECT fingerprint, name FROM project_secrets WHERE project_id = $1 AND fingerprint IS NOT NULL")
        .bind(project_id)
        .fetch_all(state.pool())
        .await
        .map_err(internal("failed to read the project's secrets"))?;
    let saved: HashMap<String, String> = saved.into_iter().collect();
    let key = state.settings_key().unwrap_or_default();
    let leaks = browser_code::leaks(files, &saved, &key);
    Ok(Item::of(ItemId::NoSecretInCode, leaks.iter().map(|leak| leak.for_person(locale)).collect(), leaks.iter().map(browser_code::Leak::for_builder).collect()))
}

async fn marked_private(pool: &PgPool, session_id: Uuid) -> Result<Vec<BuiltPage>, ApiError> {
    let blocks: Vec<serde_json::Value> = sqlx::query_scalar(
        "SELECT page FROM (SELECT DISTINCT ON (page->>'path') page FROM messages m, jsonb_array_elements(m.content_blocks) block, jsonb_array_elements(block->'pages') page \
         WHERE m.session_id = $1 AND m.content_blocks @> '[{\"kind\": \"build_ready\"}]' AND block->>'kind' = 'build_ready' ORDER BY page->>'path', m.created_at DESC) latest \
         WHERE (page->>'private')::boolean",
    )
    .bind(session_id)
    .fetch_all(pool)
    .await
    .map_err(internal("failed to read the app's pages"))?;
    Ok(blocks.into_iter().filter_map(|page| serde_json::from_value(page).ok()).collect())
}

async fn private_pages(app: &AppPages, pool: &PgPool, ctx: CodeContext, session_id: Uuid, locale: Locale) -> Result<Option<Item>, ApiError> {
    let pages = marked_private(pool, session_id).await?;
    if pages.is_empty() {
        return Ok(None);
    }
    let looks = match app.as_a_stranger(ctx, &pages.iter().map(|page| page.path.clone()).collect::<Vec<_>>()).await {
        Ok(looks) => looks,
        Err(why) => {
            tracing::info!(project_id = %ctx.project_id, %why, "an app's private pages weren't looked at");
            return Ok(Some(Item::of(ItemId::PrivatePages, vec![locale.t("publish_check.not_looked_at")], Vec::new())));
        }
    };
    let open: Vec<&BuiltPage> = pages.iter().filter(|page| looks.iter().any(|look| look.path == page.path && shows_itself(look))).collect();
    let said = open.iter().map(|page| locale.tf("publish_check.page_open", &[("page", &page.name)])).collect();
    Ok(Some(Item::of(ItemId::PrivatePages, said, open.iter().map(|page| format!("the page {} ({}) opens for someone who isn't signed in", page.path, page.name)).collect())))
}

fn shows_itself(look: &PageLook) -> bool {
    let turned_away = look.left_the_app || look.failed.is_some() || look.status.is_some_and(|status| status >= 400) || look.asks_to_sign_in || look.landed_elsewhere;
    let text = look.text.to_lowercase();
    !turned_away && !text.is_empty() && !(text.len() < SHORT_PAGE && ASKS_TO_SIGN_IN.iter().any(|words| text.contains(words)))
}

pub(crate) struct NotReady {
    pub check: PublishCheck,
    pub fixing: bool,
}

pub(crate) async fn stands_in_the_way(state: &impl ShipyardAccess, project_id: Uuid, user_id: Uuid, by_an_agent: bool) -> Result<Option<NotReady>, ApiError> {
    let Project { session_id, guarded } = project(state.pool(), project_id).await?;
    if !guarded {
        return Ok(None);
    }
    let check = check(state, project_id, user_id).await?;
    if check.ready {
        return Ok(None);
    }
    let fixing = !by_an_agent && give_to_koda(state.pool(), session_id, user_id, &check.for_builder()).await.map_err(internal("failed to give Koda the fix"))?;
    Ok(Some(NotReady { check, fixing }))
}

async fn give_to_koda(pool: &PgPool, session_id: Uuid, user_id: Uuid, task: &str) -> Result<bool, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    let in_hand: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM turn_jobs WHERE session_id = $1 AND origin = 'self_fix' AND text = $2 AND status IN ('pending', 'processing'))")
        .bind(session_id)
        .bind(task)
        .fetch_one(&mut *conn)
        .await?;
    Ok(in_hand || nomi_agent_core::delegation::queue_a_fix(&mut conn, crate::project_events::publisher(), session_id, task, user_id).await?)
}

pub async fn get(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<PublishCheck>, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    check(&state, project_id, claims.sub).await.map(Json)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> PageLook {
        PageLook { path: "/laporan".into(), status: Some(200), text: "Laporan hari ini Rp 1.250.000 dari 48 pesanan".into(), ..PageLook::default() }
    }

    #[test]
    fn a_private_page_is_open_only_when_a_stranger_sees_what_is_in_it() {
        assert!(shows_itself(&page()));
        for shut in [
            PageLook { status: Some(401), ..page() },
            PageLook { left_the_app: true, ..page() },
            PageLook { landed_elsewhere: true, ..page() },
            PageLook { asks_to_sign_in: true, ..page() },
            PageLook { failed: Some("timed out".into()), ..page() },
            PageLook { text: "Halaman ini khusus pemilik. Masuk dulu.".into(), ..page() },
            PageLook { text: String::new(), ..page() },
        ] {
            assert!(!shows_itself(&shut), "{shut:?}");
        }
        assert!(shows_itself(&PageLook { text: format!("Uang masuk {}", "Es kopi susu Rp 18.000 ".repeat(30)), ..page() }), "a full report may say masuk");
    }

    #[test]
    fn a_thing_said_twice_is_said_once() {
        let item = Item::of(ItemId::NoSecretInCode, vec!["Ada kunci".into(), "Ada kunci".into()], vec!["a.ts".into(), "b.ts".into()]);
        assert_eq!((item.ok, item.detail.as_deref(), item.to_fix.len()), (false, Some("Ada kunci"), 2));
    }
}

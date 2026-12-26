use nomi_realtime::StreamEnvelope;
use serde_json::json;
use sqlx::types::Json;
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

use crate::content_block::{ContentBlock, TodoItem, TodoStatus};
use crate::engine::todo_list_display_text;
use crate::ToolContext;

const PAGE: &str = "page:";
const NAME_ENDS: [&str; 4] = [" · ", " — ", " - ", " | "];

pub struct WrittenPage {
    pub address: String,
    pub content: String,
}

struct PageList {
    message_id: Uuid,
    items: Vec<TodoItem>,
}

pub async fn written(conn: &mut PgConnection, ctx: &ToolContext<'_>, project_id: Uuid, pages: Vec<WrittenPage>) -> Result<(), String> {
    if pages.is_empty() {
        return Ok(());
    }
    let mut tx = conn.begin().await.map_err(|e| e.to_string())?;
    if !is_first_build_without_a_plan(&mut tx, ctx.session_id, project_id).await.map_err(|e| e.to_string())? {
        return Ok(());
    }
    let list = newest_list(&mut tx, ctx.session_id).await.map_err(|e| e.to_string())?;
    if list.as_ref().is_some_and(|list| !is_of_pages(&list.items)) {
        return Ok(());
    }
    let (message_id, before) = list.map_or((None, Vec::new()), |list| (Some(list.message_id), list.items));
    let front = crate::chat_locale(&mut tx, ctx.user_id, ctx.session_id).await.t("build.front_page").to_string();
    let after = with_pages(before.clone(), pages, &front);
    if after == before {
        return Ok(());
    }
    let envelope = save(&mut tx, ctx, message_id, after).await.map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())?;
    tell(ctx, envelope).await;
    Ok(())
}

pub async fn finished<'a>(conn: &mut PgConnection, ctx: &ToolContext<'_>, named: impl Iterator<Item = (&'a str, &'a str)>) -> Result<(), sqlx::Error> {
    let Some(PageList { message_id, mut items }) = newest_list(conn, ctx.session_id).await?.filter(|list| is_of_pages(&list.items)) else { return Ok(()) };
    for (address, name) in named {
        if let Some(item) = items.iter_mut().find(|item| item.path.as_deref() == Some(address)) {
            item.text = name.to_string();
        }
    }
    for item in &mut items {
        item.status = TodoStatus::Done;
    }
    let envelope = save(conn, ctx, Some(message_id), items).await?;
    tell(ctx, envelope).await;
    Ok(())
}

pub(crate) async fn message_of(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<Uuid>, sqlx::Error> {
    Ok(newest_list(conn, session_id).await?.filter(|list| is_of_pages(&list.items)).map(|list| list.message_id))
}

async fn is_first_build_without_a_plan(conn: &mut PgConnection, session_id: Uuid, project_id: Uuid) -> Result<bool, sqlx::Error> {
    let building: Option<Uuid> = sqlx::query_scalar(
        "SELECT project_id FROM build_journeys WHERE project_id = $1 AND first_version_at IS NULL \
           AND NOT EXISTS (SELECT 1 FROM agent_plans WHERE session_id = $2) FOR UPDATE",
    )
    .bind(project_id)
    .bind(session_id)
    .fetch_optional(conn)
    .await?;
    Ok(building.is_some())
}

async fn newest_list(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<PageList>, sqlx::Error> {
    let newest: Option<(Uuid, Json<Vec<ContentBlock>>)> = sqlx::query_as(
        "SELECT id, content_blocks FROM messages WHERE session_id = $1 AND content_blocks @> '[{\"kind\": \"todo_list\"}]' ORDER BY created_at DESC LIMIT 1",
    )
    .bind(session_id)
    .fetch_optional(conn)
    .await?;
    Ok(newest.map(|(message_id, blocks)| {
        let items = blocks.0.into_iter().find_map(|block| if let ContentBlock::TodoList { items } = block { Some(items) } else { None });
        PageList { message_id, items: items.unwrap_or_default() }
    }))
}

fn is_of_pages(items: &[TodoItem]) -> bool {
    !items.is_empty() && items.iter().all(|item| item.id.starts_with(PAGE))
}

fn with_pages(mut items: Vec<TodoItem>, pages: Vec<WrittenPage>, front: &str) -> Vec<TodoItem> {
    for WrittenPage { address, content } in pages {
        let id = format!("{PAGE}{address}");
        if items.iter().any(|item| item.id == id) {
            continue;
        }
        let name = name_in(&content).filter(|name| !items.iter().any(|item| &item.text == name));
        let text = name.unwrap_or_else(|| if address == "/" { front.to_string() } else { address.clone() });
        for item in &mut items {
            item.status = TodoStatus::Done;
        }
        items.push(TodoItem { id, text, status: TodoStatus::InProgress, path: Some(address) });
    }
    items
}

fn name_in(content: &str) -> Option<String> {
    let title = content.split_once("<title>")?.1.split_once("</title>")?.0.trim();
    let name = NAME_ENDS.iter().filter_map(|end| title.find(end)).min().map_or(title, |end| &title[..end]).trim();
    (!name.is_empty() && !name.contains(['{', '<'])).then(|| name.to_string())
}

async fn save(conn: &mut PgConnection, ctx: &ToolContext<'_>, message_id: Option<Uuid>, items: Vec<TodoItem>) -> Result<StreamEnvelope, sqlx::Error> {
    let text = todo_list_display_text(&items);
    let blocks = json!([ContentBlock::TodoList { items }]);
    if let Some(message_id) = message_id {
        sqlx::query("UPDATE messages SET content = $2, content_blocks = $3 WHERE id = $1").bind(message_id).bind(text).bind(blocks).execute(conn).await?;
        return Ok(StreamEnvelope::MessageUpdated { message_id });
    }
    let message_id = sqlx::query_scalar("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, $2, $3, $4) RETURNING id")
        .bind(ctx.session_id)
        .bind(text)
        .bind(blocks)
        .bind(ctx.agent_name)
        .fetch_one(conn)
        .await?;
    Ok(StreamEnvelope::MessageCreated { message_id })
}

async fn tell(ctx: &ToolContext<'_>, envelope: StreamEnvelope) {
    if let Some((publisher, _)) = ctx.mqtt {
        let _ = publisher.publish(ctx.session_id, &envelope).await;
    }
}

use nomi_craft_skills::named_style::Style;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::locale::Locale;
use crate::plan_parts;

const LATEST_ASKS: i64 = 6;
const ASK_SHOWN: usize = 2_000;
const PLAN_SHOWN: usize = 6_000;
const STYLE_ASKS_READ: i64 = 40;

fn first(text: &str, chars: usize) -> String {
    text.trim().chars().take(chars).collect()
}

pub async fn what_was_asked(conn: &mut PgConnection, session_id: Uuid) -> Result<String, sqlx::Error> {
    let mut asked: Vec<String> = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NOT NULL AND NOT is_notice ORDER BY created_at DESC LIMIT $2")
        .bind(session_id)
        .bind(LATEST_ASKS)
        .fetch_all(&mut *conn)
        .await?;
    asked.reverse();
    let mut text = asked.iter().map(|ask| format!("- {}", first(ask, ASK_SHOWN))).collect::<Vec<_>>().join("\n");
    if let Some(plan) = plan_parts::current(conn, session_id).await? {
        text.push_str(&format!("\n\nThe plan they agreed to:\n{}", first(&plan_parts::as_text(&plan.title, &plan.parts, Locale::En), PLAN_SHOWN)));
    }
    Ok(text)
}

pub async fn named_style(conn: &mut PgConnection, session_id: Uuid) -> Option<Style> {
    let newest_first: Vec<String> = sqlx::query_scalar(
        "SELECT content FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NOT NULL AND NOT is_notice AND content ~* $2 ORDER BY created_at DESC LIMIT $3",
    )
    .bind(session_id)
    .bind(nomi_craft_skills::named_style::may_name_it())
    .bind(STYLE_ASKS_READ)
    .fetch_all(&mut *conn)
    .await
    .unwrap_or_else(|e| {
        tracing::warn!(error = %e, %session_id, "couldn't read which style was asked for");
        Vec::new()
    });
    nomi_craft_skills::named_style::latest_wish(newest_first.iter().map(String::as_str))
}

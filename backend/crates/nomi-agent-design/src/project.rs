//! A deck or a video Sora makes in an ordinary chat on the web becomes a project of that kind, with
//! the chat as its own, so it is listed in Projects and opens in Presentation Studio or Video Maker
//! Studio. It happens once per chat, never for a page or an asset, never where project pages don't
//! exist (other channels), and not past the person's project allowance.

use nomi_agent_core::design_artifact::Kind;
use sqlx::PgConnection;
use uuid::Uuid;

/// The project kind a preview of `kind` makes, if any.
pub fn project_kind(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Deck => Some("presentation"),
        Kind::Video => Some("video"),
        Kind::Design | Kind::Asset => None,
    }
}

/// Makes the chat a project of the preview's kind when it should be one, and says which.
pub async fn adopt(conn: &mut PgConnection, session_id: Uuid, user_id: Uuid, kind: Kind, title: &str) -> Result<Option<(Uuid, &'static str)>, sqlx::Error> {
    let Some(project_kind) = project_kind(kind) else { return Ok(None) };
    let (web, in_project): (bool, bool) = sqlx::query_as("SELECT channel = 'web', chat_project(id) IS NOT NULL FROM sessions WHERE id = $1")
        .bind(session_id)
        .fetch_optional(&mut *conn)
        .await?
        .unwrap_or((false, true));
    if !web || in_project {
        return Ok(None);
    }
    if !matches!(nomi_usage::entitlements::check_new_project_in(&mut *conn, user_id).await, Ok(Ok(()))) {
        return Ok(None);
    }
    let name: String = title.trim().chars().take(80).collect();
    let name = if name.is_empty() { "New project".to_string() } else { name };
    let project_id: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, kind) VALUES ($1, $2, $3, $4) RETURNING id")
        .bind(user_id)
        .bind(session_id)
        .bind(&name)
        .bind(project_kind)
        .fetch_one(&mut *conn)
        .await?;
    Ok(Some((project_id, project_kind)))
}

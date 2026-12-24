use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::connector::RemoteConnection;

pub const PENDING: &str = "pending";
pub const ACTIVE: &str = "active";
pub const ATTENTION: &str = "attention";

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ConnectedApp {
    pub id: Uuid,
    #[serde(skip)]
    pub connection_id: String,
    pub app: String,
    pub app_name: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

const COLUMNS: &str = "id, connection_id, app, app_name, status, created_at";

pub fn status_of(remote: &RemoteConnection) -> Option<&'static str> {
    match remote.status.as_str() {
        "active" if !remote.disabled => Some(ACTIVE),
        "pending" => Some(PENDING),
        "dropped" | "revoked" => None,
        _ => Some(ATTENTION),
    }
}

pub async fn list(conn: &mut PgConnection, user_id: Uuid) -> Result<Vec<ConnectedApp>, sqlx::Error> {
    sqlx::query_as(&format!("SELECT {COLUMNS} FROM app_connections WHERE user_id = $1 ORDER BY lower(app_name), created_at"))
        .bind(user_id)
        .fetch_all(conn)
        .await
}

pub async fn find(conn: &mut PgConnection, user_id: Uuid, id: Uuid) -> Result<Option<ConnectedApp>, sqlx::Error> {
    sqlx::query_as(&format!("SELECT {COLUMNS} FROM app_connections WHERE id = $1 AND user_id = $2"))
        .bind(id)
        .bind(user_id)
        .fetch_optional(conn)
        .await
}

pub async fn add(conn: &mut PgConnection, user_id: Uuid, connection_id: &str, app: &str, app_name: &str) -> Result<ConnectedApp, sqlx::Error> {
    sqlx::query_as(&format!("INSERT INTO app_connections (user_id, connection_id, app, app_name) VALUES ($1, $2, $3, $4) RETURNING {COLUMNS}"))
        .bind(user_id)
        .bind(connection_id)
        .bind(app)
        .bind(app_name)
        .fetch_one(conn)
        .await
}

pub async fn set_status(conn: &mut PgConnection, id: Uuid, status: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE app_connections SET status = $2, updated_at = now() WHERE id = $1 AND status <> $2").bind(id).bind(status).execute(conn).await?;
    Ok(())
}

pub async fn remove(conn: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM app_connections WHERE id = $1").bind(id).execute(conn).await?;
    Ok(())
}

pub async fn usable(conn: &mut PgConnection, user_id: Uuid, agent_type: &str) -> Result<Vec<ConnectedApp>, sqlx::Error> {
    sqlx::query_as(&format!(
        "SELECT DISTINCT ON (app) {COLUMNS} FROM app_connections c \
         WHERE user_id = $1 AND status = 'active' \
           AND NOT EXISTS (SELECT 1 FROM user_agent_off o WHERE o.user_id = $1 AND o.agent_type = $2 AND o.kind = 'app' AND o.key = c.app) \
         ORDER BY app, created_at DESC"
    ))
    .bind(user_id)
    .bind(agent_type)
    .fetch_all(conn)
    .await
}

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::notifications::{self, Kind, Notice};
use crate::routes::admin_access::require_admin_owned;
use crate::routes::deploy::{internal, project_role, ApiError};

const MOST_CHARS: usize = 4000;
const MOST_AN_HOUR: i64 = 20;
const LISTED: i64 = 100;
const QUOTED_CHARS: usize = 300;
const HELP_PAGE: &str = "/settings/help";

#[derive(Serialize, sqlx::FromRow)]
struct Message {
    #[serde(skip)]
    thread_id: Uuid,
    id: Uuid,
    from_team: bool,
    body: String,
    created_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct ThreadRow {
    id: Uuid,
    kind: String,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    name: Option<String>,
    email: Option<String>,
    project_id: Option<Uuid>,
    project_name: Option<String>,
}

#[derive(Serialize)]
pub struct AboutProject {
    id: Uuid,
    name: String,
}

#[derive(Serialize)]
pub struct Person {
    name: Option<String>,
    email: Option<String>,
}

#[derive(Serialize)]
pub struct Thread {
    id: Uuid,
    kind: String,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    messages: Vec<Message>,
    project: Option<AboutProject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<Person>,
}

fn checked(body: &str) -> Result<&str, ApiError> {
    let body = body.trim();
    match body.chars().count() {
        0 => Err((StatusCode::BAD_REQUEST, "empty".to_string())),
        n if n > MOST_CHARS => Err((StatusCode::BAD_REQUEST, "too_long".to_string())),
        _ => Ok(body),
    }
}

async fn threads(pool: &PgPool, one: Option<Uuid>, user_id: Option<Uuid>, status: Option<&str>, for_team: bool) -> Result<Vec<Thread>, ApiError> {
    let failed = internal("failed to load the messages");
    let rows: Vec<ThreadRow> = sqlx::query_as(
        "SELECT t.id, t.kind, t.status, t.created_at, t.updated_at, f.display_name AS name, COALESCE(w.email, g.email) AS email, p.id AS project_id, p.name AS project_name \
         FROM help_threads t JOIN users u ON u.id = t.user_id LEFT JOIN projects p ON p.id = t.project_id \
         LEFT JOIN user_profiles f ON f.user_id = u.id LEFT JOIN web_credentials w ON w.user_id = u.id LEFT JOIN google_identities g ON g.user_id = u.id \
         WHERE ($1::uuid IS NULL OR t.id = $1) AND ($2::uuid IS NULL OR t.user_id = $2) AND ($3::text IS NULL OR t.status = $3) \
         ORDER BY t.updated_at DESC LIMIT $4",
    )
    .bind(one)
    .bind(user_id)
    .bind(status)
    .bind(LISTED)
    .fetch_all(pool)
    .await
    .map_err(&failed)?;
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let messages: Vec<Message> = sqlx::query_as("SELECT thread_id, id, from_team, body, created_at FROM help_messages WHERE thread_id = ANY($1) ORDER BY created_at")
        .bind(&ids)
        .fetch_all(pool)
        .await
        .map_err(&failed)?;
    let mut by_thread: HashMap<Uuid, Vec<Message>> = HashMap::new();
    for message in messages {
        by_thread.entry(message.thread_id).or_default().push(message);
    }
    Ok(rows
        .into_iter()
        .map(|row| Thread {
            messages: by_thread.remove(&row.id).unwrap_or_default(),
            id: row.id,
            kind: row.kind,
            status: row.status,
            created_at: row.created_at,
            updated_at: row.updated_at,
            project: row.project_id.zip(row.project_name).map(|(id, name)| AboutProject { id, name }),
            from: for_team.then_some(Person { name: row.name, email: row.email }),
        })
        .collect())
}

async fn thread(pool: &PgPool, id: Uuid, user_id: Option<Uuid>) -> Result<Thread, ApiError> {
    threads(pool, Some(id), user_id, None, user_id.is_none()).await?.pop().ok_or((StatusCode::NOT_FOUND, "message not found".to_string()))
}

async fn not_too_many(pool: &PgPool, user_id: Uuid) -> Result<(), ApiError> {
    let sent: i64 = sqlx::query_scalar("SELECT count(*) FROM help_messages WHERE user_id = $1 AND NOT from_team AND created_at > now() - interval '1 hour'")
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(internal("failed to send the message"))?;
    if sent >= MOST_AN_HOUR {
        return Err((StatusCode::TOO_MANY_REQUESTS, "too_many".to_string()));
    }
    Ok(())
}

pub async fn mine(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Vec<Thread>>, ApiError> {
    threads(&state.pool, None, Some(claims.sub), None, false).await.map(Json)
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum About {
    Question,
    Problem,
    Abuse,
}

impl About {
    fn as_str(self) -> &'static str {
        match self {
            Self::Question => "question",
            Self::Problem => "problem",
            Self::Abuse => "abuse",
        }
    }
}

#[derive(Deserialize)]
pub struct NewThread {
    kind: About,
    body: String,
    project_id: Option<Uuid>,
}

pub async fn ask(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(new): Json<NewThread>) -> Result<(StatusCode, Json<Thread>), ApiError> {
    let failed = internal("failed to send the message");
    let body = checked(&new.body)?;
    if let Some(project_id) = new.project_id {
        project_role(&state.pool, project_id, claims.sub).await?;
    }
    not_too_many(&state.pool, claims.sub).await?;
    let mut tx = state.pool.begin().await.map_err(&failed)?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO help_threads (user_id, kind, project_id) VALUES ($1, $2, $3) RETURNING id")
        .bind(claims.sub)
        .bind(new.kind.as_str())
        .bind(new.project_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(&failed)?;
    sqlx::query("INSERT INTO help_messages (thread_id, user_id, sent_by, body) VALUES ($1, $2, $2, $3)")
        .bind(id)
        .bind(claims.sub)
        .bind(body)
        .execute(&mut *tx)
        .await
        .map_err(&failed)?;
    tx.commit().await.map_err(&failed)?;
    Ok((StatusCode::CREATED, Json(thread(&state.pool, id, Some(claims.sub)).await?)))
}

#[derive(Deserialize)]
pub struct Reply {
    body: String,
}

async fn add(pool: &PgPool, id: Uuid, owner: Uuid, sent_by: Uuid, from_team: bool, body: &str) -> Result<(), ApiError> {
    let failed = internal("failed to send the message");
    let mut tx = pool.begin().await.map_err(&failed)?;
    sqlx::query("INSERT INTO help_messages (thread_id, user_id, from_team, sent_by, body) VALUES ($1, $2, $3, $4, $5)")
        .bind(id)
        .bind(owner)
        .bind(from_team)
        .bind(sent_by)
        .bind(body)
        .execute(&mut *tx)
        .await
        .map_err(&failed)?;
    sqlx::query("UPDATE help_threads SET status = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(if from_team { "answered" } else { "open" })
        .execute(&mut *tx)
        .await
        .map_err(&failed)?;
    tx.commit().await.map_err(&failed)
}

async fn owner_of(pool: &PgPool, id: Uuid) -> Result<Uuid, ApiError> {
    sqlx::query_scalar("SELECT user_id FROM help_threads WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(internal("failed to load the message"))?
        .ok_or((StatusCode::NOT_FOUND, "message not found".to_string()))
}

pub async fn reply(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>, Json(reply): Json<Reply>) -> Result<Json<Thread>, ApiError> {
    let body = checked(&reply.body)?;
    if owner_of(&state.pool, id).await? != claims.sub {
        return Err((StatusCode::NOT_FOUND, "message not found".to_string()));
    }
    not_too_many(&state.pool, claims.sub).await?;
    add(&state.pool, id, claims.sub, claims.sub, false, body).await?;
    thread(&state.pool, id, Some(claims.sub)).await.map(Json)
}

#[derive(Deserialize)]
pub struct Listing {
    status: Option<String>,
}

pub async fn admin_list(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(listing): Query<Listing>) -> Result<Json<Vec<Thread>>, ApiError> {
    require_admin_owned(&claims, "support", "view")?;
    threads(&state.pool, None, None, listing.status.as_deref(), true).await.map(Json)
}

pub async fn admin_reply(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>, Json(reply): Json<Reply>) -> Result<Json<Thread>, ApiError> {
    require_admin_owned(&claims, "support", "write")?;
    let body = checked(&reply.body)?;
    let owner = owner_of(&state.pool, id).await?;
    add(&state.pool, id, owner, claims.sub, true, body).await?;
    let locale = crate::shipyard::person_locale(&state.pool, owner).await;
    let quoted: String = body.chars().take(QUOTED_CHARS).collect();
    let notice = Notice { kind: Kind::Account, title: locale.t("help.replied_title"), body: quoted, link: Some(HELP_PAGE.to_string()) };
    if let Err(error) = notifications::send(&state.pool, owner, notice).await {
        tracing::warn!(%error, "couldn't tell a person about a help reply");
    }
    thread(&state.pool, id, None).await.map(Json)
}

pub async fn admin_close(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<Json<Thread>, ApiError> {
    require_admin_owned(&claims, "support", "write")?;
    owner_of(&state.pool, id).await?;
    sqlx::query("UPDATE help_threads SET status = 'closed', updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to close the message"))?;
    thread(&state.pool, id, None).await.map(Json)
}

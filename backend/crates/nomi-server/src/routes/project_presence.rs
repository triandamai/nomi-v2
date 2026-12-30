//! Who has a project open right now, and who's typing in its chat. Both are short-lived: an
//! open project page sends a heartbeat every few seconds, and a person stays "here" until their
//! last one is older than `PRESENCE_TTL_SECONDS` (so a tab that closes without saying goodbye
//! still drops off). Changes go out on the project's live topic, which only people who can open
//! the project can subscribe to; nothing is written to the chat.

use axum::extract::{Path, State};
use serde::Deserialize;
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{internal, project_role, ApiError};

/// A heartbeat older than this means the person closed the project (or their device slept).
pub const PRESENCE_TTL_SECONDS: i64 = 45;

#[derive(Serialize, sqlx::FromRow)]
pub struct PresentPerson {
    pub user_id: Uuid,
    pub name: String,
    pub avatar_url: Option<String>,
    /// What they're looking at: `preview`, `code` or `terminal`.
    pub view: Option<String>,
    /// The file open in their code view.
    pub path: Option<String>,
}

/// Where someone is in the project, sent with each heartbeat (and as soon as it changes).
#[derive(Deserialize, Default)]
pub struct Whereabouts {
    pub view: Option<String>,
    pub path: Option<String>,
}

/// Only the project's own views; a path is at most a file path's length.
fn is_valid_view(view: &str) -> bool {
    matches!(view, "preview" | "design" | "code" | "terminal")
}

fn clean(whereabouts: Whereabouts) -> (Option<String>, Option<String>) {
    let view = whereabouts.view.filter(|v| is_valid_view(v));
    let path = whereabouts.path.map(|p| p.chars().take(300).collect::<String>()).filter(|p| !p.is_empty());
    (view, path)
}

#[derive(Serialize)]
pub struct Presence {
    /// Who's asking, so their page can tell its own typing pings from others'.
    pub me: Uuid,
    /// Everyone else who has the project open, longest-present first.
    pub people: Vec<PresentPerson>,
}

/// The name people know someone by, as the members list shows it.
const PERSON_NAME: &str = "COALESCE(NULLIF(up.display_name, ''), split_part(COALESCE(w.email, g.email, ''), '@', 1))";

fn tell_project(project_id: Uuid, event: &serde_json::Value) {
    let Some(publisher) = crate::project_events::publisher() else { return };
    if let Err(e) = publisher.try_publish_to(&crate::project_events::topic(project_id), event) {
        tracing::debug!(error = %e, %project_id, "couldn't tell the project's pages about presence");
    }
}

pub async fn person_name(pool: &sqlx::PgPool, user_id: Uuid) -> Result<String, sqlx::Error> {
    sqlx::query_scalar(&format!(
        "SELECT {PERSON_NAME} FROM users u \
         LEFT JOIN user_profiles up ON up.user_id = u.id \
         LEFT JOIN web_credentials w ON w.user_id = u.id \
         LEFT JOIN google_identities g ON g.user_id = u.id WHERE u.id = $1"
    ))
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn record_heartbeat(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    user_id: Uuid,
    whereabouts: Whereabouts,
) -> Result<(), sqlx::Error> {
    let (view, path) = clean(whereabouts);
    // Whether they'd already counted as here, and where they were, so only an arrival or a move
    // tells the others.
    let before: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT view, path FROM project_presence WHERE project_id = $1 AND user_id = $2 AND left_at IS NULL \
         AND last_seen > now() - make_interval(secs => $3)",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(PRESENCE_TTL_SECONDS as f64)
    .fetch_optional(pool)
    .await?;
    sqlx::query(
        "INSERT INTO project_presence (project_id, user_id, last_seen, view, path) VALUES ($1, $2, now(), $3, $4) \
         ON CONFLICT (project_id, user_id) DO UPDATE SET last_seen = now(), left_at = NULL, view = COALESCE($3, project_presence.view), \
         path = CASE WHEN $3 IS NULL THEN project_presence.path ELSE $4 END",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(&view)
    .bind(&path)
    .execute(pool)
    .await?;
    let moved = matches!(&before, Some((was_view, was_path)) if view.is_some() && (was_view != &view || was_path != &path));
    if before.is_none() || moved {
        tell_project(project_id, &json!({ "kind": "PresenceChanged", "user_id": user_id }));
    }
    Ok(())
}

pub async fn record_leave(pool: &sqlx::PgPool, project_id: Uuid, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE project_presence SET last_seen = now(), left_at = now(), view = NULL, path = NULL WHERE project_id = $1 AND user_id = $2")
        .bind(project_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    tell_project(project_id, &json!({ "kind": "PresenceChanged", "user_id": user_id }));
    Ok(())
}

/// Whether anyone but `user_id` has the project open now.
pub async fn someone_else_is_here(conn: &mut sqlx::PgConnection, project_id: Uuid, user_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM project_presence WHERE project_id = $1 AND user_id <> $2 AND left_at IS NULL \
         AND last_seen > now() - make_interval(secs => $3))",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(PRESENCE_TTL_SECONDS as f64)
    .fetch_one(conn)
    .await
}

pub async fn away_since(pool: &sqlx::PgPool, project_id: Uuid, user_id: Uuid) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar("SELECT last_seen FROM project_presence WHERE project_id = $1 AND user_id = $2 AND last_seen < now() - interval '1 hour'")
        .bind(project_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

/// `POST /api/projects/:id/presence`: this person has the project open.
pub async fn heartbeat(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    body: Option<Json<Whereabouts>>,
) -> Result<StatusCode, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    record_heartbeat(&state.pool, project_id, claims.sub, body.map(|Json(b)| b).unwrap_or_default())
        .await
        .map_err(internal("failed to record presence"))?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /api/projects/:id/presence`: this person closed the project.
pub async fn leave(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    record_leave(&state.pool, project_id, claims.sub)
        .await
        .map_err(internal("failed to clear presence"))?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/projects/:id/presence`: who else has the project open.
pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<Presence>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let people: Vec<PresentPerson> = sqlx::query_as(&format!(
        "SELECT pp.user_id, {PERSON_NAME} AS name, up.avatar_url, pp.view, pp.path \
         FROM project_presence pp \
         LEFT JOIN user_profiles up ON up.user_id = pp.user_id \
         LEFT JOIN web_credentials w ON w.user_id = pp.user_id \
         LEFT JOIN google_identities g ON g.user_id = pp.user_id \
         WHERE pp.project_id = $1 AND pp.user_id <> $2 AND pp.left_at IS NULL AND pp.last_seen > now() - make_interval(secs => $3) \
           AND can_open_project(pp.project_id, pp.user_id) \
         ORDER BY pp.last_seen"
    ))
    .bind(project_id)
    .bind(claims.sub)
    .bind(PRESENCE_TTL_SECONDS as f64)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to list presence"))?;
    Ok(Json(Presence { me: claims.sub, people }))
}

/// `POST /api/projects/:id/typing`: this person is writing in the project's chat. The pages
/// show it for a few seconds; the next ping keeps it up.
pub async fn typing(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let name = person_name(&state.pool, claims.sub).await.map_err(internal("failed to look up who's typing"))?;
    tell_project(project_id, &json!({ "kind": "Typing", "user_id": claims.sub, "name": name }));
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct CursorAt {
    /// Where the pointer is over the view, as fractions of its width and height (0–1).
    pub x: f64,
    pub y: f64,
    pub view: String,
}

fn valid_cursor(at: &CursorAt) -> bool {
    (0.0..=1.0).contains(&at.x) && (0.0..=1.0).contains(&at.y) && is_valid_view(&at.view)
}

/// `POST /api/projects/:id/cursor` with `{ x, y, view }`: where this person's pointer is, passed
/// straight to the others' pages (nothing is stored). Pages send it a few times a second at most.
pub async fn cursor(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(at): Json<CursorAt>,
) -> Result<StatusCode, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    if !valid_cursor(&at) {
        return Err((StatusCode::BAD_REQUEST, "x and y are fractions of the view, and view is preview, design, code or terminal".to_string()));
    }
    let name = person_name(&state.pool, claims.sub).await.map_err(internal("failed to look up whose pointer it is"))?;
    tell_project(project_id, &json!({ "kind": "Cursor", "user_id": claims.sub, "name": name, "x": at.x, "y": at.y, "view": at.view }));
    Ok(StatusCode::NO_CONTENT)
}

/// Ephemeral per-view viewport/cursor state broadcast to followers in real time:
/// - `design`: canvas camera (`pan_x`, `pan_y`, `zoom`) and world mouse (`wx`, `wy`)
/// - `code`: active file `path` and 1-based `line`
/// - `preview`: `device` (`desktop` | `phone`), scroll offsets (`scroll_x`, `scroll_y`),
///   in-preview navigation `preview_path`, and normalized desktop pointer (`rx`, `ry`)
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct FocusState {
    pub view: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pan_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pan_y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wx: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scroll_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scroll_y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rx: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ry: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<ChosenPart>,
}

const PART_SELECTOR_MAX: usize = 400;
const PART_DEPTH_MAX: usize = 200;

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct ChosenPart {
    pub tag: String,
    pub nth: u32,
    pub selector: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<PartPlace>,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum PartPlace {
    Code { path: String, line: u32, column: u32 },
    Page { page: String, nodes: Vec<u32> },
}

impl ChosenPart {
    fn is_short(&self) -> bool {
        let is_place_short = match &self.at {
            None => true,
            Some(PartPlace::Code { path, .. }) => path.len() <= PART_SELECTOR_MAX,
            Some(PartPlace::Page { page, nodes }) => page.len() <= PART_SELECTOR_MAX && nodes.len() <= PART_DEPTH_MAX,
        };
        self.tag.len() <= 40 && self.selector.len() <= PART_SELECTOR_MAX && is_place_short
    }
}

fn finite(v: Option<f64>) -> Option<f64> {
    v.filter(|n| n.is_finite())
}

fn unit_fraction(v: Option<f64>) -> Option<f64> {
    finite(v).map(|n| n.clamp(0.0, 1.0))
}

fn clean_focus(state: FocusState) -> Option<FocusState> {
    if !is_valid_view(&state.view) {
        return None;
    }
    Some(FocusState {
        view: state.view,
        pan_x: finite(state.pan_x),
        pan_y: finite(state.pan_y),
        zoom: finite(state.zoom).map(|z| z.clamp(0.05, 20.0)),
        wx: finite(state.wx),
        wy: finite(state.wy),
        path: state.path.map(|p| p.chars().take(300).collect::<String>()).filter(|p| !p.is_empty()),
        line: state.line.filter(|&l| (1..=1_000_000).contains(&l)),
        device: state.device.filter(|d| matches!(d.as_str(), "desktop" | "phone")),
        scroll_x: finite(state.scroll_x).map(|s| s.max(0.0)),
        scroll_y: finite(state.scroll_y).map(|s| s.max(0.0)),
        preview_path: state.preview_path.map(|p| p.chars().take(300).collect::<String>()).filter(|p| !p.is_empty()),
        rx: unit_fraction(state.rx),
        ry: unit_fraction(state.ry),
        part: state.part.filter(ChosenPart::is_short),
    })
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum ProjectClientFrame {
    Where(Whereabouts),
    Typing,
    Cursor(CursorAt),
    Focus(FocusState),
    FollowSync { target_user_id: Uuid },
}

/// Handles a presence, typing, cursor or focus frame sent over `/api/projects/:id/ws`.
pub async fn handle_ws_frame(pool: &sqlx::PgPool, project_id: Uuid, user_id: Uuid, name: &str, text: &str) {
    let Ok(frame) = serde_json::from_str::<ProjectClientFrame>(text) else { return };
    match frame {
        ProjectClientFrame::Where(whereabouts) => {
            let _ = record_heartbeat(pool, project_id, user_id, whereabouts).await;
        }
        ProjectClientFrame::Typing => {
            tell_project(project_id, &json!({ "kind": "Typing", "user_id": user_id, "name": name }));
        }
        ProjectClientFrame::Cursor(at) => {
            if valid_cursor(&at) {
                tell_project(project_id, &json!({ "kind": "Cursor", "user_id": user_id, "name": name, "x": at.x, "y": at.y, "view": at.view }));
            }
        }
        ProjectClientFrame::Focus(focus) => {
            if let Some(cleaned) = clean_focus(focus) {
                tell_project(project_id, &json!({ "kind": "Focus", "user_id": user_id, "name": name, "focus": cleaned }));
            }
        }
        ProjectClientFrame::FollowSync { target_user_id } => {
            tell_project(project_id, &json!({ "kind": "FollowSync", "user_id": user_id, "target_user_id": target_user_id }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_design_view_and_cleans_focus_payloads() {
        assert_eq!(clean(Whereabouts { view: Some("design".into()), path: None }).0.as_deref(), Some("design"));
        assert!(valid_cursor(&CursorAt { x: 0.4, y: 0.6, view: "design".into() }));

        let cleaned = clean_focus(FocusState {
            view: "preview".into(),
            pan_x: Some(f64::NAN),
            pan_y: Some(120.0),
            zoom: Some(50.0),
            wx: Some(400.0),
            wy: Some(250.0),
            path: Some("src/App.svelte".into()),
            line: Some(42),
            device: Some("phone".into()),
            scroll_x: Some(-5.0),
            scroll_y: Some(320.0),
            preview_path: Some("/pricing".into()),
            rx: Some(1.5),
            ry: Some(-0.2),
            part: None,
        })
        .unwrap();
        assert_eq!(cleaned.pan_x, None);
        assert_eq!(cleaned.zoom, Some(20.0));
        assert_eq!(cleaned.device.as_deref(), Some("phone"));
        assert_eq!(cleaned.scroll_x, Some(0.0));
        assert_eq!(cleaned.scroll_y, Some(320.0));
        assert_eq!(cleaned.rx, Some(1.0));
        assert_eq!(cleaned.ry, Some(0.0));
        assert_eq!(cleaned.line, Some(42));
        assert_eq!(cleaned.preview_path.as_deref(), Some("/pricing"));

        assert!(clean_focus(FocusState {
            view: "invalid".into(),
            pan_x: None,
            pan_y: None,
            zoom: None,
            wx: None,
            wy: None,
            path: None,
            line: None,
            device: None,
            scroll_x: None,
            scroll_y: None,
            preview_path: None,
            rx: None,
            ry: None,
            part: None,
        })
        .is_none());
    }

    #[test]
    fn says_which_part_of_the_app_someone_has_chosen_and_keeps_it_short() {
        let sent = |part: serde_json::Value| serde_json::from_value::<FocusState>(json!({ "view": "preview", "preview_path": "/", "part": part })).ok().and_then(clean_focus).and_then(|focus| focus.part);
        let written = json!({ "tag": "h1", "nth": 2, "selector": "main > h1", "at": { "path": "src/routes/+page.svelte", "line": 12, "column": 2 } });
        assert_eq!(serde_json::to_value(sent(written.clone()).unwrap()).unwrap(), written);
        let plain = json!({ "tag": "p", "nth": 0, "selector": "p", "at": { "page": "/", "nodes": [0, 1] } });
        assert_eq!(serde_json::to_value(sent(plain.clone()).unwrap()).unwrap(), plain);
        assert!(sent(json!({ "tag": "p", "nth": 0, "selector": "x".repeat(401) })).is_none());
        assert!(sent(json!({ "tag": "p", "nth": 0, "selector": "p", "at": { "page": "/", "nodes": vec![0; 201] } })).is_none());
    }
}

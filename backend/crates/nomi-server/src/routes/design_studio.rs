//! The Design Studio's routes. A chat's previews are listed for the people who can open the
//! chat, while Sora is on. A version's files are served to the Studio's frame by the
//! version's unguessable name alone: the frame is sandboxed into an origin of its own, so it
//! sends no sign-in and can reach nothing of Nomi's, and the response says so again in case the
//! address is opened outside the Studio.

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderName, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use chrono::{DateTime, Utc};
use nomi_agent_core::crew::{CODING_AGENT_TYPE, DESIGN_AGENT_TYPE};
use nomi_agent_core::design_approval::{self, Approval};
use nomi_agent_core::design_artifact::{self, Element, Kind, Page, ENTRY_PAGE, PREVIEW_TOKEN_CHARS};
use nomi_agent_core::design_directions::{self, Direction};
use nomi_agent_core::design_feedback::{self, Feedback, NewFeedback, MAX_OPEN_PER_CHAT};
use nomi_agent_core::design_memory;
use nomi_agent_design::board_edits::{self, BoardEdit, BoardRefusal};
use nomi_auth::extractor::AuthClaims;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::app::AppState;
use crate::routes::sessions::authorize_session_access;

/// What a preview page may do. `sandbox` without `allow-same-origin` gives it an origin of its
/// own (no cookies, no storage, nothing of Nomi's), and it can't call out, post forms or frame
/// anything. Only a page from the address it is served at (Nomi's own) can put it in a frame.
pub const PREVIEW_POLICY: &str = "sandbox allow-scripts; connect-src 'none'; form-action 'none'; base-uri 'none'; object-src 'none'; frame-src 'none'; frame-ancestors 'self'";
/// A preview's address is a link to pass on by hand, not something to be found by searching.
pub const PREVIEW_ROBOTS: &str = "noindex, nofollow";
/// How long a version's files may be kept by the browser, in seconds: a version never changes.
const PREVIEW_MAX_AGE_SECS: u32 = 3600;
/// The script that lets a page tell the Studio what was pointed at.
const BRIDGE: &str = include_str!("design_bridge.js");
const BODY_END: &str = "</body>";
const HTML_TYPE: &str = "text/html";
/// Who Sora's task comes from when the person approves a version: Nomi, on their behalf.
const APPROVED_BY: &str = "chitchat";

#[derive(Serialize)]
pub struct StudioDirectionSet {
    pub version: i32,
    pub brief_version: Option<i32>,
    pub directions: Vec<Direction>,
}

#[derive(Serialize)]
pub struct StudioPreview {
    pub version: i32,
    pub direction_id: String,
    pub title: String,
    /// What it is: a design, a deck, a video or an asset.
    pub kind: Kind,
    pub pages: Vec<Page>,
    pub elements: Vec<Element>,
    pub preview_token: String,
    pub published_url: Option<String>,
    /// Why it isn't published, when its newest publish failed.
    pub publish_error: Option<String>,
    /// Its OpenPencil `.pen` files, served beside its pages, for the Studio's canvas.
    pub pen_files: Vec<String>,
    pub drawing: Vec<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct StudioResponse {
    /// The newest proposed direction set for the chat, when Sora has proposed directions.
    pub directions: Option<StudioDirectionSet>,
    pub previews: Vec<StudioPreview>,
    /// Everything said about the chat's previews, oldest first.
    pub feedback: Vec<Feedback>,
    /// The approval that stands, when the person approved a version.
    pub approval: Option<Approval>,
    pub app_exists: bool,
}

/// `GET /api/sessions/:id/design`: the chat's preview versions, oldest first.
pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(session_id): Path<Uuid>) -> Result<Json<StudioResponse>, (StatusCode, &'static str)> {
    if !nomi_settings::config::agent_on(DESIGN_AGENT_TYPE).await {
        return Err((StatusCode::NOT_FOUND, "not found"));
    }
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    let failed = |e: sqlx::Error| {
        tracing::error!(error = %e, "design studio: couldn't list previews");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load previews")
    };
    let mut conn = state.pool.acquire().await.map_err(failed)?;
    let directions = design_directions::latest(&mut conn, session_id)
        .await
        .map_err(failed)?
        .map(|(version, brief_version, set)| StudioDirectionSet {
            version,
            brief_version,
            directions: set.directions,
        });
    let previews = design_artifact::list(&mut conn, session_id).await.map_err(failed)?;
    let feedback = design_feedback::list(&mut conn, session_id).await.map_err(failed)?;
    let approval = design_approval::current(&mut conn, session_id).await.map_err(failed)?;
    let app_exists = match project_of(&mut conn, session_id).await.map_err(failed)? {
        Some(project_id) => nomi_agent_core::build_flow::app_exists(&mut conn, project_id).await.map_err(failed)?,
        None => false,
    };
    Ok(Json(StudioResponse {
        app_exists,
        directions,
        feedback,
        approval,
        previews: previews
            .into_iter()
            .map(|stored| StudioPreview {
                version: stored.version,
                direction_id: stored.manifest.direction_id,
                title: stored.manifest.title,
                kind: stored.manifest.kind,
                pages: stored.manifest.pages,
                elements: stored.manifest.elements,
                preview_token: stored.preview_token,
                published_url: stored.published_url,
                publish_error: stored.publish_error,
                pen_files: stored.pen_files,
                drawing: stored.manifest.drawing,
                created_at: stored.created_at,
            })
            .collect(),
    }))
}

async fn project_of(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM projects WHERE id = chat_project($1)").bind(session_id).fetch_optional(conn).await
}

type Refused = (StatusCode, String);

fn refused(status: StatusCode, why: &str) -> Refused {
    (status, why.to_string())
}

fn not_finished() -> Refused {
    refused(StatusCode::CONFLICT, "that design isn't finished yet")
}

/// Says so to everyone with the chat's project open, so their page shows it without a reload.
async fn tell_open_pages(conn: &mut PgConnection, session_id: Uuid, what: &str) {
    match project_of(conn, session_id).await {
        Ok(Some(project_id)) => crate::project_events::changed(project_id, what),
        Ok(None) => {}
        Err(error) => tracing::warn!(%error, %session_id, what, "design studio: couldn't tell the project's open pages"),
    }
}

/// Whether this person may use the Studio for this chat; the refusal otherwise.
async fn studio_access(state: &AppState, user_id: Uuid, session_id: Uuid) -> Result<(), Refused> {
    if !nomi_settings::config::agent_on(DESIGN_AGENT_TYPE).await {
        return Err(refused(StatusCode::NOT_FOUND, "not found"));
    }
    authorize_session_access(&state.pool, user_id, session_id).await.map_err(|(status, why)| refused(status, why))
}

fn unavailable(e: sqlx::Error) -> Refused {
    tracing::error!(error = %e, "design studio: the database couldn't be reached");
    refused(StatusCode::INTERNAL_SERVER_ERROR, "that didn't work, try again")
}

/// The version a request's body names.
fn version_of(input: &serde_json::Value) -> Result<i32, Refused> {
    input
        .get("version")
        .and_then(serde_json::Value::as_i64)
        .and_then(|version| i32::try_from(version).ok())
        .ok_or_else(|| refused(StatusCode::UNPROCESSABLE_ENTITY, "version is required"))
}

/// `POST /api/sessions/:id/design/feedback`: something said about one version, kept for good.
pub async fn add_feedback(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(input): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<Feedback>), Refused> {
    studio_access(&state, claims.sub, session_id).await?;
    let version = version_of(&input)?;
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let manifest = design_artifact::version(&mut conn, session_id, version).await.map_err(unavailable)?.ok_or_else(|| refused(StatusCode::NOT_FOUND, "no such version"))?;
    let feedback = NewFeedback::parse(version, &manifest, &input).map_err(|why| (StatusCode::UNPROCESSABLE_ENTITY, why))?;
    if design_feedback::open_count(&mut conn, session_id).await.map_err(unavailable)? >= MAX_OPEN_PER_CHAT {
        return Err(refused(StatusCode::UNPROCESSABLE_ENTITY, "there is a lot of feedback waiting already: ask Sora for a new version first"));
    }
    let kept = design_feedback::add(&mut conn, session_id, claims.sub, &feedback).await.map_err(unavailable)?;
    tell_open_pages(&mut conn, session_id, "design.changed").await;
    Ok((StatusCode::CREATED, Json(kept)))
}

/// `POST /api/sessions/:id/design/approval`: the person says this version is the design to
/// build. Only a signed-in person who can open the chat can; in the chat, Sora records the
/// approval they type with approve_version, which checks their own words.
pub async fn approve(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(input): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<Approval>), Refused> {
    studio_access(&state, claims.sub, session_id).await?;
    let version = version_of(&input)?;
    let note = design_approval::note_of(&input).map_err(|why| (StatusCode::UNPROCESSABLE_ENTITY, why))?;
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let manifest = design_artifact::version(&mut conn, session_id, version)
        .await
        .map_err(unavailable)?
        .ok_or_else(|| refused(StatusCode::NOT_FOUND, "no such version"))?;
    if !manifest.drawing.is_empty() {
        return Err(not_finished());
    }
    let approval = design_approval::approve(&mut conn, session_id, claims.sub, version, note.as_deref()).await.map_err(unavailable)?;
    tell_open_pages(&mut conn, session_id, "design.approved").await;
    // Approving is the go-ahead to build: Sora writes the handoff and passes it to Koda without
    // the person having to say so in the chat too.
    let task = nomi_agent_core::prompts::DESIGN_APPROVED_TASK.replace("{version}", &version.to_string());
    if let Err(why) = nomi_agent_core::delegation::create_delegation(&mut conn, None, session_id, APPROVED_BY, DESIGN_AGENT_TYPE, &task, claims.sub).await {
        tracing::warn!(error = %why, %session_id, "design studio: the approval didn't reach Sora");
    }
    Ok((StatusCode::CREATED, Json(approval)))
}

pub async fn stop(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(session_id): Path<Uuid>) -> Result<StatusCode, Refused> {
    studio_access(&state, claims.sub, session_id).await?;
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    nomi_agent_core::stop::stop_agent_in_chat(&mut conn, session_id, DESIGN_AGENT_TYPE).await.map_err(unavailable)?;
    Ok(StatusCode::ACCEPTED)
}

fn passed_over(directions: Vec<Direction>, chosen: &str, undrawn: &[String]) -> Vec<String> {
    directions.into_iter().filter(|dir| dir.id != chosen && !undrawn.contains(&dir.id)).map(|dir| dir.name).collect()
}

#[derive(Serialize)]
pub struct SelectAndBuildOutcome {
    pub approval: Approval,
    pub handoff_version: i32,
    pub direction_id: String,
    pub design_system: nomi_agent_design::handoff::DesignSystemContract,
    pub delegated_to: &'static str,
    pub project_id: Option<Uuid>,
}

/// `POST /api/sessions/:id/design/select-and-build`: 1-click approval + deterministic
/// `design-system.json` handoff (`0` LLM turns) + immediate dispatch to Koda (when a project
/// exists) + async verified `direction_win` RAG memory write-back for Sora.
pub async fn select_and_build(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(input): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<SelectAndBuildOutcome>), Refused> {
    studio_access(&state, claims.sub, session_id).await?;
    let version = version_of(&input)?;
    let requested_direction = input
        .get("direction_id")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);
    let screen_id = input
        .get("screen_id")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let note = design_approval::note_of(&input).map_err(|why| (StatusCode::UNPROCESSABLE_ENTITY, why))?;

    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let manifest = design_artifact::version(&mut conn, session_id, version)
        .await
        .map_err(unavailable)?
        .ok_or_else(|| refused(StatusCode::NOT_FOUND, "no such version"))?;
    let wanted = requested_direction.as_deref().unwrap_or(&manifest.direction_id);
    if manifest.drawing.iter().any(|id| id.eq_ignore_ascii_case(wanted)) {
        return Err(not_finished());
    }
    let project_id = project_of(&mut conn, session_id).await.map_err(unavailable)?;
    if project_id.is_some() && nomi_agent_core::delegation::task_in_hand(&mut conn, session_id, CODING_AGENT_TYPE).await.map_err(unavailable)?.is_some() {
        return Err(refused(StatusCode::LOCKED, "Koda is still working in this chat"));
    }
    let files = design_artifact::files(&mut conn, session_id, version).await.map_err(unavailable)?;
    let directions_latest = design_directions::latest(&mut conn, session_id).await.map_err(unavailable)?;
    let chosen_direction_id = requested_direction
        .clone()
        .unwrap_or_else(|| manifest.direction_id.clone());
    let chosen_direction = directions_latest
        .as_ref()
        .and_then(|(_, _, set)| set.find(&chosen_direction_id).cloned());
    let approval_note = note.clone().unwrap_or_else(|| {
        chosen_direction
            .as_ref()
            .map(|d| format!("Selected {} ({})", d.name, d.id))
            .unwrap_or_else(|| format!("Selected {chosen_direction_id}"))
    });

    let approval = design_approval::approve(&mut conn, session_id, claims.sub, version, Some(&approval_note))
        .await
        .map_err(unavailable)?;
    tell_open_pages(&mut conn, session_id, "design.approved").await;

    if !manifest.drawing.is_empty() {
        nomi_agent_core::stop::stop_agent_in_chat(&mut conn, session_id, DESIGN_AGENT_TYPE).await.map_err(unavailable)?;
    }

    let design_system = nomi_agent_design::handoff::extract_design_system(
        &manifest,
        &files,
        chosen_direction.as_ref(),
        screen_id.as_deref(),
    );
    let spec = nomi_agent_design::handoff::build_deterministic_spec(
        &manifest,
        &files,
        chosen_direction.as_ref(),
        screen_id.as_deref(),
        Some(&approval_note),
    )
    .map_err(|why| refused(StatusCode::UNPROCESSABLE_ENTITY, &why))?;

    let brief_latest = nomi_agent_core::design_brief::latest(&mut conn, session_id).await.map_err(unavailable)?;
    let feedback_all = design_feedback::list(&mut conn, session_id).await.map_err(unavailable)?;
    let published = nomi_agent_core::static_publish::latest(&mut conn, session_id, version).await.map_err(unavailable)?;
    let agent_session_id: Uuid = sqlx::query_scalar(
        "SELECT agent_session_id FROM design_artifacts WHERE session_id = $1 AND version = $2 LIMIT 1",
    )
    .bind(session_id)
    .bind(version)
    .fetch_optional(&mut *conn)
    .await
    .map_err(unavailable)?
    .unwrap_or_else(Uuid::nil);

    let package = nomi_agent_core::design_handoff::Package {
        spec,
        artifact_version: version,
        direction_id: chosen_direction_id.clone(),
        studio_link: nomi_agent_design::tools::studio_link(session_id, version),
        published_url: published.map(|p| p.url),
        brief_version: brief_latest.as_ref().map(|(v, _)| *v),
        brief: brief_latest.map(|(_, b)| b),
        feedback: feedback_all
            .iter()
            .map(nomi_agent_core::design_handoff::FeedbackOutcome::from)
            .collect(),
    };
    let handoff_version = nomi_agent_core::design_handoff::save(
        &mut conn,
        session_id,
        agent_session_id,
        claims.sub,
        &package,
    )
    .await
    .map_err(unavailable)?;

    let (delegated_to, task) = match project_id {
        Some(pid) => {
            let applies = nomi_agent_core::build_flow::app_exists(&mut conn, pid).await.map_err(unavailable)?;
            let task = if applies { nomi_agent_core::prompts::DESIGN_APPLY_TASK } else { nomi_agent_core::prompts::DESIGN_BUILD_TASK };
            let task = task
                .replace("{project}", &pid.to_string())
                .replace("{version}", &version.to_string())
                .replace("{direction}", &chosen_direction_id)
                .replace("{handoff}", &handoff_version.to_string());
            (CODING_AGENT_TYPE, task)
        }
        None => (
            DESIGN_AGENT_TYPE,
            nomi_agent_core::prompts::DESIGN_APPROVED_TASK.replace("{version}", &version.to_string()),
        ),
    };
    if let Err(why) = nomi_agent_core::delegation::create_delegation(
        &mut conn,
        None,
        session_id,
        APPROVED_BY,
        delegated_to,
        &task,
        claims.sub,
    )
    .await
    {
        tracing::warn!(error = %why, %session_id, delegated_to, "design studio: select-and-build delegation failed");
    }

    let pool = state.pool.clone();
    let settings_key = state.settings_key;
    let http_client = state.http_client.clone();
    let user_id = claims.sub;
    let pick = design_memory::DesignPick {
        version,
        design_title: manifest.title.clone(),
        kind: manifest.kind,
        direction_id: chosen_direction_id.clone(),
        direction_name: chosen_direction.as_ref().map_or_else(|| chosen_direction_id.clone(), |d| d.name.clone()),
        fonts: chosen_direction.as_ref().map(|d| vec![d.typography.heading.clone(), d.typography.body.clone()]).unwrap_or_default(),
        ground_hex: design_system.colors.first().map(|c| c.value.clone()).unwrap_or_default(),
        passed_over: passed_over(directions_latest.map(|(_, _, set)| set.directions).unwrap_or_default(), &chosen_direction_id, &manifest.drawing),
    };
    tokio::spawn(async move {
        let embedder = crate::bootstrap::build_embedding_provider_from_settings_or_env(
            &pool,
            &settings_key,
            http_client,
            Some(user_id),
        )
        .await;
        let Ok(mut bg_conn) = pool.acquire().await else {
            return;
        };
        if let Err(err) = design_memory::learn_from_pick(&mut bg_conn, user_id, &pick, Some(embedder.as_ref())).await {
            tracing::warn!(%session_id, version, error = %err, "design memory: failed to store direction_win");
        }
        let comments = design_memory::learn_from_resolved_comments(&mut bg_conn, session_id, user_id, version, &pick.design_title, pick.kind, Some(embedder.as_ref()));
        if let Err(err) = comments.await {
            tracing::warn!(%session_id, version, error = %err, "design memory: failed to store feedback_resolved");
        }
    });

    Ok((
        StatusCode::CREATED,
        Json(SelectAndBuildOutcome {
            approval,
            handoff_version,
            direction_id: chosen_direction_id,
            design_system,
            delegated_to,
            project_id,
        }),
    ))
}

async fn save_changed(
    conn: &mut PgConnection,
    session_id: Uuid,
    user_id: Uuid,
    version: i32,
    manifest: &design_artifact::Manifest,
    files: Vec<design_artifact::ArtifactFile>,
) -> Result<i32, Refused> {
    let described = serde_json::json!({
        "direction_id": manifest.direction_id,
        "title": manifest.title,
        "kind": manifest.kind.name(),
    });
    let mut artifact = design_artifact::DesignArtifact::from_files(&described, files).map_err(|why| refused(StatusCode::UNPROCESSABLE_ENTITY, &why))?;
    artifact.inherit_descriptions(manifest, &described);
    let directions_version = design_directions::latest(conn, session_id).await.map_err(unavailable)?.map(|(v, _, _)| v);
    let agent_session_id: Uuid = sqlx::query_scalar("SELECT agent_session_id FROM design_artifacts WHERE session_id = $1 AND version = $2 LIMIT 1")
        .bind(session_id)
        .bind(version)
        .fetch_optional(&mut *conn)
        .await
        .map_err(unavailable)?
        .unwrap_or_else(Uuid::nil);
    design_artifact::save(conn, session_id, agent_session_id, user_id, directions_version, &artifact).await.map_err(unavailable)
}

#[derive(Deserialize)]
pub struct EditRequest {
    edits: Vec<BoardEdit>,
}

#[derive(Serialize)]
pub struct EditOutcome {
    pub version: i32,
}

pub async fn edit(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(input): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<EditOutcome>), Refused> {
    studio_access(&state, claims.sub, session_id).await?;
    let version = version_of(&input)?;
    let EditRequest { edits } = serde_json::from_value(input).map_err(|_| refused(StatusCode::UNPROCESSABLE_ENTITY, "edits is required"))?;
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let manifest = design_artifact::version(&mut conn, session_id, version)
        .await
        .map_err(unavailable)?
        .ok_or_else(|| refused(StatusCode::NOT_FOUND, "no such version"))?;
    if !manifest.drawing.is_empty() {
        return Err(not_finished());
    }
    let files = design_artifact::files(&mut conn, session_id, version).await.map_err(unavailable)?;
    let changed = board_edits::apply(&files, &edits).map_err(|why| match why {
        BoardRefusal::Gone(part) => refused(StatusCode::CONFLICT, &format!("{part} isn't on the board any more")),
        BoardRefusal::Invalid(why) => refused(StatusCode::UNPROCESSABLE_ENTITY, &why),
    })?;
    let version = save_changed(&mut conn, session_id, claims.sub, version, &manifest, changed).await?;
    tell_open_pages(&mut conn, session_id, "design.changed").await;
    Ok((StatusCode::CREATED, Json(EditOutcome { version })))
}

#[derive(Debug, Default, Deserialize)]
pub struct SwapPaletteRequest {
    pub version: Option<i32>,
    #[serde(default)]
    pub screen_id: Option<String>,
    #[serde(default)]
    pub palette_id: Option<String>,
    #[serde(default)]
    pub palette: Option<nomi_agent_design::palette_swap::PaletteTokens>,
    #[serde(default)]
    pub brand_kit_id: Option<Uuid>,
}

#[derive(Serialize)]
pub struct SwapPaletteOutcome {
    pub version: i32,
    pub palette_id: String,
    pub palette_name: String,
    pub updated_tokens: usize,
}

fn brand_kit_palette_to_tokens(
    palette: &nomi_agent_core::brand_kit::BrandKitPalette,
) -> Result<nomi_agent_design::palette_swap::PaletteTokens, String> {
    let valid = nomi_agent_core::brand_kit::validate_palette_hexes(palette)?;
    nomi_agent_design::palette_swap::PaletteTokens {
        bg: valid.bg,
        surface: valid.surface,
        ink: valid.ink,
        muted: valid.muted,
        accent: valid.accent,
        border: valid.border,
    }
    .validate()
}

/// `POST /api/sessions/:id/design/swap-palette`: instant, zero-LLM `$color-*` / `$d{slot}-*`
/// token mutation on an existing `.pen` preview version, saved cleanly as the next version.
pub async fn swap_palette(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(input): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<SwapPaletteOutcome>), Refused> {
    studio_access(&state, claims.sub, session_id).await?;
    let version = version_of(&input)?;
    let req: SwapPaletteRequest = serde_json::from_value(input.clone()).map_err(|_| {
        refused(
            StatusCode::UNPROCESSABLE_ENTITY,
            "palette needs bg, surface, ink, muted, accent, and border hex colors",
        )
    })?;
    let screen_id = req
        .screen_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let (palette_id, palette_name, tokens) = if let Some(kit_id) = req.brand_kit_id {
        let org_id: Uuid = sqlx::query_scalar("SELECT org_id FROM sessions WHERE id = $1")
            .bind(session_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(unavailable)?
            .ok_or_else(|| refused(StatusCode::NOT_FOUND, "session not found"))?;
        crate::routes::orgs::require_member(&state.pool, claims.sub, org_id)
            .await
            .map_err(|(status, why)| refused(status, why))?;
        let kit = nomi_agent_core::brand_kit::get_by_id(&state.pool, org_id, kit_id)
            .await
            .map_err(unavailable)?
            .ok_or_else(|| refused(StatusCode::NOT_FOUND, "brand kit not found"))?;
        let tokens = brand_kit_palette_to_tokens(&kit.palette)
            .map_err(|why| refused(StatusCode::UNPROCESSABLE_ENTITY, &why))?;
        (format!("brand-kit:{kit_id}"), kit.name, tokens)
    } else if let Some(preset_id) = req
        .palette_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let preset = nomi_agent_design::palette_swap::find_preset(preset_id)
            .ok_or_else(|| refused(StatusCode::UNPROCESSABLE_ENTITY, "unknown palette_id preset"))?;
        (preset.id.to_string(), preset.name.to_string(), preset.tokens)
    } else if let Some(custom) = req.palette {
        let valid = custom.validate().map_err(|why| refused(StatusCode::UNPROCESSABLE_ENTITY, &why))?;
        ("custom".to_string(), "Custom Palette".to_string(), valid)
    } else {
        return Err(refused(
            StatusCode::UNPROCESSABLE_ENTITY,
            "palette_id, palette, or brand_kit_id is required",
        ));
    };

    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let manifest = design_artifact::version(&mut conn, session_id, version)
        .await
        .map_err(unavailable)?
        .ok_or_else(|| refused(StatusCode::NOT_FOUND, "no such version"))?;
    if !manifest.drawing.is_empty() {
        return Err(not_finished());
    }
    let files = design_artifact::files(&mut conn, session_id, version).await.map_err(unavailable)?;
    let (swapped_files, updated_tokens) =
        nomi_agent_design::palette_swap::swap_pen_palette(&files, &tokens, screen_id.as_deref())
            .map_err(|why| refused(StatusCode::UNPROCESSABLE_ENTITY, &why))?;

    let next_version = save_changed(&mut conn, session_id, claims.sub, version, &manifest, swapped_files).await?;
    tell_open_pages(&mut conn, session_id, "design.changed").await;

    Ok((
        StatusCode::CREATED,
        Json(SwapPaletteOutcome {
            version: next_version,
            palette_id,
            palette_name,
            updated_tokens,
        }),
    ))
}

/// What publishing a version again came to.
#[derive(Debug, Serialize)]
pub struct PublishOutcome {
    pub version: i32,
    pub published_url: Option<String>,
    pub publish_error: Option<String>,
}

pub fn publish_outcome(version: i32, published: Result<nomi_agent_core::static_publish::Published, String>) -> PublishOutcome {
    match published {
        Ok(at) => PublishOutcome { version, published_url: Some(at.url), publish_error: None },
        Err(why) => PublishOutcome { version, published_url: None, publish_error: Some(why) },
    }
}

/// `POST /api/sessions/:id/design/publish`: publishes a version again, after it couldn't be.
/// The answer says where it is now, or why it still isn't, and both are kept for the Studio.
pub async fn publish(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(input): Json<serde_json::Value>,
) -> Result<Json<PublishOutcome>, Refused> {
    studio_access(&state, claims.sub, session_id).await?;
    let version = version_of(&input)?;
    let (manifest, files) = {
        let mut conn = state.pool.acquire().await.map_err(unavailable)?;
        let manifest = design_artifact::version(&mut conn, session_id, version).await.map_err(unavailable)?.ok_or_else(|| refused(StatusCode::NOT_FOUND, "no such version"))?;
        let listed = design_artifact::list(&mut conn, session_id).await.map_err(unavailable)?;
        let stored = listed.iter().find(|v| v.version == version).ok_or_else(|| refused(StatusCode::NOT_FOUND, "no such version"))?;
        retry_allowed(stored.published_url.as_deref(), stored.publish_error.as_deref())?;
        (manifest, design_artifact::files(&mut conn, session_id, version).await.map_err(unavailable)?)
    };
    // No connection is held through the upload, which can take minutes.
    let files = nomi_agent_core::deck_runtime::publishable_files(manifest.kind, &files);
    let request = nomi_agent_core::static_publish::PublishRequest { user_id: claims.sub, session_id, version, title: &manifest.title, files: &files };
    let publisher = crate::static_publisher::ShipyardStaticPublisher::shared(state.pool.clone());
    let published = nomi_agent_core::static_publish::publish(publisher.as_ref(), &request).await;
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let published = nomi_agent_core::static_publish::record_outcome(&mut conn, session_id, version, published).await;
    tell_open_pages(&mut conn, session_id, "design.changed").await;
    Ok(Json(publish_outcome(version, published)))
}

/// An image Sora made for the chat, to the people who can open it (the chat's image block).
pub async fn image(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path((session_id, file)): Path<(Uuid, String)>) -> Response {
    use nomi_agent_core::design_images;
    if let Err(refused) = authorize_session_access(&state.pool, claims.sub, session_id).await {
        return refused.into_response();
    }
    let path = design_images::path_in_version(&file);
    let Some(file) = design_images::file_of(&path) else {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    };
    match nomi_storage::blob::attachment_store().get_bytes(&design_images::key(session_id, file)).await {
        Ok(Some(bytes)) => (
            [
                (header::CONTENT_TYPE, HeaderValue::from_static(design_images::content_type(file))),
                (header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=3600")),
                (header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            ],
            bytes,
        )
            .into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "not found").into_response(),
        Err(e) => {
            tracing::error!(error = %e, "design studio: couldn't read a chat's image");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to load the image").into_response()
        }
    }
}

/// A version is published again only when it isn't published now: never tried, or its newest
/// publish failed. Each publish uploads every file to Shipyard again.
pub fn retry_allowed(published_url: Option<&str>, publish_error: Option<&str>) -> Result<(), Refused> {
    match (published_url, publish_error) {
        (Some(_), None) => Err(refused(StatusCode::CONFLICT, "this version is already published")),
        _ => Ok(()),
    }
}

/// The file a request path means: nothing is the entry page, a folder its index page.
pub fn file_path(requested: &str) -> String {
    let path = requested.trim_start_matches('/');
    if path.is_empty() {
        ENTRY_PAGE.to_string()
    } else if path.ends_with('/') {
        format!("{path}{ENTRY_PAGE}")
    } else {
        path.to_string()
    }
}

/// A video's root page with its scenes inline and the video runtime linked, which mounts and plays
/// them: the preview may not fetch its scene files itself.
async fn video_page(conn: &mut sqlx::PgConnection, token: &str, html: &str) -> Result<String, sqlx::Error> {
    let mut scenes = std::collections::HashMap::new();
    for src in nomi_agent_core::video_runtime::scene_sources(html) {
        if let Some((_, content)) = design_artifact::file_by_token(&mut *conn, token, &src).await? {
            scenes.insert(src, content);
        }
    }
    Ok(nomi_agent_core::video_runtime::with_scenes(html, |src| scenes.get(src).cloned()))
}

/// `html` with the Studio's script added at the end of its body, told which page it is on.
pub fn with_bridge(page: &str, html: &str) -> String {
    let script = format!("<script>window.__nomiDesignPage={};\n{BRIDGE}</script>", serde_json::Value::String(page.to_string()));
    match html.to_ascii_lowercase().rfind(BODY_END) {
        Some(at) => format!("{}{script}{}", &html[..at], &html[at..]),
        None => format!("{html}{script}"),
    }
}

fn looks_like_a_token(token: &str) -> bool {
    token.len() == PREVIEW_TOKEN_CHARS && token.chars().all(|c| c.is_ascii_hexdigit())
}

async fn serve(state: &AppState, token: &str, requested: &str) -> Response {
    let not_found = || (StatusCode::NOT_FOUND, "not found").into_response();
    if !looks_like_a_token(token) {
        return not_found();
    }
    let path = file_path(requested);
    let failed = |e: String| {
        tracing::error!(error = %e, "design studio: couldn't read a preview file");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load the preview").into_response()
    };
    let mut conn = match state.pool.acquire().await {
        Ok(conn) => conn,
        Err(e) => return failed(e.to_string()),
    };
    // An image Sora made for the version's chat (`design_images::PREFIX`): only that chat's.
    if let Some(file) = nomi_agent_core::design_images::file_of(&path) {
        let session_id = match design_artifact::session_of_token(&mut conn, token).await {
            Ok(Some(session_id)) => session_id,
            Ok(None) => return not_found(),
            Err(e) => return failed(e.to_string()),
        };
        let bytes = match nomi_storage::blob::attachment_store().get_bytes(&nomi_agent_core::design_images::key(session_id, file)).await {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return not_found(),
            Err(e) => return failed(e.to_string()),
        };
        return fenced(nomi_agent_core::design_images::content_type(file), bytes);
    }
    let runtime = nomi_agent_core::deck_runtime::file(&path).or_else(|| nomi_agent_core::video_runtime::file(&path));
    let file = match runtime {
        // The deck and video runtimes are served beside every version's own files.
        Some(text) => design_artifact::token_exists(&mut conn, token).await.map(|exists| {
            exists.then(|| (design_artifact::content_type_of(&path).unwrap_or("text/plain; charset=utf-8").to_string(), text.to_string()))
        }),
        None => design_artifact::file_by_token(&mut conn, token, &path).await,
    };
    let (content_type, content) = match file {
        Ok(Some(file)) => file,
        Ok(None) => return not_found(),
        Err(e) => return failed(e.to_string()),
    };
    let content = if path == ENTRY_PAGE && nomi_agent_core::video_runtime::is_composition(&content) {
        match video_page(&mut conn, token, &content).await {
            Ok(page) => page,
            Err(e) => return failed(e.to_string()),
        }
    } else {
        content
    };
    let body = if content_type.starts_with(HTML_TYPE) { with_bridge(&path, &content) } else { content };
    fenced(&content_type, body.into_bytes())
}

/// A preview file's answer, fenced in like every file of a preview.
fn fenced(content_type: &str, body: Vec<u8>) -> Response {
    let content_type = HeaderValue::from_str(content_type).unwrap_or(HeaderValue::from_static("application/octet-stream"));
    let cache = HeaderValue::from_str(&format!("private, max-age={PREVIEW_MAX_AGE_SECS}")).unwrap_or(HeaderValue::from_static("no-store"));
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(PREVIEW_POLICY)),
            (header::REFERRER_POLICY, HeaderValue::from_static("no-referrer")),
            (header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (HeaderName::from_static("x-robots-tag"), HeaderValue::from_static(PREVIEW_ROBOTS)),
            // The page's own origin is opaque, so its fonts and module scripts are cross-origin
            // loads; the address is already the whole permission.
            (header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*")),
            (HeaderName::from_static("cross-origin-resource-policy"), HeaderValue::from_static("cross-origin")),
            (header::CACHE_CONTROL, cache),
        ],
        body,
    )
        .into_response()
}

/// `GET /api/design/preview/:token`: the version's entry page.
pub async fn preview_index(State(state): State<AppState>, Path(token): Path<String>) -> Response {
    serve(&state, &token, "").await
}

/// `GET /api/design/preview/:token/*path`: one file of the version.
pub async fn preview_file(State(state): State<AppState>, Path((token, path)): Path<(String, String)>) -> Response {
    serve(&state, &token, &path).await
}

#[derive(Deserialize)]
pub struct ExportQuery {
    pub format: String,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub theme: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExportKind {
    Render(nomi_render::RenderKind),
    PenPng,
    PenPdf,
}

fn export_kind_for(kind: Kind, format: &str) -> Result<ExportKind, (StatusCode, String)> {
    match (kind, format.trim().to_ascii_lowercase().as_str()) {
        (Kind::Deck, "pdf") => Ok(ExportKind::Render(nomi_render::RenderKind::DeckPdf)),
        (Kind::Deck, "pptx") => Ok(ExportKind::Render(nomi_render::RenderKind::DeckPptx)),
        (Kind::Video, "mp4") => Ok(ExportKind::Render(nomi_render::RenderKind::VideoMp4)),
        (Kind::Design | Kind::Asset, "png") => Ok(ExportKind::PenPng),
        (Kind::Design | Kind::Asset, "pdf") => Ok(ExportKind::PenPdf),
        (Kind::Design | Kind::Asset, other) => Err((StatusCode::BAD_REQUEST, format!("designs export as png or pdf, not \"{other}\""))),
        (Kind::Deck, other) => Err((StatusCode::BAD_REQUEST, format!("decks export as pdf or pptx, not \"{other}\""))),
        (Kind::Video, other) => Err((StatusCode::BAD_REQUEST, format!("videos export as mp4, not \"{other}\""))),
    }
}

/// Finds `_images/<file>` paths referenced anywhere in the preview's text files.
fn referenced_images(files: &[design_artifact::ArtifactFile]) -> Vec<String> {
    let mut found = Vec::new();
    let prefix = nomi_agent_core::design_images::PREFIX;
    for file in files {
        let mut rest = file.content.as_str();
        while let Some(at) = rest.find(prefix) {
            rest = &rest[at..];
            let end = rest
                .find(|c: char| matches!(c, '"' | '\'' | ')' | ' ' | '\t' | '\r' | '\n' | '<' | '>' | '?' | '#'))
                .unwrap_or(rest.len());
            let candidate = &rest[..end];
            if let Some(name) = nomi_agent_core::design_images::file_of(candidate) {
                let name = name.to_string();
                if !found.contains(&name) {
                    found.push(name);
                }
            }
            rest = &rest[end..];
        }
    }
    found
}

fn image_mime_for_name(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "image/jpeg"
    }
}

fn export_filename(title: &str, version: i32, ext: &str) -> String {
    let slug: String = title
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let base = if slug.is_empty() { "design" } else { slug.as_str() };
    let base: String = base.chars().take(60).collect();
    format!("{base}-v{version}.{ext}")
}

fn clean_cache_tag(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let slug: String = trimmed
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .chars()
        .take(48)
        .collect();
    if slug.is_empty() {
        None
    } else {
        Some(slug)
    }
}

fn export_blob_meta(
    session_id: Uuid,
    version: i32,
    kind: ExportKind,
    target: Option<&str>,
    theme: Option<&str>,
) -> (String, &'static str, &'static str) {
    let (ext, content_type) = match kind {
        ExportKind::Render(nomi_render::RenderKind::DeckPdf) => ("pdf", "application/pdf"),
        ExportKind::Render(nomi_render::RenderKind::DeckPptx) => ("pptx", "application/vnd.openxmlformats-officedocument.presentationml.presentation"),
        ExportKind::Render(nomi_render::RenderKind::VideoMp4) => ("mp4", "video/mp4"),
        ExportKind::PenPng => ("png", "image/png"),
        ExportKind::PenPdf => ("pdf", "application/pdf"),
    };
    let key = match kind {
        ExportKind::Render(_) => format!("design-exports/{session_id}/v{version}.{ext}"),
        ExportKind::PenPng | ExportKind::PenPdf => {
            let t = clean_cache_tag(target).unwrap_or_else(|| "all".to_string());
            let th = clean_cache_tag(theme).unwrap_or_else(|| "auto".to_string());
            format!("design-exports/{session_id}/v{version}.{t}.{th}.{ext}")
        }
    };
    (key, content_type, ext)
}

fn export_response(bytes: Vec<u8>, content_type: &'static str, filename: &str, cache_hit: bool) -> Response {
    let mut response = (StatusCode::OK, bytes).into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    if let Ok(disp) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
        headers.insert(header::CONTENT_DISPOSITION, disp);
    }
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=3600"));
    headers.insert(
        HeaderName::from_static("x-export-cache"),
        HeaderValue::from_static(if cache_hit { "hit" } else { "miss" }),
    );
    response
}

/// `GET /api/sessions/:id/design/versions/:version/export?format=pdf|pptx|mp4|png`:
/// serves the cached export from S3 when already rendered; otherwise renders on demand
/// (`.pen` natively via `nomi_agent_design::render`, HTML decks/videos via `nomi-render`)
/// and persists the file to S3 for future downloads.
pub async fn export(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, version)): Path<(Uuid, i32)>,
    Query(query): Query<ExportQuery>,
) -> Result<Response, (StatusCode, String)> {
    if !nomi_settings::config::agent_on(DESIGN_AGENT_TYPE).await {
        return Err((StatusCode::NOT_FOUND, "not found".to_string()));
    }
    authorize_session_access(&state.pool, claims.sub, session_id)
        .await
        .map_err(|(code, msg)| (code, msg.to_string()))?;
    let failed = |e: sqlx::Error| {
        tracing::error!(error = %e, "design studio: couldn't load version for export");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load design version".to_string())
    };
    let mut conn = state.pool.acquire().await.map_err(failed)?;
    let manifest = design_artifact::version(&mut conn, session_id, version)
        .await
        .map_err(failed)?
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no design version {version}")))?;
    let export_kind = export_kind_for(manifest.kind, &query.format)?;
    let (blob_key, content_type, ext) = export_blob_meta(
        session_id,
        version,
        export_kind,
        query.target.as_deref(),
        query.theme.as_deref(),
    );
    let filename = export_filename(&manifest.title, version, ext);
    let store = nomi_storage::blob::attachment_store();

    // Serve directly from S3 if this immutable version+format was already exported.
    match store.get_bytes(&blob_key).await {
        Ok(Some(cached)) => return Ok(export_response(cached, content_type, &filename, true)),
        Ok(None) => {}
        Err(e) => tracing::warn!(error = %e, key = %blob_key, "design export: S3 cache lookup failed, rendering fresh"),
    }

    let raw_files = design_artifact::files(&mut conn, session_id, version).await.map_err(failed)?;

    let out_bytes: Vec<u8> = match export_kind {
        ExportKind::PenPng | ExportKind::PenPdf => {
            use base64::Engine as _;
            let mut image_map = std::collections::HashMap::new();
            for img_name in referenced_images(&raw_files) {
                let key = nomi_agent_core::design_images::key(session_id, &img_name);
                if let Ok(Some(bytes)) = store.get_bytes(&key).await {
                    let mime = image_mime_for_name(&img_name);
                    let path = nomi_agent_core::design_images::path_in_version(&img_name);
                    let data_uri = format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(&bytes));
                    image_map.insert(path, data_uri);
                }
            }
            let file_refs: Vec<(&str, &str)> = raw_files.iter().map(|f| (f.path.as_str(), f.content.as_str())).collect();
            let families = nomi_agent_design::fonts::extract_font_families(&file_refs);
            let fontdb = nomi_agent_design::fonts::FontCache::global().ensure_loaded(&families).await;
            let target = query.target.as_deref();
            let theme = query.theme.as_deref();
            match export_kind {
                ExportKind::PenPng => {
                    let shot = nomi_agent_design::render::render_pen_screenshot_with_assets(
                        &file_refs,
                        target,
                        theme,
                        &image_map,
                        fontdb,
                    )
                    .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
                    base64::engine::general_purpose::STANDARD
                        .decode(&shot.png_base64)
                        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("invalid PNG output: {e}")))?
                }
                ExportKind::PenPdf => nomi_agent_design::render::render_pen_pdf_with_assets(
                    &file_refs,
                    target,
                    theme,
                    &image_map,
                    fontdb,
                )
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?,
                ExportKind::Render(_) => unreachable!(),
            }
        }
        ExportKind::Render(render_kind) => {
            let bundled = nomi_agent_core::video_runtime::bundle_for(manifest.kind, &raw_files);

            // Stage any `_images/<file>` assets generated by Sora that the deck or video references.
            let mut binary_files = Vec::new();
            for img_name in referenced_images(&raw_files) {
                let key = nomi_agent_core::design_images::key(session_id, &img_name);
                if let Ok(Some(bytes)) = store.get_bytes(&key).await {
                    binary_files.push(nomi_render::RenderBinaryFile {
                        path: nomi_agent_core::design_images::path_in_version(&img_name),
                        bytes,
                    });
                }
            }

            let req = nomi_render::RenderRequest {
                kind: render_kind,
                title: Some(manifest.title.clone()),
                files: bundled
                    .into_iter()
                    .map(|f| nomi_render::RenderFile { path: f.path, content: f.content })
                    .collect(),
                binary_files,
            };

            let out = nomi_render::Renderer::shared().render(&req).await.map_err(|e| match e {
                nomi_render::RenderError::InvalidInput(m) => (StatusCode::BAD_REQUEST, m),
                nomi_render::RenderError::Unavailable(m) => (StatusCode::SERVICE_UNAVAILABLE, m),
                nomi_render::RenderError::Timeout(m) => (StatusCode::GATEWAY_TIMEOUT, m),
                nomi_render::RenderError::Failed(m) => (StatusCode::UNPROCESSABLE_ENTITY, m),
                nomi_render::RenderError::Internal(m) => {
                    tracing::error!(error = %m, "design export: internal render error");
                    (StatusCode::INTERNAL_SERVER_ERROR, "export failed".to_string())
                }
            })?;
            out.bytes
        }
    };

    if let Err(e) = store.put_bytes(&blob_key, out_bytes.clone(), content_type).await {
        tracing::warn!(error = %e, key = %blob_key, "design export: failed to cache rendered file in S3");
    }

    Ok(export_response(out_bytes, content_type, &filename, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_version_that_is_not_published_is_published_again() {
        assert_eq!(retry_allowed(None, Some("publishing previews isn't set up")), Ok(()));
        assert_eq!(retry_allowed(None, None), Ok(()), "never tried");
        assert_eq!(retry_allowed(Some("https://ship.example/dpl/d1"), Some("Shipyard refused it")), Ok(()), "its newest publish failed");
        assert_eq!(retry_allowed(Some("https://ship.example/dpl/d1"), None).unwrap_err().0, StatusCode::CONFLICT);
    }

    #[test]
    fn a_publish_answer_says_where_or_why_not() {
        let at = nomi_agent_core::static_publish::Published { provider: "shipyard".into(), url: "https://ship.example/dpl/d1".into() };
        let done = publish_outcome(3, Ok(at));
        assert_eq!((done.version, done.published_url.as_deref(), done.publish_error), (3, Some("https://ship.example/dpl/d1"), None));
        let failed = publish_outcome(3, Err("publishing previews isn't set up".into()));
        assert_eq!((failed.published_url, failed.publish_error.as_deref()), (None, Some("publishing previews isn't set up")));
    }

    #[test]
    fn only_designs_the_person_saw_finished_were_passed_over() {
        let direction = |id: &str, name: &str| -> Direction {
            serde_json::from_value(serde_json::json!({
                "id": id, "name": name, "summary": "s", "rationale": "r", "trade_offs": [], "layout": "l",
                "palette": [{"name": "Ink", "hex": "#111827"}], "typography": {"heading": "Inter", "body": "Inter"}
            }))
            .unwrap()
        };
        let all = vec![direction("warm", "Warm"), direction("swiss", "Swiss"), direction("night", "Night")];
        assert_eq!(passed_over(all, "warm", &["night".to_string()]), ["Swiss"]);
    }

    #[test]
    fn a_request_path_means_a_file() {
        assert_eq!(file_path(""), "index.html");
        assert_eq!(file_path("/"), "index.html");
        assert_eq!(file_path("menu/"), "menu/index.html");
        assert_eq!(file_path("menu/index.html"), "menu/index.html");
        assert_eq!(file_path("styles.css"), "styles.css");
    }

    #[test]
    fn the_studios_script_goes_at_the_end_of_the_body_with_the_pages_path() {
        let page = with_bridge("menu/index.html", "<html><body><p>Hi</p></BODY></html>");
        assert!(page.starts_with("<html><body><p>Hi</p><script>window.__nomiDesignPage=\"menu/index.html\";"), "{page}");
        assert!(page.ends_with("</script></BODY></html>"));
        let bare = with_bridge("index.html", "<p>Hi</p>");
        assert!(bare.starts_with("<p>Hi</p><script>") && bare.ends_with("</script>"));
    }

    #[test]
    fn the_script_only_listens_to_the_studio_and_names_itself() {
        assert!(BRIDGE.contains("event.source !== window.parent"));
        assert!(BRIDGE.contains("'nomi-design-preview'") && BRIDGE.contains("'nomi-design-studio'"));
        assert!(BRIDGE.contains("data-design-id"));
        assert!(!BRIDGE.contains("</script"), "it can't end the tag it is put in");
        assert!(BRIDGE.contains("'annotate'") && BRIDGE.contains("point:"), "it marks feedback and says where a click landed");
        assert!(BRIDGE.contains("textContent = String(") && !BRIDGE.contains("innerHTML"), "what the Studio sends is never read as markup");
    }

    #[test]
    fn a_preview_page_gets_an_origin_of_its_own_and_cant_call_out() {
        assert!(PREVIEW_POLICY.starts_with("sandbox allow-scripts;"));
        assert!(!PREVIEW_POLICY.contains("allow-same-origin") && !PREVIEW_POLICY.contains("allow-top-navigation") && !PREVIEW_POLICY.contains("allow-popups"));
        assert!(PREVIEW_POLICY.contains("connect-src 'none'"));
        assert!(PREVIEW_POLICY.contains("frame-ancestors 'self'"), "only Nomi's own pages can frame it");
        assert_eq!(PREVIEW_ROBOTS, "noindex, nofollow", "an address that got out isn't indexed");
    }

    #[test]
    fn only_a_whole_token_is_looked_up() {
        assert!(looks_like_a_token(&"a1".repeat(PREVIEW_TOKEN_CHARS / 2)));
        assert!(!looks_like_a_token("short"));
        assert!(!looks_like_a_token(&"g".repeat(PREVIEW_TOKEN_CHARS)));
    }

    #[test]
    fn export_format_matches_kind_and_extracts_images() {
        assert_eq!(export_kind_for(Kind::Deck, "PDF").unwrap(), ExportKind::Render(nomi_render::RenderKind::DeckPdf));
        assert_eq!(export_kind_for(Kind::Deck, "pptx").unwrap(), ExportKind::Render(nomi_render::RenderKind::DeckPptx));
        assert_eq!(export_kind_for(Kind::Video, "mp4").unwrap(), ExportKind::Render(nomi_render::RenderKind::VideoMp4));
        assert_eq!(export_kind_for(Kind::Design, "PNG").unwrap(), ExportKind::PenPng);
        assert_eq!(export_kind_for(Kind::Design, "pdf").unwrap(), ExportKind::PenPdf);
        assert_eq!(export_kind_for(Kind::Asset, "png").unwrap(), ExportKind::PenPng);
        assert!(export_kind_for(Kind::Deck, "mp4").is_err());
        assert!(export_kind_for(Kind::Design, "pptx").is_err());
        assert_eq!(export_filename("Roti Pagi Pitch!", 2, "pdf"), "roti-pagi-pitch-v2.pdf");

        let files = vec![design_artifact::ArtifactFile {
            path: "index.html".into(),
            content: r#"<img src="_images/a1b2-c3d4.png"><div style="background:url('_images/dead-beef.jpg')"></div>"#.into(),
        }];
        assert_eq!(referenced_images(&files), vec!["a1b2-c3d4.png", "dead-beef.jpg"]);

        let sid = Uuid::nil();
        assert_eq!(
            export_blob_meta(sid, 3, ExportKind::Render(nomi_render::RenderKind::DeckPdf), None, None),
            (format!("design-exports/{sid}/v3.pdf"), "application/pdf", "pdf")
        );
        assert_eq!(
            export_blob_meta(sid, 3, ExportKind::Render(nomi_render::RenderKind::DeckPptx), None, None).2,
            "pptx"
        );
        assert_eq!(
            export_blob_meta(sid, 3, ExportKind::Render(nomi_render::RenderKind::VideoMp4), None, None),
            (format!("design-exports/{sid}/v3.mp4"), "video/mp4", "mp4")
        );
        assert_eq!(
            export_blob_meta(sid, 3, ExportKind::PenPng, Some("Checkout Screen"), Some("dark")),
            (format!("design-exports/{sid}/v3.checkout-screen.dark.png"), "image/png", "png")
        );
        assert_eq!(
            export_blob_meta(sid, 3, ExportKind::PenPdf, None, None),
            (format!("design-exports/{sid}/v3.all.auto.pdf"), "application/pdf", "pdf")
        );

        let hit = export_response(vec![1, 2], "application/pdf", "deck-v3.pdf", true);
        assert_eq!(hit.headers().get("x-export-cache").unwrap(), "hit");
        let miss = export_response(vec![1, 2], "application/pdf", "deck-v3.pdf", false);
        assert_eq!(miss.headers().get("x-export-cache").unwrap(), "miss");
    }

    #[test]
    fn swap_palette_request_supports_optional_brand_kit_id_and_converts_palette() {
        let kit_id = Uuid::new_v4();
        let req: SwapPaletteRequest = serde_json::from_value(serde_json::json!({
            "version": 2,
            "brand_kit_id": kit_id,
        }))
        .unwrap();
        assert_eq!(req.version, Some(2));
        assert_eq!(req.brand_kit_id, Some(kit_id));

        let legacy: SwapPaletteRequest = serde_json::from_value(serde_json::json!({
            "version": 1,
            "palette_id": "clean-swiss",
        }))
        .unwrap();
        assert_eq!(legacy.brand_kit_id, None);
        assert_eq!(legacy.palette_id.as_deref(), Some("clean-swiss"));

        let tokens = brand_kit_palette_to_tokens(&nomi_agent_core::brand_kit::BrandKitPalette {
            bg: "#faf7f2".into(),
            surface: "#ffffff".into(),
            ink: "#1c1917".into(),
            muted: "#6b6560".into(),
            accent: "#b45309".into(),
            border: "#e7e0d6".into(),
            dark: None,
        })
        .unwrap();
        assert_eq!(tokens.accent, "#B45309");
        assert!(brand_kit_palette_to_tokens(&nomi_agent_core::brand_kit::BrandKitPalette::default()).is_err());
    }
}

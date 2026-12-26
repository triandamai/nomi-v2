use std::collections::{HashMap, HashSet};

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;
use nomi_tools_apps::connector::{is_app_slug, Action, App, Category, Connector, ConnectorError};
use nomi_tools_apps::store::{self, ConnectedApp, PENDING};

use crate::app::AppState;
use crate::routes::deploy::{internal, ApiError};

const PAGE: usize = 40;
const PAGE_MAX: usize = 100;
const LINK_LASTS_MINUTES: i64 = 15;
const ICON_CACHE: &str = "private, max-age=86400";

const POPULAR: [&str; 20] = [
    "gmail",
    "google-calendar",
    "google-drive",
    "google-sheets",
    "notion",
    "slack",
    "github",
    "telegram",
    "trello",
    "figma",
    "airtable",
    "shopify",
    "linear",
    "outlook",
    "discord",
    "hubspot",
    "stripe",
    "zoom",
    "supabase",
    "posthog",
];

fn api_error(e: ConnectorError) -> ApiError {
    match e {
        ConnectorError::NotFound => (StatusCode::NOT_FOUND, "app not found".to_string()),
        ConnectorError::NotSetUp => (StatusCode::SERVICE_UNAVAILABLE, "connecting apps isn't set up on this server".to_string()),
        ConnectorError::AppNotReady => (StatusCode::CONFLICT, "this app isn't set up on this server yet".to_string()),
        ConnectorError::Refused(why) => {
            tracing::warn!(%why, "apps: the connector refused");
            (StatusCode::BAD_GATEWAY, "the app connector refused the request".to_string())
        }
        ConnectorError::Unreachable(why) => {
            tracing::warn!(%why, "apps: the connector can't be reached");
            (StatusCode::BAD_GATEWAY, "the app connector can't be reached".to_string())
        }
    }
}

async fn connector() -> Result<Connector, ApiError> {
    Connector::current().await.ok_or_else(|| api_error(ConnectorError::NotSetUp))
}

fn slug_checked(slug: &str) -> Result<&str, ApiError> {
    is_app_slug(slug).then_some(slug).ok_or_else(|| api_error(ConnectorError::NotFound))
}

#[derive(Debug, Default, Deserialize)]
pub struct Browse {
    #[serde(default)]
    q: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    offset: usize,
    limit: Option<usize>,
}

#[derive(Serialize)]
pub struct Listed {
    #[serde(flatten)]
    app: App,
    popular: bool,
    connectable: bool,
    connection: Option<ConnectedApp>,
}

#[derive(Serialize)]
pub struct Page {
    set_up: bool,
    apps: Vec<Listed>,
    total: usize,
    categories: Vec<Category>,
}

fn found<'a>(apps: &'a [App], browse: &Browse) -> Vec<&'a App> {
    let wanted = browse.q.trim().to_lowercase();
    let mut found: Vec<&App> = apps
        .iter()
        .filter(|app| browse.category.is_empty() || app.categories.contains(&browse.category))
        .filter(|app| wanted.is_empty() || app.name.to_lowercase().contains(&wanted) || app.description.to_lowercase().contains(&wanted))
        .collect();
    let popular = |app: &App| POPULAR.iter().position(|slug| *slug == app.slug).unwrap_or(POPULAR.len());
    found.sort_by_key(|app| {
        let name = app.name.to_lowercase();
        let closeness = match wanted.as_str() {
            "" => 0,
            wanted if name.starts_with(wanted) => 0,
            wanted if name.contains(wanted) => 1,
            _ => 2,
        };
        (closeness, popular(app))
    });
    found
}

pub async fn browse(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(browse): Query<Browse>) -> Result<Json<Page>, ApiError> {
    let Some(connector) = Connector::current().await else {
        return Ok(Json(Page { set_up: false, apps: vec![], total: 0, categories: vec![] }));
    };
    let catalog = connector.catalog().await.map_err(api_error)?;
    let connectable = connectable(&connector).await;
    let mut mine = by_app(&state, claims.sub).await?;
    let found = found(&catalog.apps, &browse);
    let total = found.len();
    let limit = browse.limit.unwrap_or(PAGE).clamp(1, PAGE_MAX);
    let apps = found
        .into_iter()
        .skip(browse.offset)
        .take(limit)
        .map(|app| Listed {
            popular: POPULAR.contains(&app.slug.as_str()),
            connectable: connectable.contains(&app.slug),
            connection: mine.remove(&app.slug),
            app: app.clone(),
        })
        .collect();
    Ok(Json(Page { set_up: true, apps, total, categories: catalog.categories.clone() }))
}

async fn connectable(connector: &Connector) -> HashSet<String> {
    connector.connectable().await.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "apps: can't tell which apps are set up; offering none to connect");
        HashSet::new()
    })
}

async fn by_app(state: &AppState, user_id: Uuid) -> Result<HashMap<String, ConnectedApp>, ApiError> {
    let mut conn = state.pool.acquire().await.map_err(internal("failed to load the connected apps"))?;
    let mine = store::list(&mut conn, user_id).await.map_err(internal("failed to load the connected apps"))?;
    Ok(mine.into_iter().map(|one| (one.app.clone(), one)).collect())
}

#[derive(Serialize)]
pub struct Detail {
    #[serde(flatten)]
    listed: Listed,
    can_do: Vec<Action>,
}

pub async fn open(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(slug): Path<String>) -> Result<Json<Detail>, ApiError> {
    let connector = connector().await?;
    let app = connector.app(slug_checked(&slug)?).await.map_err(api_error)?;
    let can_do = connector.actions(&app.slug).await.map_err(api_error)?;
    let listed = Listed {
        popular: POPULAR.contains(&app.slug.as_str()),
        connectable: connectable(&connector).await.contains(&app.slug),
        connection: by_app(&state, claims.sub).await?.remove(&app.slug),
        app,
    };
    Ok(Json(Detail { listed, can_do }))
}

pub async fn icon(AuthClaims(_claims): AuthClaims, Path(slug): Path<String>) -> Result<Response, ApiError> {
    let (kind, bytes) = connector().await?.icon(slug_checked(&slug)?).await.map_err(api_error)?;
    let headers = [
        (header::CONTENT_TYPE, kind),
        (header::CACHE_CONTROL, ICON_CACHE.to_string()),
        (header::CONTENT_SECURITY_POLICY, "default-src 'none'; style-src 'unsafe-inline'; sandbox".to_string()),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
    ];
    Ok((headers, bytes).into_response())
}

#[derive(Serialize)]
pub struct Started {
    url: String,
    connection: ConnectedApp,
}

pub async fn connect(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(slug): Path<String>) -> Result<Json<Started>, ApiError> {
    let connector = connector().await?;
    let app = connector.app(slug_checked(&slug)?).await.map_err(api_error)?;
    let link = connector.link(&app, claims.sub).await.map_err(api_error)?;
    if !link.url.starts_with("https://") && !link.url.starts_with("http://") {
        return Err(api_error(ConnectorError::Refused("the connect link isn't a web address".to_string())));
    }
    let failed = internal("failed to start the connection");
    let mut conn = state.pool.acquire().await.map_err(&failed)?;
    let waiting: Vec<ConnectedApp> =
        store::list(&mut conn, claims.sub).await.map_err(&failed)?.into_iter().filter(|one| one.app == app.slug && one.status == PENDING).collect();
    let connection = store::add(&mut conn, claims.sub, &link.connection_id, &app.slug, &app.name).await.map_err(&failed)?;
    for old in &waiting {
        store::remove(&mut conn, old.id).await.map_err(&failed)?;
    }
    drop(conn);
    for old in waiting {
        if let Err(e) = connector.disconnect(&old.connection_id).await {
            tracing::warn!(error = %e, "apps: couldn't drop an unfinished connection");
        }
    }
    Ok(Json(Started { url: link.url, connection }))
}

#[derive(Serialize)]
pub struct Mine {
    set_up: bool,
    apps: Vec<ConnectedApp>,
}

pub async fn mine(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Mine>, ApiError> {
    let failed = internal("failed to load the connected apps");
    let connector = Connector::current().await;
    let set_up = connector.is_some();
    let mut conn = state.pool.acquire().await.map_err(&failed)?;
    let apps = store::list(&mut conn, claims.sub).await.map_err(&failed)?;
    drop(conn);
    let Some(connector) = connector.filter(|c| c.can_connect() && !apps.is_empty()) else {
        return Ok(Json(Mine { set_up, apps }));
    };
    let remote = match connector.connections(claims.sub).await {
        Ok(remote) => remote,
        Err(e) => {
            tracing::warn!(error = %e, "apps: can't refresh the connections; showing the last known ones");
            return Ok(Json(Mine { set_up, apps }));
        }
    };
    let mut conn = state.pool.acquire().await.map_err(&failed)?;
    let mut kept = Vec::with_capacity(apps.len());
    for mut one in apps {
        let expired = one.created_at + Duration::minutes(LINK_LASTS_MINUTES) < Utc::now();
        let status = match remote.iter().find(|r| r.id == one.connection_id) {
            Some(r) => store::status_of(r),
            None if one.status == PENDING => Some(PENDING),
            None => None,
        };
        match status {
            Some(status) if !(status == PENDING && expired) => {
                store::set_status(&mut conn, one.id, status).await.map_err(&failed)?;
                one.status = status.to_string();
                kept.push(one);
            }
            _ => store::remove(&mut conn, one.id).await.map_err(&failed)?,
        }
    }
    Ok(Json(Mine { set_up, apps: kept }))
}

pub async fn disconnect(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    let failed = internal("failed to disconnect the app");
    let mut conn = state.pool.acquire().await.map_err(&failed)?;
    let one = store::find(&mut conn, claims.sub, id).await.map_err(&failed)?.ok_or((StatusCode::NOT_FOUND, "connection not found".to_string()))?;
    drop(conn);
    if let Some(connector) = Connector::current().await.filter(Connector::can_connect) {
        connector.disconnect(&one.connection_id).await.map_err(api_error)?;
    }
    let mut conn = state.pool.acquire().await.map_err(&failed)?;
    store::remove(&mut conn, one.id).await.map_err(&failed)?;
    Ok(StatusCode::NO_CONTENT)
}

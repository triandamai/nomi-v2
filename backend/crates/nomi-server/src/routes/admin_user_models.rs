//! The models a person brought to Nomi themselves (connected providers, or a key saved before
//! providers were connected), for the admin console to list and delete. Keys are never returned.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;
use nomi_settings::llm_models;
use nomi_settings::provider_connections::{self as connections, DeleteConnectionError, Scope};

use crate::app::AppState;
use crate::routes::admin_users::require_user_or_people_permission;
use crate::routes::llm_models::provider_display_name;

type RouteError = (StatusCode, &'static str);

/// The id of a key saved without a connected provider; a person has at most one.
const SAVED_KEY: &str = "saved-key";

#[derive(Serialize)]
pub struct UserModel {
    /// A connection's id, or `saved-key`.
    id: String,
    label: String,
    provider: String,
    /// The model they picked from it, if any.
    model_id: Option<String>,
    /// Whether their chats run on it now.
    in_use: bool,
    /// How the key fared on its last call: "ok", "balance_empty" or "rejected".
    status: String,
    created_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct UserModels {
    models: Vec<UserModel>,
}

fn failed(what: &'static str) -> impl Fn(sqlx::Error) -> RouteError {
    move |e| {
        tracing::error!(error = %e, "{what}");
        (StatusCode::INTERNAL_SERVER_ERROR, what)
    }
}

/// `GET /api/admin/users/:id/models`
#[tracing::instrument(skip(state, claims))]
pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(user_id): Path<Uuid>) -> Result<Json<UserModels>, RouteError> {
    require_user_or_people_permission(&claims, "view")?;
    let fail = failed("failed to load their models");
    let connected = connections::list_connections(&state.pool, Scope::User(user_id)).await.map_err(&fail)?;
    let picked = llm_models::get_user_llm_selection(&state.pool, user_id).await.map_err(&fail)?;

    let mut models: Vec<UserModel> = connected
        .into_iter()
        .map(|connection| {
            let picked = picked.as_ref().filter(|p| p.custom_connection_id == Some(connection.id));
            UserModel {
                id: connection.id.to_string(),
                provider: nomi_llm::catalog::provider(&connection.provider_id).map_or_else(|| connection.provider_id.clone(), |p| p.name.clone()),
                label: connection.label,
                model_id: picked.and_then(|p| p.custom_model_id.clone()),
                in_use: picked.is_some_and(|p| p.admin_model_id.is_none()),
                status: connection.key_status,
                created_at: Some(connection.created_at),
            }
        })
        .collect();
    if let Some(saved) = picked.filter(|p| p.custom_connection_id.is_none()) {
        if let Some(provider) = saved.custom_provider {
            models.push(UserModel {
                id: SAVED_KEY.to_string(),
                label: saved.custom_label.or_else(|| saved.custom_model_id.clone()).unwrap_or_default(),
                provider: provider_display_name(&provider),
                model_id: saved.custom_model_id,
                in_use: saved.admin_model_id.is_none(),
                status: "ok".to_string(),
                created_at: None,
            });
        }
    }
    Ok(Json(UserModels { models }))
}

/// `DELETE /api/admin/users/:id/models/:model_id`: their chats go back to Nomi's models.
#[tracing::instrument(skip(state, claims))]
pub async fn remove(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path((user_id, model_id)): Path<(Uuid, String)>) -> Result<StatusCode, RouteError> {
    require_user_or_people_permission(&claims, "manage")?;
    const NOT_FOUND: RouteError = (StatusCode::NOT_FOUND, "they don't have this model any more");
    let fail = failed("failed to delete the model");
    if model_id == SAVED_KEY {
        if !llm_models::delete_user_saved_key(&state.pool, user_id).await.map_err(&fail)? {
            return Err(NOT_FOUND);
        }
    } else {
        let connection: Uuid = model_id.parse().map_err(|_| NOT_FOUND)?;
        connections::delete_connection(&state.pool, Scope::User(user_id), connection).await.map_err(|e| match e {
            DeleteConnectionError::NotFound => NOT_FOUND,
            DeleteConnectionError::Database(e) => fail(e),
        })?;
    }
    tracing::info!(by = %claims.sub, %user_id, %model_id, "an admin deleted a person's model");
    Ok(StatusCode::NO_CONTENT)
}

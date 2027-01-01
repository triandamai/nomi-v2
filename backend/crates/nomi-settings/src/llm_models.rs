use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AdminLlmModel {
    pub id: Uuid,
    pub label: String,
    pub provider: String,
    pub model_id: String,
    /// The model's own key, saved before providers were connected; used before the connection's.
    pub api_key_encrypted: Option<Vec<u8>>,
    pub base_url: Option<String>,
    /// The connected provider the model comes from (Admin → Providers).
    pub connection_id: Option<Uuid>,
    pub is_default: bool,
    /// Reads files the person's own model can't open (at most one model is).
    pub is_files_model: bool,
    /// What Koda builds projects with, unless the person picked another (at most one model is).
    pub is_coding_model: bool,
    pub is_design_model: bool,
    pub is_design_pictures_model: bool,
    /// What it takes besides text ("image", "pdf", "audio", "video"); `None` = guess from the id.
    pub media_inputs: Option<Vec<String>>,
    /// USD per million input tokens; `None` until an admin sets it.
    pub input_usd_per_mtok: Option<f64>,
    /// USD per million output tokens.
    pub output_usd_per_mtok: Option<f64>,
    /// USD per million input tokens served from the provider's prompt cache; `None` charges
    /// them at the full input price.
    pub cached_input_usd_per_mtok: Option<f64>,
    /// Switched off by an admin: nobody can pick it and nothing is routed to it.
    pub enabled: bool,
}

pub async fn list_admin_llm_models(pool: &PgPool) -> Result<Vec<AdminLlmModel>, sqlx::Error> {
    sqlx::query_as::<_, AdminLlmModel>(
        "SELECT id, label, provider, model_id, api_key_encrypted, base_url, connection_id, is_default, is_files_model, is_coding_model, is_design_model, is_design_pictures_model, media_inputs, \
         input_usd_per_mtok::float8 AS input_usd_per_mtok, output_usd_per_mtok::float8 AS output_usd_per_mtok, cached_input_usd_per_mtok::float8 AS cached_input_usd_per_mtok, enabled \
         FROM admin_llm_models ORDER BY created_at",
    )
    .fetch_all(pool)
    .await
}

pub async fn get_admin_llm_model(pool: &PgPool, id: Uuid) -> Result<Option<AdminLlmModel>, sqlx::Error> {
    sqlx::query_as::<_, AdminLlmModel>(
        "SELECT id, label, provider, model_id, api_key_encrypted, base_url, connection_id, is_default, is_files_model, is_coding_model, is_design_model, is_design_pictures_model, media_inputs, \
         input_usd_per_mtok::float8 AS input_usd_per_mtok, output_usd_per_mtok::float8 AS output_usd_per_mtok, cached_input_usd_per_mtok::float8 AS cached_input_usd_per_mtok, enabled \
         FROM admin_llm_models WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn get_default_admin_llm_model(pool: &PgPool) -> Result<Option<AdminLlmModel>, sqlx::Error> {
    sqlx::query_as::<_, AdminLlmModel>(
        "SELECT id, label, provider, model_id, api_key_encrypted, base_url, connection_id, is_default, is_files_model, is_coding_model, is_design_model, is_design_pictures_model, media_inputs, \
         input_usd_per_mtok::float8 AS input_usd_per_mtok, output_usd_per_mtok::float8 AS output_usd_per_mtok, cached_input_usd_per_mtok::float8 AS cached_input_usd_per_mtok, enabled \
         FROM admin_llm_models WHERE is_default = true",
    )
    .fetch_optional(pool)
    .await
}

pub struct NewAdminLlmModel<'a> {
    pub label: &'a str,
    pub provider: &'a str,
    pub model_id: &'a str,
    pub api_key_encrypted: Vec<u8>,
    pub base_url: Option<&'a str>,
    pub input_usd_per_mtok: Option<f64>,
    pub output_usd_per_mtok: Option<f64>,
    pub cached_input_usd_per_mtok: Option<f64>,
    pub media_inputs: Option<Vec<String>>,
    pub updated_by: Uuid,
}

/// The first model ever created becomes the default automatically (there must always be one
/// once at least one exists); later ones are created non-default until an admin explicitly
/// promotes them via `set_default_admin_llm_model`.
pub async fn create_admin_llm_model(pool: &PgPool, input: NewAdminLlmModel<'_>) -> Result<AdminLlmModel, sqlx::Error> {
    let existing_count: i64 = sqlx::query_scalar("SELECT count(*) FROM admin_llm_models").fetch_one(pool).await?;
    let is_default = existing_count == 0;

    sqlx::query_as::<_, AdminLlmModel>(
        "INSERT INTO admin_llm_models (label, provider, model_id, api_key_encrypted, base_url, is_default, updated_by, \
                                       input_usd_per_mtok, output_usd_per_mtok, media_inputs, cached_input_usd_per_mtok) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
         RETURNING id, label, provider, model_id, api_key_encrypted, base_url, connection_id, is_default, is_files_model, is_coding_model, is_design_model, is_design_pictures_model, media_inputs, \
         input_usd_per_mtok::float8 AS input_usd_per_mtok, output_usd_per_mtok::float8 AS output_usd_per_mtok, cached_input_usd_per_mtok::float8 AS cached_input_usd_per_mtok, enabled",
    )
    .bind(input.label)
    .bind(input.provider)
    .bind(input.model_id)
    .bind(input.api_key_encrypted)
    .bind(input.base_url)
    .bind(is_default)
    .bind(input.updated_by)
    .bind(input.input_usd_per_mtok)
    .bind(input.output_usd_per_mtok)
    .bind(input.media_inputs)
    .bind(input.cached_input_usd_per_mtok)
    .fetch_one(pool)
    .await
}

pub struct NewConnectionModel<'a> {
    pub label: &'a str,
    /// One of the instance's connections (Admin → Providers); its kind becomes the provider.
    pub connection_id: Uuid,
    pub model_id: &'a str,
    pub input_usd_per_mtok: Option<f64>,
    pub output_usd_per_mtok: Option<f64>,
    pub cached_input_usd_per_mtok: Option<f64>,
    pub media_inputs: Option<Vec<String>>,
    pub updated_by: Uuid,
}

/// A model from one of the instance's connected providers: no key of its own. Becomes the default
/// when it's the first model, like [`create_admin_llm_model`]. `RowNotFound` when the connection
/// isn't an instance connection.
pub async fn create_connection_model(pool: &PgPool, input: NewConnectionModel<'_>) -> Result<AdminLlmModel, sqlx::Error> {
    let kind: String = sqlx::query_scalar("SELECT kind FROM llm_provider_connections WHERE id = $1 AND user_id IS NULL")
        .bind(input.connection_id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
    let existing_count: i64 = sqlx::query_scalar("SELECT count(*) FROM admin_llm_models").fetch_one(pool).await?;

    sqlx::query_as::<_, AdminLlmModel>(
        "INSERT INTO admin_llm_models (label, provider, model_id, connection_id, is_default, updated_by, \
                                       input_usd_per_mtok, output_usd_per_mtok, media_inputs, cached_input_usd_per_mtok) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         RETURNING id, label, provider, model_id, api_key_encrypted, base_url, connection_id, is_default, is_files_model, is_coding_model, is_design_model, is_design_pictures_model, media_inputs, \
         input_usd_per_mtok::float8 AS input_usd_per_mtok, output_usd_per_mtok::float8 AS output_usd_per_mtok, cached_input_usd_per_mtok::float8 AS cached_input_usd_per_mtok, enabled",
    )
    .bind(input.label)
    .bind(kind)
    .bind(input.model_id)
    .bind(input.connection_id)
    .bind(existing_count == 0)
    .bind(input.updated_by)
    .bind(input.input_usd_per_mtok)
    .bind(input.output_usd_per_mtok)
    .bind(input.media_inputs)
    .bind(input.cached_input_usd_per_mtok)
    .fetch_one(pool)
    .await
}

/// Runs the model on one of the instance's connections from now on, dropping the key and address
/// it carried itself.
pub async fn link_admin_llm_model_to_connection(pool: &PgPool, id: Uuid, connection_id: Uuid) -> Result<Option<AdminLlmModel>, sqlx::Error> {
    sqlx::query_as::<_, AdminLlmModel>(
        "UPDATE admin_llm_models SET connection_id = $2, api_key_encrypted = NULL, base_url = NULL, updated_at = now() WHERE id = $1 \
         RETURNING id, label, provider, model_id, api_key_encrypted, base_url, connection_id, is_default, is_files_model, is_coding_model, is_design_model, is_design_pictures_model, media_inputs, \
         input_usd_per_mtok::float8 AS input_usd_per_mtok, output_usd_per_mtok::float8 AS output_usd_per_mtok, cached_input_usd_per_mtok::float8 AS cached_input_usd_per_mtok, enabled",
    )
    .bind(id)
    .bind(connection_id)
    .fetch_optional(pool)
    .await
}

pub struct UpdateAdminLlmModel<'a> {
    pub label: &'a str,
    pub provider: &'a str,
    pub model_id: &'a str,
    pub api_key_encrypted: Option<Vec<u8>>,
    pub base_url: Option<&'a str>,
    pub input_usd_per_mtok: Option<f64>,
    pub output_usd_per_mtok: Option<f64>,
    pub cached_input_usd_per_mtok: Option<f64>,
    pub media_inputs: Option<Vec<String>>,
    pub updated_by: Uuid,
}

pub async fn update_admin_llm_model(
    pool: &PgPool,
    id: Uuid,
    input: UpdateAdminLlmModel<'_>,
) -> Result<Option<AdminLlmModel>, sqlx::Error> {
    sqlx::query_as::<_, AdminLlmModel>(
        "UPDATE admin_llm_models SET \
         label = $2, provider = $3, model_id = $4, \
         api_key_encrypted = COALESCE($5, api_key_encrypted), \
         base_url = $6, updated_by = $7, updated_at = now(), \
         input_usd_per_mtok = $8, output_usd_per_mtok = $9, media_inputs = $10, cached_input_usd_per_mtok = $11 \
         WHERE id = $1 \
         RETURNING id, label, provider, model_id, api_key_encrypted, base_url, connection_id, is_default, is_files_model, is_coding_model, is_design_model, is_design_pictures_model, media_inputs, \
         input_usd_per_mtok::float8 AS input_usd_per_mtok, output_usd_per_mtok::float8 AS output_usd_per_mtok, cached_input_usd_per_mtok::float8 AS cached_input_usd_per_mtok, enabled",
    )
    .bind(id)
    .bind(input.label)
    .bind(input.provider)
    .bind(input.model_id)
    .bind(input.api_key_encrypted)
    .bind(input.base_url)
    .bind(input.updated_by)
    .bind(input.input_usd_per_mtok)
    .bind(input.output_usd_per_mtok)
    .bind(input.media_inputs)
    .bind(input.cached_input_usd_per_mtok)
    .fetch_optional(pool)
    .await
}

#[derive(Debug, thiserror::Error)]
pub enum DeleteAdminLlmModelError {
    #[error("model not found")]
    NotFound,
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Deletes a model, the default too: the default then passes to the oldest model that is on (or,
/// with none on, the oldest left), so chats keep a model to fall back on while any remain.
pub async fn delete_admin_llm_model(pool: &PgPool, id: Uuid) -> Result<(), DeleteAdminLlmModelError> {
    let mut tx = pool.begin().await?;
    let deleted = sqlx::query("DELETE FROM admin_llm_models WHERE id = $1").bind(id).execute(&mut *tx).await?;
    if deleted.rows_affected() == 0 {
        return Err(DeleteAdminLlmModelError::NotFound);
    }
    keep_a_default(&mut tx).await?;
    tx.commit().await?;
    Ok(())
}

/// Makes the oldest model that is on the default (the oldest of all when none is on) unless one
/// already is. Run after models are deleted.
pub async fn keep_a_default(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE admin_llm_models SET is_default = true \
         WHERE id = (SELECT id FROM admin_llm_models ORDER BY enabled DESC, created_at, id LIMIT 1) \
           AND NOT EXISTS (SELECT 1 FROM admin_llm_models WHERE is_default)",
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum SetDefaultAdminLlmModelError {
    #[error("model not found")]
    NotFound,
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

pub async fn set_default_admin_llm_model(pool: &PgPool, id: Uuid) -> Result<(), SetDefaultAdminLlmModelError> {
    let mut tx = pool.begin().await?;
    let updated = sqlx::query("UPDATE admin_llm_models SET is_default = true WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if updated.rows_affected() == 0 {
        return Err(SetDefaultAdminLlmModelError::NotFound);
    }
    sqlx::query("UPDATE admin_llm_models SET is_default = false WHERE id != $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelRole {
    Files,
    Coding,
    Design,
    DesignPictures,
}

impl ModelRole {
    fn column(self) -> &'static str {
        match self {
            ModelRole::Files => "is_files_model",
            ModelRole::Coding => "is_coding_model",
            ModelRole::Design => "is_design_model",
            ModelRole::DesignPictures => "is_design_pictures_model",
        }
    }
}

/// The model an admin gave this job to, if it's switched on.
pub async fn get_admin_model_for_role(pool: &PgPool, role: ModelRole) -> Result<Option<AdminLlmModel>, sqlx::Error> {
    let models = list_admin_llm_models(pool).await?;
    Ok(models.into_iter().find(|m| {
        m.enabled
            && match role {
                ModelRole::Files => m.is_files_model,
                ModelRole::Coding => m.is_coding_model,
                ModelRole::Design => m.is_design_model,
                ModelRole::DesignPictures => m.is_design_pictures_model,
            }
    }))
}

/// Gives the job to `id`, or to nobody with `None`. `Ok(false)` when `id` doesn't exist.
pub async fn set_admin_model_role(pool: &PgPool, role: ModelRole, id: Option<Uuid>) -> Result<bool, sqlx::Error> {
    let column = role.column();
    let mut tx = pool.begin().await?;
    sqlx::query(&format!("UPDATE admin_llm_models SET {column} = false WHERE {column}")).execute(&mut *tx).await?;
    if let Some(id) = id {
        let updated = sqlx::query(&format!("UPDATE admin_llm_models SET {column} = true WHERE id = $1")).bind(id).execute(&mut *tx).await?;
        if updated.rows_affected() == 0 {
            return Ok(false);
        }
    }
    tx.commit().await?;
    Ok(true)
}

/// Which model a person wants Koda to build with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodingChoice {
    /// Nomi's coding model, or their chat model when an admin hasn't picked one.
    Default,
    /// The same model as their chats (their own key included).
    SameAsChat,
    /// One of Nomi's models.
    Admin(Uuid),
}

pub async fn get_user_coding_choice(pool: &PgPool, user_id: Uuid) -> Result<CodingChoice, sqlx::Error> {
    let row: Option<(Option<Uuid>, bool)> =
        sqlx::query_as("SELECT coding_admin_model_id, coding_same_as_chat FROM user_llm_selections WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    Ok(match row {
        Some((Some(id), _)) => CodingChoice::Admin(id),
        Some((None, true)) => CodingChoice::SameAsChat,
        _ => CodingChoice::Default,
    })
}

pub async fn set_user_coding_choice(pool: &PgPool, user_id: Uuid, choice: CodingChoice) -> Result<(), sqlx::Error> {
    let (admin_model_id, same_as_chat) = match choice {
        CodingChoice::Default => (None, false),
        CodingChoice::SameAsChat => (None, true),
        CodingChoice::Admin(id) => (Some(id), false),
    };
    sqlx::query(
        "INSERT INTO user_llm_selections (user_id, coding_admin_model_id, coding_same_as_chat) VALUES ($1, $2, $3) \
         ON CONFLICT (user_id) DO UPDATE SET coding_admin_model_id = $2, coding_same_as_chat = $3, updated_at = now()",
    )
    .bind(user_id)
    .bind(admin_model_id)
    .bind(same_as_chat)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserLlmSelectionRow {
    pub admin_model_id: Option<Uuid>,
    pub custom_label: Option<String>,
    pub custom_provider: Option<String>,
    pub custom_model_id: Option<String>,
    pub custom_api_key_encrypted: Option<Vec<u8>>,
    pub custom_base_url: Option<String>,
    /// Their own connected provider (Providers) the custom model comes from.
    pub custom_connection_id: Option<Uuid>,
}

pub async fn get_user_llm_selection(pool: &PgPool, user_id: Uuid) -> Result<Option<UserLlmSelectionRow>, sqlx::Error> {
    sqlx::query_as::<_, UserLlmSelectionRow>(
        "SELECT admin_model_id, custom_label, custom_provider, custom_model_id, \
         custom_api_key_encrypted, custom_base_url, custom_connection_id \
         FROM user_llm_selections WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn set_user_llm_selection_admin(pool: &PgPool, user_id: Uuid, admin_model_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO user_llm_selections (user_id, admin_model_id) VALUES ($1, $2) \
         ON CONFLICT (user_id) DO UPDATE SET admin_model_id = $2, updated_at = now()",
    )
    .bind(user_id)
    .bind(admin_model_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub struct CustomLlmSelection<'a> {
    pub label: &'a str,
    pub provider: &'a str,
    pub model_id: &'a str,
    pub api_key_encrypted: Vec<u8>,
    pub base_url: Option<&'a str>,
}

pub async fn set_user_llm_selection_custom(
    pool: &PgPool,
    user_id: Uuid,
    input: CustomLlmSelection<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO user_llm_selections (user_id, custom_label, custom_provider, custom_model_id, \
         custom_api_key_encrypted, custom_base_url) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         ON CONFLICT (user_id) DO UPDATE SET \
         admin_model_id = NULL, custom_label = $2, custom_provider = $3, custom_model_id = $4, \
         custom_api_key_encrypted = $5, custom_base_url = $6, updated_at = now()",
    )
    .bind(user_id)
    .bind(input.label)
    .bind(input.provider)
    .bind(input.model_id)
    .bind(input.api_key_encrypted)
    .bind(input.base_url)
    .execute(pool)
    .await?;
    Ok(())
}

/// Forgets the key the person saved the old way (without a connected provider). `false` when there
/// is none.
pub async fn delete_user_saved_key(pool: &PgPool, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let cleared = sqlx::query(
        "UPDATE user_llm_selections SET custom_label = NULL, custom_provider = NULL, custom_model_id = NULL, \
            custom_api_key_encrypted = NULL, custom_base_url = NULL, updated_at = now() \
         WHERE user_id = $1 AND custom_provider IS NOT NULL AND custom_connection_id IS NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(cleared.rows_affected() > 0)
}

/// Runs the person on `model_id` from one of their own connections, in place of any key saved the
/// old way. `false` (nothing changed) when the connection isn't theirs.
pub async fn set_user_llm_selection_connection(pool: &PgPool, user_id: Uuid, connection_id: Uuid, model_id: &str, label: &str) -> Result<bool, sqlx::Error> {
    let saved = sqlx::query(
        "INSERT INTO user_llm_selections (user_id, custom_label, custom_provider, custom_model_id, custom_connection_id) \
         SELECT $1, $4, c.kind, $3, c.id FROM llm_provider_connections c WHERE c.id = $2 AND c.user_id = $1 \
         ON CONFLICT (user_id) DO UPDATE SET \
         admin_model_id = NULL, custom_label = EXCLUDED.custom_label, custom_provider = EXCLUDED.custom_provider, \
         custom_model_id = EXCLUDED.custom_model_id, custom_connection_id = EXCLUDED.custom_connection_id, \
         custom_api_key_encrypted = NULL, custom_base_url = NULL, updated_at = now()",
    )
    .bind(user_id)
    .bind(connection_id)
    .bind(model_id)
    .bind(label)
    .execute(pool)
    .await?;
    Ok(saved.rows_affected() > 0)
}

/// Switches a model on or off. The default model can't be switched off (something must answer);
/// `Ok(None)` when the model doesn't exist.
pub async fn set_admin_llm_model_enabled(pool: &PgPool, id: Uuid, enabled: bool) -> Result<Option<Result<(), &'static str>>, sqlx::Error> {
    let Some(model) = get_admin_llm_model(pool, id).await? else { return Ok(None) };
    if !enabled && model.is_default {
        return Ok(Some(Err("make another model the default before switching this one off")));
    }
    sqlx::query("UPDATE admin_llm_models SET enabled = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(enabled)
        .execute(pool)
        .await?;
    Ok(Some(Ok(())))
}

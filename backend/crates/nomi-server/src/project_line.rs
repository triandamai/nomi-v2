use nomi_i18n::Locale;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

pub struct Teller {
    session_id: Uuid,
    pub name: String,
    pub locale: Locale,
}

pub async fn teller(pool: &PgPool, project_id: Uuid, user_id: Uuid) -> Result<Option<Teller>, sqlx::Error> {
    let found: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT p.session_id, COALESCE(NULLIF(up.display_name, ''), split_part(COALESCE(w.email, g.email, ''), '@', 1)) FROM projects p \
         LEFT JOIN user_profiles up ON up.user_id = $2 LEFT JOIN web_credentials w ON w.user_id = $2 LEFT JOIN google_identities g ON g.user_id = $2 \
         WHERE p.id = $1 AND p.session_id IS NOT NULL",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    let Some((session_id, name)) = found else { return Ok(None) };
    let locale = crate::shipyard::person_locale(pool, user_id).await;
    Ok(Some(Teller { session_id, name, locale }))
}

impl Teller {
    pub async fn say(&self, pool: &PgPool, text: &str, block: Value) -> Result<(), sqlx::Error> {
        let message_id: Uuid = sqlx::query_scalar(
            "INSERT INTO messages (session_id, sender_channel_identity_id, content, content_blocks, is_notice) VALUES ($1, NULL, $2, $3, true) RETURNING id",
        )
        .bind(self.session_id)
        .bind(text)
        .bind(Value::Array(vec![block]))
        .fetch_one(pool)
        .await?;
        if let Some(publisher) = crate::project_events::publisher() {
            let _ = publisher.publish(self.session_id, &nomi_realtime::StreamEnvelope::MessageCreated { message_id }).await;
        }
        Ok(())
    }
}

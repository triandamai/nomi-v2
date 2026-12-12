use sqlx::PgConnection;
use uuid::Uuid;

pub async fn signup_open(conn: &mut PgConnection, email: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT nomi_beta_allows_signup($1)").bind(email).fetch_one(conn).await
}

pub async fn note_signup(conn: &mut PgConnection, user_id: Uuid, email: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE waitlist_entries SET joined_user_id = $1, status = CASE WHEN status = 'unsubscribed' THEN status ELSE 'joined' END \
         WHERE lower(email) = lower($2) AND joined_user_id IS NULL",
    )
    .bind(user_id)
    .bind(email)
    .execute(conn)
    .await?;
    Ok(())
}

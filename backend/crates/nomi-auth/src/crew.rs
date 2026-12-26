use sqlx::PgConnection;
use uuid::Uuid;

const REST_AT_FIRST: [&str; 5] = ["money", "reminders", "workspace", "files", "health"];

pub(crate) async fn start_with_the_builders(conn: &mut PgConnection, user_id: Uuid) -> Result<(), sqlx::Error> {
    let settings = nomi_settings::config::current_on(conn, &nomi_settings::config::AGENT_LOOP).await?;
    if nomi_settings::config::build_order_from(&settings, &mut *conn, user_id).await? != "build_first" {
        return Ok(());
    }
    sqlx::query("INSERT INTO user_agent_settings (user_id, agent_type, enabled) SELECT $1, kind, false FROM unnest($2::text[]) kind ON CONFLICT DO NOTHING")
        .bind(user_id)
        .bind(REST_AT_FIRST.map(str::to_string).to_vec())
        .execute(conn)
        .await
        .map(|_| ())
}

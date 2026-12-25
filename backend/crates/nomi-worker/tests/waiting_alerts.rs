#[path = "../../nomi-server/tests/support/mod.rs"]
mod support;

use nomi_worker::waiting_alerts::tell_if_someone_waits;
use sqlx::PgPool;
use support::App;
use uuid::Uuid;

async fn a_message_waiting_for(pool: &PgPool, app: &App, seconds: i32) -> Uuid {
    let email = format!("{}@acme.test", Uuid::new_v4().simple());
    let person = app.person(&email).await;
    let (_, session) = app.project(&person, "Kasir").await;
    let identity: Uuid = sqlx::query_scalar("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'web', $1::uuid::text) RETURNING id").bind(person.id).fetch_one(pool).await.unwrap();
    sqlx::query_scalar(
        "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, lane, created_at) \
         VALUES ($1, $2, 'halo', 'build', now() - make_interval(secs => $3)) RETURNING id",
    )
    .bind(session)
    .bind(identity)
    .bind(f64::from(seconds))
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn told(pool: &PgPool, user: Uuid) -> Vec<(String, String)> {
    sqlx::query_as("SELECT title, body FROM notifications WHERE user_id = $1 ORDER BY created_at").bind(user).fetch_all(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_people_who_run_nomi_hear_when_someone_waits_longer_than_30_seconds(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@nomi.test").await;
    let ana = app.person("ana@acme.test").await;
    let before = told(&pool, ana.id).await.len();

    a_message_waiting_for(&pool, &app, 20).await;
    assert_eq!(tell_if_someone_waits(&pool).await.unwrap(), 0);
    a_message_waiting_for(&pool, &app, 40).await;
    assert_eq!(tell_if_someone_waits(&pool).await.unwrap(), 1);

    let told_admin = told(&pool, admin.id).await;
    let (title, body) = told_admin.last().unwrap();
    assert_eq!(title, "People are waiting for the crew");
    assert!(body.contains("2 people") && body.contains("builds") && body.contains("40 seconds"), "{body}");
    assert_eq!(told(&pool, ana.id).await.len(), before);
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_wait_is_told_once_however_many_servers_look(pool: PgPool) {
    let app = App::new(pool.clone());
    app.admin("admin@nomi.test").await;
    a_message_waiting_for(&pool, &app, 50).await;
    let looks = futures_util::future::join_all((0..5).map(|_| tell_if_someone_waits(&pool))).await;
    assert_eq!(looks.into_iter().map(Result::unwrap).sum::<usize>(), 1);
    assert_eq!(tell_if_someone_waits(&pool).await.unwrap(), 0);
    sqlx::query("UPDATE operator_alerts SET sent_at = now() - interval '31 minutes'").execute(&pool).await.unwrap();
    assert_eq!(tell_if_someone_waits(&pool).await.unwrap(), 1, "still waiting half an hour later");
}

#[sqlx::test(migrations = "../../migrations")]
async fn it_is_told_in_each_ones_language(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@nomi.test").await;
    sqlx::query("INSERT INTO user_preferences (user_id, language) VALUES ($1, 'id') ON CONFLICT (user_id) DO UPDATE SET language = 'id'").bind(admin.id).execute(&pool).await.unwrap();
    a_message_waiting_for(&pool, &app, 65).await;
    tell_if_someone_waits(&pool).await.unwrap();
    let told_admin = told(&pool, admin.id).await;
    assert_eq!(told_admin.last().unwrap().0, "Ada yang menunggu kru");
}

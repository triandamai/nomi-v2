use nomi_turn::queue::{waiting, Lane, Waiting};
use sqlx::PgPool;
use uuid::Uuid;

async fn person(pool: &PgPool) -> (Uuid, Uuid) {
    let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let identity: Uuid = sqlx::query_scalar("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'web', $1::uuid::text) RETURNING id")
        .bind(user)
        .fetch_one(pool)
        .await
        .unwrap();
    (user, identity)
}

async fn chat(pool: &PgPool, user: Uuid) -> Uuid {
    let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Kopi Teduh') RETURNING id").fetch_one(pool).await.unwrap();
    sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id) VALUES ($1, 'web', gen_random_uuid()::text, $2) RETURNING id")
        .bind(org)
        .bind(user)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn ask(pool: &PgPool, session: Uuid, identity: Uuid, lane: Lane, status: &str, seconds_ago: i32) {
    sqlx::query(
        "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, lane, status, created_at) \
         VALUES ($1, $2, 'halo', $3, $4, now() - make_interval(secs => $5))",
    )
    .bind(session)
    .bind(identity)
    .bind(lane)
    .bind(status)
    .bind(f64::from(seconds_ago))
    .execute(pool)
    .await
    .unwrap();
}

fn of(lane: &str, waiting: &[Waiting]) -> (i64, i64) {
    let one = waiting.iter().find(|one| one.lane == lane).unwrap();
    (one.people, one.longest_seconds)
}

#[sqlx::test(migrations = "../../migrations")]
async fn people_wait_when_no_server_has_taken_their_message(pool: PgPool) {
    let (user, identity) = person(&pool).await;
    let (first, second, busy) = (chat(&pool, user).await, chat(&pool, user).await, chat(&pool, user).await);
    ask(&pool, first, identity, Lane::Build, "pending", 45).await;
    ask(&pool, second, identity, Lane::Build, "pending", 5).await;
    ask(&pool, busy, identity, Lane::Chat, "processing", 90).await;
    ask(&pool, busy, identity, Lane::Chat, "pending", 80).await;

    let now = waiting(&pool).await.unwrap();

    let (people, longest) = of("build", &now);
    assert_eq!(people, 2);
    assert!((45..50).contains(&longest), "{longest}");
    assert_eq!(of("chat", &now), (0, 0), "a message behind their own running one isn't kept waiting by us");
    assert_eq!(of("background", &now), (0, 0));
}

#[sqlx::test(migrations = "../../migrations")]
async fn work_handed_to_another_crew_member_waits_too(pool: PgPool) {
    let (user, _) = person(&pool).await;
    let session = chat(&pool, user).await;
    for (status, seconds_ago) in [("processing", 100), ("pending", 90)] {
        sqlx::query(
            "INSERT INTO agent_delegations (session_id, user_id, requesting_agent_type, target_agent_type, task, status, created_at) \
             VALUES ($1, $2, 'supervisor', 'coding', 'bangun', $3, now() - make_interval(secs => $4))",
        )
        .bind(session)
        .bind(user)
        .bind(status)
        .bind(f64::from(seconds_ago))
        .execute(&pool)
        .await
        .unwrap();
    }
    assert_eq!(of("background", &waiting(&pool).await.unwrap()), (0, 0));
    sqlx::query("UPDATE agent_delegations SET status = 'completed' WHERE status = 'processing'").execute(&pool).await.unwrap();
    assert_eq!(of("background", &waiting(&pool).await.unwrap()).0, 1);
}

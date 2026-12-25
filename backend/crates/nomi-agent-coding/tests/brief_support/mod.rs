#![allow(dead_code)]

use nomi_agent_coding::CodingAgent;
use nomi_llm::{ContentBlock, LlmMessage, LlmRole};
use sqlx::PgPool;
use uuid::Uuid;

pub fn agent() -> CodingAgent {
    CodingAgent::new(nomi_test_support::test_project_storage())
}

pub fn said(text: &str) -> LlmMessage {
    LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: text.to_string() }] }
}

pub struct Seeded {
    pub session_id: Uuid,
    pub project_id: Uuid,
    pub rena: Uuid,
    pub koda: Uuid,
    pub user_id: Uuid,
}

pub async fn seed(pool: &PgPool) -> Seeded {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let identity: Uuid = sqlx::query_scalar("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(user_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let project_id: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, stack) VALUES ($1, $2, 'Bakery', 'sveltekit') RETURNING id")
        .bind(user_id)
        .bind(session_id)
        .fetch_one(pool)
        .await
        .unwrap();
    for (path, size) in [("package.json", 512), ("src/routes/+page.svelte", 1834)] {
        sqlx::query("INSERT INTO project_files (project_id, path, size_bytes) VALUES ($1, $2, $3)").bind(project_id).bind(path).bind(size).execute(pool).await.unwrap();
    }
    let agent_session = |agent_type: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, Uuid>("INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status) VALUES ($1, $2, $3, 'completed') RETURNING id")
                .bind(session_id)
                .bind(identity)
                .bind(agent_type)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let rena = agent_session("planning").await;
    let koda = agent_session("coding").await;
    Seeded { session_id, project_id, rena, koda, user_id }
}

pub async fn plan(pool: &PgPool, seeded: &Seeded, by: Uuid, title: &str, version: i32, content: &str) {
    sqlx::query("INSERT INTO agent_plans (session_id, agent_session_id, user_id, title, content, version) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(seeded.session_id)
        .bind(by)
        .bind(seeded.user_id)
        .bind(title)
        .bind(content)
        .bind(version)
        .execute(pool)
        .await
        .unwrap();
}

pub const BAKERY_PLAN: &str = "## Pages\n- Home with today's bakes\n\n## Steps\n- [x] Pick the colours\n- [ ] Home shows the menu\n- [ ] Contact page with a map\n";

use std::sync::Arc;

use async_trait::async_trait;
use nomi_agent_coding::{CodingAgent, USE_CONNECTED_TOOL_NAME};
use nomi_agent_core::mcp_ops::{McpListing, McpOps, SORA_REFS};
use nomi_agent_core::taste_analysis::{self, SAVE_TASTE_ANALYSIS_TOOL_NAME};
use nomi_agent_core::SubAgent;
use nomi_storage::ProjectStore;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

struct RefsMcp;

#[async_trait]
impl McpOps for RefsMcp {
    async fn tools(&self, _user_id: Uuid) -> McpListing {
        McpListing::default()
    }

    async fn call(&self, _user_id: Uuid, _server: &str, _tool: &str, _arguments: serde_json::Value) -> Result<String, String> {
        Ok("ok".to_string())
    }

    fn has_references(&self) -> bool {
        true
    }
}

async fn seed_session_with_project(pool: &PgPool) -> (Uuid, Uuid, Uuid) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Roti Pagi') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid =
        sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', gen_random_uuid()::text) RETURNING id")
            .bind(org_id)
            .bind(user_id)
            .fetch_one(pool)
            .await
            .unwrap();
    let project_id: Uuid =
        sqlx::query_scalar("INSERT INTO projects (user_id, session_id, org_id, name, stack) VALUES ($1, $2, $3, 'Roti Pagi', 'sveltekit') RETURNING id")
            .bind(user_id)
            .bind(session_id)
            .bind(org_id)
            .fetch_one(pool)
            .await
            .unwrap();
    (user_id, session_id, project_id)
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_gets_refs_mcp_tools_shared_rules_and_session_taste_analysis(pool: PgPool) {
    let (user_id, session_id, _project_id) = seed_session_with_project(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let koda = CodingAgent::new(ProjectStore::at(std::env::temp_dir())).with_mcp_ops(Arc::new(RefsMcp));

    let tools = koda.chat_tools(&mut conn, session_id, user_id, &[]).await;
    assert!(tools.iter().any(|t| t.name == USE_CONNECTED_TOOL_NAME));
    assert!(tools.iter().any(|t| t.name == SAVE_TASTE_ANALYSIS_TOOL_NAME));

    let saved = koda
        .execute_tool(
            &mut conn,
            session_id,
            Uuid::new_v4(),
            user_id,
            SAVE_TASTE_ANALYSIS_TOOL_NAME,
            json!({"content": "Proportion: airy top header.\nContrast: high-ink primary CTA."}),
        )
        .await
        .unwrap();
    assert!(saved.display_text.contains("TASTE-ANALYSIS.md"));

    let loaded = taste_analysis::load(&mut *conn, session_id).await.unwrap().unwrap();
    assert!(loaded.contains("Proportion: airy top header."));

    let context = koda.domain_context(&mut conn, None, session_id, user_id, &[]).await.unwrap();
    assert!(context.contains("## Design Craft"), "{context}");
    assert!(context.contains("# Layout") && context.contains("# Motion"), "{context}");
    assert!(context.contains(SORA_REFS), "{context}");
    assert!(context.contains("## TASTE-ANALYSIS.md (saved for this session)"), "{context}");
    assert!(context.contains("Proportion: airy top header."), "{context}");
}

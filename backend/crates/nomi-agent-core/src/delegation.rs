use sqlx::pool::PoolConnection;
use sqlx::{PgConnection, Postgres};
use uuid::Uuid;

use nomi_realtime::{MqttPublisher, StreamEnvelope};

pub async fn task_in_hand(conn: &mut PgConnection, session_id: Uuid, agent_type: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT task FROM ( \
             SELECT task, created_at FROM agent_delegations WHERE session_id = $1 AND target_agent_type = $2 AND status IN ('pending', 'claimed', 'processing') \
             UNION ALL \
             SELECT text, created_at FROM turn_jobs WHERE session_id = $1 AND $2 = 'coding' AND origin = 'self_fix' AND status IN ('pending', 'processing') \
         ) in_hand WHERE created_at > now() - interval '30 minutes' ORDER BY created_at DESC LIMIT 1",
    )
    .bind(session_id)
    .bind(agent_type)
    .fetch_optional(conn)
    .await
}

pub async fn create_delegation(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    session_id: Uuid,
    requesting_agent_type: &str,
    target_agent_type: &str,
    task: &str,
    user_id: Uuid,
) -> Result<String, String> {
    let busy = task_in_hand(conn, session_id, target_agent_type).await.map_err(|e| format!("failed to check delegations: {e}"))?;
    if let Some(task_in_hand) = busy {
        return Ok(format!(
            "{target_agent_type} is already working on \"{task_in_hand}\" in this chat. Don't delegate again: tell the user \
             it's in progress and that its result will appear here. If the new request changes that work, say so and \
             it will be picked up after."
        ));
    }

    if target_agent_type == crate::crew::CODING_AGENT_TYPE && queue_for_the_seat(conn, session_id, task, user_id, false).await.map_err(|e| format!("failed to queue the work: {e}"))? {
        return Ok(delegated_to(target_agent_type));
    }

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO agent_delegations (session_id, user_id, requesting_agent_type, target_agent_type, task) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(requesting_agent_type)
    .bind(target_agent_type)
    .bind(task)
    .fetch_one(&mut **conn)
    .await
    .map_err(|e| format!("failed to create delegation: {e}"))?;

    let _ = sqlx::query("SELECT pg_notify('agent_delegations_channel', $1)")
        .bind(id.to_string())
        .execute(&mut **conn)
        .await;

    if let Some((publisher, _)) = mqtt {
        let _ = publisher.publish(session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id: id }).await;
    }

    Ok(delegated_to(target_agent_type))
}

fn delegated_to(target_agent_type: &str) -> String {
    format!("Delegated to {target_agent_type}. Tell the user you'll follow up once it's done — do not wait for the result now.")
}

pub async fn queue_a_fix(conn: &mut PoolConnection<Postgres>, publisher: Option<&MqttPublisher>, session_id: Uuid, task: &str, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let free = nomi_usage::free_fixes_left(conn, user_id).await? > 0;
    if !queue_for_the_seat(conn, session_id, task, user_id, free).await? {
        return Ok(false);
    }
    if !free {
        let text = crate::locale::chat_locale(conn, user_id, session_id).await.t("build.fix_counts");
        let koda = crate::crew::display_name_for(crate::crew::CODING_AGENT_TYPE);
        crate::engine::post_activity_message(conn, publisher, session_id, &koda, &text, None).await;
    }
    Ok(true)
}

async fn queue_for_the_seat(conn: &mut PgConnection, session_id: Uuid, task: &str, user_id: Uuid, free: bool) -> Result<bool, sqlx::Error> {
    let queued = sqlx::query(
        "WITH job AS ( \
             INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, org_id_hint, lane, mode, delivery, origin, free) \
             SELECT s.id, ci.id, $2, s.org_id, 'build', 'build', 'next', 'self_fix', $4 FROM sessions s \
             JOIN LATERAL (SELECT id FROM channel_identities WHERE user_id = $3 ORDER BY (channel = s.channel) DESC, created_at LIMIT 1) ci ON true \
             WHERE s.id = $1 AND EXISTS (SELECT 1 FROM projects p WHERE p.session_id = s.id AND p.build_order = 'build_first' AND p.kind = 'web') \
             RETURNING id \
         ) SELECT pg_notify('turn_jobs_channel', id::text) FROM job",
    )
    .bind(session_id)
    .bind(task)
    .bind(user_id)
    .bind(free)
    .execute(conn)
    .await?;
    Ok(queued.rows_affected() > 0)
}

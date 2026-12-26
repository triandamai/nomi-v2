//! Requests to build something (an app, a website, a game...) belong to a project: Rena plans
//! it, Koda builds it. On the web, a build request in a regular chat starts a new project chat
//! and moves the request there, leaving a link to it behind; in a project chat it always goes to
//! Rena, whichever agent was talking before.

use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::build::{BuildOrder, Mode};
use nomi_agent_core::build_intent::wants_plan;
use nomi_agent_core::{ContentBlock as RichBlock, TurnError};
use nomi_realtime::{MqttPublisher, StreamEnvelope};

use crate::queue;

/// Rena, who plans projects (nomi-agent-planning), and Koda, who builds them (nomi-agent-coding).
pub const PLANNING_AGENT_TYPE: &str = "planning";
pub const CODING_AGENT_TYPE: &str = "coding";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lead {
    Rena,
    Sora,
    Koda,
}

impl Lead {
    fn started(self) -> &'static str {
        match self {
            Lead::Rena => "turn.started_planning",
            Lead::Sora => "turn.started_designing",
            Lead::Koda => "turn.started_building",
        }
    }
}

// The build-request heuristic lives in nomi-agent-core so Rena can use it too (her app-building
// playbook is only for build requests); kept here under its old path for the router and tests.
pub use nomi_agent_core::build_intent::{is_specific_design_prompt, wants_to_build, wants_to_publish};

/// The project this chat belongs to, if it's a project chat.
pub async fn session_project(conn: &mut PoolConnection<Postgres>, session_id: Uuid) -> Result<Option<Uuid>, TurnError> {
    Ok(sqlx::query_scalar("SELECT id FROM projects WHERE id = chat_project($1)")
        .bind(session_id)
        .fetch_optional(&mut **conn)
        .await?)
}

/// What the chat's project is (`web`, `presentation`, `video`), if it's a project chat.
pub async fn session_project_kind(conn: &mut PoolConnection<Postgres>, session_id: Uuid) -> Result<Option<String>, TurnError> {
    Ok(sqlx::query_scalar("SELECT kind FROM projects WHERE id = chat_project($1)")
        .bind(session_id)
        .fetch_optional(&mut **conn)
        .await?)
}

/// Whether the chat is on the web (the only place with project pages).
pub async fn is_web_session(conn: &mut PoolConnection<Postgres>, session_id: Uuid) -> Result<bool, TurnError> {
    let channel: Option<String> = sqlx::query_scalar("SELECT channel FROM sessions WHERE id = $1").bind(session_id).fetch_optional(&mut **conn).await?;
    Ok(channel.as_deref() == Some("web"))
}

/// A short project name from the request, until Rena names it properly.
pub fn draft_name(text: &str) -> String {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("New project");
    let mut name: String = line.chars().take(48).collect();
    if line.chars().count() > 48 {
        name = format!("{}…", name.trim_end());
    }
    name
}

/// Starts a project chat for `text`, sends the request there (Rena picks it up as that chat's
/// first message) and leaves a card linking to it in this chat. Returns that card's text and id.
pub async fn move_to_new_project(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
    user_id: Uuid,
    text: &str,
    agent_display_name: &str,
) -> Result<(String, Option<Uuid>), TurnError> {
    move_to_new_project_with_mode(conn, mqtt, session_id, sender_channel_identity_id, user_id, text, agent_display_name, Lead::Rena).await
}

pub(crate) async fn plans_first(conn: &mut PoolConnection<Postgres>, turn_job_id: Option<Uuid>, text: &str) -> Result<bool, sqlx::Error> {
    let mode: Option<Mode> = sqlx::query_scalar("SELECT mode FROM turn_jobs WHERE id = $1").bind(turn_job_id).fetch_optional(&mut **conn).await?;
    Ok(mode == Some(Mode::Plan) || wants_plan(text))
}

#[allow(clippy::too_many_arguments)]
pub async fn move_to_new_project_with_mode(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
    user_id: Uuid,
    text: &str,
    agent_display_name: &str,
    lead: Lead,
) -> Result<(String, Option<Uuid>), TurnError> {
    let name = draft_name(text);
    // Over their plan's project limit: no project is started, and Rena's reply says why.
    if let Err(hit) = nomi_usage::entitlements::check_new_project_in(&mut **conn, user_id).await? {
        let reply = hit.message();
        let message_id: Uuid = sqlx::query_scalar(
            "INSERT INTO messages (session_id, sender_channel_identity_id, content, agent_display_name) VALUES ($1, NULL, $2, $3) RETURNING id",
        )
        .bind(session_id)
        .bind(&reply)
        .bind(agent_display_name)
        .fetch_one(&mut **conn)
        .await?;
        if let Some((publisher, _)) = mqtt {
            let _ = publisher.publish(session_id, &StreamEnvelope::MessageCreated { message_id }).await;
        }
        return Ok((reply, Some(message_id)));
    }
    let mut tx = sqlx::Connection::begin(&mut **conn).await?;
    let (project_session_id, org_id): (Uuid, Uuid) = sqlx::query_as(
        "INSERT INTO sessions (org_id, user_id, channel, chat_type, chat_id, title) \
         SELECT org_id, user_id, 'web', 'dm', gen_random_uuid()::text, $2 FROM sessions WHERE id = $1 \
         RETURNING id, org_id",
    )
    .bind(session_id)
    .bind(&name)
    .fetch_one(&mut *tx)
    .await?;
    let runtime = nomi_settings::config::new_project_runtime(user_id).await;
    let build_order = nomi_settings::config::new_project_build_order(&mut *tx, user_id).await?;
    let chat_mode = if build_order == BuildOrder::BuildFirst.as_str() && lead == Lead::Rena { Mode::Plan } else { Mode::Build };
    let project_id: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, runtime, build_order, chat_mode) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id")
        .bind(user_id)
        .bind(project_session_id)
        .bind(&name)
        .bind(runtime)
        .bind(build_order)
        .bind(chat_mode)
        .fetch_one(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, $3)")
        .bind(project_session_id)
        .bind(sender_channel_identity_id)
        .bind(text)
        .execute(&mut *tx)
        .await?;
    queue::enqueue(&mut tx, project_session_id, sender_channel_identity_id, text, Some(org_id)).await?;

    let block = RichBlock::ProjectLink { project_id, session_id: project_session_id, name: name.clone(), project_type: "web".to_string() };
    let reply = nomi_agent_core::chat_locale(&mut tx, user_id, project_session_id).await.t(lead.started());
    let message_id: Uuid = sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, content, content_blocks, agent_display_name) \
         VALUES ($1, NULL, $2, $3, $4) RETURNING id",
    )
    .bind(session_id)
    .bind(&reply)
    .bind(serde_json::json!([block]))
    .bind(agent_display_name)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    if let Some((publisher, _)) = mqtt {
        let _ = publisher.publish(session_id, &StreamEnvelope::MessageCreated { message_id }).await;
    }
    Ok((reply, Some(message_id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_requests_are_spotted_in_english_and_indonesian() {
        for text in [
            "create a web app for tracking my habits",
            "Can you build me a website for my bakery?",
            "make a simple todo list app",
            "bikinin aplikasi kasir dong",
            "buatkan website portfolio untuk saya",
            "I want to build a game like snake",
            "set up a landing page for my startup",
        ] {
            assert!(wants_to_build(text), "{text}");
        }
    }

    #[test]
    fn other_requests_are_left_to_the_router() {
        for text in [
            "create a Google Doc with my meeting notes",
            "make a spreadsheet of my expenses",
            "remind me to call mom tomorrow",
            "what's a good app for budgeting?",
            "I spent 50k on lunch",
            "make a plan for my trip to Bali",
            "happy birthday!",
            "the website is down",
        ] {
            assert!(!wants_to_build(text), "{text}");
        }
    }

    #[test]
    fn draft_names_are_short_first_lines() {
        assert_eq!(draft_name("  \nBuild a habit tracker\nwith streaks"), "Build a habit tracker");
        let long = "Create a web app that helps small bakeries manage orders, stock and deliveries";
        assert!(draft_name(long).ends_with('…') && draft_name(long).chars().count() <= 49);
    }

    #[test]
    fn the_first_reply_says_who_has_the_request() {
        for (lead, says) in [(Lead::Rena, "Rena is planning it now."), (Lead::Sora, "Sora is designing directions now."), (Lead::Koda, "Koda is building it now.")] {
            assert_eq!(nomi_agent_core::Locale::En.t(lead.started()), format!("I started a project for this. {says}"));
        }
        assert!(is_specific_design_prompt("Design a clean minimal fintech wallet dashboard with dark mode option"));
        assert!(!is_specific_design_prompt("Create a web app to track my habits"));
    }
}

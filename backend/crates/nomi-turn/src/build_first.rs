use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::background::parse_wakeup_marker;
use nomi_agent_core::build::{Mode, Origin};
use nomi_agent_core::crew::DESIGN_AGENT_TYPE;
use nomi_agent_core::{Db, SubAgent, TurnError};
use nomi_realtime::MqttPublisher;

use crate::projects::{CODING_AGENT_TYPE, PLANNING_AGENT_TYPE};
use crate::routing::{self, Mentioned};
use crate::HandOffContext;

const GUESTS: [&str; 3] = [DESIGN_AGENT_TYPE, "inspector", "chitchat"];

type Mqtt<'a> = Option<(&'a MqttPublisher, Uuid)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Koda,
    Rena,
    Guest(&'static str),
    NotHere,
}

pub fn project_target(mode: Mode, mentioned: Option<&str>) -> Target {
    let builder = match mode {
        Mode::Build => Target::Koda,
        Mode::Plan => Target::Rena,
    };
    match mentioned {
        None | Some(CODING_AGENT_TYPE) => builder,
        Some(PLANNING_AGENT_TYPE) => Target::Rena,
        Some(named) => GUESTS.iter().find(|guest| **guest == named).map_or(Target::NotHere, |guest| Target::Guest(guest)),
    }
}

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct Project {
    id: Uuid,
    seat: Option<Uuid>,
    mode: Mode,
    origin: Origin,
}

pub(crate) async fn project(conn: &mut PoolConnection<Postgres>, session_id: Uuid, turn_job_id: Option<Uuid>) -> Result<Option<Project>, sqlx::Error> {
    sqlx::query_as(
        "SELECT p.id, p.builder_agent_session_id AS seat, COALESCE(j.mode, p.chat_mode) AS mode, COALESCE(j.origin, 'person') AS origin \
         FROM projects p LEFT JOIN turn_jobs j ON j.id = $2 \
         WHERE p.session_id = $1 AND p.build_order = 'build_first' AND p.kind = 'web' ORDER BY p.created_at DESC LIMIT 1",
    )
    .bind(session_id)
    .bind(turn_job_id)
    .fetch_optional(&mut **conn)
    .await
}

pub(crate) async fn run(
    db: &mut Db,
    mqtt: Mqtt<'_>,
    ctx: &HandOffContext<'_>,
    session_id: Uuid,
    project: &Project,
    text: &str,
) -> Result<Option<(String, Option<Uuid>)>, TurnError> {
    let conn = db.conn().await?;
    let off = nomi_agent_core::personal_crew::disabled_agent_types(conn, ctx.user_id).await;
    let available = |kind: &str| ctx.registry.find(kind).filter(|_| !off.contains(kind));
    let Some(koda) = available(CODING_AGENT_TYPE) else { return Ok(None) };
    let note = match parse_wakeup_marker(text) {
        Some(wakeup) => Some(wakeup.prompt_note()),
        None => (project.origin != Origin::Person).then(|| text.to_string()),
    };
    let target = match &note {
        Some(_) => Target::Koda,
        None => {
            let mentioned = routing::mentioned_agent(conn, ctx.registry, ctx.catalog, ctx.user_id, text).await;
            let waiting = if mentioned.is_none() { who_waits_for_an_answer(conn, session_id, ctx.sender_channel_identity_id, project.mode).await? } else { None };
            if let Some((asked_by, guest)) = waiting.and_then(|(row, kind)| Some((row, available(&kind)?))) {
                let row = take_up(conn, mqtt, session_id, ctx.sender_channel_identity_id, Some(asked_by), guest.as_ref()).await?;
                return crate::run_with_note(db, mqtt, ctx, session_id, guest, row, None).await.map(Some);
            }
            let (kind, name) = match &mentioned {
                Some(Mentioned::Agent(agent)) => (Some(agent.agent_type().into_owned()), agent.display_name().into_owned()),
                Some(Mentioned::SwitchedOff(name)) => (Some(String::new()), name.clone()),
                None => (None, String::new()),
            };
            let named = project_target(project.mode, kind.as_deref());
            if named == Target::NotHere {
                let builder = project_target(project.mode, None);
                let helper = if builder == Target::Rena { available(PLANNING_AGENT_TYPE).unwrap_or_else(|| koda.clone()) } else { koda.clone() };
                announce_not_here(conn, mqtt, session_id, ctx.user_id, &name, helper.display_name().as_ref()).await;
                builder
            } else {
                named
            }
        }
    };
    let guest = match target {
        Target::Rena => available(PLANNING_AGENT_TYPE),
        Target::Guest(kind) => available(kind),
        Target::Koda | Target::NotHere => None,
    };
    let (agent, row) = match guest {
        Some(guest) if guest.is_default() => (guest, session_id),
        Some(guest) => {
            let before = if target == Target::Rena { last_session_of(conn, session_id, PLANNING_AGENT_TYPE).await? } else { None };
            let row = take_up(conn, mqtt, session_id, ctx.sender_channel_identity_id, before, guest.as_ref()).await?;
            (guest, row)
        }
        None => {
            let row = take_seat(conn, mqtt, session_id, ctx.sender_channel_identity_id, project, koda.as_ref()).await?;
            (koda, row)
        }
    };
    crate::run_with_note(db, mqtt, ctx, session_id, agent, row, note).await.map(Some)
}

pub(crate) async fn session_for(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Mqtt<'_>,
    session_id: Uuid,
    speaker: Uuid,
    agent: &dyn SubAgent,
) -> Result<Uuid, TurnError> {
    if agent.agent_type() == CODING_AGENT_TYPE {
        if let Some(project) = project(conn, session_id, None).await? {
            return take_seat(conn, mqtt, session_id, speaker, &project, agent).await;
        }
    }
    routing::spawn_agent_session(conn, mqtt, session_id, speaker, agent.agent_type().as_ref(), agent.display_name().as_ref()).await
}

pub(crate) async fn guest_is_done(conn: &mut PoolConnection<Postgres>, mqtt: Mqtt<'_>, session_id: Uuid, row: Uuid, agent: &dyn SubAgent) -> Result<(), TurnError> {
    if row == session_id || agent.agent_type() == CODING_AGENT_TYPE || project(conn, session_id, None).await?.is_none() {
        return Ok(());
    }
    routing::complete_agent_session(conn, mqtt, row, session_id, agent.agent_type().as_ref(), "completed", "answered as a guest").await
}

async fn take_seat(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Mqtt<'_>,
    session_id: Uuid,
    speaker: Uuid,
    project: &Project,
    koda: &dyn SubAgent,
) -> Result<Uuid, TurnError> {
    let row = take_up(conn, mqtt, session_id, speaker, project.seat, koda).await?;
    if project.seat != Some(row) {
        sqlx::query("UPDATE projects SET builder_agent_session_id = $2 WHERE id = $1").bind(project.id).bind(row).execute(&mut **conn).await?;
    }
    Ok(row)
}

async fn take_up(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Mqtt<'_>,
    session_id: Uuid,
    speaker: Uuid,
    row: Option<Uuid>,
    agent: &dyn SubAgent,
) -> Result<Uuid, TurnError> {
    let (kind, name) = (agent.agent_type(), agent.display_name());
    let Some(row) = row else {
        return routing::spawn_agent_session(conn, mqtt, session_id, speaker, kind.as_ref(), name.as_ref()).await;
    };
    if let Some(other) = routing::find_active_agent_session(conn, session_id, speaker).await?.filter(|active| *active != row) {
        let details = routing::load_active_agent_session_details(conn, other).await?;
        routing::complete_agent_session(conn, mqtt, other, session_id, &details.agent_type, "completed", &format!("Handed to {kind}")).await?;
    }
    sqlx::query(
        "UPDATE agent_sessions SET status = 'active', ended_at = NULL, started_at = now(), last_activity_at = now(), \
         sender_channel_identity_id = $2, state = state - 'todo_message_id' WHERE id = $1",
    )
    .bind(row)
    .bind(speaker)
    .execute(&mut **conn)
    .await?;
    routing::announce_started(conn, mqtt, session_id, row, speaker, kind.as_ref(), name.as_ref()).await;
    Ok(row)
}

async fn last_session_of(conn: &mut PoolConnection<Postgres>, session_id: Uuid, kind: &str) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM agent_sessions WHERE session_id = $1 AND agent_type = $2 ORDER BY started_at DESC LIMIT 1")
        .bind(session_id)
        .bind(kind)
        .fetch_optional(&mut **conn)
        .await
}

async fn who_waits_for_an_answer(
    conn: &mut PoolConnection<Postgres>,
    session_id: Uuid,
    speaker: Uuid,
    mode: Mode,
) -> Result<Option<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT a.id, a.agent_type FROM agent_sessions a \
         WHERE a.session_id = $1 AND a.sender_channel_identity_id = $2 AND a.status = 'active' AND a.agent_type <> $3 \
           AND (a.agent_type <> $4 OR $5 = 'plan' \
                OR (SELECT j.mode FROM turn_jobs j WHERE j.session_id = $1 AND j.status = 'completed' ORDER BY j.created_at DESC LIMIT 1) IS DISTINCT FROM 'plan') \
           AND (SELECT m.content_blocks->0->>'kind' = 'questions' AND COALESCE((m.content_blocks->0->>'blocking')::boolean, true) FROM messages m \
                WHERE m.session_id = $1 AND m.sender_channel_identity_id IS NULL AND NOT m.is_notice ORDER BY m.created_at DESC LIMIT 1)",
    )
    .bind(session_id)
    .bind(speaker)
    .bind(CODING_AGENT_TYPE)
    .bind(PLANNING_AGENT_TYPE)
    .bind(mode)
    .fetch_optional(&mut **conn)
    .await
}

async fn announce_not_here(conn: &mut PoolConnection<Postgres>, mqtt: Mqtt<'_>, session_id: Uuid, user_id: Uuid, name: &str, helper: &str) {
    let locale = nomi_agent_core::chat_locale(conn, user_id, session_id).await;
    let text = locale.tf("crew.not_in_project", &[("name", name), ("helper", helper)]);
    nomi_agent_core::engine::post_activity_message(conn, mqtt.map(|(p, _)| p), session_id, helper, &text, None).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_builders_can_be_named_in_a_project() {
        use Target::*;
        for (mode, mentioned, target) in [
            (Mode::Build, None, Koda),
            (Mode::Build, Some("coding"), Koda),
            (Mode::Build, Some("planning"), Rena),
            (Mode::Build, Some("design"), Guest("design")),
            (Mode::Build, Some("inspector"), Guest("inspector")),
            (Mode::Build, Some("chitchat"), Guest("chitchat")),
            (Mode::Build, Some("money"), NotHere),
            (Mode::Build, Some("8f7c1c1e-0000-4000-8000-000000000000"), NotHere),
            (Mode::Plan, None, Rena),
            (Mode::Plan, Some("coding"), Rena),
            (Mode::Plan, Some("design"), Guest("design")),
        ] {
            assert_eq!(project_target(mode, mentioned), target, "{mode:?} {mentioned:?}");
        }
    }
}

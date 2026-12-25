use std::time::Duration;

use nomi_i18n::Locale;
use nomi_server::notifications::{send, Kind, Notice};
use nomi_turn::queue::{waiting, Waiting};
use sqlx::PgPool;
use uuid::Uuid;

const TOO_LONG_SECONDS: i64 = 30;
const QUIET_MINUTES: i32 = 30;
const LOOK_EVERY: Duration = Duration::from_secs(10);

pub async fn run(pool: PgPool) {
    tracing::info!("waiting alerts: started");
    loop {
        if let Err(e) = tell_if_someone_waits(&pool).await {
            tracing::error!(error = %e, "waiting alerts: pass failed");
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
}

pub async fn tell_if_someone_waits(pool: &PgPool) -> Result<usize, sqlx::Error> {
    let too_long: Vec<Waiting> = waiting(pool).await?.into_iter().filter(|lane| lane.longest_seconds > TOO_LONG_SECONDS).collect();
    if too_long.is_empty() || !ours_to_tell(pool).await? {
        return Ok(0);
    }
    tracing::warn!(waiting = ?too_long, "people wait longer than they should for the crew");
    let run_nomi: Vec<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT u.id, p.language FROM users u LEFT JOIN user_preferences p ON p.user_id = u.id WHERE u.is_platform_admin AND u.deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await?;
    for (user, language) in &run_nomi {
        send(pool, *user, notice(Locale::from_code_or_default(language.as_deref()), &too_long)).await?;
    }
    Ok(run_nomi.len())
}

async fn ours_to_tell(pool: &PgPool) -> Result<bool, sqlx::Error> {
    let claimed = sqlx::query(
        "INSERT INTO operator_alerts (kind) VALUES ('waiting') \
         ON CONFLICT (kind) DO UPDATE SET sent_at = now() WHERE operator_alerts.sent_at < now() - make_interval(mins => $1)",
    )
    .bind(QUIET_MINUTES)
    .execute(pool)
    .await?;
    Ok(claimed.rows_affected() == 1)
}

fn notice(locale: Locale, too_long: &[Waiting]) -> Notice {
    let lines = too_long.iter().map(|lane| {
        let line = if lane.people == 1 { "ops.waiting_one" } else { "ops.waiting_many" };
        let what = locale.t(&format!("ops.waiting_for_{}", lane.lane));
        locale.tf(line, &[("people", &lane.people.to_string()), ("what", &what), ("seconds", &lane.longest_seconds.to_string())])
    });
    let body = lines.chain([locale.t("ops.waiting_do")]).collect::<Vec<_>>().join("\n\n");
    Notice { kind: Kind::Account, title: locale.t("ops.waiting_title"), body, link: Some("/admin".into()) }
}

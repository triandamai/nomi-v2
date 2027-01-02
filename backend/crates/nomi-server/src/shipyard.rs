//! Nomi's side of Shipyard: making a project's organization and app exist there, the webhook
//! endpoint Nomi registers for itself, and what Shipyard's events change in Nomi (a publish's
//! status, a note to the project's admins when something goes wrong, and, in the project's
//! chat, where the app is live or why its publish failed, so Koda can fix it).

use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_shipyard::{OrgQuotaPatch, Shipyard, ShipyardConfig, ShipyardError};

use crate::notifications::{self, Kind, Notice};

/// The path Shipyard posts its events to on Nomi's web app (forwarded to `/api/hooks/shipyard`).
pub const WEBHOOK_PATH: &str = "/hooks/shipyard";

/// Translates a Nomi limit (`None` = unlimited, `Some(n)`) into Shipyard's quota value
/// (`-1` = unlimited, `>= 1` = finite cap; Shipyard rejects `0`).
pub fn shipyard_limit(limit: Option<i32>) -> i32 {
    match limit {
        None => -1,
        Some(n) => n.max(1),
    }
}

/// Builds a Shipyard [`OrgQuotaPatch`] from a user's Nomi plan entitlements.
pub fn quota_patch_from_entitlements(entitlements: &nomi_usage::entitlements::Entitlements) -> OrgQuotaPatch {
    OrgQuotaPatch {
        max_projects: Some(shipyard_limit(entitlements.max_projects)),
        max_members: Some(shipyard_limit(entitlements.max_org_members)),
        max_orgs: Some(shipyard_limit(entitlements.max_orgs)),
    }
}

/// Computes the Shipyard quota patch for `org_id` from its owner's current Nomi plan
/// (falling back to the default plan when the organization has no owner recorded).
pub async fn org_quota_patch(pool: &PgPool, org_id: Uuid) -> Result<OrgQuotaPatch, sqlx::Error> {
    let owner: Option<Uuid> = sqlx::query_scalar(
        "SELECT COALESCE( \
            (SELECT user_id FROM memberships WHERE org_id = $1 AND role = 'owner' AND status = 'active' ORDER BY created_at LIMIT 1), \
            (SELECT created_by FROM organizations WHERE id = $1) \
        )",
    )
    .bind(org_id)
    .fetch_one(pool)
    .await?;
    let entitlements = match owner {
        Some(user_id) => nomi_usage::entitlements::for_user(pool, user_id).await?,
        None => nomi_usage::entitlements::Entitlements::from_plan(&nomi_usage::plans::default_plan(pool).await?),
    };
    Ok(quota_patch_from_entitlements(&entitlements))
}

/// What a project is on Shipyard.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ProjectTarget {
    pub id: Uuid,
    pub name: String,
    pub stack: String,
    pub files_version: i64,
    /// The version people see (one per crew reply that changed the files).
    pub version: i64,
    pub org_id: Uuid,
    pub org_name: String,
    pub shipyard_app: Option<String>,
    pub deploy_provider: String,
    pub cf_script_name: Option<String>,
    pub fly_app_name: Option<String>,
    pub fly_machine_id: Option<String>,
    pub cloud_run_service: Option<String>,
    pub user_id: Uuid,
}

impl ProjectTarget {
    /// The organization's id on Shipyard (Nomi's own id).
    pub fn org_key(&self) -> String {
        self.org_id.to_string()
    }
}

pub async fn load_target(pool: &PgPool, project_id: Uuid) -> Result<Option<ProjectTarget>, sqlx::Error> {
    sqlx::query_as(
        "SELECT p.id, p.name, p.stack, p.files_version, p.version, p.org_id, o.name AS org_name, \
                p.shipyard_app, p.deploy_provider, p.cf_script_name, p.fly_app_name, p.fly_machine_id, p.cloud_run_service, p.user_id \
         FROM projects p JOIN organizations o ON o.id = p.org_id WHERE p.id = $1",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await
}

/// Makes sure the project's organization (with up-to-date project quota) and app exist on Shipyard
/// and returns the app's key. Both calls are idempotent, so this runs before every publish.
pub async fn ensure_app(pool: &PgPool, client: &Shipyard<'_>, target: &ProjectTarget) -> Result<String, EnsureError> {
    let quota = org_quota_patch(pool, target.org_id).await?;
    client.put_org_with_quota(&target.org_key(), &target.org_name, Some(&quota)).await?;
    sqlx::query("UPDATE organizations SET shipyard_synced_at = now() WHERE id = $1")
        .bind(target.org_id)
        .execute(pool)
        .await?;
    let app = match &target.shipyard_app {
        Some(app) => app.clone(),
        None => nomi_shipyard::app_slug(&target.name, &target.id.simple().to_string()),
    };
    client.put_app(&target.org_key(), &app, &target.name, false).await?;
    if target.shipyard_app.is_none() {
        sqlx::query("UPDATE projects SET shipyard_app = $2 WHERE id = $1 AND shipyard_app IS NULL")
            .bind(target.id)
            .bind(&app)
            .execute(pool)
            .await?;
    }
    Ok(app)
}

#[derive(Debug)]
pub enum EnsureError {
    Shipyard(ShipyardError),
    Db(sqlx::Error),
}

impl std::fmt::Display for EnsureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnsureError::Shipyard(e) => write!(f, "{e}"),
            EnsureError::Db(e) => write!(f, "couldn't update the project record: {e}"),
        }
    }
}

impl From<ShipyardError> for EnsureError {
    fn from(e: ShipyardError) -> Self {
        EnsureError::Shipyard(e)
    }
}

impl From<sqlx::Error> for EnsureError {
    fn from(e: sqlx::Error) -> Self {
        EnsureError::Db(e)
    }
}

/// The host `service` answers at in `env` (its first URL), `None` before it has an address or
/// when Shipyard can't be asked.
pub async fn service_host(client: &Shipyard<'_>, org: &str, app: &str, env: &str, service: &str) -> Option<String> {
    let env_data = client.get_env(org, app, env).await.ok()?;
    let url = env_data
        .get("services")?
        .as_array()?
        .iter()
        .find(|s| s.get("name").and_then(Value::as_str) == Some(service))?
        .get("urls")?
        .as_array()?
        .first()?
        .as_str()?;
    reqwest::Url::parse(url).ok()?.host_str().map(str::to_string)
}

/// The first label of `host`: `todo` for `todo.nomi.app`.
pub fn first_label(host: &str) -> &str {
    host.split('.').next().unwrap_or(host)
}

/// The secrets a Shipyard webhook may be signed with: SHIPYARD_WEBHOOK_SECRET, and the one Nomi
/// stored when it registered (or rotated) its own endpoint. Both count, so an endpoint Nomi
/// registers itself works even when the environment also names a secret.
pub async fn webhook_secrets(pool: &PgPool, config: &ShipyardConfig, settings_key: &[u8; 32]) -> Vec<String> {
    let stored: Option<Vec<u8>> = sqlx::query_scalar("SELECT secret_encrypted FROM shipyard_webhook WHERE singleton")
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    config
        .webhook_secret
        .clone()
        .into_iter()
        .chain(stored.and_then(|bytes| nomi_settings::crypto::decrypt(settings_key, &bytes).ok()))
        .collect()
}

/// Nomi's own endpoint among Shipyard's (`GET /webhooks`): the one Nomi registered, else any
/// pointing at a `/hooks/shipyard` path (one set up by hand, e.g. with SHIPYARD_WEBHOOK_SECRET).
pub fn own_endpoint<'a>(endpoints: &'a serde_json::Value, registered_id: Option<&str>) -> Option<&'a serde_json::Value> {
    let list = endpoints.as_array()?;
    let str_of = |e: &serde_json::Value, key: &str| e.get(key).and_then(serde_json::Value::as_str).map(str::to_string);
    registered_id
        .and_then(|id| list.iter().find(|e| str_of(e, "id").as_deref() == Some(id)))
        .or_else(|| {
            list.iter().find(|e| {
                str_of(e, "url")
                    .and_then(|url| reqwest::Url::parse(&url).ok())
                    .is_some_and(|url| url.path().trim_end_matches('/').ends_with(WEBHOOK_PATH))
            })
        })
}

/// Keeps `secret` as the one for Nomi's own endpoint `endpoint_id` (registered, rotated or adopted).
pub async fn keep_webhook(pool: &PgPool, settings_key: &[u8; 32], endpoint_id: &str, url: &str, secret: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO shipyard_webhook (singleton, endpoint_id, url, secret_encrypted) VALUES (true, $1, $2, $3) \
         ON CONFLICT (singleton) DO UPDATE SET endpoint_id = $1, url = $2, secret_encrypted = $3, created_at = now()",
    )
    .bind(endpoint_id)
    .bind(url)
    .bind(nomi_settings::crypto::encrypt(settings_key, secret))
    .execute(pool)
    .await?;
    Ok(())
}

/// The registered endpoint, if Nomi registered one itself.
pub async fn registered_webhook(pool: &PgPool) -> Result<Option<(String, String, chrono::DateTime<chrono::Utc>)>, sqlx::Error> {
    sqlx::query_as("SELECT endpoint_id, url, created_at FROM shipyard_webhook WHERE singleton").fetch_optional(pool).await
}

/// Registers `<APP_URL>/hooks/shipyard` on Shipyard (replacing an endpoint Nomi registered
/// before) and keeps its secret, encrypted.
pub async fn register_webhook(pool: &PgPool, client: &Shipyard<'_>, settings_key: &[u8; 32], app_url: &str) -> Result<String, EnsureError> {
    let url = format!("{}{WEBHOOK_PATH}", app_url.trim_end_matches('/'));
    if let Some((old_id, _, _)) = registered_webhook(pool).await? {
        // Gone already is fine.
        let _ = client.delete_webhook(&old_id).await;
    }
    let (endpoint_id, secret) = client.create_webhook(&url).await?;
    keep_webhook(pool, settings_key, &endpoint_id, &url, &secret).await?;
    Ok(url)
}

/// At startup: when Shipyard has no endpoint for Nomi (never registered, or deleted there),
/// register one at `APP_URL`, so events arrive without anyone pressing "Catch up".
pub async fn register_webhook_on_start(pool: PgPool, http: reqwest::Client, config: ShipyardConfig, settings_key: [u8; 32]) {
    let client = Shipyard::new(&http, &config);
    let registered = match registered_webhook(&pool).await {
        Ok(registered) => registered.map(|(id, _, _)| id),
        Err(e) => {
            tracing::warn!(error = %e, "couldn't check the Shipyard webhook");
            return;
        }
    };
    match client.list_webhooks().await {
        Ok(endpoints) if own_endpoint(&endpoints, registered.as_deref()).is_some() => return,
        Ok(_) => {}
        Err(e) => {
            tracing::warn!(error = ?e, "couldn't list Shipyard's webhooks");
            return;
        }
    }
    let Some(app_url) = crate::public_url::app_url() else {
        tracing::warn!("Shipyard has no webhook for Nomi and APP_URL isn't set: set it so Nomi can register one");
        return;
    };
    match register_webhook(&pool, &client, &settings_key, &app_url).await {
        Ok(url) => tracing::info!(%url, "registered Nomi's Shipyard webhook"),
        Err(e) => tracing::warn!(error = ?e, "couldn't register Nomi's Shipyard webhook"),
    }
}

/// One webhook delivery, as Shipyard sends it.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Event {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    #[serde(default)]
    pub app: Option<String>,
    #[serde(default)]
    pub environment: Option<String>,
    #[serde(default)]
    pub service: Option<String>,
    #[serde(default)]
    pub data: Value,
}

/// Stores the event once (deliveries repeat). Returns its project when it's new and belongs
/// to one, for [`apply_event`].
pub async fn store_event(pool: &PgPool, event: &Event) -> Result<Option<Uuid>, sqlx::Error> {
    let project_id: Option<Uuid> = match &event.app {
        Some(app) => {
            let base = app.strip_suffix(nomi_shipyard::manifest::BACKEND_SUFFIX);
            sqlx::query_scalar("SELECT id FROM projects WHERE shipyard_app = $1 OR ($2::text IS NOT NULL AND shipyard_app = $2)")
                .bind(app)
                .bind(base)
                .fetch_optional(pool)
                .await?
        }
        None => None,
    };
    let inserted = sqlx::query(
        "INSERT INTO shipyard_events (id, type, project_id, environment, service, data, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (id) DO NOTHING",
    )
    .bind(&event.id)
    .bind(&event.kind)
    .bind(project_id)
    .bind(&event.environment)
    .bind(&event.service)
    .bind(&event.data)
    .bind(event.created_at)
    .execute(pool)
    .await?
    .rows_affected()
        > 0;
    Ok(if inserted { project_id } else { None })
}

/// Whether an event is for the project's Relay backend on Shipyard rather than its web app.
pub async fn is_backend_event(pool: &PgPool, project_id: Uuid, event: &Event) -> Result<bool, sqlx::Error> {
    let Some(event_app) = event.app.as_deref() else {
        return Ok(false);
    };
    let shipyard_app: Option<String> = sqlx::query_scalar("SELECT shipyard_app FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_optional(pool)
        .await?
        .flatten();
    let Some(app) = shipyard_app.as_deref() else {
        return Ok(false);
    };
    if crate::relay_backend::backend_app(app) == event_app {
        return Ok(true);
    }
    if app != event_app {
        return Ok(false);
    }
    if matches!(event.service.as_deref(), Some("relay" | "postgrest" | "functions")) {
        return Ok(true);
    }
    if matches!(event.service.as_deref(), Some("web")) {
        return Ok(false);
    }
    if event
        .data
        .get("deployments")
        .and_then(Value::as_array)
        .is_some_and(|deployments| deployments.iter().any(|d| d.get("service").and_then(Value::as_str) == Some("relay")))
    {
        return Ok(true);
    }
    if event
        .data
        .get("deployments")
        .and_then(Value::as_array)
        .is_some_and(|deployments| deployments.iter().any(|d| d.get("service").and_then(Value::as_str) == Some("web")))
    {
        return Ok(false);
    }
    if event
        .data
        .get("services")
        .and_then(Value::as_array)
        .is_some_and(|services| services.iter().any(|s| s.as_str() == Some("relay")))
    {
        return Ok(true);
    }
    if event
        .data
        .get("services")
        .and_then(Value::as_array)
        .is_some_and(|services| services.iter().any(|s| s.as_str() == Some("web")))
    {
        return Ok(false);
    }
    let env = event.environment.as_deref().unwrap_or(crate::relay_backend::DEV);
    if let Some(publish_id) = event.data.get("publish_id").and_then(Value::as_str) {
        let is_web_publish: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM project_publishes WHERE project_id = $1 AND shipyard_publish_id = $2)",
        )
        .bind(project_id)
        .bind(publish_id)
        .fetch_one(pool)
        .await?;
        if is_web_publish {
            return Ok(false);
        }
    }
    let has_backend_stack = crate::project_relays::stack(pool, project_id, env)
        .await
        .ok()
        .flatten()
        .is_some_and(|stack| env == crate::relay_backend::DEV || stack.state != crate::project_relays::READY);
    Ok(has_backend_stack)
}

/// The error text of a failed publish or deployment.
pub(crate) fn error_text(data: &Value) -> Option<String> {
    match data.get("error") {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        Some(Value::Object(o)) => o.get("message").and_then(Value::as_str).map(str::to_string),
        _ => None,
    }
}

/// Where a failed publish broke, from its failed deployment (see `nomi_shipyard::DeploymentFailure`),
/// with what the app printed when it failed while starting.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct PublishFailure {
    pub service: String,
    pub deployment_id: String,
    pub step: String,
    pub phase: String,
    pub message: String,
    pub tail: Vec<String>,
    pub runtime_logs: Vec<String>,
}

/// Lines of the app's own output kept when it failed while starting.
const FAILURE_RUNTIME_LOG_LINES: u32 = 60;
/// Log lines quoted in the chat.
const FAILURE_LOG_LINES_IN_CHAT: usize = 30;

/// The failed deployment of a failed publish: from the event's `deployments`, or by asking for
/// the publish when the event didn't list them.
async fn publish_failure(pool: &PgPool, client: &Shipyard<'_>, project_id: Uuid, event: &Event) -> Option<PublishFailure> {
    let target = load_target(pool, project_id).await.ok()??;
    let app = target.shipyard_app.as_deref()?;
    let env = event.environment.as_deref()?;
    let mut deployments = event.data.get("deployments").and_then(Value::as_array).cloned().unwrap_or_default();
    if deployments.is_empty() {
        let publish_id = event.data.get("publish_id").and_then(Value::as_str)?;
        let publish = client.get_publish(&target.org_key(), app, env, publish_id).await.ok()?;
        deployments = publish.get("deployments").and_then(Value::as_array).cloned().unwrap_or_default();
    }
    let failed = deployments.iter().find(|d| d.get("status").and_then(Value::as_str) == Some("failed"))?;
    let service = failed.get("service").and_then(Value::as_str).unwrap_or_default().to_string();
    let deployment_id = failed.get("deployment_id").and_then(Value::as_str)?.to_string();
    let found = client.deployment_failure(&target.org_key(), app, env, &deployment_id).await.ok()??;
    // The image built but the app didn't come up: what it printed says why.
    let runtime_logs = if matches!(found.phase.as_str(), "deploy" | "finalize") && !service.is_empty() {
        client
            .service_logs(&target.org_key(), app, env, &service, FAILURE_RUNTIME_LOG_LINES, None)
            .await
            .ok()
            .map(|logs| nomi_shipyard::log_lines(&logs))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    Some(PublishFailure { service, deployment_id, step: found.step, phase: found.phase, message: found.message, tail: found.tail, runtime_logs })
}

/// The steps with words of their own. Shipyard's and Fly's are told by their phase and name.
const NOMIS_OWN_STEPS: [&str; 7] = ["preparing", "cloud_run_identity", "cloud_run_secrets", "image", "migrations", "cloud_run_deploy", "cloud_run_check"];

/// What the project's chat says about a failed publish: where it broke and the end of the log,
/// in the project owner's language. It's an ordinary message, so the crew reads it.
pub fn failure_chat_text(locale: nomi_i18n::Locale, environment: &str, why: &str, failure: Option<&PublishFailure>) -> String {
    let Some(failure) = failure else {
        return locale.tf("deploy.chat_failed_plain", &[("env", environment), ("message", why)]);
    };
    let message = if failure.message.is_empty() { why } else { &failure.message };
    let mut text = if NOMIS_OWN_STEPS.contains(&failure.step.as_str()) {
        let doing = locale.t(&format!("deploy.step_{}", failure.step));
        locale.tf("deploy.chat_failed_while", &[("env", environment), ("doing", &doing), ("message", message)])
    } else {
        let phase = locale.t(&format!("deploy.phase_{}", failure.phase));
        locale.tf("deploy.chat_failed", &[("env", environment), ("phase", &phase), ("step", &failure.step), ("message", message)])
    };
    let quote = |title: String, lines: &[String]| {
        let shown = &lines[lines.len().saturating_sub(FAILURE_LOG_LINES_IN_CHAT)..];
        format!("\n\n{title}\n\n```\n{}\n```", shown.join("\n"))
    };
    if !failure.tail.is_empty() {
        text.push_str(&quote(locale.t("deploy.chat_failed_log"), &failure.tail));
    }
    if !failure.runtime_logs.is_empty() {
        text.push_str(&quote(locale.t("deploy.chat_runtime_log"), &failure.runtime_logs));
    }
    text.push_str("\n\n");
    text.push_str(&locale.t("deploy.chat_failed_still_up"));
    text
}

/// Posts into the project's chat, live, as Nomi; with next-step buttons when given, and the
/// event it reports (a publish) as a logged line above the text.
async fn post_to_project_chat(pool: &PgPool, project_id: Uuid, text: &str, suggestions: Vec<String>, event: Option<serde_json::Value>) {
    let Ok(Some(session_id)) = sqlx::query_scalar::<_, Uuid>("SELECT session_id FROM projects WHERE id = $1").bind(project_id).fetch_optional(pool).await else {
        return;
    };
    let Ok(mut conn) = pool.acquire().await else { return };
    let blocks = event.map(|event| serde_json::Value::Array(vec![event]));
    let message_id: Option<Uuid> = sqlx::query_scalar("INSERT INTO messages (session_id, sender_channel_identity_id, content, content_blocks) VALUES ($1, NULL, $2, $3) RETURNING id")
        .bind(session_id)
        .bind(text)
        .bind(blocks)
        .fetch_one(&mut *conn)
        .await
        .ok();
    let mqtt = crate::project_events::publisher();
    if let (Some(message_id), Some(mqtt)) = (message_id, mqtt) {
        let _ = mqtt.publish(session_id, &nomi_realtime::StreamEnvelope::MessageCreated { message_id }).await;
    }
    nomi_agent_core::suggestions::post_suggestions(&mut conn, mqtt, session_id, "Nomi", suggestions).await;
}

/// A publish as the chat shows it: `text` is the logged line ("production · published ·
/// shop.example.app") a failed publish is drawn as, and a publish that went live also carries
/// its address (`url`) and `environment`, which the frontend draws as the live card.
pub fn publish_event(environment: &str, ok: bool, detail: Option<&str>, url: Option<&str>) -> serde_json::Value {
    let mut parts = vec![environment.to_string(), if ok { "published" } else { "failed" }.to_string()];
    if let Some(detail) = detail.filter(|d| !d.is_empty()) {
        parts.push(detail.to_string());
    }
    let mut block = serde_json::json!({ "kind": "project_event", "event": "deploy", "ok": ok, "environment": environment, "text": parts.join(" · ") });
    if let Some(url) = url.filter(|u| !u.is_empty()) {
        block["url"] = serde_json::Value::String(url.to_string());
    }
    block
}

/// The project owner's language, for what Nomi says in the project's chat.
pub(crate) async fn project_locale(pool: &PgPool, project_id: Uuid) -> nomi_i18n::Locale {
    match sqlx::query_scalar::<_, Uuid>("SELECT user_id FROM projects WHERE id = $1").bind(project_id).fetch_optional(pool).await {
        Ok(Some(owner)) => person_locale(pool, owner).await,
        _ => nomi_i18n::Locale::from_code_or_default(None),
    }
}

/// What an event changes: a publish's status, a note to the admins when something broke, and
/// the outcome in the project's chat. `client` looks up why a publish failed.
pub async fn apply_event(pool: &PgPool, client: Option<&Shipyard<'_>>, project_id: Uuid, event: &Event) -> Result<(), sqlx::Error> {
    let publish_id = event.data.get("publish_id").and_then(Value::as_str);
    match event.kind.as_str() {
        "publish.succeeded" | "publish.failed" => {
            if is_backend_event(pool, project_id, event).await? {
                crate::relay_backend::record_publish_event(pool, client, project_id, event).await;
                crate::project_events::changed(project_id, &event.kind);
                return Ok(());
            }
            let status = if event.kind == "publish.succeeded" { "succeeded" } else { "failed" };
            let url = event
                .data
                .get("urls")
                .and_then(Value::as_array)
                .and_then(|urls| {
                    urls.iter()
                        .filter_map(Value::as_str)
                        .find(|u| !crate::routes::showcase::is_relay_url(u))
                        .or_else(|| urls.first().and_then(Value::as_str))
                });
            if let Some(publish_id) = publish_id {
                // Events can arrive out of order: a finished publish stays finished.
                sqlx::query(
                    "UPDATE project_publishes SET status = $2, url = COALESCE($3, url), error = $4, finished_at = $5 \
                     WHERE shipyard_publish_id = $1 AND status = 'running'",
                )
                .bind(publish_id)
                .bind(status)
                .bind(url)
                .bind(error_text(&event.data))
                .bind(event.created_at)
                .execute(pool)
                .await?;
            }
            // The open pages update now, before the admins' notifications go out.
            crate::project_events::changed(project_id, &event.kind);
            let environment = event.environment.as_deref().unwrap_or("production");
            let locale = project_locale(pool, project_id).await;
            if status == "failed" {
                let why = error_text(&event.data).unwrap_or_default();
                let failure = match client {
                    Some(client) => publish_failure(pool, client, project_id, event).await,
                    None => None,
                };
                if let (Some(publish_id), Some(failure)) = (publish_id, &failure) {
                    sqlx::query("UPDATE project_publishes SET failure = $2 WHERE shipyard_publish_id = $1")
                        .bind(publish_id)
                        .bind(serde_json::to_value(failure).unwrap_or_default())
                        .execute(pool)
                        .await?;
                    crate::project_events::changed(project_id, "publish.failure");
                }
                let text = failure_chat_text(locale, environment, &why, failure.as_ref());
                let line = publish_event(environment, false, failure.as_ref().map(|f| f.step.as_str()), None);
                post_to_project_chat(pool, project_id, &text, vec![locale.t("deploy.suggest_fix")], Some(line)).await;
                notify_admins(pool, project_id, "publish_failed", &why).await;
            } else if let Some(url) = url {
                let line = publish_event(environment, true, Some(url.trim_start_matches("https://").trim_start_matches("http://")), Some(url));
                post_to_project_chat(pool, project_id, &locale.tf("deploy.chat_published", &[("env", environment), ("url", url)]), Vec::new(), Some(line)).await;
                notify_admins(pool, project_id, "published", url).await;
            }
        }
        "service.crashed" => {
            let code = event.data.get("exit_code").map(|c| c.to_string()).unwrap_or_default();
            if !alerted_recently(pool, project_id, &event.kind, &event.id).await? {
                notify_admins(pool, project_id, "crashed", &code).await;
            }
        }
        "service.resource_alert" => {
            let metric = event.data.get("metric").and_then(Value::as_str).unwrap_or("cpu");
            let value = event.data.get("value").and_then(Value::as_f64).map(|v| format!("{v:.0}%")).unwrap_or_default();
            if !alerted_recently(pool, project_id, &event.kind, &event.id).await? {
                notify_admins(pool, project_id, "resource_alert", &format!("{metric} {value}")).await;
            }
        }
        "service.error_rate_alert" => {
            let count = |key: &str| event.data.get(key).and_then(Value::as_u64).unwrap_or_default();
            let rate = event.data.get("error_rate").and_then(Value::as_f64).map(|v| format!("{v:.0}%")).unwrap_or_default();
            if !alerted_recently(pool, project_id, &event.kind, &event.id).await? {
                notify_admins(pool, project_id, "error_rate_alert", &format!("{} of {} ({rate})", count("errors_5xx"), count("requests"))).await;
            }
        }
        _ => {}
    }
    if !event.kind.starts_with("publish.") {
        crate::project_events::changed(project_id, &event.kind);
    }
    Ok(())
}

/// Posts a publish completion or failure into the project's chat, broadcasts live `project_events`,
/// and notifies project admins — shared by Shipyard webhooks and Cloudflare deployments.
pub async fn announce_publish_outcome(
    pool: &PgPool,
    project_id: Uuid,
    environment: &str,
    url: Option<&str>,
    error: Option<&str>,
    failure: Option<&PublishFailure>,
) {
    let event_kind = if error.is_none() && failure.is_none() {
        "publish.succeeded"
    } else {
        "publish.failed"
    };
    crate::project_events::changed(project_id, event_kind);
    let locale = project_locale(pool, project_id).await;
    if event_kind == "publish.failed" {
        if failure.is_some() {
            crate::project_events::changed(project_id, "publish.failure");
        }
        let why = error
            .or_else(|| failure.map(|f| f.message.as_str()))
            .unwrap_or("publish failed");
        let text = failure_chat_text(locale, environment, why, failure);
        let line = publish_event(environment, false, failure.map(|f| f.step.as_str()), None);
        post_to_project_chat(pool, project_id, &text, vec![locale.t("deploy.suggest_fix")], Some(line)).await;
        notify_admins(pool, project_id, "publish_failed", why).await;
    } else if let Some(url) = url {
        let short = url.trim_start_matches("https://").trim_start_matches("http://");
        let line = publish_event(environment, true, Some(short), Some(url));
        post_to_project_chat(
            pool,
            project_id,
            &locale.tf("deploy.chat_published", &[("env", environment), ("url", url)]),
            Vec::new(),
            Some(line),
        )
        .await;
        notify_admins(pool, project_id, "published", url).await;
    }
}

/// Whether the admins already heard about this kind of event in the last half hour.
async fn alerted_recently(pool: &PgPool, project_id: Uuid, kind: &str, this_event: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM shipyard_events WHERE project_id = $1 AND type = $2 AND id <> $3 \
         AND received_at > now() - interval '30 minutes')",
    )
    .bind(project_id)
    .bind(kind)
    .bind(this_event)
    .fetch_one(pool)
    .await
}

/// The project's admins: whoever started it, and everyone made an admin on it.
pub async fn project_admins(pool: &PgPool, project_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT user_id FROM projects WHERE id = $1 \
         UNION SELECT user_id FROM project_members WHERE project_id = $1 AND role = 'admin'",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

/// Tells each of the project's admins, in their language, by notification, push and email.
pub(crate) async fn notify_admins(pool: &PgPool, project_id: Uuid, what: &str, detail: &str) {
    let name: String = sqlx::query_scalar("SELECT name FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_one(pool)
        .await
        .unwrap_or_default();
    let admins = project_admins(pool, project_id).await.unwrap_or_default();
    for user_id in admins {
        let locale = person_locale(pool, user_id).await;
        let (title_key, body_key) = match what {
            "published" => ("deploy.published_title", "deploy.published_body"),
            "publish_failed" => ("deploy.publish_failed_title", "deploy.publish_failed_body"),
            "backend_failed" => ("deploy.publish_failed_title", "deploy.backend_failed_body"),
            "backend_setup_failed" => ("deploy.backend_setup_failed_title", "deploy.backend_setup_failed_body"),
            "secrets_left_behind" => ("deploy.secrets_left_behind_title", "deploy.secrets_left_behind_body"),
            "crashed" => ("deploy.crashed_title", "deploy.crashed_body"),
            "error_rate_alert" => ("deploy.error_rate_title", "deploy.error_rate_body"),
            "publish_requested" => ("deploy.request_title", "deploy.request_body"),
            _ => ("deploy.resource_title", "deploy.resource_body"),
        };
        let title = locale.tf(title_key, &[("name", &name)]);
        let body = locale.tf(body_key, &[("detail", detail)]);
        let notice = Notice { kind: Kind::Deploy, title, body, link: Some(format!("/projects/{project_id}/app?sheet=deploy")) };
        if let Err(e) = notifications::send_as(pool, user_id, notice, deploy_category(what)).await {
            tracing::warn!(error = %e, "couldn't send a deploy notification");
        }
    }
}

/// The notification type (Settings › Notifications) of a deploy event: a deploy that went live
/// and health alerts are quieter (no email by default) than failures and publish requests.
pub(crate) fn deploy_category(what: &str) -> crate::notification_settings::Category {
    use crate::notification_settings::Category;
    match what {
        "published" => Category::DeployReady,
        "publish_requested" => Category::PublishRequests,
        "publish_failed" | "backend_failed" | "backend_setup_failed" | "secrets_left_behind" | "crashed" => Category::DeployFailures,
        _ => Category::AppHealth,
    }
}

pub(crate) async fn person_locale(pool: &PgPool, user_id: Uuid) -> nomi_i18n::Locale {
    let language: Option<String> = sqlx::query_scalar("SELECT language FROM user_preferences WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    nomi_i18n::Locale::from_code_or_default(language.as_deref())
}

/// What one catch-up pass found.
#[derive(Debug, Default, serde::Serialize)]
pub struct CatchUp {
    pub orgs: usize,
    /// Events Nomi hadn't seen yet.
    pub new_events: usize,
    /// Organizations Shipyard couldn't be asked about.
    pub errors: Vec<String>,
}

/// Pulls each synced organization's event feed from where Nomi last got to, and records and
/// applies the events no webhook delivered. Safe to run any time: events are deduplicated.
pub async fn catch_up(pool: &PgPool, client: &Shipyard<'_>) -> Result<CatchUp, sqlx::Error> {
    let orgs: Vec<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT o.id, c.after_id FROM organizations o LEFT JOIN shipyard_event_cursors c ON c.org_id = o.id \
         WHERE o.shipyard_synced_at IS NOT NULL",
    )
    .fetch_all(pool)
    .await?;
    let mut result = CatchUp { orgs: orgs.len(), ..Default::default() };
    for (org_id, mut after) in orgs {
        // A few pages per pass; the next pass continues from the cursor.
        for _ in 0..5 {
            let page = match client.org_events(&org_id.to_string(), after.as_deref(), 200).await {
                Ok(page) => page,
                Err(ShipyardError::NotFound(_)) => break,
                Err(e) => {
                    result.errors.push(format!("{org_id}: {e}"));
                    break;
                }
            };
            let events = page.get("events").and_then(Value::as_array).cloned().unwrap_or_default();
            for raw in &events {
                let Ok(event) = serde_json::from_value::<Event>(raw.clone()) else { continue };
                let existed: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM shipyard_events WHERE id = $1)")
                    .bind(&event.id)
                    .fetch_one(pool)
                    .await?;
                if existed {
                    continue;
                }
                result.new_events += 1;
                // Old events are only recorded: a first catch-up shouldn't send stale alerts.
                let recent = event.created_at > chrono::Utc::now() - chrono::Duration::hours(1);
                if let Some(project_id) = store_event(pool, &event).await?.filter(|_| recent) {
                    if let Err(e) = apply_event(pool, Some(client), project_id, &event).await {
                        tracing::warn!(error = %e, event = %event.id, "failed to apply a caught-up Shipyard event");
                    }
                }
            }
            let next = page.get("next_after").and_then(Value::as_str).map(str::to_string);
            if next.is_some() && next != after {
                sqlx::query(
                    "INSERT INTO shipyard_event_cursors (org_id, after_id) VALUES ($1, $2) \
                     ON CONFLICT (org_id) DO UPDATE SET after_id = $2, updated_at = now()",
                )
                .bind(org_id)
                .bind(&next)
                .execute(pool)
                .await?;
                after = next;
            }
            if events.len() < 200 {
                break;
            }
        }
    }
    Ok(result)
}

/// Every ten minutes, [`catch_up`] — in case a webhook delivery never arrived.
pub async fn catch_up_loop(pool: PgPool, http: reqwest::Client, config: ShipyardConfig) {
    let client = Shipyard::new(&http, &config);
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(600));
    loop {
        tick.tick().await;
        match catch_up(&pool, &client).await {
            Ok(done) if done.new_events > 0 => tracing::info!(events = done.new_events, "caught up on Shipyard events"),
            Ok(_) => {}
            Err(e) => tracing::warn!(error = %e, "Shipyard catch-up failed"),
        }
    }
}

/// Creates or updates the organization on Shipyard with both its name and its owner's current
/// plan quota. Returns `Ok(false)` when the organization does not exist (or was deleted).
pub async fn sync_org(pool: &PgPool, client: &Shipyard<'_>, org_id: Uuid) -> Result<bool, EnsureError> {
    let name: Option<String> = sqlx::query_scalar("SELECT name FROM organizations WHERE id = $1 AND deleted_at IS NULL")
        .bind(org_id)
        .fetch_optional(pool)
        .await?;
    let Some(name) = name else { return Ok(false) };
    let quota = org_quota_patch(pool, org_id).await?;
    client.put_org_with_quota(&org_id.to_string(), &name, Some(&quota)).await?;
    sqlx::query("UPDATE organizations SET shipyard_synced_at = now() WHERE id = $1").bind(org_id).execute(pool).await?;
    Ok(true)
}

/// Keeps the organization's name and quota on Shipyard in step with Nomi, when it's there.
pub async fn sync_org_name(pool: &PgPool, client: &Shipyard<'_>, org_id: Uuid) -> Result<bool, EnsureError> {
    let row: Option<(String, Option<chrono::DateTime<chrono::Utc>>)> =
        sqlx::query_as("SELECT name, shipyard_synced_at FROM organizations WHERE id = $1").bind(org_id).fetch_optional(pool).await?;
    let Some((name, Some(_))) = row else { return Ok(false) };
    let quota = org_quota_patch(pool, org_id).await?;
    client.put_org_with_quota(&org_id.to_string(), &name, Some(&quota)).await?;
    sqlx::query("UPDATE organizations SET shipyard_synced_at = now() WHERE id = $1").bind(org_id).execute(pool).await?;
    Ok(true)
}

/// Syncs the Shipyard quota for every active organization owned by `user_id` (for plan upgrades,
/// downgrades, and new signups). Already-synced orgs use `PUT /orgs/:org/quota`; orgs not yet on
/// Shipyard are provisioned with their display name and quota via `PUT /orgs/:org`.
pub async fn sync_user_orgs_quota(pool: &PgPool, client: &Shipyard<'_>, user_id: Uuid) {
    let entitlements = match nomi_usage::entitlements::for_user(pool, user_id).await {
        Ok(e) => e,
        Err(e) => {
            tracing::warn!(error = %e, %user_id, "couldn't load entitlements to sync Shipyard org quotas");
            return;
        }
    };
    let quota = quota_patch_from_entitlements(&entitlements);
    let orgs: Vec<(Uuid, String, Option<chrono::DateTime<chrono::Utc>>)> = match sqlx::query_as(
        "SELECT o.id, o.name, o.shipyard_synced_at \
         FROM organizations o \
         JOIN memberships m ON m.org_id = o.id \
         WHERE m.user_id = $1 AND m.role = 'owner' AND m.status = 'active' AND o.deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    {
        Ok(orgs) => orgs,
        Err(e) => {
            tracing::warn!(error = %e, %user_id, "couldn't list user's organizations for Shipyard quota sync");
            return;
        }
    };
    for (org_id, name, synced_at) in orgs {
        let key = org_id.to_string();
        if synced_at.is_some() {
            if let Err(e) = client.put_org_quota(&key, &quota).await {
                tracing::warn!(error = ?e, %org_id, %user_id, "couldn't sync organization quota to Shipyard");
            }
        } else {
            match client.put_org_with_quota(&key, &name, Some(&quota)).await {
                Ok(_) => {
                    if let Err(e) = sqlx::query("UPDATE organizations SET shipyard_synced_at = now() WHERE id = $1").bind(org_id).execute(pool).await {
                        tracing::warn!(error = %e, %org_id, "couldn't note organization synced to Shipyard");
                    }
                }
                Err(e) => {
                    tracing::warn!(error = ?e, %org_id, %user_id, "couldn't provision organization with quota on Shipyard");
                }
            }
        }
    }
}

/// Syncs Shipyard quotas for all already-synced organizations whose owner is currently on `plan_id`
/// (called when an admin updates a plan's limits).
pub async fn sync_plan_orgs_quota(pool: &PgPool, client: &Shipyard<'_>, plan_id: Uuid) {
    let plan = match nomi_usage::plans::get_plan(pool, plan_id).await {
        Ok(Some(plan)) => plan,
        Ok(None) => return,
        Err(e) => {
            tracing::warn!(error = %e, %plan_id, "couldn't load plan for Shipyard quota sync");
            return;
        }
    };
    let quota = quota_patch_from_entitlements(&nomi_usage::entitlements::Entitlements::from_plan(&plan));
    let org_ids: Vec<Uuid> = match if plan.is_default {
        sqlx::query_scalar(
            "SELECT DISTINCT o.id \
             FROM organizations o \
             JOIN memberships m ON m.org_id = o.id AND m.role = 'owner' AND m.status = 'active' \
             LEFT JOIN user_subscriptions s ON s.user_id = m.user_id \
             WHERE o.shipyard_synced_at IS NOT NULL AND o.deleted_at IS NULL \
               AND (s.plan_id IS NULL OR s.plan_id = $1)",
        )
        .bind(plan_id)
        .fetch_all(pool)
        .await
    } else {
        sqlx::query_scalar(
            "SELECT DISTINCT o.id \
             FROM organizations o \
             JOIN memberships m ON m.org_id = o.id AND m.role = 'owner' AND m.status = 'active' \
             JOIN user_subscriptions s ON s.user_id = m.user_id \
             WHERE o.shipyard_synced_at IS NOT NULL AND o.deleted_at IS NULL \
               AND s.plan_id = $1",
        )
        .bind(plan_id)
        .fetch_all(pool)
        .await
    } {
        Ok(ids) => ids,
        Err(e) => {
            tracing::warn!(error = %e, %plan_id, "couldn't list organizations on plan for Shipyard quota sync");
            return;
        }
    };
    for org_id in org_ids {
        if let Err(e) = client.put_org_quota(&org_id.to_string(), &quota).await {
            tracing::warn!(error = ?e, %org_id, %plan_id, "couldn't sync plan quota change to Shipyard");
        }
    }
}

/// Spawns a best-effort background task to create/update `org_id` (name + quota) on Shipyard.
pub fn spawn_sync_org(pool: PgPool, http: reqwest::Client, config: Option<ShipyardConfig>, org_id: Uuid) {
    let Some(config) = config else { return };
    tokio::spawn(async move {
        let client = Shipyard::new(&http, &config);
        if let Err(e) = sync_org(&pool, &client, org_id).await {
            tracing::warn!(error = ?e, %org_id, "couldn't sync organization to Shipyard");
        }
    });
}

/// Spawns a best-effort background task to sync Shipyard quotas for all orgs owned by `user_id`.
pub fn spawn_sync_user_orgs_quota(pool: PgPool, http: reqwest::Client, config: Option<ShipyardConfig>, user_id: Uuid) {
    let Some(config) = config else { return };
    tokio::spawn(async move {
        let client = Shipyard::new(&http, &config);
        sync_user_orgs_quota(&pool, &client, user_id).await;
    });
}

/// Spawns a best-effort background task to sync Shipyard quotas for synced orgs on `plan_id`.
pub fn spawn_sync_plan_orgs_quota(pool: PgPool, http: reqwest::Client, config: Option<ShipyardConfig>, plan_id: Uuid) {
    let Some(config) = config else { return };
    tokio::spawn(async move {
        let client = Shipyard::new(&http, &config);
        sync_plan_orgs_quota(&pool, &client, plan_id).await;
    });
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_publish_is_one_logged_line_in_the_chat() {
        let ok = super::publish_event("production", true, Some("shop.example.app"), Some("https://shop.example.app"));
        assert_eq!((ok["url"].as_str(), ok["environment"].as_str()), (Some("https://shop.example.app"), Some("production")));
        assert_eq!(ok["kind"], "project_event");
        assert_eq!(ok["text"], "production · published · shop.example.app");
        let failed = super::publish_event("dev", false, None, None);
        assert!(failed.get("url").is_none());
        assert_eq!((failed["ok"].as_bool(), failed["text"].as_str()), (Some(false), Some("dev · failed")));
    }


    #[test]
    fn a_failed_publish_reads_as_where_it_broke_and_the_log() {
        let failure = PublishFailure {
            service: "web".into(),
            deployment_id: "d1".into(),
            step: "build_image".into(),
            phase: "build".into(),
            message: "npm run build exited with code 1".into(),
            tail: vec!["src/routes/+page.svelte:12:5 'x' is not defined".into()],
            runtime_logs: vec![],
        };
        let text = failure_chat_text(nomi_i18n::Locale::En, "production", "web failed", Some(&failure));
        assert!(text.starts_with("Publishing to production failed while building (`build_image`): npm run build exited with code 1"), "{text}");
        assert!(text.contains("```\nsrc/routes/+page.svelte:12:5 'x' is not defined\n```"), "{text}");
        assert!(text.ends_with("The version that was live keeps running."), "{text}");
        assert_eq!(
            failure_chat_text(nomi_i18n::Locale::En, "staging", "missing secret STRIPE_KEY", None),
            "Publishing to staging failed: missing secret STRIPE_KEY"
        );
        for (step, phase) in [("cloud_run_identity", "setting up access"), ("cloud_run_secrets", "connecting your secrets"), ("image", "packing the app"), ("migrations", "updating the database"), ("cloud_run_deploy", "starting the app"), ("cloud_run_check", "checking that it opens"), ("preparing", "preparing the database")] {
            let failure = PublishFailure { step: step.into(), phase: "deploy".into(), message: "no room".into(), ..failure.clone() };
            let text = failure_chat_text(nomi_i18n::Locale::En, "production", "no room", Some(&failure));
            assert!(text.starts_with(&format!("Publishing to production failed while {phase}: no room")), "{text}");
            assert!(!text.contains(&format!("`{step}`")), "{text}");
        }
    }
    use super::*;

    #[test]
    fn deploy_events_fall_into_their_notification_types() {
        use crate::notification_settings::Category;
        assert_eq!(deploy_category("published"), Category::DeployReady);
        assert_eq!(deploy_category("crashed"), Category::DeployFailures);
        assert_eq!(deploy_category("backend_setup_failed"), Category::DeployFailures);
        assert_eq!(deploy_category("publish_requested"), Category::PublishRequests);
        assert_eq!(deploy_category("error_rate_alert"), Category::AppHealth);
        assert_eq!(deploy_category("resource_alert"), Category::AppHealth);
    }
    use serde_json::json;

    #[test]
    fn nomis_endpoint_is_the_registered_one_else_one_at_its_hook_path() {
        let endpoints = json!([
            { "id": "a", "url": "https://ops.example/events" },
            { "id": "b", "url": "https://nomi.example/hooks/shipyard" },
            { "id": "c", "url": "https://nomi.example/api/hooks/shipyard/" },
        ]);
        assert_eq!(own_endpoint(&endpoints, Some("a")).unwrap()["id"], "a");
        assert_eq!(own_endpoint(&endpoints, Some("gone")).unwrap()["id"], "b");
        assert_eq!(own_endpoint(&endpoints, None).unwrap()["id"], "b");
        assert!(own_endpoint(&json!([{ "id": "a", "url": "https://ops.example/hooks/shipyard-x" }]), None).is_none());
        assert!(own_endpoint(&json!([]), None).is_none());
    }

    #[test]
    fn shipyard_limit_translates_unlimited_and_clamps_zero() {
        assert_eq!(shipyard_limit(None), -1);
        assert_eq!(shipyard_limit(Some(0)), 1);
        assert_eq!(shipyard_limit(Some(-5)), 1);
        assert_eq!(shipyard_limit(Some(12)), 12);
    }

    #[test]
    fn quota_patch_from_entitlements_maps_all_org_limits() {
        let entitlements = nomi_usage::entitlements::Entitlements {
            max_projects: None,
            max_orgs: Some(5),
            max_org_members: Some(0),
            max_custom_crew: None,
            max_storage_mb: None,
            custom_domain: true,
            sandbox_size: None,
            all_models: true,
            model_ids: vec![],
            chat_model_id: None,
            plan_name: "Pro".into(),
        };
        assert_eq!(
            quota_patch_from_entitlements(&entitlements),
            OrgQuotaPatch { max_projects: Some(-1), max_members: Some(1), max_orgs: Some(5) }
        );
    }
}

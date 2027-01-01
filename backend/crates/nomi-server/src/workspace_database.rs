//! The development database a project's workspace works on. Each app that talks to Postgres itself
//! gets a database and a login of its own on the shared server set in Admin; nobody else's login
//! opens it, and its login has no say over the server. The address goes to the app's dev server
//! only: not to the browser, not to Koda, and it's taken out of whatever the app prints.
//!
//! A whole database rather than a schema: Drizzle's migrations name `"public"` in foreign keys, so
//! only a database of its own runs the very same files production will.

use std::time::Duration;

use nomi_settings::crypto;
use nomi_shipyard::manifest::{detect_database, Database};
use nomi_storage::ProjectStore;
use rand::RngCore;
use reqwest::Url;
use sha2::{Digest, Sha256};
use sqlx::postgres::PgConnection;
use sqlx::{Connection, Executor, PgPool};
use uuid::Uuid;

use crate::app_database::{answering, checked, connect, shared_server};

const PREFIX: &str = "nomi_dev_";
const SETUP_TIMEOUT: Duration = Duration::from_secs(60);
/// Several people may have one app open; one app can't take every seat on the server.
const MOST_CONNECTIONS: u32 = 10;
/// For whom `make` makes a database, so its errors name the right server.
pub(crate) struct MadeFor {
    pub server: &'static str,
    pub most_connections: u32,
}

const DEVELOPMENT: MadeFor = MadeFor { server: "the shared development server", most_connections: MOST_CONNECTIONS };
const DROPS_PER_PASS: i64 = 20;
const HIDDEN: &str = "[hidden]";

pub struct DevelopmentDatabase {
    url: String,
}

impl std::fmt::Debug for DevelopmentDatabase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DevelopmentDatabase([redacted])")
    }
}

impl DevelopmentDatabase {
    pub fn url(&self) -> &str {
        &self.url
    }

    /// `text` without the address or its password.
    pub fn scrub(&self, text: &str) -> String {
        let password = Url::parse(&self.url).ok().and_then(|url| url.password().map(str::to_string));
        let text = text.replace(&self.url, HIDDEN);
        match password.filter(|p| !p.is_empty()) {
            Some(password) => text.replace(&password, HIDDEN),
            None => text,
        }
    }
}

/// Whether `url` leads to a workspace's database, which can never be an app's production one.
pub(crate) fn is_workspaces(url: &Url) -> bool {
    url.path().trim_start_matches('/').starts_with(PREFIX)
}

/// The database's name. Everyone on the server can list names, so it doesn't tell the project.
fn name_for(project_id: Uuid) -> String {
    format!("{PREFIX}{}", &hex::encode(Sha256::digest(project_id.as_bytes()))[..24])
}

fn server_of(url: &Url) -> String {
    format!("{}:{}", url.host_str().unwrap_or_default().to_lowercase(), url.port().unwrap_or(5432))
}

pub(crate) fn own_address(shared: &Url, name: &str, password: &str) -> Option<String> {
    let mut url = shared.clone();
    url.set_username(name).ok()?;
    url.set_password(Some(password)).ok()?;
    url.set_path(name);
    Some(url.to_string())
}

async fn talks_to_postgres(pool: &PgPool, storage: &ProjectStore, project_id: Uuid) -> Result<bool, String> {
    let itself: Option<bool> = sqlx::query_scalar("SELECT backend <> 'relay' AND stack <> 'static' FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_optional(pool)
        .await
        .map_err(|_| "the project couldn't be looked up".to_string())?;
    if itself != Some(true) {
        return Ok(false);
    }
    let mut files = Vec::new();
    for path in ["drizzle.config.ts", "drizzle.config.js", "package.json"] {
        let found = storage.get_bytes(&nomi_agent_coding::project_file_key(project_id, path)).await;
        if let Some(bytes) = found.map_err(|_| "the project's files couldn't be read".to_string())? {
            files.push((path.to_string(), bytes));
        }
    }
    Ok(detect_database(&files) == Database::Postgres)
}

struct Shared {
    pooler: Option<Url>,
    direct: Url,
}

async fn shared(pool: &PgPool, settings_key: &[u8; 32]) -> Result<Option<Shared>, String> {
    let section = shared_server(pool, settings_key).await.map_err(|_| "the shared development server couldn't be looked up".to_string())?;
    let address = |field: &str| section.get(field).and_then(|raw| checked(&raw));
    Ok(address("dev_direct_url").map(|direct| Shared { pooler: address("dev_transaction_pooler_url"), direct }))
}

struct Kept {
    server: String,
    url: String,
    ready: bool,
}

async fn kept(pool: &PgPool, settings_key: &[u8; 32], project_id: Uuid) -> Result<Option<Kept>, String> {
    let row: Option<(String, Vec<u8>, bool)> =
        sqlx::query_as("SELECT server, url_encrypted, ready_at IS NOT NULL FROM workspace_databases WHERE project_id = $1")
            .bind(project_id)
            .fetch_optional(pool)
            .await
            .map_err(|_| "the development database couldn't be looked up".to_string())?;
    // One that can't be opened any more is set up again with a new password.
    Ok(row.and_then(|(server, sealed, ready)| Some(Kept { server, url: crypto::decrypt(settings_key, &sealed).ok()?, ready })))
}

/// The database the project already has, without asking the shared server.
pub async fn current(pool: &PgPool, settings_key: &[u8; 32], project_id: Uuid) -> Result<Option<DevelopmentDatabase>, String> {
    Ok(kept(pool, settings_key, project_id).await?.map(|kept| DevelopmentDatabase { url: kept.url }))
}

/// The project's development database, made the first time. `None` for an app that doesn't talk to
/// Postgres itself, and while no shared server is set. Safe to repeat and to call at the same time.
pub async fn assign(
    pool: &PgPool,
    storage: &ProjectStore,
    settings_key: &[u8; 32],
    project_id: Uuid,
) -> Result<Option<DevelopmentDatabase>, String> {
    let Some(shared) = shared(pool, settings_key).await? else { return Ok(None) };
    if !talks_to_postgres(pool, storage, project_id).await? {
        return Ok(None);
    }
    let unsaved = |_: sqlx::Error| "the development database couldn't be saved".to_string();
    let mut turn = pool.begin().await.map_err(unsaved)?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('workspace_database:' || $1, 0))")
        .bind(project_id.to_string())
        .execute(&mut *turn)
        .await
        .map_err(unsaved)?;
    let server = server_of(&shared.direct);
    if let Some(kept) = kept(pool, settings_key, project_id).await?.filter(|kept| kept.ready && kept.server == server) {
        return Ok(Some(DevelopmentDatabase { url: kept.url }));
    }

    let name = name_for(project_id);
    let mut secret = [0u8; 24];
    rand::rngs::OsRng.fill_bytes(&mut secret);
    let password = hex::encode(secret);
    let unusable = || "the shared development server's address can't be used".to_string();
    let direct = own_address(&shared.direct, &name, &password).ok_or_else(unusable)?;
    // Written down before anything is made there, so a crash can't leave one nobody drops.
    sqlx::query(
        "INSERT INTO workspace_databases (project_id, name, server, url_encrypted) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (project_id) DO UPDATE SET name = $2, server = $3, url_encrypted = $4, ready_at = NULL",
    )
    .bind(project_id)
    .bind(&name)
    .bind(&server)
    .bind(crypto::encrypt(settings_key, &direct))
    .execute(pool)
    .await
    .map_err(unsaved)?;

    tokio::time::timeout(SETUP_TIMEOUT, make(shared.direct.as_str(), &name, &password, &DEVELOPMENT))
        .await
        .map_err(|_| "the shared development server took too long".to_string())??;
    let pooled = shared.pooler.as_ref().and_then(|pooler| own_address(pooler, &name, &password));
    let mut url = None;
    // Some poolers only know the logins and databases in their own list.
    for address in [pooled, Some(direct)].into_iter().flatten() {
        if answering(&address).await.as_deref() == Some(name.as_str()) {
            url = Some(address);
            break;
        }
    }
    let url = url.ok_or_else(|| "the new development database didn't accept its own login".to_string())?;
    sqlx::query("UPDATE workspace_databases SET url_encrypted = $2, ready_at = now() WHERE project_id = $1")
        .bind(project_id)
        .bind(crypto::encrypt(settings_key, &url))
        .execute(pool)
        .await
        .map_err(unsaved)?;
    turn.commit().await.map_err(unsaved)?;
    tracing::info!(%project_id, database = %name, event = "database.provisioned", "workspace: development database ready");
    crate::project_events::changed(project_id, "database.provisioned");
    Ok(Some(DevelopmentDatabase { url }))
}

/// The login and the database, each only if it isn't there yet. `name` and `password` are hex and
/// a fixed prefix, so they can stand in the statements, which take no parameters.
pub(crate) async fn make(admin_url: &str, name: &str, password: &str, place: &MadeFor) -> Result<(), String> {
    let MadeFor { server, most_connections } = *place;
    let mut admin = connect(admin_url).await.ok_or_else(|| format!("{server} didn't answer"))?;
    let refused = |step: &'static str| {
        move |e: sqlx::Error| {
            let code = e.as_database_error().and_then(|said| said.code().map(|c| c.to_string()));
            tracing::warn!(step, code = code.as_deref().unwrap_or("none"), "workspace: {server} refused");
            format!("{server} refused to {step}")
        }
    };
    let has_login = exists(&mut admin, "pg_roles", "rolname", name).await.map_err(refused("list its logins"))?;
    let login = if has_login {
        format!("ALTER ROLE \"{name}\" LOGIN PASSWORD '{password}'")
    } else {
        format!("CREATE ROLE \"{name}\" LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE CONNECTION LIMIT {most_connections} PASSWORD '{password}'")
    };
    admin.execute(login.as_str()).await.map_err(refused("make a login"))?;
    // An administrator who isn't a superuser has to belong to a login to make things for it.
    admin.execute(format!("GRANT \"{name}\" TO CURRENT_USER").as_str()).await.map_err(refused("make a login"))?;
    if !exists(&mut admin, "pg_database", "datname", name).await.map_err(refused("list its databases"))? {
        admin.execute(format!("CREATE DATABASE \"{name}\" OWNER \"{name}\"").as_str()).await.map_err(refused("make a database"))?;
    }
    admin.execute(format!("REVOKE ALL ON DATABASE \"{name}\" FROM PUBLIC").as_str()).await.map_err(refused("close a database to others"))?;
    let _ = admin.close().await;
    Ok(())
}

async fn exists(admin: &mut PgConnection, table: &str, column: &str, name: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(&format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE {column} = $1)")).bind(name).fetch_one(admin).await
}

/// Drops the databases and logins of projects that are gone, and returns how many. One on another
/// server than the one set now stays listed.
pub async fn drop_orphans(pool: &PgPool, settings_key: &[u8; 32]) -> Result<usize, sqlx::Error> {
    let Ok(Some(shared)) = shared(pool, settings_key).await else { return Ok(0) };
    let gone: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT w.project_id, w.name FROM workspace_databases w \
         WHERE w.server = $1 AND NOT EXISTS (SELECT 1 FROM projects p WHERE p.id = w.project_id) ORDER BY w.created_at LIMIT $2",
    )
    .bind(server_of(&shared.direct))
    .bind(DROPS_PER_PASS)
    .fetch_all(pool)
    .await?;
    if gone.is_empty() {
        return Ok(0);
    }
    let Some(mut admin) = connect(shared.direct.as_str()).await else {
        tracing::warn!(waiting = gone.len(), "workspace: the shared development server didn't answer, so deleted projects' databases are still there");
        return Ok(0);
    };
    let mut dropped = 0;
    for (project_id, name) in gone.into_iter().filter(|(_, name)| name.starts_with(PREFIX)) {
        let work = async {
            admin.execute(format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)").as_str()).await?;
            admin.execute(format!("DROP ROLE IF EXISTS \"{name}\"").as_str()).await
        };
        if let Err(e) = work.await {
            tracing::warn!(%project_id, database = %name, error = %e, "workspace: a deleted project's development database is still there");
            continue;
        }
        sqlx::query("DELETE FROM workspace_databases WHERE project_id = $1").bind(project_id).execute(pool).await?;
        tracing::info!(%project_id, database = %name, event = "database.dropped", "workspace: a deleted project's development database is gone");
        dropped += 1;
    }
    let _ = admin.close().await;
    Ok(dropped)
}

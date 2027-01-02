//! The production database of a published app. An operator makes it by hand at the provider and
//! registers its two addresses here: the pooler's for the running app, the direct one for
//! migrations. Both carry the login, so they're kept encrypted and only the server reads them.

use std::collections::BTreeSet;
use std::str::FromStr;
use std::time::Duration;

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use nomi_settings::config;
use nomi_settings::crypto;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgConnection};
use sqlx::{ConnectOptions, Connection, Executor, PgPool, Row};
use uuid::Uuid;

use crate::routes::deploy::{internal, ApiError};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const MIGRATE_TIMEOUT: Duration = Duration::from_secs(10 * 60);
const MAX_RESOURCE: usize = 120;
const JOURNAL: &str = "drizzle/meta/_journal.json";
const STATEMENT_BREAK: &str = "--> statement-breakpoint";
/// Any number, the same for every Nomi: two publishes of one app take turns by it.
const MIGRATION_LOCK: i64 = 6_045_772_013;

const COLUMNS: &str = "SELECT d.project_id, p.name AS project_name, d.environment, d.resource, d.created_at, d.checked_at \
     FROM project_databases d JOIN projects p ON p.id = d.project_id";

/// A registered database as operators see it: never its address.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct AppDatabase {
    pub project_id: Uuid,
    pub project_name: String,
    pub environment: String,
    pub resource: String,
    pub created_at: DateTime<Utc>,
    pub checked_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct Registration {
    pub resource: String,
    pub pooler_url: String,
    pub direct_url: String,
}

/// Where an app's database answers.
pub struct AppConnection {
    pub pooler_url: String,
    pub direct_url: String,
}

impl std::fmt::Debug for AppConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AppConnection([redacted])")
    }
}

fn unprocessable(why: &str) -> ApiError {
    (StatusCode::UNPROCESSABLE_ENTITY, why.to_string())
}

/// `raw` when it's a PostgreSQL address with a server, a login and one database.
pub(crate) fn checked(raw: &str) -> Option<Url> {
    let url = Url::parse(raw.trim()).ok()?;
    let database = url.path().trim_start_matches('/');
    let whole = matches!(url.scheme(), "postgres" | "postgresql")
        && url.host_str().is_some_and(|host| !host.is_empty())
        && !url.username().is_empty()
        && !database.is_empty()
        && !database.contains('/');
    whole.then_some(url)
}

/// Which database an address leads to, whoever signs in there.
fn fingerprint(url: &Url) -> String {
    let host = url.host_str().unwrap_or_default().to_lowercase();
    let place = format!("{host}:{}/{}", url.port().unwrap_or(5432), url.path().trim_start_matches('/'));
    hex::encode(Sha256::digest(place.as_bytes()))
}

/// Its statements aren't logged: some set a password.
pub(crate) async fn connect(url: &str) -> Option<PgConnection> {
    let options = PgConnectOptions::from_str(url).ok()?.disable_statement_logging();
    tokio::time::timeout(CONNECT_TIMEOUT, PgConnection::connect_with(&options)).await.ok()?.ok()
}

/// The name of the database that answers at `url`. Asked without a prepared statement, which a
/// transaction pooler can't keep.
pub(crate) async fn answering(url: &str) -> Option<String> {
    let mut connection = connect(url).await?;
    let row = tokio::time::timeout(CONNECT_TIMEOUT, connection.fetch_one("SELECT current_database()::text")).await.ok()?.ok()?;
    let _ = connection.close().await;
    row.try_get(0).ok()
}

/// The shared servers, development's and production's, as Admin (or the environment) has it.
pub(crate) async fn shared_server(pool: &PgPool, settings_key: &[u8; 32]) -> Result<config::Section, sqlx::Error> {
    Ok(config::load(pool, Some(settings_key), &config::SUMOPOD).await?.with_env(|name| std::env::var(name).ok()))
}

pub async fn register(
    pool: &PgPool,
    settings_key: &[u8; 32],
    project_id: Uuid,
    environment: &str,
    wanted: &Registration,
    operator: Uuid,
) -> Result<AppDatabase, ApiError> {
    crate::routes::deploy::valid_env(environment)?;
    let resource = wanted.resource.trim();
    if resource.is_empty() || resource.chars().count() > MAX_RESOURCE {
        return Err(unprocessable("name the database, in up to 120 characters"));
    }
    let shape = "both addresses have to look like postgres://user:password@host:port/database";
    let pooler = checked(&wanted.pooler_url).ok_or_else(|| unprocessable(shape))?;
    let direct = checked(&wanted.direct_url).ok_or_else(|| unprocessable(shape))?;
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM projects WHERE id = $1)")
        .bind(project_id)
        .fetch_one(pool)
        .await
        .map_err(internal("failed to look up the project"))?;
    if !exists {
        return Err((StatusCode::NOT_FOUND, "project not found".to_string()));
    }
    let shared = shared_server(pool, settings_key).await.map_err(|e| {
        tracing::error!(error = %e, "couldn't read the shared development database");
        (StatusCode::INTERNAL_SERVER_ERROR, "couldn't read the configuration".to_string())
    })?;
    let shared: Vec<String> = ["dev_transaction_pooler_url", "dev_direct_url", "prod_transaction_pooler_url", "prod_direct_url"]
        .iter()
        .filter_map(|field| Some(fingerprint(&checked(&shared.get(field)?)?)))
        .collect();
    let fingerprints = [fingerprint(&direct), fingerprint(&pooler)];
    let workspaces = [&pooler, &direct].into_iter().any(crate::workspace_database::is_workspaces);
    if workspaces || fingerprints.iter().any(|one| shared.contains(one)) {
        return Err((StatusCode::CONFLICT, "that's the shared database itself; each app needs one of its own".to_string()));
    }
    let (by_pooler, by_direct) = tokio::join!(answering(pooler.as_str()), answering(direct.as_str()));
    match (by_pooler, by_direct) {
        (Some(a), Some(b)) if a == b => {}
        (Some(_), Some(_)) => return Err(unprocessable("the two addresses lead to different databases")),
        (None, _) => return Err(unprocessable("the pooler address didn't answer; check it and its password")),
        (_, None) => return Err(unprocessable("the direct address didn't answer; check it and its password")),
    }

    sqlx::query(
        "INSERT INTO project_databases (project_id, environment, resource, pooler_url_encrypted, direct_url_encrypted, fingerprint, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (project_id, environment) DO UPDATE SET resource = $3, pooler_url_encrypted = $4, direct_url_encrypted = $5, \
         fingerprint = $6, created_by = $7, checked_at = now()",
    )
    .bind(project_id)
    .bind(environment)
    .bind(resource)
    .bind(crypto::encrypt(settings_key, wanted.pooler_url.trim()))
    .bind(crypto::encrypt(settings_key, wanted.direct_url.trim()))
    .bind(&fingerprints[0])
    .bind(operator)
    .execute(pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(taken) if taken.is_unique_violation() => {
            (StatusCode::CONFLICT, "another app already uses that database; each app needs one of its own".to_string())
        }
        _ => internal("failed to save the database")(e),
    })?;
    sqlx::query_as(&format!("{COLUMNS} WHERE d.project_id = $1 AND d.environment = $2"))
        .bind(project_id)
        .bind(environment)
        .fetch_one(pool)
        .await
        .map_err(internal("failed to load the database"))
}

/// Keeps a database Nomi made itself for the project.
pub(crate) async fn keep_made(
    pool: &PgPool,
    settings_key: &[u8; 32],
    project_id: Uuid,
    environment: &str,
    resource: &str,
    at: &crate::google_databases::Addresses,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO project_databases (project_id, environment, resource, pooler_url_encrypted, direct_url_encrypted, fingerprint) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(project_id)
    .bind(environment)
    .bind(resource)
    .bind(crypto::encrypt(settings_key, at.inside.as_str()))
    .bind(crypto::encrypt(settings_key, at.outside.as_str()))
    .bind(fingerprint(&at.outside))
    .execute(pool)
    .await
    .map(|_| ())
}

pub async fn list(pool: &PgPool) -> Result<Vec<AppDatabase>, sqlx::Error> {
    sqlx::query_as(&format!("{COLUMNS} ORDER BY p.name, d.environment")).fetch_all(pool).await
}

/// Forgets the database; what's in it stays at the provider. `false` when there was none.
pub async fn forget(pool: &PgPool, project_id: Uuid, environment: &str) -> Result<bool, sqlx::Error> {
    sqlx::query("DELETE FROM project_databases WHERE project_id = $1 AND environment = $2")
        .bind(project_id)
        .bind(environment)
        .execute(pool)
        .await
        .map(|done| done.rows_affected() > 0)
}

/// The database registered for the project's `environment`, for the server's own use.
pub async fn connection(
    pool: &PgPool,
    settings_key: &[u8; 32],
    project_id: Uuid,
    environment: &str,
) -> Result<Option<AppConnection>, String> {
    let kept: Option<(Vec<u8>, Vec<u8>)> = sqlx::query_as(
        "SELECT pooler_url_encrypted, direct_url_encrypted FROM project_databases WHERE project_id = $1 AND environment = $2",
    )
    .bind(project_id)
    .bind(environment)
    .fetch_optional(pool)
    .await
    .map_err(|_| "the app's database couldn't be looked up".to_string())?;
    let Some((pooler, direct)) = kept else { return Ok(None) };
    let open = |sealed: &[u8]| {
        crypto::decrypt(settings_key, sealed).map_err(|_| "the app's database has to be registered again".to_string())
    };
    Ok(Some(AppConnection { pooler_url: open(&pooler)?, direct_url: open(&direct)? }))
}

#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    #[error("the app's migrations don't add up: {0}")]
    Files(String),
    #[error("the app's database didn't answer")]
    Unreachable,
    #[error("the migrations took too long, so none were kept")]
    TimedOut,
    #[error("{file} failed, so no migration was kept: {why}")]
    Failed { file: String, why: String },
}

#[derive(Deserialize)]
struct Journal {
    entries: Vec<JournalEntry>,
}

#[derive(Deserialize)]
struct JournalEntry {
    when: i64,
    tag: String,
}

struct Migration<'a> {
    file: String,
    when: i64,
    sql: &'a str,
}

fn read_migrations(files: &[(String, Vec<u8>)]) -> Result<Vec<Migration<'_>>, MigrationError> {
    let mut unlisted: BTreeSet<&str> = files
        .iter()
        .map(|(path, _)| path.as_str())
        .filter(|path| path.strip_prefix("drizzle/").is_some_and(|name| name.ends_with(".sql") && !name.contains('/')))
        .collect();
    let Some((_, journal)) = files.iter().find(|(path, _)| path == JOURNAL) else {
        return match unlisted.first() {
            Some(file) => Err(MigrationError::Files(format!("{file} is there, but {JOURNAL} isn't"))),
            None => Ok(Vec::new()),
        };
    };
    let journal: Journal = serde_json::from_slice(journal).map_err(|_| MigrationError::Files(format!("{JOURNAL} can't be read")))?;
    let mut found = Vec::new();
    for entry in journal.entries {
        let file = format!("drizzle/{}.sql", entry.tag);
        unlisted.remove(file.as_str());
        let (_, bytes) = files.iter().find(|(path, _)| *path == file).ok_or_else(|| MigrationError::Files(format!("{file} is missing")))?;
        let sql = std::str::from_utf8(bytes).map_err(|_| MigrationError::Files(format!("{file} isn't text")))?;
        found.push(Migration { file, when: entry.when, sql });
    }
    match unlisted.first() {
        Some(file) => Err(MigrationError::Files(format!("{file} isn't in {JOURNAL}"))),
        None => Ok(found),
    }
}

/// Runs the app's new Drizzle migrations over its direct address, all or none, and returns how
/// many ran. They're recorded the way Drizzle's own migrator does, so an app that also migrates
/// when it starts finds nothing left to do.
pub async fn migrate(direct_url: &str, files: &[(String, Vec<u8>)]) -> Result<usize, MigrationError> {
    let migrations = read_migrations(files)?;
    if migrations.is_empty() {
        return Ok(0);
    }
    let mut connection = connect(direct_url).await.ok_or(MigrationError::Unreachable)?;
    // Dropping the connection halfway makes the database undo what wasn't committed.
    tokio::time::timeout(MIGRATE_TIMEOUT, run(&mut connection, &migrations)).await.unwrap_or(Err(MigrationError::TimedOut))
}

async fn run(connection: &mut PgConnection, migrations: &[Migration<'_>]) -> Result<usize, MigrationError> {
    let failed = |file: &str| {
        let file = file.to_string();
        move |e: sqlx::Error| match e {
            sqlx::Error::Database(said) => MigrationError::Failed { file, why: said.message().to_string() },
            _ => MigrationError::Unreachable,
        }
    };
    let record = failed("Nomi's record of migrations");
    let mut work = connection.begin().await.map_err(|_| MigrationError::Unreachable)?;
    let last: Option<i64> = async {
        work.execute(format!("SELECT pg_advisory_xact_lock({MIGRATION_LOCK})").as_str()).await?;
        work.execute(
            "CREATE SCHEMA IF NOT EXISTS drizzle; \
             CREATE TABLE IF NOT EXISTS drizzle.__drizzle_migrations (id SERIAL PRIMARY KEY, hash text NOT NULL, created_at bigint)",
        )
        .await?;
        sqlx::query_scalar("SELECT max(created_at) FROM drizzle.__drizzle_migrations").fetch_one(&mut *work).await
    }
    .await
    .map_err(record)?;
    let mut ran = 0;
    for migration in migrations.iter().filter(|m| last.map_or(true, |last| last < m.when)) {
        for statement in migration.sql.split(STATEMENT_BREAK).filter(|s| !s.trim().is_empty()) {
            work.execute(statement).await.map_err(failed(&migration.file))?;
        }
        sqlx::query("INSERT INTO drizzle.__drizzle_migrations (hash, created_at) VALUES ($1, $2)")
            .bind(hex::encode(Sha256::digest(migration.sql.as_bytes())))
            .bind(migration.when)
            .execute(&mut *work)
            .await
            .map_err(failed(&migration.file))?;
        ran += 1;
    }
    work.commit().await.map_err(|_| MigrationError::Unreachable)?;
    Ok(ran)
}

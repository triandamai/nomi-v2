//! Opening projects to PostgREST: it logs in as one role (the authenticator) and switches to the
//! project's role per request, so the authenticator is granted each project's roles; it serves
//! the schemas listed in its `pgrst.db_schemas` setting for that database, which Relay keeps
//! equal to the free projects' schemas there.

use relay_core::names::{role, RoleKind};
use sqlx::{Executor, PgConnection, PgPool};
use uuid::Uuid;

use crate::RelayError;

const SETTINGS_SQL: &str = include_str!("postgrest_settings.sql");
/// The longest a single app request may run in the database.
pub const REQUEST_STATEMENT_TIMEOUT: &str = "8s";
/// Serialises rewrites of `pgrst.db_schemas`, so two projects made at once both end up listed.
const SCHEMAS_LOCK: i64 = 0x7265_6c61_7900_0001;
/// A free project's schema: `app_` and its id without dashes.
const FREE_SCHEMA_PATTERN: &str = "^app_[0-9a-f]{32}$";
/// Postgres' "duplicate object", raised when two starts create the role at once.
const DUPLICATE_OBJECT: &str = "42710";
/// What Postgres says when two sessions change the same role at once (roles are shared by the
/// whole cluster, so Relays started together against one cluster can meet here).
const CONCURRENT_ROLE_UPDATE: &str = "tuple concurrently updated";
/// How many times a role change is tried, and how long to wait between tries.
const ROLE_CHANGE_ATTEMPTS: u32 = 10;
const ROLE_CHANGE_RETRY: std::time::Duration = std::time::Duration::from_millis(50);

fn quoted(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

fn literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// The login PostgREST uses next to a standalone Relay (`relay_core::settings::AUTHENTICATOR`),
/// made when missing and given `password` every time, so it matches `RELAY_PGRST_PASSWORD`.
/// NOINHERIT: it only becomes a project's role when a request's token says so.
pub async fn ensure_authenticator(pool: &PgPool, password: &str) -> Result<(), RelayError> {
    let mut attempt = 1;
    loop {
        match make_authenticator(pool, password).await {
            Err(RelayError::Internal(message)) if message.contains(CONCURRENT_ROLE_UPDATE) && attempt < ROLE_CHANGE_ATTEMPTS => {
                attempt += 1;
                tokio::time::sleep(ROLE_CHANGE_RETRY).await;
            }
            result => return result,
        }
    }
}

async fn make_authenticator(pool: &PgPool, password: &str) -> Result<(), RelayError> {
    let name = quoted(relay_core::settings::AUTHENTICATOR);
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = $1)")
        .bind(relay_core::settings::AUTHENTICATOR)
        .fetch_one(pool)
        .await?;
    if !exists {
        if let Err(e) = sqlx::query(&format!("CREATE ROLE {name} LOGIN NOINHERIT")).execute(pool).await {
            let duplicate = e.as_database_error().and_then(|d| d.code()).is_some_and(|code| code == DUPLICATE_OBJECT);
            if !duplicate {
                return Err(e.into());
            }
        }
    }
    sqlx::query(&format!("ALTER ROLE {name} LOGIN NOINHERIT PASSWORD {}", literal(password))).execute(pool).await?;
    let_connect(pool, relay_core::settings::AUTHENTICATOR).await
}

/// Lets `role` sign in to this database, where not everyone may.
pub(crate) async fn let_connect(pool: &PgPool, role: &str) -> Result<(), RelayError> {
    let database: String = sqlx::query_scalar("SELECT current_database()").fetch_one(pool).await?;
    sqlx::query(&format!("GRANT CONNECT ON DATABASE {} TO {}", quoted(&database), quoted(role))).execute(pool).await?;
    Ok(())
}

/// Prevents shared-database project roles from creating objects in `public` (each project lives in
/// its own `app_<id>` schema instead). Safe to run on every start.
pub async fn harden_shared_database(pool: &PgPool) -> Result<(), RelayError> {
    sqlx::query("REVOKE CREATE ON SCHEMA public FROM PUBLIC").execute(pool).await?;
    Ok(())
}

async fn require_role(pool: &PgPool, authenticator: &str) -> Result<(), RelayError> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = $1)").bind(authenticator).fetch_one(pool).await?;
    if exists {
        Ok(())
    } else {
        Err(RelayError::Internal(format!("PostgREST's role {authenticator} doesn't exist in this database's cluster")))
    }
}

/// Lets PostgREST switch to `project`'s roles and limits how long their requests may run.
pub async fn open_project(pool: &PgPool, authenticator: &str, project: Uuid) -> Result<(), RelayError> {
    require_role(pool, authenticator).await?;
    for kind in [RoleKind::Anon, RoleKind::Authenticated, RoleKind::Owner] {
        sqlx::query(&format!("GRANT {} TO {}", quoted(&role(project, kind)), quoted(authenticator))).execute(pool).await?;
    }
    for kind in [RoleKind::Anon, RoleKind::Authenticated] {
        sqlx::query(&format!("ALTER ROLE {} SET statement_timeout = '{REQUEST_STATEMENT_TIMEOUT}'", quoted(&role(project, kind)))).execute(pool).await?;
    }
    Ok(())
}

/// Gives PostgREST `settings` in this database; `None` takes one away. They go on its role, or,
/// where only a superuser may put them there (Cloud SQL has none), in a table its
/// `db-pre-config` function reads.
pub(crate) async fn tell(db: &mut PgConnection, authenticator: &str, settings: &[(&str, Option<&str>)]) -> Result<(), RelayError> {
    let superuser: bool = sqlx::query_scalar("SELECT rolsuper FROM pg_roles WHERE rolname = current_user").fetch_one(&mut *db).await?;
    if superuser {
        let database: String = sqlx::query_scalar("SELECT current_database()").fetch_one(&mut *db).await?;
        let target = format!("ALTER ROLE {} IN DATABASE {}", quoted(authenticator), quoted(&database));
        for (name, value) in settings {
            let change = match value {
                Some(value) => format!("{target} SET {name} = {}", literal(value)),
                None => format!("{target} RESET {name}"),
            };
            sqlx::query(&change).execute(&mut *db).await?;
        }
        return Ok(());
    }
    db.execute(SETTINGS_SQL).await?;
    let reader = quoted(authenticator);
    for grant in [
        format!("GRANT USAGE ON SCHEMA nomi_postgrest TO {reader}"),
        format!("GRANT SELECT ON nomi_postgrest.settings TO {reader}"),
        format!("GRANT EXECUTE ON FUNCTION nomi_postgrest.pre_config() TO {reader}"),
    ] {
        sqlx::query(&grant).execute(&mut *db).await?;
    }
    for (name, value) in settings {
        match value {
            Some(value) => sqlx::query("INSERT INTO nomi_postgrest.settings (name, value) VALUES ($1, $2) ON CONFLICT (name) DO UPDATE SET value = EXCLUDED.value").bind(name).bind(value),
            None => sqlx::query("DELETE FROM nomi_postgrest.settings WHERE name = $1").bind(name),
        }
        .execute(&mut *db)
        .await?;
    }
    Ok(())
}

/// Sets the authenticator's `pgrst.db_schemas` in this database to every free project's schema
/// here, and tells PostgREST to reload.
pub async fn refresh_schemas(pool: &PgPool, authenticator: &str) -> Result<(), RelayError> {
    require_role(pool, authenticator).await?;
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(SCHEMAS_LOCK).execute(&mut *tx).await?;
    let schemas: Vec<String> = sqlx::query_scalar("SELECT nspname::text FROM pg_namespace WHERE nspname ~ $1 ORDER BY nspname")
        .bind(FREE_SCHEMA_PATTERN)
        .fetch_all(&mut *tx)
        .await?;
    let schemas = schemas.join(", ");
    tell(&mut tx, authenticator, &[("pgrst.db_schemas", Some(schemas.as_str()).filter(|s| !s.is_empty()))]).await?;
    sqlx::query("NOTIFY pgrst, 'reload config'").execute(&mut *tx).await?;
    sqlx::query("NOTIFY pgrst, 'reload schema'").execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

//! Databases on the one shared PostgreSQL server at Google (Cloud SQL). Every app that talks to
//! Postgres itself gets a database and a login of its own there the first time it's published;
//! nobody else's login opens it. Nomi reaches the server at its public address, apps at its
//! private one.

use std::time::Duration;

use nomi_settings::config::{self, Section};
use rand::RngCore;
use reqwest::Url;
use sha2::{Digest, Sha256};
use sqlx::{Connection, Executor, PgPool};
use uuid::Uuid;

use crate::app_database::{self, answering, checked, connect, AppConnection};
use crate::workspace_database::{make, own_address, MadeFor};

const PREFIX: &str = "nomi_app_";
const SETUP_TIMEOUT: Duration = Duration::from_secs(60);
/// For one app: three instances with an ordinary pool each still leave room for a migration.
const MOST_CONNECTIONS: u32 = 32;

pub(crate) struct Server {
    admin: Url,
    private_host: Option<String>,
}

/// Where one database answers, login included.
pub(crate) struct Addresses {
    /// For what runs at Google.
    pub inside: Url,
    /// For Nomi.
    pub outside: Url,
}

pub(crate) fn from_section(section: &Section) -> Option<Server> {
    let admin = checked(&section.get("gcp_sql_admin_url")?)?;
    Some(Server { admin, private_host: section.get("gcp_sql_private_host").map(|host| host.trim().to_string()).filter(|host| !host.is_empty()) })
}

pub(crate) async fn server(pool: &PgPool, settings_key: &[u8; 32]) -> Result<Option<Server>, String> {
    let section = config::load(pool, Some(settings_key), &config::HOSTING).await.map_err(|_| "the hosting settings couldn't be read".to_string())?;
    Ok(from_section(&section.with_env(|name| std::env::var(name).ok())))
}

pub(crate) fn new_password() -> String {
    let mut secret = [0u8; 24];
    rand::rngs::OsRng.fill_bytes(&mut secret);
    hex::encode(secret)
}

/// The database's name. Everyone on the server can list names, so it doesn't tell the project.
fn name_for(project_id: Uuid, environment: &str) -> String {
    format!("{PREFIX}{}", &hex::encode(Sha256::digest(format!("{project_id}:{environment}").as_bytes()))[..24])
}

impl Server {
    pub(crate) fn has_private_address(&self) -> bool {
        self.private_host.is_some()
    }

    fn addresses(&self, name: &str, password: &str) -> Result<Addresses, String> {
        let unusable = || "the address of the database server at Google can't be used".to_string();
        let outside: Url = own_address(&self.admin, name, password).and_then(|url| url.parse().ok()).ok_or_else(unusable)?;
        let mut inside = outside.clone();
        if let Some(private) = &self.private_host {
            let (host, port) = private.split_once(':').unwrap_or((private, "5432"));
            inside.set_host(Some(host)).map_err(|_| unusable())?;
            inside.set_port(Some(port.parse().map_err(|_| unusable())?)).map_err(|()| unusable())?;
            inside.set_query(None);
        }
        Ok(Addresses { inside, outside })
    }

    /// The database and login `name`, made when they aren't there, with `password` from now on.
    async fn ensure(&self, name: &str, password: &str, most_connections: u32) -> Result<Addresses, String> {
        let addresses = self.addresses(name, password)?;
        let place = MadeFor { server: "the database server at Google", most_connections };
        tokio::time::timeout(SETUP_TIMEOUT, make(self.admin.as_str(), name, password, &place))
            .await
            .map_err(|_| "the database server at Google took too long".to_string())??;
        if answering(addresses.outside.as_str()).await.as_deref() != Some(name) {
            return Err("the new database at Google didn't accept its own login".to_string());
        }
        Ok(addresses)
    }

    /// Whether its administrator can make databases and logins, and apps have a private way in.
    pub(crate) async fn check(&self) -> Result<(), String> {
        let mut admin = connect(self.admin.as_str()).await.ok_or("The database server didn't answer. Check the administrator address, and that its authorized networks hold this server's address.")?;
        let may: bool = sqlx::query_scalar("SELECT rolsuper OR (rolcreatedb AND rolcreaterole) FROM pg_roles WHERE rolname = current_user")
            .fetch_one(&mut admin)
            .await
            .map_err(|_| "The database server didn't say what its administrator may do.".to_string())?;
        let _ = admin.close().await;
        if !may {
            return Err("The administrator login can't make databases and logins.".into());
        }
        if !self.has_private_address() {
            return Err("Add the server's private address: apps reach their database through it.".into());
        }
        Ok(())
    }

    /// [`Self::ensure`] for a login that makes logins of its own, as Relay does for its projects.
    pub(crate) async fn ensure_for_relay(&self, name: &str, password: &str, most_connections: u32) -> Result<Addresses, String> {
        let addresses = self.ensure(name, password, most_connections).await?;
        let mut admin = connect(self.admin.as_str()).await.ok_or_else(|| "the database server at Google didn't answer".to_string())?;
        admin.execute(format!("ALTER ROLE \"{name}\" CREATEROLE").as_str()).await.map_err(|_| "the database server at Google refused to let Relay make logins".to_string())?;
        let _ = admin.close().await;
        Ok(addresses)
    }
}

/// Whether `url` leads to the server's private address, which only its network reaches.
pub(crate) async fn is_private(pool: &PgPool, settings_key: &[u8; 32], url: &str) -> bool {
    let Ok(Some(Server { private_host: Some(private), .. })) = server(pool, settings_key).await else { return false };
    let private = private.split(':').next().unwrap_or_default().to_lowercase();
    checked(url).and_then(|url| url.host_str().map(str::to_lowercase)).is_some_and(|host| host == private)
}

/// The project's own database for `environment`, made the first time. `None` while no server is
/// set. Safe to repeat and to call at the same time.
pub(crate) async fn assign(pool: &PgPool, settings_key: &[u8; 32], project_id: Uuid, environment: &str) -> Result<Option<AppConnection>, String> {
    let Some(server) = server(pool, settings_key).await? else { return Ok(None) };
    let unsaved = |_: sqlx::Error| "the app's database couldn't be saved".to_string();
    let mut turn = pool.begin().await.map_err(unsaved)?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('google_database:' || $1, 0))")
        .bind(project_id.to_string())
        .execute(&mut *turn)
        .await
        .map_err(unsaved)?;
    if let Some(made_meanwhile) = app_database::connection(pool, settings_key, project_id, environment).await? {
        return Ok(Some(made_meanwhile));
    }
    let name = name_for(project_id, environment);
    let addresses = server.ensure(&name, &new_password(), MOST_CONNECTIONS).await?;
    app_database::keep_made(pool, settings_key, project_id, environment, &format!("Google Cloud SQL: {name}"), &addresses).await.map_err(unsaved)?;
    turn.commit().await.map_err(unsaved)?;
    tracing::info!(%project_id, environment, database = %name, event = "database.provisioned", "an app's own database at Google is ready");
    crate::project_events::changed(project_id, "database.provisioned");
    Ok(Some(AppConnection { pooler_url: addresses.inside.to_string(), direct_url: addresses.outside.to_string() }))
}

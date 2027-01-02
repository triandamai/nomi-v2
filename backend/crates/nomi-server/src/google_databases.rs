//! Databases of published apps, on the PostgreSQL server an operator saved under Admin → App
//! databases: production's, or development's while production has none of its own. Every app that talks to Postgres itself
//! gets a database and a login of its own there the first time it's published; nobody else's login
//! opens it. A server at Google (Cloud SQL) is used instead only when its address is saved under
//! App hosting; apps then reach it at its private address.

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
const SHARED: &str = "the shared database server";
const PRODUCTION: &str = "the production database server";
const AT_GOOGLE: &str = "the database server at Google";
const SETUP_TIMEOUT: Duration = Duration::from_secs(60);
/// For one app: three instances with an ordinary pool each still leave room for a migration.
const MOST_CONNECTIONS: u32 = 32;

/// What an operator has to do while no server is set.
pub(crate) const NO_SERVER: &str = "Save the production database's direct address in Admin → Configuration → App databases.";

pub(crate) struct Server {
    admin: Url,
    private_host: Option<String>,
    pooler: Option<Url>,
    /// How errors call it.
    called: &'static str,
}

/// Where one database answers, login included.
pub(crate) struct Addresses {
    /// For what runs at Google.
    pub inside: Url,
    /// For Nomi.
    pub outside: Url,
}

fn at_google(section: &Section) -> Option<Server> {
    let admin = checked(&section.get("gcp_sql_admin_url")?)?;
    let private_host = section.get("gcp_sql_private_host").map(|host| host.trim().to_string()).filter(|host| !host.is_empty());
    Some(Server { admin, private_host, pooler: None, called: AT_GOOGLE })
}

/// Production's own server, else the one development uses. A production address nobody can read is
/// an error: falling back would put published apps next to development without anyone noticing.
fn shared(section: &Section) -> Result<Option<Server>, String> {
    let address = |field: &str| section.get(field).and_then(|raw| checked(&raw));
    if section.get("prod_direct_url").is_some() {
        let admin = address("prod_direct_url").ok_or("The production database's direct address isn't a PostgreSQL address. Save it again in Admin → Configuration → App databases.")?;
        return Ok(Some(Server { admin, private_host: None, pooler: address("prod_transaction_pooler_url"), called: PRODUCTION }));
    }
    Ok(address("dev_direct_url").map(|admin| Server { admin, private_host: None, pooler: address("dev_transaction_pooler_url"), called: SHARED }))
}

pub(crate) async fn server(pool: &PgPool, settings_key: &[u8; 32]) -> Result<Option<Server>, String> {
    let section = config::load(pool, Some(settings_key), &config::HOSTING).await.map_err(|_| "the hosting settings couldn't be read".to_string())?;
    if let Some(server) = at_google(&section.with_env(|name| std::env::var(name).ok())) {
        return Ok(Some(server));
    }
    let section = app_database::shared_server(pool, settings_key).await.map_err(|_| "the shared database's settings couldn't be read".to_string())?;
    shared(&section)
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

    /// The `sslmode` for what connects without the whole address.
    pub(crate) fn ssl_mode(&self) -> String {
        let saved = self.admin.query_pairs().find(|(name, _)| name == "sslmode").map(|(_, mode)| mode.into_owned());
        saved.unwrap_or_else(|| "prefer".to_string())
    }

    fn addresses(&self, name: &str, password: &str) -> Result<Addresses, String> {
        let unusable = || format!("the address of {} can't be used", self.called);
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
        let place = MadeFor { server: self.called, most_connections };
        tokio::time::timeout(SETUP_TIMEOUT, make(self.admin.as_str(), name, password, &place))
            .await
            .map_err(|_| format!("{} took too long", self.called))??;
        if answering(addresses.outside.as_str()).await.as_deref() != Some(name) {
            return Err(format!("the new database on {} didn't accept its own login", self.called));
        }
        Ok(addresses)
    }

    /// [`Self::ensure`] for an app: through the pooler when that knows the app's login. Some only
    /// know the logins in their own list.
    async fn ensure_for_app(&self, name: &str, password: &str) -> Result<Addresses, String> {
        let mut addresses = self.ensure(name, password, MOST_CONNECTIONS).await?;
        if let Some(pooled) = self.pooler.as_ref().and_then(|pooler| own_address(pooler, name, password)).and_then(|url| url.parse::<Url>().ok()) {
            if answering(pooled.as_str()).await.as_deref() == Some(name) {
                addresses.inside = pooled;
            }
        }
        Ok(addresses)
    }

    /// Whether its administrator can make databases and logins, and apps have a private way in.
    pub(crate) async fn check(&self) -> Result<(), String> {
        let mut admin = connect(self.admin.as_str()).await.ok_or("The database server didn't answer. Check its address, and that it accepts connections from this server.")?;
        let (login, databases, logins): (String, bool, bool) = sqlx::query_as("SELECT rolname::text, rolsuper OR rolcreatedb, rolsuper OR rolcreaterole FROM pg_roles WHERE rolname = current_user")
            .fetch_one(&mut admin)
            .await
            .map_err(|_| "The database server didn't say what its administrator may do.".to_string())?;
        let _ = admin.close().await;
        let lacks = match (databases, logins) {
            (true, true) => None,
            (true, false) => Some(("logins, and every app needs one of its own", "CREATEROLE")),
            (false, true) => Some(("databases", "CREATEDB")),
            (false, false) => Some(("databases and logins", "CREATEDB CREATEROLE")),
        };
        if let Some((what, rights)) = lacks {
            let login = login.replace('"', "\"\"");
            return Err(format!("The login in the direct address can't make {what}. Ask whoever runs the server to run this as its administrator: ALTER ROLE \"{login}\" {rights};"));
        }
        if self.called == AT_GOOGLE && !self.has_private_address() {
            return Err("Add the server's private address: apps reach their database through it.".into());
        }
        Ok(())
    }

    /// [`Self::ensure`] for a login that makes logins of its own, as Relay does for its projects.
    /// It listens, so its address is never the pooler's. `owner` (hex) says which Nomi made it:
    /// another one's is left alone, since setting it up would change the password under it.
    pub(crate) async fn ensure_for_relay(&self, name: &str, password: &str, most_connections: u32, owner: &str) -> Result<Addresses, String> {
        let silent = || format!("{} didn't answer", self.called);
        let mut admin = connect(self.admin.as_str()).await.ok_or_else(silent)?;
        let made_by: Option<String> = sqlx::query_scalar("SELECT shobj_description(oid, 'pg_authid') FROM pg_roles WHERE rolname = $1")
            .bind(name)
            .fetch_optional(&mut admin)
            .await
            .map_err(|_| silent())?
            .flatten();
        let mark = format!("nomi:{owner}");
        if made_by.is_some_and(|made_by| made_by.starts_with("nomi:") && made_by != mark) {
            return Err(format!("Another Nomi already runs its Relay on {}. Give this one a server of its own.", self.called));
        }
        let addresses = self.ensure(name, password, most_connections).await?;
        for allow in [format!("ALTER ROLE \"{name}\" CREATEROLE"), format!("COMMENT ON ROLE \"{name}\" IS '{mark}'")] {
            admin.execute(allow.as_str()).await.map_err(|_| format!("{} refused to let Relay make logins", self.called))?;
        }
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
    let addresses = server.ensure_for_app(&name, &new_password()).await?;
    app_database::keep_made(pool, settings_key, project_id, environment, &format!("{}: {name}", match server.called { AT_GOOGLE => "Google Cloud SQL", PRODUCTION => "Production database", _ => "Shared database" }), &addresses).await.map_err(unsaved)?;
    turn.commit().await.map_err(unsaved)?;
    tracing::info!(%project_id, environment, database = %name, event = "database.provisioned", "a published app's own database is ready");
    crate::project_events::changed(project_id, "database.provisioned");
    Ok(Some(AppConnection { pooler_url: addresses.inside.to_string(), direct_url: addresses.outside.to_string() }))
}

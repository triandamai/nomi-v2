//! Relay on a Postgres someone else runs (Cloud SQL): its login makes roles and databases but is
//! no superuser, so it can't put PostgREST's settings on PostgREST's role.
use relay_control::backend::{delete_backend, ensure_backend};
use relay_control::migrations::apply;
use relay_control::query::{run, Access};
use relay_control::settings::{save, SettingsInput};
use relay_control::Relay;
use relay_core::config::Shared;
use relay_core::names::{role, schema_for, RoleKind};
use relay_core::settings::AUTHENTICATOR;
use relay_core::{Env, Tier};
use relay_migrate::MigrationFile;
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: [u8; 32] = [6u8; 32];

/// A login that owns this test's database and can make roles, and the address it signs in at.
async fn managed(admin: &PgPool) -> (PgPool, String) {
    let login = format!("managed_{}", Uuid::new_v4().simple());
    let database: String = sqlx::query_scalar("SELECT current_database()").fetch_one(admin).await.unwrap();
    for statement in [
        format!("CREATE ROLE {login} LOGIN PASSWORD 'managed-pw' NOSUPERUSER CREATEROLE CREATEDB"),
        format!("ALTER DATABASE \"{database}\" OWNER TO {login}"),
        format!("ALTER SCHEMA relay OWNER TO {login}"),
        format!("DO $$ DECLARE t record; BEGIN FOR t IN SELECT tablename FROM pg_tables WHERE schemaname = 'relay' LOOP EXECUTE format('ALTER TABLE relay.%I OWNER TO {login}', t.tablename); END LOOP; END $$"),
        // Other apps have logins on this server too.
        format!("REVOKE CONNECT ON DATABASE \"{database}\" FROM PUBLIC"),
        // Other tests share this server and may have made the role first.
        format!("DO $$ BEGIN CREATE ROLE {AUTHENTICATOR} LOGIN NOINHERIT; EXCEPTION WHEN duplicate_object OR unique_violation THEN NULL; END $$"),
        format!("GRANT {AUTHENTICATOR} TO {login} WITH ADMIN OPTION"),
    ] {
        sqlx::query(&statement).execute(admin).await.unwrap();
    }
    let base = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let server = base.rsplit_once('/').unwrap().0.rsplit_once('@').unwrap().1;
    let url = format!("postgres://{login}:managed-pw@{server}/{database}");
    (PgPool::connect(&url).await.unwrap(), url)
}

async fn start(pool: &PgPool, url: &str, postgrest: &str) -> Relay {
    let config = Shared { env: Env::Production, postgrest_url: postgrest.into(), pgrst_password: "pgrst-pw".into(), functions: None, path_routing: true };
    Relay::start_shared(pool.clone(), KEY, url.to_string(), config).await.unwrap()
}

fn from_nomi() -> SettingsInput {
    SettingsInput {
        public_domain: "relay.apps.test".into(),
        shared_dev_url: None,
        shared_production_url: None,
        postgrest_dev_url: String::new(),
        postgrest_production_url: String::new(),
        postgrest_role: None,
        preview_origins: Vec::new(),
        shared_smtp: None,
        storage: None,
        functions: None,
    }
}

async fn may_connect(admin: &PgPool, who: &str) -> bool {
    sqlx::query_scalar("SELECT has_database_privilege($1, current_database(), 'CONNECT')").bind(who).fetch_one(admin).await.unwrap()
}

/// What PostgREST reads once it has run its `db-pre-config` function.
async fn told(admin: &PgPool, setting: &str) -> Option<String> {
    let mut tx = admin.begin().await.unwrap();
    sqlx::query(&format!("SET LOCAL ROLE {AUTHENTICATOR}")).execute(&mut *tx).await.unwrap();
    sqlx::query("SELECT nomi_postgrest.pre_config()").execute(&mut *tx).await.unwrap();
    sqlx::query_scalar("SELECT NULLIF(current_setting($1, true), '')").bind(setting).fetch_one(&mut *tx).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn projects_come_and_go_without_a_superuser(admin: PgPool) {
    let postgrest = MockServer::start().await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(200)).mount(&postgrest).await;
    let (pool, url) = managed(&admin).await;
    let relay = start(&pool, &url, &postgrest.uri()).await;
    save(&relay, from_nomi()).await.unwrap();

    let secret = relay.live().unwrap().settings.postgrest_jwt_secret.clone();
    assert_eq!(told(&admin, "pgrst.jwt_secret").await, Some(secret));
    assert_eq!(told(&admin, "pgrst.jwt_role_claim_key").await.as_deref(), Some(".db_role"));
    assert_eq!(told(&admin, "pgrst.db_schemas").await, None);

    let (one, two) = (Uuid::new_v4(), Uuid::new_v4());
    for project in [one, two] {
        ensure_backend(&relay, project, "Kopi", Tier::Free, None).await.unwrap();
        ensure_backend(&relay, project, "Kopi", Tier::Free, None).await.unwrap();
        let table = MigrationFile {
            path: "nomi/migrations/0001_init.sql".into(),
            content: "create table note (id int primary key);\nalter table note enable row level security;\n".into(),
        };
        apply(&relay, project, Env::Production, &[table]).await.unwrap();
    }
    assert!(may_connect(&admin, AUTHENTICATOR).await && may_connect(&admin, &role(one, RoleKind::Owner)).await);
    let served = told(&admin, "pgrst.db_schemas").await.unwrap();
    let (first, second) = (schema_for(one, Tier::Free), schema_for(two, Tier::Free));
    assert!(served.contains(&first) && served.contains(&second), "{served}");

    for secret_place in [format!("SELECT * FROM \"{second}\".note"), "SELECT * FROM nomi_postgrest.settings".into(), "SELECT nomi_postgrest.pre_config()".into()] {
        assert!(run(&relay, one, Env::Production, &secret_place, Access::ReadOnly).await.is_err(), "{secret_place}");
    }

    // A restart finds everything as it was.
    start(&pool, &url, &postgrest.uri()).await;
    assert_eq!(told(&admin, "pgrst.db_schemas").await.unwrap(), served);

    delete_backend(&relay, one).await.unwrap();
    assert_eq!(told(&admin, "pgrst.db_schemas").await, Some(second));
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_roles WHERE rolname LIKE $1").bind(format!("app_{}_%", one.simple())).fetch_one(&admin).await.unwrap();
    assert_eq!((left, RoleKind::ALL.len() > 1), (0, true));
}

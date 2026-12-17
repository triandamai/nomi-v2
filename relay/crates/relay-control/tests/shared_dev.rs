//! Shared development Relay: one database, one PostgREST and one Relay serving many projects,
//! each isolated in its own schema and roles, configured from its environment and addressed by
//! path (`/p/<slug>`).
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

const KEY: [u8; 32] = [5u8; 32];
const PUBLIC_DOMAIN: &str = "nomi-dev-relay.apps.test";

async fn own_url(pool: &PgPool) -> String {
    let base = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let database: String = sqlx::query_scalar("SELECT current_database()").fetch_one(pool).await.unwrap();
    let (server, _) = base.rsplit_once('/').unwrap();
    format!("{server}/{database}")
}

async fn postgrest() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
    server
}

async fn shared_relay(pool: &PgPool, postgrest_url: &str) -> Relay {
    let config = Shared {
        env: Env::Dev,
        postgrest_url: postgrest_url.to_string(),
        pgrst_password: "pgrst-shared-pw".into(),
        functions: None,
        path_routing: true,
    };
    Relay::start_shared(pool.clone(), KEY, own_url(pool).await, config).await.unwrap()
}

fn from_nomi() -> SettingsInput {
    SettingsInput {
        public_domain: PUBLIC_DOMAIN.into(),
        shared_dev_url: None,
        shared_production_url: None,
        postgrest_dev_url: String::new(),
        postgrest_production_url: String::new(),
        postgrest_role: None,
        preview_origins: vec![".webcontainer-api.io".into()],
        shared_smtp: None,
        storage: None,
        functions: None,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn shared_dev_relay_bootstraps_authenticator_hardens_public_and_provisions_isolated_projects(pool: PgPool) {
    let postgrest = postgrest().await;
    let relay = shared_relay(&pool, &postgrest.uri()).await;
    save(&relay, from_nomi()).await.unwrap();

    let project_a = Uuid::new_v4();
    let project_b = Uuid::new_v4();
    let keys_a = ensure_backend(&relay, project_a, "Alpha App", Tier::Free, None).await.unwrap();
    let keys_b = ensure_backend(&relay, project_b, "Beta App", Tier::Free, None).await.unwrap();

    assert_eq!(keys_a.tier, "free");
    assert_eq!(keys_b.tier, "free");
    assert_eq!(keys_a.environments["dev"].url, format!("https://{PUBLIC_DOMAIN}/p/{}", keys_a.slug));
    assert_eq!(keys_b.environments["dev"].url, format!("https://{PUBLIC_DOMAIN}/p/{}", keys_b.slug));

    // Each project gets its own schema and migrations land in that schema, never in public.
    let mig = vec![MigrationFile {
        path: "nomi/migrations/0001_init.sql".into(),
        content: "create table note (id int primary key, title text not null);\nalter table note enable row level security;\n".into(),
    }];
    apply(&relay, project_a, Env::Dev, &mig).await.unwrap();
    apply(&relay, project_b, Env::Dev, &mig).await.unwrap();

    let schema_a = schema_for(project_a, Tier::Free);
    let schema_b = schema_for(project_b, Tier::Free);
    let in_a: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = $1 AND tablename = 'note')")
        .bind(&schema_a)
        .fetch_one(&pool)
        .await
        .unwrap();
    let in_b: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = $1 AND tablename = 'note')")
        .bind(&schema_b)
        .fetch_one(&pool)
        .await
        .unwrap();
    let in_public: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = 'public' AND tablename = 'note')")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(in_a && in_b && !in_public);

    // Project A's owner cannot read project B's schema or create tables in public.
    let cross = run(&relay, project_a, Env::Dev, &format!("SELECT * FROM \"{schema_b}\".note"), Access::ReadOnly).await;
    assert!(cross.is_err(), "project A must not read project B's schema");
    let pub_create = run(&relay, project_a, Env::Dev, "CREATE TABLE public.escape_hatch (id int)", Access::ReadWrite).await;
    assert!(pub_create.is_err(), "project A must not create objects in public schema");

    // PostgREST authenticator has both schemas configured.
    let database: String = sqlx::query_scalar("SELECT current_database()").fetch_one(&pool).await.unwrap();
    let configured: Vec<String> = sqlx::query_scalar(
        "SELECT unnest(s.setconfig) FROM pg_db_role_setting s JOIN pg_roles r ON r.oid = s.setrole JOIN pg_database d ON d.oid = s.setdatabase WHERE r.rolname = $1 AND d.datname = $2",
    )
    .bind(AUTHENTICATOR)
    .bind(&database)
    .fetch_all(&pool)
    .await
    .unwrap();
    let db_schemas = configured.iter().find(|s| s.starts_with("pgrst.db_schemas=")).expect("pgrst.db_schemas");
    assert!(db_schemas.contains(&schema_a) && db_schemas.contains(&schema_b), "{db_schemas}");

    // Deleting project A drops its schema and roles while leaving project B intact.
    delete_backend(&relay, project_a).await.unwrap();
    let schema_a_exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_namespace WHERE nspname = $1)")
        .bind(&schema_a)
        .fetch_one(&pool)
        .await
        .unwrap();
    let role_a_exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = $1)")
        .bind(role(project_a, RoleKind::Owner))
        .fetch_one(&pool)
        .await
        .unwrap();
    let schema_b_still_exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_namespace WHERE nspname = $1)")
        .bind(&schema_b)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!schema_a_exists && !role_a_exists && schema_b_still_exists);
}

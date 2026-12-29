use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde_json::{json, Map, Value};
use sqlx::{Executor, PgPool, Row};
use uuid::Uuid;

type File = (String, Vec<u8>);

#[derive(Clone)]
struct Service {
    pool: PgPool,
    address: String,
    files: Arc<Mutex<HashMap<String, File>>>,
    asked: Arc<Mutex<Vec<(String, String)>>>,
    before_migrating: Arc<Mutex<(std::time::Duration, Option<String>)>>,
}

pub struct DataService {
    service: Service,
}

const NOMI: &str = "CREATE SCHEMA nomi; CREATE TABLE nomi.users (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), email TEXT); \
    CREATE FUNCTION nomi.claims() RETURNS jsonb LANGUAGE sql STABLE AS $$ SELECT COALESCE(NULLIF(current_setting('request.jwt.claims', true), ''), '{}')::jsonb $$; \
    CREATE FUNCTION nomi.uid() RETURNS uuid LANGUAGE sql STABLE AS $$ SELECT NULLIF(nomi.claims()->>'sub', '')::uuid $$; \
    CREATE FUNCTION nomi.role() RETURNS text LANGUAGE sql STABLE AS $$ SELECT COALESCE(nomi.claims()->>'role', 'anon') $$; \
    CREATE SCHEMA dev; CREATE SCHEMA production;";

const AN_APPS_VISITOR: &str = "DO $$ BEGIN CREATE ROLE an_apps_visitor NOLOGIN; EXCEPTION WHEN duplicate_object OR unique_violation THEN NULL; END $$; \
    GRANT USAGE ON SCHEMA nomi, dev TO an_apps_visitor; GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA dev TO an_apps_visitor; \
    SET LOCAL search_path = dev; SET LOCAL ROLE an_apps_visitor";

const TABLES: &str = "SELECT c.relname::text AS name, c.relrowsecurity AS rls_enabled, \
    COALESCE((SELECT jsonb_agg(jsonb_build_object('name', a.attname, 'type', t.typname, 'nullable', NOT a.attnotnull, 'identity', a.attidentity <> '') ORDER BY a.attnum) \
              FROM pg_attribute a JOIN pg_type t ON t.oid = a.atttypid WHERE a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped), '[]') AS columns, \
    COALESCE((SELECT jsonb_agg(jsonb_build_object('name', p.policyname, 'command', p.cmd, 'using', p.qual, 'check', p.with_check)) \
              FROM pg_policies p WHERE p.schemaname = $1 AND p.tablename = c.relname), '[]') AS policies \
    FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = $1 AND c.relkind = 'r' ORDER BY c.relname";

fn ok(data: Value) -> Response {
    Json(json!({ "data": data, "error": null })).into_response()
}

fn refused(message: String) -> Response {
    (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "data": null, "error": { "code": "QUERY_FAILED", "message": message } }))).into_response()
}

impl DataService {
    pub async fn start(pool: &PgPool) -> Self {
        sqlx::raw_sql(NOMI).execute(pool).await.unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let service = Service { pool: pool.clone(), address: format!("http://{}", listener.local_addr().unwrap()), files: Arc::default(), asked: Arc::default(), before_migrating: Arc::default() };
        let router = Router::new()
            .route("/control/projects/:id", get(project).put(project))
            .route("/control/projects/:id/environments/:env/schema", get(schema))
            .route("/control/projects/:id/environments/:env/migrations", post(migrations))
            .route("/control/projects/:id/environments/:env/query", post(query))
            .route("/control/projects/:id/environments/:env/:part", put(|| async { ok(json!({})) }))
            .route("/control/projects/:id/secrets/:name", put(|| async { ok(json!({})) }))
            .route("/:env/storage/object/:bucket/*path", get(download).put(upload))
            .with_state(service.clone());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        Self { service }
    }

    /// The database changes take this long, and then fail with `why` when there is one.
    pub fn migrates_slowly(&self, wait: std::time::Duration, why: Option<&str>) {
        *self.service.before_migrating.lock().unwrap() = (wait, why.map(str::to_string));
    }

    pub async fn belongs_to(&self, project: Uuid) {
        let (pool, key) = (&self.service.pool, nomi_test_support::TEST_SETTINGS_KEY);
        sqlx::query("UPDATE projects SET backend = 'relay' WHERE id = $1").bind(project).execute(pool).await.unwrap();
        for env in ["dev", "production"] {
            nomi_server::project_relays::begin(pool, &key, project, env, "control-key", "0.1.5").await.unwrap();
            nomi_server::project_relays::set_url(pool, project, env, &self.service.address).await.unwrap();
            nomi_server::project_relays::set_state(pool, project, env, nomi_server::project_relays::READY, None, None).await.unwrap();
        }
    }

    pub fn url(&self, env: &str) -> String {
        format!("{}/{env}", self.service.address)
    }

    pub async fn run(&self, env: &str, sql: &str) {
        in_schema(&self.service.pool, env, sql).await.unwrap();
    }

    pub async fn all(&self, sql: &str) -> Value {
        sqlx::query_scalar(&format!("SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]') FROM ({sql}) t")).fetch_one(&self.service.pool).await.unwrap()
    }

    pub async fn as_person(&self, claims: Value, sql: &str) -> Result<Value, String> {
        let mut tx = self.service.pool.begin().await.unwrap();
        (&mut *tx).execute(AN_APPS_VISITOR).await.unwrap();
        sqlx::query("SELECT set_config('request.jwt.claims', $1, true)").bind(claims.to_string()).execute(&mut *tx).await.unwrap();
        let asked = if sql.starts_with("select") {
            sqlx::query_scalar(&format!("SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]') FROM ({sql}) t")).fetch_one(&mut *tx).await
        } else {
            sqlx::query(sql).execute(&mut *tx).await.map(|done| json!(done.rows_affected()))
        };
        if asked.is_ok() {
            tx.commit().await.unwrap();
        }
        asked.map_err(|why| why.to_string())
    }

    pub fn keep(&self, env: &str, path: &str, kind: &str, bytes: &[u8]) {
        self.service.files.lock().unwrap().insert(format!("{env}/{path}"), (kind.to_string(), bytes.to_vec()));
    }

    pub fn file(&self, env: &str, path: &str) -> Option<File> {
        self.service.files.lock().unwrap().get(&format!("{env}/{path}")).cloned()
    }

    pub fn asked(&self, env: &str) -> Vec<String> {
        self.service.asked.lock().unwrap().iter().filter(|(at, _)| at == env).map(|(_, sql)| sql.clone()).collect()
    }
}

async fn in_schema(pool: &PgPool, schema: &str, sql: &str) -> Result<(), sqlx::Error> {
    pool.execute(format!("BEGIN; SET LOCAL search_path = {schema}; {sql}; COMMIT;").as_str()).await.map(|_| ())
}

async fn project(State(service): State<Service>, Path(id): Path<Uuid>) -> Response {
    let at = |env: &str| json!({ "url": format!("{}/{env}", service.address), "anon_key": format!("{env}-anon"), "service_key": format!("{env}-service") });
    ok(json!({ "id": id, "slug": "kasir", "tier": "free", "environments": { "dev": at("dev"), "production": at("production") } }))
}

async fn schema(State(service): State<Service>, Path((_, env)): Path<(Uuid, String)>) -> Response {
    let rows = sqlx::query(TABLES).bind(&env).fetch_all(&service.pool).await.unwrap();
    let tables: Vec<Value> = rows
        .iter()
        .map(|row| json!({ "name": row.get::<String, _>("name"), "rls_enabled": row.get::<bool, _>("rls_enabled"), "columns": row.get::<Value, _>("columns"), "policies": row.get::<Value, _>("policies") }))
        .collect();
    ok(json!({ "tables": tables, "buckets": [{ "name": "menu", "public": true }] }))
}

async fn migrations(State(service): State<Service>, Path((_, env)): Path<(Uuid, String)>, Json(body): Json<Value>) -> Response {
    let (wait, why) = service.before_migrating.lock().unwrap().clone();
    tokio::time::sleep(wait).await;
    if let Some(why) = why {
        return refused(why);
    }
    let there: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_tables WHERE schemaname = $1").bind(&env).fetch_one(&service.pool).await.unwrap();
    for file in body["files"].as_array().unwrap().iter().filter(|_| there == 0) {
        in_schema(&service.pool, &env, file["content"].as_str().unwrap()).await.unwrap();
    }
    ok(json!({ "applied": [] }))
}

async fn query(State(service): State<Service>, Path((_, env)): Path<(Uuid, String)>, Json(body): Json<Value>) -> Response {
    let sql = body["sql"].as_str().unwrap().trim().trim_end_matches(';').to_string();
    service.asked.lock().unwrap().push((env.clone(), sql.clone()));
    let reads = sql.to_lowercase().starts_with("select") || sql.to_lowercase().starts_with("with");
    match answer(&service.pool, &env, &sql, reads, body["access"] == "read_only").await {
        Ok(answer) => ok(answer),
        Err(e) => refused(e.to_string()),
    }
}

async fn answer(pool: &PgPool, env: &str, sql: &str, reads: bool, read_only: bool) -> Result<Value, sqlx::Error> {
    let mut tx = pool.begin().await?;
    (&mut *tx).execute(format!("SET LOCAL search_path = {env}").as_str()).await?;
    if read_only {
        (&mut *tx).execute("SET TRANSACTION READ ONLY").await?;
    }
    let answer = if reads {
        let described = (&mut *tx).describe(sql).await?;
        let columns: Vec<String> = described.columns().iter().map(|c| sqlx::Column::name(c).to_string()).collect();
        let lines: Vec<String> = sqlx::query_scalar(&format!("SELECT row_to_json(t)::text FROM ({sql}) t LIMIT 501")).fetch_all(&mut *tx).await?;
        let rows: Vec<Vec<Value>> = lines
            .iter()
            .take(500)
            .map(|line| serde_json::from_str::<Map<String, Value>>(line).unwrap())
            .map(|row| columns.iter().map(|name| row.get(name).cloned().unwrap_or(Value::Null)).collect())
            .collect();
        json!({ "columns": columns, "rows": rows, "truncated": lines.len() > 500, "rows_affected": null, "took_ms": 1 })
    } else {
        let done = sqlx::query(sql).execute(&mut *tx).await?;
        json!({ "columns": [], "rows": [], "truncated": false, "rows_affected": done.rows_affected(), "took_ms": 1 })
    };
    tx.commit().await?;
    Ok(answer)
}

fn opens(env: &str, headers: &HeaderMap) -> bool {
    headers.get("apikey").and_then(|key| key.to_str().ok()) == Some(&format!("{env}-service"))
}

async fn download(State(service): State<Service>, Path((env, bucket, path)): Path<(String, String, String)>, headers: HeaderMap) -> Response {
    if !opens(&env, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match service.files.lock().unwrap().get(&format!("{env}/{bucket}/{path}")) {
        Some((kind, bytes)) => ([(header::CONTENT_TYPE, kind.clone())], bytes.clone()).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn upload(State(service): State<Service>, Path((env, bucket, path)): Path<(String, String, String)>, headers: HeaderMap, bytes: Bytes) -> Response {
    if !opens(&env, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let kind = headers.get(header::CONTENT_TYPE).and_then(|kind| kind.to_str().ok()).unwrap_or_default().to_string();
    service.files.lock().unwrap().insert(format!("{env}/{bucket}/{path}"), (kind, bytes.to_vec()));
    Json(json!({ "path": path })).into_response()
}

//! A project's databases on Shipyard, for its admins: the development database Shipyard keeps
//! for the app, and the database of its published production environment. Nomi connects with
//! the owner login (revealed server-side, never shown to a model) to list tables and run SQL;
//! the login itself is only shown to an admin who asks for it.

use std::time::{Duration, Instant};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Connection, Executor, Row};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;
use nomi_shipyard::manifest;

use crate::app::AppState;
use crate::project_ops::ShipyardAccess;
use crate::routes::deploy::{client, internal, require_admin, shipyard_error, ApiError};

const MAX_ROWS: usize = 500;
const STATEMENT_TIMEOUT_SECS: u64 = 15;

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    #[default]
    Development,
    Production,
}

/// Short-lived cache for resolved project database owner URLs so multi-query Iris turns don't
/// repeat S3 reads and Shipyard `list_secrets` + `reveal` HTTP calls on every SQL statement.
const OWNER_URL_CACHE_TTL: Duration = Duration::from_secs(60);

struct OwnerUrlCache {
    entries: std::sync::Mutex<std::collections::HashMap<(Uuid, Source), (Instant, String)>>,
    ttl: Duration,
}

impl OwnerUrlCache {
    fn new(ttl: Duration) -> Self {
        Self { entries: std::sync::Mutex::new(std::collections::HashMap::new()), ttl }
    }

    fn get(&self, project_id: Uuid, source: Source) -> Option<String> {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((at, url)) = map.get(&(project_id, source)) {
            if at.elapsed() < self.ttl {
                return Some(url.clone());
            }
            map.remove(&(project_id, source));
        }
        None
    }

    fn put(&self, project_id: Uuid, source: Source, url: String) {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if map.len() > 256 {
            let ttl = self.ttl;
            map.retain(|_, (at, _)| at.elapsed() < ttl);
        }
        map.insert((project_id, source), (Instant::now(), url));
    }
}

fn owner_url_cache() -> &'static OwnerUrlCache {
    static CACHE: std::sync::OnceLock<OwnerUrlCache> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| OwnerUrlCache::new(OWNER_URL_CACHE_TTL))
}

#[derive(Deserialize)]
pub struct SourceQuery {
    #[serde(default)]
    pub source: Source,
}

#[derive(Serialize)]
pub struct DatabaseInfo {
    pub source: &'static str,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub database: Option<String>,
    pub user: Option<String>,
}

/// The owner login of the chosen database. The development one is created when missing.
pub(crate) async fn owner_url(state: &impl ShipyardAccess, project_id: Uuid, source: Source) -> Result<String, ApiError> {
    let client = client(state)?;
    if let Some(cached) = owner_url_cache().get(project_id, source) {
        return Ok(cached);
    }

    // Fetch manifest candidate files concurrently (1 RTT instead of 3 sequential S3 GETs) on cache miss.
    // Reads directly from object storage so storage-only files (including test fixtures) are always observed.
    let candidate_paths: [&str; 3] = ["drizzle.config.ts", "drizzle.config.js", "package.json"];
    let storage = state.project_storage();
    let fetched = futures_util::future::join_all(candidate_paths.into_iter().map(|path| async move {
        let key = nomi_agent_coding::project_file_key(project_id, path);
        match storage.get_bytes(&key).await {
            Ok(Some(bytes)) => Some((path.to_string(), bytes)),
            _ => None,
        }
    }))
    .await;
    let files: Vec<(String, Vec<u8>)> = fetched.into_iter().flatten().collect();
    if !files.is_empty() && manifest::detect_database(&files) == manifest::Database::None {
        return Err((StatusCode::NOT_FOUND, "This project does not use a database.".to_string()));
    }
    let target = crate::shipyard::load_target(state.pool(), project_id)
        .await
        .map_err(internal("failed to load project"))?
        .ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))?;
    let revealed = match source {
        Source::Development => {
            let app = crate::shipyard::ensure_app(state.pool(), &client, &target).await.map_err(|e| match e {
                crate::shipyard::EnsureError::Shipyard(e) => shipyard_error(e),
                crate::shipyard::EnsureError::Db(e) => internal("failed to prepare the database")(e),
            })?;
            let dev = client.ensure_dev_database(&target.org_key(), &app).await.map_err(shipyard_error)?;
            let owner_ref = dev
                .get("owner_url_ref")
                .and_then(Value::as_str)
                .ok_or((StatusCode::BAD_GATEWAY, "Shipyard didn't return the database login".to_string()))?;
            client.reveal(owner_ref).await.map_err(shipyard_error)?
        }
        Source::Production => {
            let app = target
                .shipyard_app
                .as_deref()
                .ok_or((StatusCode::NOT_FOUND, "this project hasn't been published yet".to_string()))?;
            // The environment's own login, kept by Shipyard as its DATABASE_URL secret.
            let secrets = client.list_secrets(&target.org_key(), app).await.map_err(shipyard_error)?;
            let secret_ref = secrets
                .get("secrets")
                .and_then(Value::as_array)
                .or_else(|| secrets.as_array())
                .and_then(|list| {
                    list.iter().find(|s| {
                        s.get("name").and_then(Value::as_str) == Some("DATABASE_URL")
                            && s.get("environment").and_then(Value::as_str) == Some("production")
                    })
                })
                .and_then(|s| s.get("ref").and_then(Value::as_str))
                .ok_or((StatusCode::NOT_FOUND, "the published app has no database".to_string()))?;
            client.reveal(secret_ref).await.map_err(shipyard_error)?
        }
    };
    owner_url_cache().put(project_id, source, revealed.clone());
    Ok(revealed)
}

fn describe(url: &str, source: Source) -> DatabaseInfo {
    let parsed = reqwest::Url::parse(url).ok();
    DatabaseInfo {
        source: if source == Source::Development { "development" } else { "production" },
        host: parsed.as_ref().and_then(|u| u.host_str().map(str::to_string)),
        port: parsed.as_ref().and_then(|u| u.port()).or(Some(5432)),
        database: parsed.as_ref().map(|u| u.path().trim_start_matches('/').to_string()).filter(|d| !d.is_empty()),
        user: parsed.as_ref().map(|u| u.username().to_string()).filter(|u| !u.is_empty()),
    }
}

pub(crate) async fn connect(url: &str) -> Result<sqlx::PgConnection, ApiError> {
    match tokio::time::timeout(Duration::from_secs(10), sqlx::PgConnection::connect(url)).await {
        Ok(Ok(conn)) => Ok(conn),
        Ok(Err(e)) => {
            tracing::warn!(error = %e, "couldn't connect to a project database");
            Err((StatusCode::BAD_GATEWAY, "Nomi couldn't connect to this database".to_string()))
        }
        Err(_) => Err((StatusCode::GATEWAY_TIMEOUT, "the database didn't answer".to_string())),
    }
}

const LIST_TABLES_SQL: &str =
    "SELECT n.nspname AS schema, c.relname AS name, c.reltuples::bigint AS rows_estimate, \
            COALESCE((SELECT array_agg(a.attname::text ORDER BY a.attnum) FROM pg_index i \
                      JOIN pg_attribute a ON a.attrelid = i.indrelid AND a.attnum = ANY(i.indkey) \
                      WHERE i.indrelid = c.oid AND i.indisprimary), '{}') AS primary_key \
     FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
     WHERE c.relkind IN ('r', 'p', 'v', 'm') AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
       AND n.nspname NOT LIKE 'pg_toast%' \
     ORDER BY n.nspname, c.relname";

const RELAY_LIST_TABLES_SQL: &str =
    "SELECT n.nspname AS schema, c.relname AS name, c.reltuples::bigint AS rows_estimate, \
            COALESCE((SELECT array_agg(a.attname::text ORDER BY a.attnum) FROM pg_index i \
                      JOIN pg_attribute a ON a.attrelid = i.indrelid AND a.attnum = ANY(i.indkey) \
                      WHERE i.indrelid = c.oid AND i.indisprimary), '{}') AS primary_key \
     FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
     WHERE c.relkind IN ('r', 'p', 'v', 'm') AND n.nspname = current_schema() \
     ORDER BY n.nspname, c.relname";

fn relay_list_tables_sql() -> &'static str {
    RELAY_LIST_TABLES_SQL
}

async fn relay_config(state: &AppState, project_id: Uuid, source: Source) -> Result<(nomi_relay_client::RelayConfig, &'static str), ApiError> {
    let env = crate::relay_ops::relay_env(source == Source::Production);
    if let Some(stack) = crate::project_relays::stack(&state.pool, project_id, env)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        if stack.state != crate::project_relays::READY {
            if stack.state == crate::project_relays::SLEEPING && env == crate::relay_backend::DEV {
                if let Some(shipyard) = state.shipyard.clone() {
                    crate::relay_backend::wake_in_background(
                        state.pool.clone(),
                        state.http_client.clone(),
                        shipyard,
                        state.settings_key,
                        project_id,
                    );
                }
            }
            return Err((StatusCode::SERVICE_UNAVAILABLE, crate::project_relays::unavailable(&stack)));
        }
    }
    let config = crate::project_relays::for_request(&state.pool, Some(&state.settings_key), project_id, env)
        .await?
        .ok_or((StatusCode::SERVICE_UNAVAILABLE, "this project is on Relay, and Relay isn't set up on this Nomi".to_string()))?;
    Ok((config, env))
}

fn parse_pg_string_array(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        Some(Value::String(text)) => {
            let inner = text.trim().trim_start_matches('{').trim_end_matches('}');
            if inner.is_empty() {
                Vec::new()
            } else {
                inner
                    .split(',')
                    .map(|part| part.trim().trim_matches('"').to_string())
                    .filter(|part| !part.is_empty())
                    .collect()
            }
        }
        _ => Vec::new(),
    }
}

fn tables_from_relay_query(value: &Value) -> Option<Vec<Table>> {
    let rows = value.get("rows")?.as_array()?;
    let mut tables = Vec::with_capacity(rows.len());
    for row in rows {
        let cols = row.as_array()?;
        let schema = cols.first().and_then(Value::as_str).unwrap_or("public").to_string();
        let name = cols.get(1).and_then(Value::as_str)?.to_string();
        let rows_estimate = cols
            .get(2)
            .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
            .unwrap_or(-1);
        let primary_key = parse_pg_string_array(cols.get(3));
        tables.push(Table { schema, name, rows_estimate, primary_key });
    }
    Some(tables)
}

fn tables_from_relay_describe(value: &Value) -> Vec<Table> {
    let Some(list) = value.get("tables").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|item| {
            let name = item.get("name").and_then(Value::as_str)?.to_string();
            let schema = item.get("schema").and_then(Value::as_str).unwrap_or("public").to_string();
            let rows_estimate = item
                .get("rows_estimate")
                .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
                .unwrap_or(-1);
            let primary_key = parse_pg_string_array(item.get("primary_key"));
            Some(Table { schema, name, rows_estimate, primary_key })
        })
        .collect()
}

async fn relay_list_tables(
    http: &reqwest::Client,
    config: &nomi_relay_client::RelayConfig,
    project_id: Uuid,
    env: &str,
) -> Result<Vec<Table>, ApiError> {
    let relay = nomi_relay_client::Relay::new(http, config);
    match relay.query(project_id, env, relay_list_tables_sql(), true).await {
        Ok(answer) => {
            if let Some(tables) = tables_from_relay_query(&answer) {
                return Ok(tables);
            }
        }
        Err(nomi_relay_client::RelayError::Rejected { .. }) => {}
        Err(e) => return Err(crate::relay_ops::relay_error(e)),
    }
    let schema = relay.describe(project_id, env).await.map_err(crate::relay_ops::relay_error)?;
    Ok(tables_from_relay_describe(&schema))
}

/// `GET /api/projects/:id/database?source=`: where the database is (no password).
pub async fn info(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<SourceQuery>,
) -> Result<Json<DatabaseInfo>, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    if crate::relay_ops::on_relay(&state.pool, project_id).await? {
        let (config, env) = relay_config(&state, project_id, query.source).await?;
        let found = nomi_relay_client::Relay::new(&state.http_client, &config)
            .backend(project_id)
            .await
            .map_err(crate::relay_ops::relay_error)?;
        let keys = found
            .environment(env)
            .ok_or((StatusCode::NOT_FOUND, format!("the project's backend has no {env} environment")))?;
        return Ok(Json(describe(&keys.url, query.source)));
    }
    let url = owner_url(&state, project_id, query.source).await?;
    Ok(Json(describe(&url, query.source)))
}

#[derive(Serialize)]
pub struct Credentials {
    pub url: String,
}

/// `POST /api/projects/:id/database/credentials?source=`: the full login, for the admin's own
/// database client.
pub async fn credentials(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<SourceQuery>,
) -> Result<Json<Credentials>, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    tracing::info!(%project_id, user = %claims.sub, "database login revealed");
    Ok(Json(Credentials { url: owner_url(&state, project_id, query.source).await? }))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Table {
    pub schema: String,
    pub name: String,
    /// Postgres' estimate; -1 before the table was first analyzed.
    pub rows_estimate: i64,
    /// The primary key's columns, which pick out one row to edit; empty when it has none.
    pub primary_key: Vec<String>,
}

/// `GET /api/projects/:id/database/tables?source=`
pub async fn tables(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<SourceQuery>,
) -> Result<Json<Vec<Table>>, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    if crate::relay_ops::on_relay(&state.pool, project_id).await? {
        let (config, env) = relay_config(&state, project_id, query.source).await?;
        return Ok(Json(relay_list_tables(&state.http_client, &config, project_id, env).await?));
    }
    let url = owner_url(&state, project_id, query.source).await?;
    Ok(Json(list_tables(&url).await?))
}

/// The tables in the database at `url`.
pub(crate) async fn list_tables(url: &str) -> Result<Vec<Table>, ApiError> {
    let mut conn = connect(url).await?;
    let tables: Vec<Table> = sqlx::query_as(LIST_TABLES_SQL)
        .fetch_all(&mut conn)
        .await
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
    Ok(tables)
}

#[derive(Deserialize)]
pub struct QueryRequest {
    pub sql: String,
    #[serde(default)]
    pub source: Source,
}

#[derive(Serialize, Deserialize, Default)]
pub struct QueryResult {
    #[serde(default)]
    pub columns: Vec<String>,
    #[serde(default)]
    pub rows: Vec<Vec<Value>>,
    /// More rows matched than are shown.
    #[serde(default)]
    pub truncated: bool,
    /// For statements that change data.
    #[serde(default)]
    pub rows_affected: Option<u64>,
    #[serde(default)]
    pub took_ms: u128,
}

/// Whether the statement returns rows and can be wrapped to read them as JSON.
fn reads_rows(sql: &str) -> bool {
    let first = sql
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("--"))
        .collect::<Vec<_>>()
        .join(" ");
    let word = first.split(|c: char| c.is_whitespace() || c == '(').find(|w| !w.is_empty()).unwrap_or_default().to_lowercase();
    matches!(word.as_str(), "select" | "with" | "table" | "values")
}

/// `POST /api/projects/:id/database/query`: runs SQL as the database's owner. Reads return up
/// to 500 rows; statements time out after 15 seconds.
pub async fn run_query(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<QueryRequest>,
) -> Result<Json<QueryResult>, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    let sql = req.sql.trim().trim_end_matches(';').trim().to_string();
    if sql.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "write a query first".to_string()));
    }
    if crate::relay_ops::on_relay(&state.pool, project_id).await? {
        let (config, env) = relay_config(&state, project_id, req.source).await?;
        let raw = nomi_relay_client::Relay::new(&state.http_client, &config)
            .query(project_id, env, &sql, false)
            .await
            .map_err(crate::relay_ops::relay_error)?;
        let result: QueryResult = serde_json::from_value(raw)
            .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Relay returned an unexpected query answer: {e}")))?;
        return Ok(Json(result));
    }
    let url = owner_url(&state, project_id, req.source).await?;
    Ok(Json(execute_sql(&url, &sql, Access::ReadWrite).await?))
}

/// Whether a statement may change data. Agents only ever read: the database refuses writes in a
/// read-only transaction, whatever the statement is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    ReadWrite,
    ReadOnly,
}

/// Runs `sql` on the database at `url`: reads return up to `MAX_ROWS` rows, statements time out
/// after `STATEMENT_TIMEOUT_SECS`.
pub(crate) async fn execute_sql(url: &str, sql: &str, access: Access) -> Result<QueryResult, ApiError> {
    if access == Access::ReadOnly && !reads_rows(sql) {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "only reads are allowed here (SELECT, WITH, TABLE or VALUES)".to_string()));
    }
    let mut conn = connect(url).await?;
    let started = Instant::now();
    let sql_error = |e: sqlx::Error| match e {
        sqlx::Error::Database(db) => (StatusCode::UNPROCESSABLE_ENTITY, db.message().to_string()),
        other => (StatusCode::UNPROCESSABLE_ENTITY, other.to_string()),
    };
    let mut tx = conn.begin().await.map_err(internal("failed to start the query"))?;
    tx.execute(format!("SET LOCAL statement_timeout = '{STATEMENT_TIMEOUT_SECS}s'").as_str())
        .await
        .map_err(sql_error)?;
    if access == Access::ReadOnly {
        tx.execute("SET TRANSACTION READ ONLY").await.map_err(sql_error)?;
    }
    let mut result = QueryResult::default();
    if reads_rows(sql) {
        let described = (&mut *tx).describe(sql).await.map_err(sql_error)?;
        result.columns = described.columns().iter().map(|c| sqlx::Column::name(c).to_string()).collect();
        let wrapped = format!("SELECT row_to_json(t)::text FROM ({sql}) t LIMIT {}", MAX_ROWS + 1);
        let rows = sqlx::query(&wrapped).fetch_all(&mut *tx).await.map_err(sql_error)?;
        result.truncated = rows.len() > MAX_ROWS;
        for row in rows.into_iter().take(MAX_ROWS) {
            let text: String = row.try_get(0).map_err(sql_error)?;
            let object: serde_json::Map<String, Value> = serde_json::from_str(&text).unwrap_or_default();
            result.rows.push(result.columns.iter().map(|c| object.get(c).cloned().unwrap_or(Value::Null)).collect());
        }
    } else {
        let done = tx.execute(sql).await.map_err(sql_error)?;
        result.rows_affected = Some(done.rows_affected());
    }
    tx.commit().await.map_err(sql_error)?;
    result.took_ms = started.elapsed().as_millis();
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{parse_pg_string_array, reads_rows, tables_from_relay_describe, tables_from_relay_query};
    use serde_json::json;

    #[test]
    fn tells_reads_from_writes() {
        assert!(reads_rows("SELECT * FROM task"));
        assert!(reads_rows("-- recent\n  with x as (select 1) select * from x"));
        assert!(reads_rows("(select 1)"));
        assert!(!reads_rows("insert into task (title) values ('a')"));
        assert!(!reads_rows("DELETE FROM task"));
        assert!(!reads_rows("create table t (id int)"));
    }

    #[test]
    fn parses_relay_table_rows_and_describe_fallback() {
        assert_eq!(parse_pg_string_array(Some(&json!(["id", "org_id"]))), vec!["id", "org_id"]);
        assert_eq!(parse_pg_string_array(Some(&json!("{id,\"user_id\"}"))), vec!["id", "user_id"]);
        assert!(parse_pg_string_array(Some(&json!("{}"))).is_empty());

        let queried = tables_from_relay_query(&json!({
            "columns": ["schema", "name", "rows_estimate", "primary_key"],
            "rows": [
                ["public", "todos", 42, ["id"]],
                ["public", "notes", "7", "{id}"]
            ]
        }))
        .unwrap();
        assert_eq!(queried.len(), 2);
        assert_eq!(queried[0].schema, "public");
        assert_eq!(queried[0].name, "todos");
        assert_eq!(queried[0].rows_estimate, 42);
        assert_eq!(queried[0].primary_key, vec!["id"]);
        assert_eq!(queried[1].rows_estimate, 7);
        assert_eq!(queried[1].primary_key, vec!["id"]);

        let described = tables_from_relay_describe(&json!({
            "tables": [{ "name": "orders" }, { "schema": "app", "name": "items", "rows_estimate": 12, "primary_key": ["id"] }]
        }));
        assert_eq!(described.len(), 2);
        assert_eq!(described[0].schema, "public");
        assert_eq!(described[0].name, "orders");
        assert_eq!(described[0].rows_estimate, -1);
        assert_eq!(described[1].schema, "app");
        assert_eq!(described[1].rows_estimate, 12);
        assert_eq!(described[1].primary_key, vec!["id"]);
    }

    #[test]
    fn owner_url_cache_caches_per_source_and_expires_after_ttl() {
        use super::{OwnerUrlCache, Source};
        use std::time::Duration;
        use uuid::Uuid;

        let cache = OwnerUrlCache::new(Duration::from_millis(25));
        let project_id = Uuid::new_v4();

        assert_eq!(cache.get(project_id, Source::Development), None);
        cache.put(project_id, Source::Development, "postgres://dev".to_string());
        cache.put(project_id, Source::Production, "postgres://prod".to_string());

        assert_eq!(cache.get(project_id, Source::Development).as_deref(), Some("postgres://dev"));
        assert_eq!(cache.get(project_id, Source::Production).as_deref(), Some("postgres://prod"));

        std::thread::sleep(Duration::from_millis(35));
        assert_eq!(cache.get(project_id, Source::Development), None);
        assert_eq!(cache.get(project_id, Source::Production), None);
    }

    #[test]
    fn relay_table_listing_scopes_to_current_schema() {
        let sql = super::relay_list_tables_sql();
        assert!(
            sql.contains("n.nspname = current_schema()"),
            "Relay table listing must scope to current_schema() to avoid listing other projects' schemas: {sql}"
        );
    }
}

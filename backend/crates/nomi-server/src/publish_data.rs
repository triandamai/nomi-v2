use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::Duration;

use axum::http::{header, StatusCode};
use futures_util::future::join_all;
use nomi_relay_client::{EnvironmentKeys, Relay, RelayConfig};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::project_ops::ShipyardAccess;
use crate::project_relays;
use crate::publish_check::tables::{about_people, Table};
use crate::relay_backend::{wait_until_ready, Deps, BACKEND_READY_WAIT, DEV, PRODUCTION};
use crate::relay_ops::{apply_before_publish, on_relay, relay_error};
use crate::routes::deploy::{internal, ApiError};
use crate::share_door::percent_decoded;
use crate::shipyard::notify_admins;

const MOST_ROWS: i64 = 5_000;
const ROWS_AT_ONCE: i64 = 500;
const LARGEST_WRITE: usize = 1024 * 1024;
const MOST_FILES: usize = 300;
const LARGEST_FILE: usize = 20 * 1024 * 1024;
const FILES_AT_ONCE: usize = 4;
const FILE_TIMEOUT: Duration = Duration::from_secs(30);

const FACTS: &str = "select c.relname::text as name, \
    (select json_agg(a.attname order by a.attnum) from pg_attribute a where a.attrelid = c.oid and a.attnum > 0 and not a.attisdropped and a.attgenerated = '') as columns, \
    (select json_agg(a.attname) from pg_attribute a where a.attrelid = c.oid and a.attnum > 0 and not a.attisdropped and pg_get_serial_sequence(quote_ident(c.relname), a.attname) is not null) as counters, \
    exists (select 1 from pg_index i where i.indrelid = c.oid and i.indisunique) as keyed, \
    (select json_agg(json_build_object('to', r.relname, 'here', r.relnamespace = c.relnamespace, \
        'columns', (select json_agg(a.attname) from pg_attribute a where a.attrelid = c.oid and a.attnum = any(f.conkey)), \
        'may_be_empty', (select json_agg(a.attname) from pg_attribute a where a.attrelid = c.oid and a.attnum = any(f.conkey) and not a.attnotnull))) \
     from pg_constraint f join pg_class r on r.oid = f.confrelid where f.conrelid = c.oid and f.contype = 'f') as links \
    from pg_class c where c.relnamespace = current_schema()::regnamespace and c.relkind in ('r', 'p') and not c.relispartition order by c.relname";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cannot {
    Accounts,
    TooMany,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DataTable {
    pub name: String,
    pub rows: i64,
    pub suggested: bool,
    pub cannot: Option<Cannot>,
    pub needs: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Facts {
    name: String,
    columns: Option<Vec<String>>,
    counters: Option<Vec<String>>,
    keyed: bool,
    links: Option<Vec<Link>>,
}

#[derive(Debug, Clone, Deserialize)]
struct Link {
    to: String,
    here: bool,
    columns: Vec<String>,
    may_be_empty: Option<Vec<String>>,
}

impl Link {
    fn needed(&self) -> bool {
        self.may_be_empty.is_none()
    }
}

impl Facts {
    fn links(&self) -> impl Iterator<Item = &Link> {
        self.links.iter().flatten()
    }

    fn account_columns(&self) -> impl Iterator<Item = &String> {
        self.links().filter(|link| !link.here).flat_map(|link| &link.columns)
    }
}

pub(crate) struct TestData {
    pub described: Vec<Table>,
    http: reqwest::Client,
    config: RelayConfig,
    project_id: Uuid,
}

pub(crate) async fn nothing_live_yet(pool: &PgPool, project_id: Uuid) -> Result<bool, ApiError> {
    sqlx::query_scalar("SELECT NOT EXISTS (SELECT 1 FROM project_publishes WHERE project_id = $1 AND environment = 'production' AND status = 'succeeded')")
        .bind(project_id)
        .fetch_one(pool)
        .await
        .map_err(internal("failed to look at the earlier publishes"))
}

fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn text(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn list(names: &[&str]) -> String {
    names.iter().map(|name| quoted(name)).collect::<Vec<_>>().join(", ")
}

async fn rows(relay: &Relay<'_>, project_id: Uuid, env: &str, sql: &str, only_reads: bool) -> Result<Vec<HashMap<String, Value>>, ApiError> {
    let answer = relay.query(project_id, env, sql, only_reads).await.map_err(relay_error)?;
    let columns: Vec<String> = serde_json::from_value(answer["columns"].clone()).unwrap_or_default();
    let rows: Vec<Vec<Value>> = serde_json::from_value(answer["rows"].clone()).unwrap_or_default();
    Ok(rows.into_iter().map(|row| columns.iter().cloned().zip(row).collect()).collect())
}

struct Counted {
    rows: i64,
    people: i64,
}

impl TestData {
    pub(crate) async fn of(state: &impl ShipyardAccess, project_id: Uuid) -> Result<Option<Self>, ApiError> {
        if !on_relay(state.pool(), project_id).await? {
            return Ok(None);
        }
        let key = state.settings_key();
        if let (Some(shipyard), Some(settings_key)) = (state.shipyard(), &key) {
            let deps = Deps { pool: state.pool(), http: state.http_client(), shipyard, settings_key };
            wait_until_ready(&deps, project_id, BACKEND_READY_WAIT).await.map_err(|why| (StatusCode::SERVICE_UNAVAILABLE, why))?;
        }
        let Some(config) = project_relays::for_request(state.pool(), key.as_ref(), project_id, DEV).await? else { return Ok(None) };
        let schema = Relay::new(state.http_client(), &config).describe(project_id, DEV).await.map_err(relay_error)?;
        let described = serde_json::from_value(schema["tables"].clone()).map_err(internal("failed to read the app's tables"))?;
        Ok(Some(Self { described, http: state.http_client().clone(), config, project_id }))
    }

    fn relay(&self) -> Relay<'_> {
        Relay::new(&self.http, &self.config)
    }

    async fn facts(&self) -> Result<BTreeMap<String, Facts>, ApiError> {
        if self.described.is_empty() {
            return Ok(BTreeMap::new());
        }
        let found = rows(&self.relay(), self.project_id, DEV, FACTS, true).await?;
        let facts = found.into_iter().map(|row| serde_json::from_value::<Facts>(Value::Object(row.into_iter().collect())));
        let facts: Vec<Facts> = facts.collect::<Result<_, _>>().map_err(internal("failed to read how the app's tables hang together"))?;
        Ok(facts.into_iter().map(|one| (one.name.clone(), one)).collect())
    }

    async fn counted(&self, facts: &BTreeMap<String, Facts>) -> Result<HashMap<String, Counted>, ApiError> {
        if facts.is_empty() {
            return Ok(HashMap::new());
        }
        let count = |one: &Facts| {
            let people = one.account_columns().map(|column| format!("count(distinct {})", quoted(column))).collect::<Vec<_>>().join(", ");
            format!("select {} as name, count(*) as rows, greatest(0, {}) as people from {}", text(&one.name), if people.is_empty() { "0" } else { &people }, quoted(&one.name))
        };
        let sql = facts.values().map(count).collect::<Vec<_>>().join(" union all ");
        let number = |row: &HashMap<String, Value>, name: &str| row.get(name).and_then(Value::as_i64).unwrap_or_default();
        let found = rows(&self.relay(), self.project_id, DEV, &sql, true).await?;
        Ok(found.iter().filter_map(|row| Some((row.get("name")?.as_str()?.to_string(), Counted { rows: number(row, "rows"), people: number(row, "people") }))).collect())
    }

    pub(crate) async fn tables(&self) -> Result<Vec<DataTable>, ApiError> {
        let facts = self.facts().await?;
        let counted = self.counted(&facts).await?;
        let personal: BTreeSet<&str> = self.described.iter().filter(|table| about_people(table)).map(|table| table.name.as_str()).collect();
        Ok(offered(&facts, &counted, &personal))
    }
}

fn offered(facts: &BTreeMap<String, Facts>, counted: &HashMap<String, Counted>, personal: &BTreeSet<&str>) -> Vec<DataTable> {
    let rows = |name: &str| counted.get(name).map_or(0, |counted| counted.rows);
    let filled = facts.keys().filter(|name| rows(name) > 0);
    filled
        .map(|name| {
            let cannot = cannot(name, facts, &rows, &mut BTreeSet::new());
            let one_person = |name: &str| counted.get(name).is_none_or(|counted| counted.people <= 1);
            let mut needs = needed_with(name, facts);
            let plain = needs.iter().all(|one| !personal.contains(one.as_str()) && one_person(one));
            needs.retain(|one| one != name && rows(one) > 0);
            DataTable { name: name.clone(), rows: rows(name), suggested: cannot.is_none() && plain, cannot, needs: needs.into_iter().collect() }
        })
        .collect()
}

fn cannot(name: &str, facts: &BTreeMap<String, Facts>, rows: &impl Fn(&str) -> i64, seen: &mut BTreeSet<String>) -> Option<Cannot> {
    if !seen.insert(name.to_string()) {
        return None;
    }
    if rows(name) > MOST_ROWS {
        return Some(Cannot::TooMany);
    }
    let one = facts.get(name)?;
    one.links().filter(|link| link.needed()).find_map(|link| if link.here { cannot(&link.to, facts, rows, seen) } else { Some(Cannot::Accounts) })
}

fn needed_with(name: &str, facts: &BTreeMap<String, Facts>) -> BTreeSet<String> {
    let (mut found, mut ahead) = (BTreeSet::new(), vec![name.to_string()]);
    while let Some(next) = ahead.pop() {
        if let Some(one) = facts.get(&next).filter(|_| found.insert(next)) {
            ahead.extend(one.links().filter(|link| link.here && link.needed()).map(|link| link.to.clone()));
        }
    }
    found
}

fn in_order(chosen: &BTreeSet<String>, facts: &BTreeMap<String, Facts>) -> Vec<String> {
    fn place(name: &str, chosen: &BTreeSet<String>, facts: &BTreeMap<String, Facts>, seen: &mut BTreeSet<String>, order: &mut Vec<String>) {
        if !chosen.contains(name) || !seen.insert(name.to_string()) {
            return;
        }
        for link in facts[name].links().filter(|link| link.here) {
            place(&link.to, chosen, facts, seen, order);
        }
        order.push(name.to_string());
    }
    let (mut seen, mut order) = (BTreeSet::new(), Vec::new());
    chosen.iter().for_each(|name| place(name, chosen, facts, &mut seen, &mut order));
    order
}

pub(crate) async fn suggested(state: &impl ShipyardAccess, project_id: Uuid, environment: &str) -> Result<Vec<String>, ApiError> {
    let koda_builds: bool = sqlx::query_scalar("SELECT build_order = 'build_first' FROM projects WHERE id = $1").bind(project_id).fetch_one(state.pool()).await.map_err(internal("failed to read the project"))?;
    if !koda_builds || environment != PRODUCTION || !nothing_live_yet(state.pool(), project_id).await? {
        return Ok(Vec::new());
    }
    let Some(data) = TestData::of(state, project_id).await? else { return Ok(Vec::new()) };
    Ok(data.tables().await?.into_iter().filter(|table| table.suggested).map(|table| table.name).collect())
}

pub(crate) async fn make_live_data_ready(
    state: &impl ShipyardAccess,
    project_id: Uuid,
    environment: &str,
    live: Option<&RelayConfig>,
    files: &[(String, Vec<u8>)],
    agent: Option<&str>,
    tables: &[String],
) -> Result<(), ApiError> {
    if let Err(refused) = apply_before_publish(state.pool(), state.http_client(), live, project_id, files).await {
        if agent.is_some() {
            notify_admins(state.pool(), project_id, "backend_failed", &refused.1).await;
        }
        return Err(refused);
    }
    if tables.is_empty() || environment != PRODUCTION {
        return Ok(());
    }
    let brought = copy(state, project_id, tables).await.map_err(|why| (StatusCode::BAD_GATEWAY, format!("the data couldn't be brought along, so nothing was published: {why}")))?;
    tracing::info!(%project_id, brought, "test data brought to the live app");
    Ok(())
}

pub(crate) async fn copy(state: &impl ShipyardAccess, project_id: Uuid, tables: &[String]) -> Result<u64, String> {
    let said = |(_, why): ApiError| why;
    if !nothing_live_yet(state.pool(), project_id).await.map_err(said)? {
        return Ok(0);
    }
    let Some(data) = TestData::of(state, project_id).await.map_err(said)? else { return Ok(0) };
    let Some(live) = project_relays::for_request(state.pool(), state.settings_key().as_ref(), project_id, PRODUCTION).await.map_err(said)? else { return Ok(0) };
    let facts = data.facts().await.map_err(said)?;
    let possible: BTreeSet<String> = data.tables().await.map_err(said)?.into_iter().filter(|table| table.cannot.is_none()).map(|table| table.name).collect();
    let chosen: BTreeSet<String> = tables.iter().filter(|name| possible.contains(*name)).flat_map(|name| needed_with(name, &facts)).collect();
    if chosen.is_empty() {
        return Ok(0);
    }
    let from = data.relay().backend(project_id).await.map_err(relay_error).map_err(said)?;
    let relay = Relay::new(state.http_client(), &live);
    let to = relay.backend(project_id).await.map_err(relay_error).map_err(said)?;
    let (Some(from), Some(to)) = (from.environment(DEV), to.environment(PRODUCTION)) else { return Err("the live database has no address yet".to_string()) };
    let mut moving = Moving { data: &data, live: relay, from, to, project_id, pictures: BTreeSet::new() };
    let order = in_order(&chosen, &facts);
    for name in order.iter().rev() {
        moving.clear(name).await;
    }
    let mut brought = 0;
    for name in &order {
        brought += moving.table(&facts[name], &chosen).await.map_err(said)?;
    }
    moving.pictures().await;
    Ok(brought)
}

struct Moving<'a> {
    data: &'a TestData,
    live: Relay<'a>,
    from: &'a EnvironmentKeys,
    to: &'a EnvironmentKeys,
    project_id: Uuid,
    pictures: BTreeSet<Picture>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Picture {
    bucket: Option<String>,
    path: String,
}

impl Moving<'_> {
    async fn table(&mut self, facts: &Facts, chosen: &BTreeSet<String>) -> Result<u64, ApiError> {
        let table = quoted(&facts.name);
        let left_empty: BTreeSet<&String> = facts.links().filter(|link| !link.here || !chosen.contains(&link.to)).flat_map(|link| link.may_be_empty.iter().flatten()).collect();
        let columns: Vec<&str> = facts.columns.iter().flatten().filter(|column| !left_empty.contains(column)).map(String::as_str).collect();
        if columns.is_empty() || (!facts.keyed && !self.is_empty(&table).await?) {
            return Ok(0);
        }
        let columns = list(&columns);
        let mut brought = 0;
        for page in 0.. {
            let sql = format!("select row_to_json(x)::text as line from (select {columns} from {table} order by ctid limit {ROWS_AT_ONCE} offset {}) x", page * ROWS_AT_ONCE);
            let read = rows(&self.data.relay(), self.project_id, DEV, &sql, true).await?;
            let last = (read.len() as i64) < ROWS_AT_ONCE;
            let lines: Vec<String> = read.into_iter().filter_map(|mut row| row.remove("line")).filter_map(|line| line.as_str().map(str::to_string)).collect();
            lines.iter().filter_map(|line| serde_json::from_str(line).ok()).for_each(|row: Value| pictures_in(&row, &mut self.pictures));
            for lines in in_writes(lines) {
                let lines = lines.join(",").replace(&self.from.url, &self.to.url);
                let sql = format!("insert into {table} ({columns}) overriding system value select {columns} from json_populate_recordset(null::{table}, {}) on conflict do nothing", text(&format!("[{lines}]")));
                let done = self.live.query(self.project_id, PRODUCTION, &sql, false).await.map_err(relay_error)?;
                brought += done["rows_affected"].as_u64().unwrap_or_default();
            }
            if last {
                break;
            }
        }
        for counter in facts.counters.iter().flatten() {
            let sql = format!("select setval(pg_get_serial_sequence({}, {}), max({})) as next from {table} having count(*) > 0", text(&table), text(counter), quoted(counter));
            rows(&self.live, self.project_id, PRODUCTION, &sql, false).await?;
        }
        Ok(brought)
    }

    async fn clear(&self, name: &str) {
        if let Err(why) = self.live.query(self.project_id, PRODUCTION, &format!("delete from {}", quoted(name)), false).await {
            tracing::warn!(project_id = %self.project_id, table = name, %why, "what the setup put in a live table stays next to the owner's rows");
        }
    }

    async fn is_empty(&self, table: &str) -> Result<bool, ApiError> {
        Ok(rows(&self.live, self.project_id, PRODUCTION, &format!("select 1 as one from {table} limit 1"), true).await?.is_empty())
    }

    async fn pictures(&self) {
        let buckets: Vec<String> = match self.data.relay().describe(self.project_id, DEV).await {
            Ok(schema) => schema["buckets"].as_array().into_iter().flatten().filter_map(|bucket| bucket["name"].as_str().map(str::to_string)).collect(),
            Err(_) => return,
        };
        let mut places: Vec<(String, String)> = Vec::new();
        for picture in &self.pictures {
            match &picture.bucket {
                Some(bucket) => places.push((bucket.clone(), picture.path.clone())),
                None => places.extend(buckets.iter().map(|bucket| (bucket.clone(), picture.path.clone()))),
            }
        }
        places.truncate(MOST_FILES);
        for some in places.chunks(FILES_AT_ONCE) {
            let moves: Vec<_> = some.iter().map(|(bucket, path)| self.picture(bucket, path)).collect();
            for why in join_all(moves).await.into_iter().filter_map(Result::err) {
                tracing::warn!(project_id = %self.project_id, %why, "a picture didn't come along to the live app");
            }
        }
    }

    async fn picture(&self, bucket: &str, path: &str) -> Result<(), reqwest::Error> {
        let (Some(from), Some(to)) = (place(self.from, bucket, path), place(self.to, bucket, path)) else { return Ok(()) };
        let http = &self.data.http;
        let found = http.get(from).header("apikey", &self.from.service_key).timeout(FILE_TIMEOUT).send().await?;
        if !found.status().is_success() || found.content_length().is_some_and(|length| length > LARGEST_FILE as u64) {
            return Ok(());
        }
        let kind = found.headers().get(header::CONTENT_TYPE).cloned();
        let mut write = http.put(to).header("apikey", &self.to.service_key).timeout(FILE_TIMEOUT);
        if let Some(kind) = kind {
            write = write.header(header::CONTENT_TYPE, kind);
        }
        let written = write.body(found.bytes().await?).send().await?;
        if written.status() == StatusCode::CONFLICT { Ok(()) } else { written.error_for_status().map(|_| ()) }
    }
}

fn place(keys: &EnvironmentKeys, bucket: &str, path: &str) -> Option<reqwest::Url> {
    let mut place = reqwest::Url::parse(&keys.url).ok()?;
    place.path_segments_mut().ok()?.pop_if_empty().extend(["storage", "object", bucket]).extend(path.split('/'));
    Some(place)
}

fn in_writes(lines: Vec<String>) -> Vec<Vec<String>> {
    let (mut writes, mut size): (Vec<Vec<String>>, usize) = (Vec::new(), 0);
    for line in lines {
        if writes.is_empty() || size + line.len() > LARGEST_WRITE {
            writes.push(Vec::new());
            size = 0;
        }
        size += line.len();
        writes.last_mut().expect("just made").push(line);
    }
    writes
}

fn pictures_in(value: &Value, found: &mut BTreeSet<Picture>) {
    match value {
        Value::String(said) => found.extend(picture(said)),
        Value::Array(all) => all.iter().for_each(|one| pictures_in(one, found)),
        Value::Object(all) => all.values().for_each(|one| pictures_in(one, found)),
        _ => {}
    }
}

fn picture(said: &str) -> Option<Picture> {
    let plain = said.split(['?', '#']).next()?;
    if let Some((_, place)) = plain.split_once("/storage/public/").or_else(|| plain.split_once("/storage/object/")) {
        let (bucket, path) = place.split_once('/')?;
        return Some(Picture { bucket: Some(percent_decoded(bucket)), path: percent_decoded(path) });
    }
    let (name, kind) = said.rsplit_once('.')?;
    let a_file = !name.is_empty() && !said.contains("://") && !said.starts_with(['/', '.']) && said.len() < 300 && !said.contains(char::is_whitespace);
    (a_file && (2..=5).contains(&kind.len()) && kind.chars().all(|c| c.is_ascii_alphanumeric()) && kind.chars().any(|c| c.is_ascii_alphabetic())).then(|| Picture { bucket: None, path: said.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(all: &[(&str, &[(&str, bool, bool)])]) -> BTreeMap<String, Facts> {
        let link = |(to, here, needed): &(&str, bool, bool)| Link { to: to.to_string(), here: *here, columns: vec![format!("{to}_id")], may_be_empty: (!needed).then(|| vec![format!("{to}_id")]) };
        all.iter().map(|(name, links)| (name.to_string(), Facts { name: name.to_string(), links: Some(links.iter().map(link).collect()), ..Facts::default() })).collect()
    }

    fn counted(all: &[(&str, i64, i64)]) -> HashMap<String, Counted> {
        all.iter().map(|(name, rows, people)| (name.to_string(), Counted { rows: *rows, people: *people })).collect()
    }

    #[test]
    fn only_what_the_owner_filled_in_is_suggested() {
        let facts = facts(&[
            ("category", &[]),
            ("empty", &[]),
            ("item", &[("order", true, true)]),
            ("log", &[]),
            ("note", &[("users", false, false)]),
            ("order", &[]),
            ("product", &[("category", true, true), ("users", false, false)]),
            ("wish", &[("list", true, true)]),
            ("list", &[("users", false, true)]),
        ]);
        let counted = counted(&[("category", 3, 0), ("item", 4, 0), ("log", 9_000, 0), ("note", 2, 2), ("order", 2, 0), ("product", 24, 1), ("wish", 1, 0), ("list", 1, 1)]);
        let offered = offered(&facts, &counted, &BTreeSet::from(["order"]));
        let told: Vec<(&str, bool, Option<Cannot>)> = offered.iter().map(|table| (table.name.as_str(), table.suggested, table.cannot)).collect();
        assert_eq!(
            told,
            [
                ("category", true, None),
                ("item", false, None),
                ("list", false, Some(Cannot::Accounts)),
                ("log", false, Some(Cannot::TooMany)),
                ("note", false, None),
                ("order", false, None),
                ("product", true, None),
                ("wish", false, Some(Cannot::Accounts)),
            ]
        );
        assert_eq!(offered.iter().find(|table| table.name == "product").unwrap().needs, ["category"]);
    }

    #[test]
    fn a_table_goes_after_the_ones_it_points_to_even_in_a_circle() {
        let facts = facts(&[("a", &[("c", true, true)]), ("b", &[("b", true, false)]), ("c", &[("b", true, true)]), ("x", &[("y", true, true)]), ("y", &[("x", true, false)])]);
        let all: BTreeSet<String> = facts.keys().cloned().collect();
        assert_eq!(in_order(&all, &facts), ["b", "c", "a", "y", "x"]);
        assert_eq!(needed_with("a", &facts), BTreeSet::from(["a", "b", "c"].map(String::from)));
    }

    #[test]
    fn pictures_are_known_by_address_or_by_name() {
        let named = |bucket: Option<&str>, path: &str| Some(Picture { bucket: bucket.map(String::from), path: path.into() });
        assert_eq!(picture("https://dev.kasir.test/storage/public/menu/es%20kopi.png?v=2"), named(Some("menu"), "es kopi.png"));
        assert_eq!(picture("menu/es-kopi.webp"), named(None, "menu/es-kopi.webp"));
        for not in ["Es kopi susu.", "https://images.test/a.png", "/static/logo.png", "18000.50", "Budi S.Kom", "../a.png"] {
            assert_eq!(picture(not), None, "{not}");
        }
    }

    #[test]
    fn a_large_page_is_written_in_parts() {
        let line = "x".repeat(LARGEST_WRITE / 2 - 10);
        assert_eq!(in_writes(vec![line.clone(), line.clone(), line]).iter().map(Vec::len).collect::<Vec<_>>(), [2, 1]);
        assert!(in_writes(Vec::new()).is_empty());
    }
}

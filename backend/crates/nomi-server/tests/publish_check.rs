mod support;
#[path = "support/data_service.rs"]
mod data_service;

use std::time::{Duration, Instant};

use axum::http::StatusCode;
use data_service::DataService;
use nomi_server::publish_start::{begin_within, Started};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use support::{App, Person};
use uuid::Uuid;
use wiremock::matchers::{method, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

const LOCKED: &str = "create table category (id bigint generated always as identity primary key, name text not null); \
    alter table category enable row level security; create policy see on category for select using (true); \
    create table product (id bigint generated always as identity primary key, category_id bigint not null references category(id), name text not null, price numeric(12,2) not null, photo text, tags text[], added_by uuid references nomi.users(id)); \
    alter table product enable row level security; create policy see on product for select using (true); \
    create table orders (id bigint generated always as identity primary key, customer uuid not null references nomi.users(id), phone text not null, total numeric not null); \
    alter table orders enable row level security; create policy own on orders using (customer = nomi.uid()) with check (customer = nomi.uid()); \
    create table walk_in (id uuid primary key default gen_random_uuid(), customer_name text not null, total numeric not null); \
    alter table walk_in enable row level security; create policy own on walk_in using (nomi.role() = 'service');";
const OPEN: &str = "create table pesanan (id bigint primary key, no_hp text); alter table pesanan enable row level security; create policy semua on pesanan for select using (true);";
const PHOTO: &[u8] = b"\x89PNG es kopi susu";

struct Shop {
    app: App,
    owner: Person,
    project: Uuid,
    session: Uuid,
    data: DataService,
    host: MockServer,
    state: nomi_server::app::AppState,
}

impl Shop {
    async fn open(pool: PgPool, migration: &str) -> Self {
        let nomis_own_tables = pool.connect_options().as_ref().clone().options([("search_path", "public")]);
        let pool = PgPoolOptions::new().max_connections(5).connect_with(nomis_own_tables).await.unwrap();
        let host = MockServer::start().await;
        let created = ResponseTemplate::new(201).set_body_json(json!({ "data": { "created": true, "ref": "sec-1" }, "error": null }));
        Mock::given(method("PUT")).respond_with(created).mount(&host).await;
        let taken = ResponseTemplate::new(202).set_body_json(json!({ "data": { "publish_id": "pub-1", "status": "running", "url": "https://kasir.apps.test", "warnings": [] }, "error": null }));
        Mock::given(method("POST")).and(path_regex(r"/envs/production/publish$")).respond_with(taken).mount(&host).await;
        let mut state = support::state(pool.clone());
        state.shipyard = Some(nomi_shipyard::ShipyardConfig { base_url: host.uri(), key: "ship_int_manage".into(), reveal_key: None, webhook_secret: None });
        let app = App::with_state(pool.clone(), state.clone());
        let owner = app.person("sari@acme.test").await;
        sqlx::query("INSERT INTO user_preferences (user_id, language) VALUES ($1, 'id') ON CONFLICT (user_id) DO UPDATE SET language = 'id'").bind(owner.id).execute(&pool).await.unwrap();
        let (project, session) = app.build_first(&owner, "Kasir Kopi Senja").await;
        let data = DataService::start(&pool).await;
        data.belongs_to(project).await;
        data.run("dev", migration).await;
        let shop = Self { app, owner, project, session, data, host, state };
        shop.write("package.json", r#"{"name":"kasir"}"#).await;
        shop.write("index.html", "<h1>Kasir</h1>").await;
        shop.write("nomi/migrations/0001_init.sql", migration).await;
        shop
    }

    async fn write(&self, file: &str, content: &str) {
        let (status, body) = self.app.send("PUT", &format!("/api/projects/{}/files/{file}", self.project), &self.owner, json!({ "content": content })).await;
        assert_eq!(status, StatusCode::OK, "{file}: {body}");
    }

    async fn check(&self) -> Value {
        let (status, check) = self.app.get(&format!("/api/projects/{}/deploy/check", self.project), &self.owner).await;
        assert_eq!(status, StatusCode::OK, "{check}");
        check
    }

    async fn publish(&self, tables: Value) -> (StatusCode, Value) {
        self.app.send("POST", &format!("/api/projects/{}/deploy/publish", self.project), &self.owner, json!({ "data_tables": tables })).await
    }

    async fn publish_answering_within(&self, wait: Duration) -> Result<Started, (StatusCode, String)> {
        begin_within(&self.state, self.project, self.owner.id, "production", &[], wait).await
    }

    async fn overview(&self) -> Value {
        self.app.get(&format!("/api/projects/{}/deploy", self.project), &self.owner).await.1
    }

    async fn overview_once(&self, ready: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..100 {
            let now = self.overview().await;
            if ready(&now) {
                return now;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("never got there: {}", self.overview().await);
    }

    /// How many chat messages say `what`. The publish is closed just before the chat hears of it, so
    /// this waits for the first one.
    async fn told_in_the_chat(&self, what: &str) -> i64 {
        for _ in 0..100 {
            let told: i64 = sqlx::query_scalar("SELECT count(*) FROM messages WHERE session_id = $1 AND content LIKE '%' || $2 || '%'").bind(self.session).bind(what).fetch_one(&self.app.pool).await.unwrap();
            if told > 0 {
                return told;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        0
    }

    async fn went_live(&self) {
        sqlx::query("INSERT INTO project_publishes (project_id, environment, status, manifest, files_version, created_by, url) VALUES ($1, 'production', 'succeeded', '{}', 1, $2, 'https://kasir.apps.test')")
            .bind(self.project)
            .bind(self.owner.id)
            .execute(&self.app.pool)
            .await
            .unwrap();
    }

    async fn fixes(&self) -> Vec<(String, bool)> {
        sqlx::query_as("SELECT text, free FROM turn_jobs WHERE session_id = $1 AND origin = 'self_fix'").bind(self.session).fetch_all(&self.app.pool).await.unwrap()
    }

    async fn sent_to_the_host(&self) -> usize {
        self.host.received_requests().await.unwrap().iter().filter(|request| request.url.path().ends_with("/publish")).count()
    }
}

fn item<'a>(check: &'a Value, id: &str) -> &'a Value {
    check["items"].as_array().unwrap().iter().find(|item| item["id"] == id).unwrap_or(&Value::Null)
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_open_table_stops_the_publish(pool: PgPool) {
    let shop = Shop::open(pool, OPEN).await;

    let check = shop.check().await;
    assert_eq!(check["ready"], false, "{check}");
    assert_eq!(item(&check, "tables_locked")["ok"], false, "{check}");
    assert_eq!(item(&check, "tables_locked")["detail"], "Tabel pesanan bisa dibaca semua orang");
    assert_eq!(item(&check, "no_secret_in_code"), &json!({ "id": "no_secret_in_code", "ok": true, "detail": null }));
    assert!(shop.fixes().await.is_empty(), "looking starts no work");

    let (status, refused) = shop.publish(json!([])).await;
    assert_eq!((status, &refused["error"], &refused["fixing"]), (StatusCode::CONFLICT, &json!("check_failed"), &json!(true)), "{refused}");
    assert_eq!(refused["check"]["items"], check["items"]);
    let (again, _) = shop.publish(json!([])).await;
    assert_eq!(again, StatusCode::CONFLICT);
    let fixes = shop.fixes().await;
    assert_eq!(fixes.len(), 1, "one fix, however often it is pressed: {fixes:?}");
    assert!(fixes[0].1 && fixes[0].0.contains("pesanan") && fixes[0].0.contains("nomi/migrations"), "{fixes:?}");
    assert_eq!(shop.sent_to_the_host().await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_secret_in_the_browser_code_is_found(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    let secret = "rahasia-midtrans-9f8e7d6c";
    let (status, body) = shop.app.send("PUT", &format!("/api/projects/{}/secrets/MIDTRANS_KEY", shop.project), &shop.owner, json!({ "value": secret })).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    shop.write("src/routes/bayar/+page.server.ts", &format!("const key = '{secret}';")).await;
    assert_eq!(item(&shop.check().await, "no_secret_in_code")["ok"], true, "the server's own file never reaches a browser");

    shop.write("src/lib/pay.ts", &format!("export const key = '{secret}';")).await;
    let check = shop.check().await;
    let found = item(&check, "no_secret_in_code");
    assert_eq!((&check["ready"], &found["ok"]), (&json!(false), &json!(false)), "{check}");
    assert_eq!(found["detail"], "Kunci rahasia MIDTRANS_KEY bisa dilihat siapa saja yang membuka aplikasinya");
    let kept: String = sqlx::query_scalar("SELECT to_jsonb(s)::text FROM project_secrets s WHERE project_id = $1 AND name = 'MIDTRANS_KEY'").bind(shop.project).fetch_one(&shop.app.pool).await.unwrap();
    assert!(!kept.contains(secret), "{kept}");
    let (status, refused) = shop.publish(json!([])).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let fixes = shop.fixes().await;
    assert!(fixes[0].0.contains("src/lib/pay.ts") && !fixes[0].0.contains(secret) && !refused.to_string().contains(secret), "{fixes:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn it_says_how_many_pictures_are_still_examples(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    assert_eq!(shop.check().await["example_pictures"], 0);
    for (name, state, by_hand) in [("bar", "made", false), ("kopi", "made", false), ("es-kopi", "made", false), ("teh", "failed", false), ("teras", "made", true)] {
        sqlx::query("INSERT INTO app_pictures (batch_id, project_id, session_id, user_id, paid_by, path, prompt, alt, shape, state, by_hand) VALUES (gen_random_uuid(), $1, $2, $3, $3, $4, 'x', 'x', '4:3', $5, $6)")
            .bind(shop.project)
            .bind(shop.session)
            .bind(shop.owner.id)
            .bind(format!("static/images/{name}.jpg"))
            .bind(state)
            .bind(by_hand)
            .execute(&shop.app.pool)
            .await
            .unwrap();
    }
    shop.write("src/routes/+page.svelte", r#"<Picture src="/images/bar.jpg" /><Picture src="/images/es-kopi.jpg" /><Picture src="/images/teh.jpg" /><Picture src="/images/teras.jpg" />"#).await;
    let check = shop.check().await;
    assert_eq!(check["example_pictures"], 2, "the ones still on a page, not the one that was swapped and not the one the person asked for");
    assert_eq!(check["ready"], true, "an example never stops a publish");
}

#[sqlx::test(migrations = "../../migrations")]
async fn menu_items_come_along_and_test_orders_do_not(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    let photo = format!("{}/storage/public/menu/kopi/es-kopi.png", shop.data.url("dev"));
    shop.data
        .run(
            "dev",
            &format!(
                "insert into nomi.users (id) values ('6f9619ff-8b86-d011-b42d-00c04fc964ff'); insert into category (name) values ('Kopi'), ('Makanan'); delete from category where id = 1; insert into category (name) values ('Teh'); \
                 insert into product (category_id, name, price, photo, tags, added_by) select 2 + n % 2, 'Kopi O''Neil ' || n, 18000.50 + n, case when n = 1 then '{photo}' when n = 2 then 'kopi/teh.png' end, array['es','manis'], '6f9619ff-8b86-d011-b42d-00c04fc964ff' from generate_series(1, 730) n; \
                 insert into orders (customer, phone, total) values ('6f9619ff-8b86-d011-b42d-00c04fc964ff', '0812', 36000); insert into walk_in (customer_name, total) values ('Budi Santoso', 18000);"
            ),
        )
        .await;
    shop.data.keep("dev", "menu/kopi/es-kopi.png", "image/png", PHOTO);
    shop.data.keep("dev", "menu/kopi/teh.png", "image/png", PHOTO);
    shop.data.keep("dev", "menu/nota/pesanan.png", "image/png", PHOTO);

    let check = shop.check().await;
    assert_eq!(check["ready"], true, "{check}");
    assert_eq!(check["data"]["first_publish"], true);
    assert_eq!(
        check["data"]["tables"],
        json!([
            { "name": "category", "rows": 2, "suggested": true, "cannot": null, "needs": [] },
            { "name": "orders", "rows": 1, "suggested": false, "cannot": "accounts", "needs": [] },
            { "name": "product", "rows": 730, "suggested": true, "cannot": null, "needs": ["category"] },
            { "name": "walk_in", "rows": 1, "suggested": false, "cannot": null, "needs": [] },
        ])
    );

    let (status, body) = shop.publish(json!(["product", "category"])).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(shop.sent_to_the_host().await, 1);
    assert_eq!(shop.data.all("select id, name from production.category order by id").await, shop.data.all("select id, name from dev.category order by id").await);
    let columns = "id, category_id, name, price, tags";
    assert_eq!(shop.data.all(&format!("select {columns} from production.product order by id")).await, shop.data.all(&format!("select {columns} from dev.product order by id")).await);
    let live = shop.data.all("select photo from production.product where photo is not null order by id").await;
    assert_eq!(live, json!([{ "photo": format!("{}/storage/public/menu/kopi/es-kopi.png", shop.data.url("production")) }, { "photo": "kopi/teh.png" }]));
    for path in ["menu/kopi/es-kopi.png", "menu/kopi/teh.png"] {
        assert_eq!(shop.data.file("production", path), Some(("image/png".to_string(), PHOTO.to_vec())), "{path}");
    }
    assert_eq!(shop.data.file("production", "menu/nota/pesanan.png"), None);
    assert_eq!(shop.data.all("select id from production.orders union all select 1 from production.walk_in").await, json!([]));
    shop.data.run("production", "insert into category (name) values ('Kue')").await;
    assert_eq!(shop.data.all("select max(id) as id from production.category").await, json!([{ "id": 4 }]), "the next one the shop adds gets its own number");
}

#[sqlx::test(migrations = "../../migrations")]
async fn what_a_chosen_table_leans_on_comes_with_it(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    shop.data.run("dev", "insert into category (name) values ('Kopi'); insert into product (category_id, name, price) values (1, 'Es kopi', 18000);").await;

    let (status, body) = shop.publish(json!(["product", "orders", "bukan_tabel"])).await;

    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(shop.data.all("select name from production.category union all select name from production.product").await, json!([{ "name": "Kopi" }, { "name": "Es kopi" }]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_second_publish_never_touches_live_data(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    shop.data.run("dev", "insert into category (name) values ('Kopi percobaan');").await;
    shop.data.run("production", LOCKED).await;
    shop.data.run("production", "insert into category (name) values ('Kopi');").await;
    shop.went_live().await;

    let check = shop.check().await;
    assert_eq!(check["data"], json!({ "first_publish": false, "tables": [] }));
    let (status, body) = shop.publish(json!(["category"])).await;

    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(shop.data.asked("production"), Vec::<String>::new());
    assert_eq!(shop.data.all("select name from production.category").await, json!([{ "name": "Kopi" }]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publish_that_is_tried_again_doubles_nothing(pool: PgPool) {
    let shop = Shop::open(pool, "create table jam_buka (hari text not null, jam text not null); alter table jam_buka enable row level security; create policy see on jam_buka for select using (true);").await;
    shop.data.run("dev", "insert into jam_buka values ('Senin', '08.00'), ('Selasa', '08.00');").await;

    for _ in 0..2 {
        let (status, body) = shop.publish(json!(["jam_buka"])).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        sqlx::query("UPDATE project_publishes SET status = 'failed', shipyard_publish_id = NULL WHERE project_id = $1").bind(shop.project).execute(&shop.app.pool).await.unwrap();
    }

    assert_eq!(shop.data.all("select count(*) as rows from production.jam_buka").await, json!([{ "rows": 2 }]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_live_menu_is_the_one_the_owner_sees_and_not_the_one_koda_started_with(pool: PgPool) {
    let migration = "create table menu (id uuid primary key default gen_random_uuid(), name text not null, price integer not null); \
        alter table menu enable row level security; create policy see on menu for select using (true); \
        insert into menu (name, price) values ('Es Kopi Susu', 18000), ('Teh Tarik', 12000);";
    let shop = Shop::open(pool, migration).await;
    shop.data.run("production", migration).await;
    shop.data.run("dev", "update menu set price = 20000 where name = 'Es Kopi Susu'; delete from menu where name = 'Teh Tarik';").await;

    let (status, body) = shop.publish(json!(["menu"])).await;

    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(shop.data.all("select name, price from production.menu").await, json!([{ "name": "Es Kopi Susu", "price": 20000 }]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_check_leaves_the_old_version_online(pool: PgPool) {
    let shop = Shop::open(pool, OPEN).await;
    shop.went_live().await;

    let (status, _) = shop.publish(json!([])).await;

    assert_eq!(status, StatusCode::CONFLICT);
    let (_, overview) = shop.app.get(&format!("/api/projects/{}/deploy", shop.project), &shop.owner).await;
    assert_eq!((&overview["url"], overview["publishes"].as_array().unwrap().len()), (&json!("https://kasir.apps.test"), 1), "{overview}");
    assert_eq!((shop.sent_to_the_host().await, shop.data.asked("production").len()), (0, 0));
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_an_admin_sees_the_check_and_an_older_project_isnt_held_back(pool: PgPool) {
    let shop = Shop::open(pool, OPEN).await;
    let member = shop.app.person("budi@acme.test").await;
    shop.app.joins(&member, shop.project, "member").await;
    let (status, _) = shop.app.get(&format!("/api/projects/{}/deploy/check", shop.project), &member).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    sqlx::query("UPDATE projects SET build_order = 'relay' WHERE id = $1").bind(shop.project).execute(&shop.app.pool).await.unwrap();
    let check = shop.check().await;
    assert_eq!((&check["ready"], &check["items"]), (&json!(true), &json!([])), "{check}");
    assert_eq!(shop.publish(json!([])).await.0, StatusCode::ACCEPTED);
}

fn rules_in_the_guide(topic: &str) -> String {
    let guide = nomi_agent_coding::guides::read_guide(&json!({ "topic": topic })).unwrap();
    guide.split("```sql\n").skip(1).map(|rest| rest.split("```").next().unwrap()).collect()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_shop_built_by_the_guides_keeps_the_report_from_the_cashier_and_passes_the_check(pool: PgPool) {
    let orders = "create table orders (id uuid primary key default gen_random_uuid(), total integer not null, status text not null default 'open', paid_at timestamptz); \
        alter table orders enable row level security; create policy till on orders using (staff_role() is not null) with check (staff_role() is not null); \
        create table category (id bigint generated always as identity primary key, name text not null, place integer not null); \
        alter table category enable row level security; create policy see on category for select using (true); \
        create table product (id bigint generated always as identity primary key, category_id bigint not null references category(id), name text not null, price integer not null); \
        alter table product enable row level security; create policy see on product for select using (true);";
    let shop = Shop::open(pool, &[rules_in_the_guide("staff-roles"), orders.to_string(), rules_in_the_guide("own-data"), rules_in_the_guide("payments-id")].concat()).await;
    let (owner, cashier) = (json!({ "role": "authenticated", "email": "Sari@KopiSenja.example" }), json!({ "role": "authenticated", "email": "budi@kopisenja.example" }));
    let (stranger, service) = (json!({ "role": "authenticated", "email": "orang@lain.example" }), json!({ "role": "service" }));
    let ask = |who: &Value, sql: &'static str| shop.data.as_person(who.clone(), sql);

    assert_eq!(ask(&owner, "insert into staff (email, name, role) values ('budi@kopisenja.example', 'Budi', 'cashier')").await, Ok(json!(1)));
    assert!(ask(&cashier, "insert into staff (email, name, role) values ('teman@budi.example', 'Teman', 'owner')").await.is_err());
    assert_eq!(ask(&cashier, "update staff set role = 'owner' where email = 'budi@kopisenja.example'").await, Ok(json!(0)));

    assert_eq!(ask(&cashier, "insert into sale (total) values (18000)").await, Ok(json!(1)));
    assert!(ask(&stranger, "insert into sale (total) values (1)").await.is_err());
    shop.data.run("dev", "insert into sale (total, sold_at) values (50000, now() - interval '3 days');").await;
    assert_eq!(ask(&owner, "select total from daily_report order by day").await, Ok(json!([{ "total": 50000 }, { "total": 18000 }])));
    assert_eq!(ask(&cashier, "select total from daily_report").await, Ok(json!([])));
    assert_eq!(ask(&cashier, "select total from sale").await, Ok(json!([{ "total": 18000 }])));
    assert_eq!(ask(&stranger, "select email from staff").await, Ok(json!([])));

    shop.data.run("dev", "insert into orders (id, total) values ('6f9619ff-8b86-d011-b42d-00c04fc964ff', 36000); insert into payment (id, order_id, amount, live) values ('7f9619ff-8b86-d011-b42d-00c04fc964ff', '6f9619ff-8b86-d011-b42d-00c04fc964ff', 36000, false);").await;
    let paid = "select payment_done('7f9619ff-8b86-d011-b42d-00c04fc964ff', true) is null as done";
    assert!(ask(&cashier, paid).await.unwrap_err().contains("only the payment functions"));
    assert_eq!(ask(&cashier, "update payment_settings set live = true").await, Ok(json!(0)));
    assert!(ask(&service, paid).await.is_ok());
    assert_eq!(shop.data.all("select o.status, p.status as payment, o.paid_at is not null as at from dev.orders o join dev.payment p on p.order_id = o.id").await, json!([{ "status": "paid", "payment": "paid", "at": true }]));

    let check = shop.check().await;
    assert_eq!(check["ready"], true, "{check}");
    let menu = check["data"]["tables"].as_array().unwrap().iter().find(|table| table["name"] == "product").unwrap();
    assert_eq!((&menu["rows"], &menu["suggested"]), (&json!(3), &json!(true)), "{check}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_private_page_that_cant_be_looked_at_is_said_so(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    assert!(item(&shop.check().await, "private_pages").is_null(), "nothing private, nothing to say");
    let ready = json!([{ "kind": "build_ready", "version": 1, "first": true, "pages": [{ "name": "Laporan", "path": "/laporan", "private": true }], "left_out": [], "problems": [] }]);
    sqlx::query("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, 'Siap', $2, 'Koda')").bind(shop.session).bind(ready).execute(&shop.app.pool).await.unwrap();

    let check = shop.check().await;

    assert_eq!(check["ready"], true);
    assert_eq!(item(&check, "private_pages"), &json!({ "id": "private_pages", "ok": true, "detail": "Belum bisa diperiksa karena pratinjaunya sedang tidak menyala" }));
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_an_answer_about_the_data_nothing_is_called_safe(pool: PgPool) {
    let shop = Shop::open(pool.clone(), LOCKED).await;
    nomi_server::project_relays::set_url(&pool, shop.project, "dev", "http://127.0.0.1:9").await.unwrap();
    let (status, body) = shop.app.get(&format!("/api/projects/{}/deploy/check", shop.project), &shop.owner).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    let (status, _) = shop.publish(json!([])).await;
    assert!(status.is_server_error());
    assert_eq!(shop.sent_to_the_host().await, 0);
}

const SOON: Duration = Duration::from_millis(300);

#[sqlx::test(migrations = "../../migrations")]
async fn a_slow_publish_answers_in_time_and_goes_on_by_itself(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    shop.data.migrates_slowly(Duration::from_secs(3), None);
    let asked = Instant::now();

    let answer = shop.publish_answering_within(SOON).await;

    assert!(matches!(answer, Ok(Started::Preparing(_))));
    assert!(asked.elapsed() < Duration::from_secs(2), "{:?}", asked.elapsed());
    let now = shop.overview().await;
    assert_eq!((&now["backend_setup"]["state"], now["publishes"].as_array().unwrap().len()), (&json!("preparing"), 0), "{now}");
    assert!(now["backend_setup"]["started_at"].is_string(), "{now}");
    let (again, said) = shop.publish(json!([])).await;
    assert_eq!((again, said), (StatusCode::CONFLICT, json!("a publish is already running")));

    let now = shop.overview_once(|now| now["publishes"][0]["status"] == "running" && now["backend_setup"].is_null()).await;
    assert_eq!(now["publishes"].as_array().unwrap().len(), 1, "{now}");
    assert_eq!(shop.sent_to_the_host().await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publish_that_fails_after_the_answer_says_why_in_the_history(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    shop.data.migrates_slowly(Duration::from_secs(1), Some("0002_menu.sql, line 3: relation menu already exists"));

    assert!(matches!(shop.publish_answering_within(SOON).await, Ok(Started::Preparing(_))));

    let now = shop.overview_once(|now| now["publishes"][0]["status"] == "failed").await;
    let failed = &now["publishes"][0];
    assert!(failed["error"].as_str().unwrap().contains("relation menu already exists"), "{failed}");
    assert_eq!((&failed["failure"]["step"], failed["finished_at"].is_string()), (&json!("preparing"), true), "{failed}");
    assert!(now["backend_setup"].is_null(), "{now}");
    assert_eq!(shop.told_in_the_chat("relation menu already exists").await, 1);
    assert_eq!(shop.sent_to_the_host().await, 0);

    shop.data.migrates_slowly(Duration::ZERO, None);
    assert_eq!(shop.publish(json!([])).await.0, StatusCode::ACCEPTED, "it can be tried again at once");
    assert_eq!(shop.told_in_the_chat("relation menu already exists").await, 1, "and it's said only once");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_host_that_refuses_after_the_answer_leaves_one_failed_publish(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    shop.data.migrates_slowly(Duration::from_secs(1), None);
    shop.host.reset().await;
    Mock::given(method("PUT")).respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": { "created": true, "ref": "sec-1" }, "error": null }))).mount(&shop.host).await;
    let no = ResponseTemplate::new(422).set_body_json(json!({ "data": null, "error": { "code": "PLAN_LIMIT", "message": "no room for another app" } }));
    Mock::given(method("POST")).and(path_regex(r"/envs/production/publish$")).respond_with(no).mount(&shop.host).await;

    assert!(matches!(shop.publish_answering_within(SOON).await, Ok(Started::Preparing(_))));

    let now = shop.overview_once(|now| now["publishes"][0]["status"] == "failed" && now["backend_setup"].is_null()).await;
    assert_eq!(now["publishes"].as_array().unwrap().len(), 1, "{now}");
    assert!(now["publishes"][0]["error"].as_str().unwrap().contains("no room for another app"), "{now}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publish_nobody_waits_for_any_more_still_finishes(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    shop.data.migrates_slowly(Duration::from_secs(1), None);

    assert!(tokio::time::timeout(SOON, shop.publish_answering_within(Duration::from_secs(60))).await.is_err(), "the browser's request was dropped");

    let now = shop.overview_once(|now| now["publishes"][0]["status"] == "running").await;
    assert_eq!(now["publishes"].as_array().unwrap().len(), 1, "{now}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_quick_refusal_is_still_the_answer_and_leaves_no_trace(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    shop.data.migrates_slowly(Duration::ZERO, Some("0002_menu.sql, line 3: relation menu already exists"));

    let (_, said) = shop.publish(json!([])).await;

    assert!(said.to_string().contains("relation menu already exists"), "{said}");
    let now = shop.overview().await;
    assert_eq!((&now["publishes"], &now["backend_setup"]), (&json!([]), &Value::Null), "{now}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publish_cut_off_by_a_restart_is_closed_and_can_be_tried_again(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    let cut_off = "INSERT INTO publish_preparations (project_id, environment, created_by, started_at, seen_at) VALUES ($1, 'production', $2, now() - interval '6 minutes', now() - interval '5 minutes')";
    sqlx::query(cut_off).bind(shop.project).bind(shop.owner.id).execute(&shop.app.pool).await.unwrap();
    assert!(shop.overview().await["backend_setup"].is_null(), "nothing is going on any more");

    assert_eq!(nomi_server::app_cleanup::close_abandoned_publishes(&shop.app.pool).await.unwrap(), 1);
    assert_eq!(nomi_server::app_cleanup::close_abandoned_publishes(&shop.app.pool).await.unwrap(), 0);

    let now = shop.overview().await;
    assert_eq!((&now["publishes"][0]["status"], &now["publishes"][0]["failure"]["step"]), (&json!("failed"), &json!("interrupted")), "{now}");
    sqlx::query(cut_off).bind(shop.project).bind(shop.owner.id).execute(&shop.app.pool).await.unwrap();
    assert_eq!(shop.publish(json!([])).await.0, StatusCode::ACCEPTED, "it doesn't hold up the next one");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_sleeping_backend_isnt_a_publish_going_on(pool: PgPool) {
    let shop = Shop::open(pool, LOCKED).await;
    for state in ["sleeping", "waking"] {
        sqlx::query("UPDATE project_relays SET state = $2 WHERE project_id = $1 AND env = 'production'").bind(shop.project).bind(state).execute(&shop.app.pool).await.unwrap();
        let now = shop.overview().await;
        assert!(now["backend_setup"].is_null(), "{state}: {now}");
    }
}

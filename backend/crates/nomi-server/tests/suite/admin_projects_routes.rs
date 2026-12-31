//! Admin → Projects and Sandboxes: every project with its sandbox and issues at a glance, every
//! sandbox record in every state, and a project's issues for an admin who isn't in it.

use crate::support;
use axum::http::StatusCode;
use sqlx::PgPool;
use support::App;
use uuid::Uuid;

async fn sandbox(pool: &PgPool, project_id: Uuid, sandbox_id: &str, state: &str) {
    sqlx::query(
        "INSERT INTO project_sandboxes (project_id, provider, sandbox_id, state) VALUES ($1, 'boat', $2, $3) \
         ON CONFLICT (project_id) DO UPDATE SET sandbox_id = EXCLUDED.sandbox_id, state = EXCLUDED.state",
    )
    .bind(project_id)
    .bind(sandbox_id)
    .bind(state)
    .execute(pool)
    .await
    .unwrap();
}

async fn issue(pool: &PgPool, project_id: Uuid, number: i32, title: &str, status: &str) {
    sqlx::query("INSERT INTO project_issues (project_id, number, title, status, kind, severity) VALUES ($1, $2, $3, $4, 'bug', 'high')")
        .bind(project_id)
        .bind(number)
        .bind(title)
        .bind(status)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_an_admin_sees_the_projects(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@projects.test").await;
    for path in ["/api/admin/projects", "/api/admin/sandboxes", &format!("/api/admin/projects/{}/issues", Uuid::new_v4())] {
        assert_eq!(app.get(path, &budi).await.0, StatusCode::FORBIDDEN, "{path}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_project_shows_its_sandbox_and_issues(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@projects.test").await;
    let owner = app.person("budi@projects.test").await;
    let (bakery, _) = app.project(&owner, "roti-pagi").await;
    let (quiet, _) = app.project(&owner, "warung-kopi").await;
    sandbox(&pool, bakery, "box-1", "stopped").await;
    sandbox(&pool, bakery, "box-2", "running").await;
    issue(&pool, bakery, 1, "Checkout button does nothing", "open").await;
    issue(&pool, bakery, 2, "Typo on the menu", "closed").await;

    let (status, body) = app.get("/api/admin/projects", &admin).await;
    assert_eq!(status, StatusCode::OK);
    let row = |id: Uuid| body["projects"].as_array().unwrap().iter().find(|p| p["id"] == id.to_string()).cloned().unwrap();
    let bakery_row = row(bakery);
    assert_eq!(bakery_row["name"], "roti-pagi");
    assert_eq!(bakery_row["owner_email"], "budi@projects.test");
    assert_eq!(bakery_row["sandbox_phase"], "running");
    assert_eq!(bakery_row["sandbox_records"], 2);
    assert_eq!((bakery_row["open_issues"].as_i64(), bakery_row["issues"].as_i64()), (Some(1), Some(2)));
    let quiet_row = row(quiet);
    assert!(quiet_row["sandbox_phase"].is_null(), "no sandbox yet");
    assert_eq!(quiet_row["sandbox_records"], 0);

    let (_, found) = app.get("/api/admin/projects?q=kopi", &admin).await;
    assert_eq!(found["projects"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_sandbox_record_is_listed_whatever_its_state(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@projects.test").await;
    let owner = app.person("budi@projects.test").await;
    let (bakery, _) = app.project(&owner, "roti-pagi").await;
    let (other, _) = app.project(&owner, "warung-kopi").await;
    sandbox(&pool, bakery, "box-1", "stopped").await;
    sandbox(&pool, bakery, "box-2", "starting").await;
    sandbox(&pool, other, "box-9", "running").await;

    let (status, body) = app.get(&format!("/api/admin/sandboxes?project={bakery}"), &admin).await;
    assert_eq!(status, StatusCode::OK);
    let rows = body["sandboxes"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "only that project's");
    assert_eq!((rows[0]["sandbox_id"].as_str(), rows[0]["phase"].as_str(), rows[0]["current"].as_bool()), (Some("box-2"), Some("waking"), Some(true)));
    assert_eq!((rows[1]["sandbox_id"].as_str(), rows[1]["phase"].as_str(), rows[1]["current"].as_bool()), (Some("box-1"), Some("stopped"), Some(false)));
    assert_eq!(rows[0]["project_name"], "roti-pagi");

    let (_, all) = app.get("/api/admin/sandboxes", &admin).await;
    assert_eq!(all["sandboxes"].as_array().unwrap().len(), 3);
}

#[sqlx::test(migrations = "../../migrations")]
async fn fly_sprites_are_listed_with_the_ones_made_ahead(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@projects.test").await;
    let owner = app.person("budi@projects.test").await;
    let (bakery, _) = app.project(&owner, "roti-pagi").await;
    sandbox(&pool, bakery, "box-1", "stopped").await;
    // The project moves to Fly the way the worker does it.
    sqlx::query("UPDATE project_sandboxes SET sandbox_id = NULL, state = 'none' WHERE project_id = $1").bind(bakery).execute(&pool).await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET provider = 'fly' WHERE project_id = $1").bind(bakery).execute(&pool).await.unwrap();
    sandbox(&pool, bakery, "nomi-sprite-1", "running").await;
    sqlx::query("INSERT INTO warm_sandboxes (provider, sandbox_id, starter_hash, state) VALUES ('fly', 'nomi-warm-1', 'h', 'ready'), ('fly', NULL, 'h', 'making')").execute(&pool).await.unwrap();

    let (_, body) = app.get("/api/admin/sandboxes", &admin).await;
    let rows: Vec<(&str, &str)> = body["sandboxes"].as_array().unwrap().iter().map(|r| (r["sandbox_id"].as_str().unwrap(), r["provider"].as_str().unwrap())).collect();
    assert_eq!(rows, [("nomi-sprite-1", "fly"), ("box-1", "boat")]);
    let mut spares: Vec<(Option<&str>, &str, &str)> =
        body["spares"].as_array().unwrap().iter().map(|r| (r["sandbox_id"].as_str(), r["provider"].as_str().unwrap(), r["state"].as_str().unwrap())).collect();
    spares.sort();
    assert_eq!(spares, [(None, "fly", "making"), (Some("nomi-warm-1"), "fly", "ready")]);

    let (_, one) = app.get(&format!("/api/admin/sandboxes?project={bakery}"), &admin).await;
    assert_eq!(one["spares"].as_array().unwrap().len(), 0, "one project's list has only its own");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_admin_reads_a_projects_issues_without_being_in_it(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@projects.test").await;
    let owner = app.person("budi@projects.test").await;
    let (bakery, _) = app.project(&owner, "roti-pagi").await;
    issue(&pool, bakery, 1, "Checkout button does nothing", "open").await;
    issue(&pool, bakery, 2, "Typo on the menu", "closed").await;

    let (status, body) = app.get(&format!("/api/admin/projects/{bakery}/issues"), &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["project"]["name"], "roti-pagi");
    let titles: Vec<&str> = body["issues"].as_array().unwrap().iter().map(|i| i["title"].as_str().unwrap()).collect();
    assert_eq!(titles, ["Typo on the menu", "Checkout button does nothing"], "newest first, open and closed");
    assert_eq!(app.get(&format!("/api/admin/projects/{}/issues", Uuid::new_v4()), &admin).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_can_transfer_project_to_another_org_and_filter_by_org(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@projects.test").await;
    let viewer = app.person("viewer@projects.test").await;
    let writer = app.person("writer@projects.test").await;
    let owner_a = app.person("owner-a@projects.test").await;
    let owner_b = app.person("owner-b@projects.test").await;
    let shared_member = app.person("shared@projects.test").await;
    let leaving_member = app.person("leaving@projects.test").await;

    let (status, _) = app
        .send(
            "PUT",
            &format!("/api/admin/users/{}/admin-access", viewer.id),
            &admin,
            serde_json::json!({ "access": [{ "resource": "projects", "level": "view" }] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let viewer = app.login(&viewer.email).await;

    let (status, _) = app
        .send(
            "PUT",
            &format!("/api/admin/users/{}/admin-access", writer.id),
            &admin,
            serde_json::json!({ "access": [{ "resource": "projects", "level": "write" }] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let writer = app.login(&writer.email).await;

    let (project_id, session_id) = app.project(&owner_a, "kopi-senja").await;
    let org_a: Uuid = sqlx::query_scalar("SELECT org_id FROM projects WHERE id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    let org_b: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal) VALUES ('Warung Maju', false) RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let empty_org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal) VALUES ('Empty Org', false) RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let deleted_org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal, deleted_at) VALUES ('Deleted Org', false, now()) RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'owner', 'active')")
        .bind(org_b)
        .bind(owner_b.id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'member', 'active')")
        .bind(org_b)
        .bind(shared_member.id)
        .execute(&pool)
        .await
        .unwrap();
    app.joins(&shared_member, project_id, "member").await;
    app.joins(&leaving_member, project_id, "member").await;

    sqlx::query("INSERT INTO project_transfer_requests (project_id, from_org_id, to_org_id, requested_by, status) VALUES ($1, $2, $3, $4, 'pending')")
        .bind(project_id)
        .bind(org_a)
        .bind(empty_org)
        .bind(owner_a.id)
        .execute(&pool)
        .await
        .unwrap();

    let (status, _) = app
        .send("POST", &format!("/api/admin/projects/{project_id}/transfer"), &owner_a, serde_json::json!({ "target_org_id": org_b }))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = app
        .send("POST", &format!("/api/admin/projects/{project_id}/transfer"), &viewer, serde_json::json!({ "target_org_id": org_b }))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = app
        .send("POST", &format!("/api/admin/projects/{project_id}/transfer"), &writer, serde_json::json!({ "target_org_id": org_a }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &format!("/api/admin/projects/{}/transfer", Uuid::new_v4()), &writer, serde_json::json!({ "target_org_id": org_b }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app
        .send("POST", &format!("/api/admin/projects/{project_id}/transfer"), &writer, serde_json::json!({ "target_org_id": Uuid::new_v4() }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app
        .send("POST", &format!("/api/admin/projects/{project_id}/transfer"), &writer, serde_json::json!({ "target_org_id": deleted_org }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app
        .send("POST", &format!("/api/admin/projects/{project_id}/transfer"), &writer, serde_json::json!({ "target_org_id": empty_org }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (colliding_project, _) = app.project(&owner_b, "existing-in-b").await;
    sqlx::query("UPDATE projects SET org_id = $1, slug = 'shared-slug' WHERE id = $2").bind(org_b).bind(colliding_project).execute(&pool).await.unwrap();
    sqlx::query("UPDATE projects SET slug = 'shared-slug' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    let (status, _) = app
        .send("POST", &format!("/api/admin/projects/{project_id}/transfer"), &writer, serde_json::json!({ "target_org_id": org_b }))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    sqlx::query("UPDATE projects SET slug = 'kopi-senja-unique' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();

    let (status, body) = app
        .send("POST", &format!("/api/admin/projects/{project_id}/transfer"), &writer, serde_json::json!({ "target_org_id": org_b }))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["project_id"], project_id.to_string());
    assert_eq!(body["org_id"], org_b.to_string());
    assert_eq!(body["owner_id"], owner_b.id.to_string());

    let (proj_org, proj_user): (Uuid, Uuid) = sqlx::query_as("SELECT org_id, user_id FROM projects WHERE id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    assert_eq!((proj_org, proj_user), (org_b, owner_b.id));
    let (sess_org, sess_user): (Uuid, Uuid) = sqlx::query_as("SELECT org_id, user_id FROM sessions WHERE id = $1").bind(session_id).fetch_one(&pool).await.unwrap();
    assert_eq!((sess_org, sess_user), (org_b, owner_b.id));
    let remaining_members: Vec<Uuid> = sqlx::query_scalar("SELECT user_id FROM project_members WHERE project_id = $1 ORDER BY user_id")
        .bind(project_id)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(remaining_members, vec![shared_member.id]);
    let req_status: String = sqlx::query_scalar("SELECT status FROM project_transfer_requests WHERE project_id = $1")
        .bind(project_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(req_status, "cancelled");

    let (status, filtered) = app.get(&format!("/api/admin/projects?org={org_b}"), &admin).await;
    assert_eq!(status, StatusCode::OK);
    let rows = filtered["projects"].as_array().unwrap();
    let moved = rows.iter().find(|p| p["id"] == project_id.to_string()).expect("moved project should be in org_b");
    assert_eq!(moved["org_id"], org_b.to_string());
    assert_eq!(moved["workspace"], "Warung Maju");
    assert_eq!(moved["owner_email"], "owner-b@projects.test");
    assert!(rows.iter().all(|p| p["org_id"] == org_b.to_string()));

    let (status, searched) = app.get("/api/admin/projects?q=Warung%20Maju", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert!(searched["projects"].as_array().unwrap().iter().any(|p| p["id"] == project_id.to_string()));

    let (status, moved_back) = app
        .send("POST", &format!("/api/admin/projects/{project_id}/transfer"), &admin, serde_json::json!({ "target_org_id": org_a }))
        .await;
    assert_eq!(status, StatusCode::OK, "{moved_back}");
    assert_eq!(moved_back["org_id"], org_a.to_string());
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_admin_opens_one_project(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@projects.test").await;
    let owner = app.person("budi@projects.test").await;
    let (bakery, _) = app.project(&owner, "roti-pagi").await;
    sandbox(&pool, bakery, "box-1", "running").await;
    issue(&pool, bakery, 1, "Checkout button does nothing", "open").await;

    let path = format!("/api/admin/projects/{bakery}");
    assert_eq!(app.get(&path, &app.person("ani@projects.test").await).await.0, StatusCode::FORBIDDEN);
    let (status, body) = app.get(&path, &admin).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["id"], bakery.to_string());
    assert_eq!(body["name"], "roti-pagi");
    assert_eq!(body["owner_email"], "budi@projects.test");
    assert_eq!(body["sandbox_phase"], "running");
    assert_eq!((body["open_issues"].as_i64(), body["issues"].as_i64()), (Some(1), Some(1)));
    assert_eq!(app.get(&format!("/api/admin/projects/{}", Uuid::new_v4()), &admin).await.0, StatusCode::NOT_FOUND);
}

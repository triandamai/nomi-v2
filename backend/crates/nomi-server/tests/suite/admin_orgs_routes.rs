use crate::support;
use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use support::App;
use uuid::Uuid;

#[sqlx::test(migrations = "../../migrations")]
async fn non_admin_and_unrelated_staff_cannot_list_organizations(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@orgs.test").await;
    let plain = app.person("plain@orgs.test").await;
    let projects_viewer = app.person("pview@orgs.test").await;
    let orgs_viewer = app.person("oview@orgs.test").await;
    let projects_writer = app.person("pwrite@orgs.test").await;

    for (who, resource, level) in [
        (&projects_viewer, "projects", "view"),
        (&orgs_viewer, "organizations", "view"),
        (&projects_writer, "projects", "write"),
    ] {
        let (status, _) = app
            .send(
                "PUT",
                &format!("/api/admin/users/{}/admin-access", who.id),
                &admin,
                json!({ "access": [{ "resource": resource, "level": level }] }),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
    }

    let projects_viewer = app.login(&projects_viewer.email).await;
    let orgs_viewer = app.login(&orgs_viewer.email).await;
    let projects_writer = app.login(&projects_writer.email).await;

    assert_eq!(app.get("/api/admin/organizations", &plain).await.0, StatusCode::FORBIDDEN);
    assert_eq!(app.get("/api/admin/organizations", &projects_viewer).await.0, StatusCode::FORBIDDEN);
    assert_eq!(app.get("/api/admin/organizations", &orgs_viewer).await.0, StatusCode::OK);
    assert_eq!(app.get("/api/admin/organizations", &projects_writer).await.0, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_lists_searches_filters_and_paginates_organizations(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@orgs.test").await;
    let owner = app.person("owner@orgs.test").await;
    let member = app.person("member@orgs.test").await;

    let google_owner_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO google_identities (user_id, google_sub, email) VALUES ($1, 'sub-orgs-test', 'google-owner@orgs.test')")
        .bind(google_owner_id)
        .execute(&pool)
        .await
        .unwrap();

    let team_org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal) VALUES ('Nusantara Labs', false) RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let personal_org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal) VALUES ('Sari Personal', true) RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let memberless_org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal) VALUES ('Ghost Team', false) RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let deleted_org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal, deleted_at) VALUES ('Deleted Team', false, now()) RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'owner', 'active'), ($1, $3, 'member', 'active')")
        .bind(team_org)
        .bind(owner.id)
        .bind(member.id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'owner', 'active')")
        .bind(personal_org)
        .bind(google_owner_id)
        .execute(&pool)
        .await
        .unwrap();

    let (proj_id, _) = app.project(&owner, "toko-baju").await;
    sqlx::query("UPDATE projects SET org_id = $1 WHERE id = $2").bind(team_org).bind(proj_id).execute(&pool).await.unwrap();

    let (status, all) = app.get("/api/admin/organizations?page_size=50", &admin).await;
    assert_eq!(status, StatusCode::OK, "{all}");
    let rows = all["organizations"].as_array().unwrap();
    assert_eq!(all["total"].as_i64(), Some(rows.len() as i64));
    assert!(rows.iter().all(|o| o["id"] != deleted_org.to_string()));

    let team_row = rows.iter().find(|o| o["id"] == team_org.to_string()).expect("team org present");
    assert_eq!(team_row["name"], "Nusantara Labs");
    assert_eq!(team_row["is_personal"], false);
    assert_eq!(team_row["owner_email"], "owner@orgs.test");
    assert_eq!(team_row["member_count"], 2);
    assert_eq!(team_row["project_count"], 1);
    assert!(team_row["created_at"].is_string());

    let personal_row = rows.iter().find(|o| o["id"] == personal_org.to_string()).expect("personal org present");
    assert_eq!(personal_row["is_personal"], true);
    assert_eq!(personal_row["owner_email"], "google-owner@orgs.test");
    assert_eq!(personal_row["member_count"], 1);

    let (status, only_team) = app.get("/api/admin/organizations?kind=team&page_size=50", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert!(only_team["organizations"].as_array().unwrap().iter().all(|o| o["is_personal"] == false));
    assert!(only_team["organizations"].as_array().unwrap().iter().any(|o| o["id"] == team_org.to_string()));

    let (status, only_personal) = app.get("/api/admin/organizations?kind=personal&page_size=50", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(only_personal["organizations"].as_array().unwrap().len(), 1);
    assert_eq!(only_personal["organizations"][0]["id"], personal_org.to_string());

    let (status, active_only) = app.get("/api/admin/organizations?active_only=true&page_size=50", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert!(active_only["organizations"].as_array().unwrap().iter().all(|o| o["id"] != memberless_org.to_string()));

    let (status, by_name) = app.get("/api/admin/organizations?query=Nusantara", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(by_name["total"], 1);
    assert_eq!(by_name["organizations"][0]["id"], team_org.to_string());

    let (status, by_owner) = app.get("/api/admin/organizations?query=google-owner", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(by_owner["total"], 1);
    assert_eq!(by_owner["organizations"][0]["id"], personal_org.to_string());

    let (status, page1) = app.get("/api/admin/organizations?page=1&page_size=2", &admin).await;
    let (status2, page2) = app.get("/api/admin/organizations?page=2&page_size=2", &admin).await;
    assert_eq!((status, status2), (StatusCode::OK, StatusCode::OK));
    assert_eq!(page1["organizations"].as_array().unwrap().len(), 2);
    assert_eq!(page2["organizations"].as_array().unwrap().len(), 2);
    assert_ne!(page1["organizations"][0]["id"], page2["organizations"][0]["id"]);
    assert_eq!(page1["total"], all["total"]);

    assert_eq!(app.get("/api/admin/organizations?kind=bogus", &admin).await.0, StatusCode::BAD_REQUEST);
}

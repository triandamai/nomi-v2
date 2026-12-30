use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const SECRET: &str = "test-secret-do-not-use-in-prod";

fn test_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        jwt_secret: SECRET.to_string(),
        http_client: reqwest::Client::new(),
        settings_key: nomi_test_support::TEST_SETTINGS_KEY,
        mqtt_broker_host: nomi_test_support::TEST_MQTT_BROKER_HOST.to_string(),
        mqtt_broker_port: nomi_test_support::TEST_MQTT_BROKER_PORT,
        s3: None,
        project_storage: nomi_test_support::test_project_storage(),
        tool_catalog: std::sync::Arc::new(nomi_agent_core::ToolCatalog::empty()),
        email_codes: nomi_server::sign_in_codes::EmailCodes::Off,
        push: std::sync::Arc::new(nomi_server::push::NoopPush),
        shipyard: None,
    }
}

async fn json_request(
    router: axum::Router,
    method: &str,
    uri: &str,
    body: Value,
    bearer: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri).header("content-type", "application/json");
    if let Some(token) = bearer {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let response = router.oneshot(builder.body(Body::from(body.to_string())).unwrap()).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json_body = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::Null) };
    (status, json_body)
}

async fn register_via_api(router: axum::Router, email: &str) {
    json_request(
        router,
        "POST",
        "/api/auth/register",
        json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Acme" } }),
        None,
    )
    .await;
}

async fn login_via_api(router: axum::Router, email: &str) -> String {
    let (_, login_body) = json_request(
        router,
        "POST",
        "/api/auth/login",
        json!({ "email": email, "password": "correct-password" }),
        None,
    )
    .await;
    login_body["access_token"].as_str().unwrap().to_string()
}

async fn make_platform_admin(pool: &PgPool, email: &str) {
    sqlx::query("UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1)")
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
}

async fn register_admin_and_login(router: axum::Router, pool: &PgPool, email: &str) -> String {
    register_via_api(router.clone(), email).await;
    make_platform_admin(pool, email).await;
    login_via_api(router, email).await
}

async fn user_id_by_email(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar("SELECT user_id FROM web_credentials WHERE email = $1").bind(email).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn non_admin_is_forbidden_from_listing_users(pool: PgPool) {
    let router = build_router(test_state(pool));
    register_via_api(router.clone(), "regular@example.com").await;
    let token = login_via_api(router.clone(), "regular@example.com").await;

    let (status, _) = json_request(router, "GET", "/api/admin/users", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_can_list_users_and_search_by_email(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "alice@example.com").await;
    register_via_api(router.clone(), "bob@example.com").await;

    let (status, body) = json_request(router.clone(), "GET", "/api/admin/users?query=alice", Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    let users = body["users"].as_array().unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0]["email"], "alice@example.com");
    assert_eq!(users[0]["is_staff"], false);

    let (status, body) = json_request(router, "GET", "/api/admin/users", Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    // admin + alice + bob
    assert_eq!(body["total"], 3);
}

#[sqlx::test(migrations = "../../migrations")]
async fn promoting_a_user_makes_them_staff_and_gets_them_into_the_admin_panel(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "staff@example.com").await;
    let staff_user_id = user_id_by_email(&pool, "staff@example.com").await;

    let (status, _) = json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{staff_user_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "user", "actions": ["view"] }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Confirm it lands in the roster's is_staff flag.
    let (_, body) = json_request(router.clone(), "GET", "/api/admin/users", Value::Null, Some(&admin_token)).await;
    let staff_row = body["users"].as_array().unwrap().iter().find(|u| u["id"] == staff_user_id.to_string()).unwrap();
    assert_eq!(staff_row["is_staff"], true);

    // Confirm it lands in the staff member's own token after a fresh login (claims-freshness
    // rule from the auth-claims design: only guaranteed on refresh/re-login, not instantly).
    let staff_token = login_via_api(router.clone(), "staff@example.com").await;
    let (status, whoami_body) = json_request(router, "GET", "/api/whoami", Value::Null, Some(&staff_token)).await;
    assert_eq!(status, StatusCode::OK);
    let permissions = whoami_body["permissions"].as_array().unwrap();
    assert!(permissions.iter().any(|p| p == "nomi:admin:user:[view]"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn get_user_detail_returns_permissions_and_memberships(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;

    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Beta Org') RETURNING id").fetch_one(&pool).await.unwrap();
    json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{target_id}/memberships"),
        json!({ "org_id": org_id, "role": "member" }),
        Some(&admin_token),
    )
    .await;
    json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{target_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "support", "actions": ["view"] }),
        Some(&admin_token),
    )
    .await;

    let (status, body) = json_request(router, "GET", &format!("/api/admin/users/{target_id}"), Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["email"], "target@example.com");
    assert_eq!(body["permissions"].as_array().unwrap().len(), 1);
    assert_eq!(body["permissions"][0]["resource"], "support");
    // Registration itself creates and assigns an "Acme" org (owner), so the assigned "Beta Org"
    // membership shows up alongside it.
    let memberships = body["memberships"].as_array().unwrap();
    assert_eq!(memberships.len(), 2);
    let beta = memberships.iter().find(|m| m["org_name"] == "Beta Org").unwrap();
    assert_eq!(beta["role"], "member");
}

#[sqlx::test(migrations = "../../migrations")]
async fn get_user_detail_has_null_profile_fields_when_none_set(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;

    let (status, body) = json_request(router, "GET", &format!("/api/admin/users/{target_id}"), Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["display_name"], Value::Null);
    assert_eq!(body["username"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_can_update_another_users_profile(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;

    let (status, body) = json_request(
        router.clone(),
        "PUT",
        &format!("/api/admin/users/{target_id}/profile"),
        json!({ "display_name": "Target User", "username": "target_user" }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["display_name"], "Target User");
    assert_eq!(body["username"], "target_user");

    let (status, body) = json_request(router, "GET", &format!("/api/admin/users/{target_id}"), Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["display_name"], "Target User");
    assert_eq!(body["username"], "target_user");
}

#[sqlx::test(migrations = "../../migrations")]
async fn updating_profile_with_invalid_username_characters_returns_400(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;

    let (status, _) = json_request(
        router,
        "PUT",
        &format!("/api/admin/users/{target_id}/profile"),
        json!({ "display_name": null, "username": "not valid!" }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn updating_profile_to_a_taken_username_returns_409(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "alice@example.com").await;
    register_via_api(router.clone(), "bob@example.com").await;
    let alice_id = user_id_by_email(&pool, "alice@example.com").await;
    let bob_id = user_id_by_email(&pool, "bob@example.com").await;

    json_request(
        router.clone(),
        "PUT",
        &format!("/api/admin/users/{alice_id}/profile"),
        json!({ "display_name": null, "username": "taken_name" }),
        Some(&admin_token),
    )
    .await;

    let (status, _) = json_request(
        router,
        "PUT",
        &format!("/api/admin/users/{bob_id}/profile"),
        json!({ "display_name": null, "username": "taken_name" }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn view_only_staff_is_forbidden_from_updating_a_profile(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "staff@example.com").await;
    let staff_id = user_id_by_email(&pool, "staff@example.com").await;

    json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{staff_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "user", "actions": ["view"] }),
        Some(&admin_token),
    )
    .await;
    let staff_token = login_via_api(router.clone(), "staff@example.com").await;

    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;

    let (status, _) = json_request(
        router,
        "PUT",
        &format!("/api/admin/users/{target_id}/profile"),
        json!({ "display_name": "Nope", "username": null }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn assigning_to_org_twice_updates_the_role_instead_of_erroring(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Beta Org') RETURNING id").fetch_one(&pool).await.unwrap();

    json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{target_id}/memberships"),
        json!({ "org_id": org_id, "role": "member" }),
        Some(&admin_token),
    )
    .await;
    let (status, body) = json_request(
        router,
        "POST",
        &format!("/api/admin/users/{target_id}/memberships"),
        json!({ "org_id": org_id, "role": "admin" }),
        Some(&admin_token),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let rows = body.as_array().unwrap();
    // Registration itself creates and assigns an "Acme" org (owner); confirm the assigned org
    // wasn't duplicated by the second assignment, and its role was updated in place.
    assert_eq!(rows.len(), 2);
    let beta_rows: Vec<_> = rows.iter().filter(|m| m["org_id"] == org_id.to_string()).collect();
    assert_eq!(beta_rows.len(), 1);
    assert_eq!(beta_rows[0]["role"], "admin");
}

#[sqlx::test(migrations = "../../migrations")]
async fn removing_from_org_sets_status_removed_and_excludes_from_the_list(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Beta Org') RETURNING id").fetch_one(&pool).await.unwrap();
    json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{target_id}/memberships"),
        json!({ "org_id": org_id, "role": "member" }),
        Some(&admin_token),
    )
    .await;

    let (status, body) = json_request(
        router,
        "DELETE",
        &format!("/api/admin/users/{target_id}/memberships/{org_id}"),
        Value::Null,
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // Registration itself creates and assigns an "Acme" org (owner), which remains; only the
    // removed "Beta Org" membership should be gone.
    let rows = body.as_array().unwrap();
    assert!(rows.iter().all(|m| m["org_id"] != org_id.to_string()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn granting_an_invalid_resource_returns_400(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;

    let (status, _) = json_request(
        router,
        "POST",
        &format!("/api/admin/users/{target_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "Not Valid", "actions": ["view"] }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_orgs_excludes_personal_orgs(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    sqlx::query("INSERT INTO organizations (name, is_personal) VALUES ('Real Org', false)").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO organizations (name, is_personal) VALUES ('Someones Personal Org', true)").execute(&pool).await.unwrap();

    let (status, body) = json_request(router, "GET", "/api/admin/orgs", Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    let orgs = body.as_array().unwrap();
    // The admin's own registration-created "Acme" org is non-personal too, so it's present
    // alongside "Real Org"; only the personal org must be excluded.
    let names: Vec<&str> = orgs.iter().map(|o| o["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"Real Org"));
    assert!(!names.contains(&"Someones Personal Org"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn view_only_staff_is_forbidden_from_every_mutating_endpoint(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "staff@example.com").await;
    let staff_id = user_id_by_email(&pool, "staff@example.com").await;

    json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{staff_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "user", "actions": ["view"] }),
        Some(&admin_token),
    )
    .await;
    let staff_token = login_via_api(router.clone(), "staff@example.com").await;

    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Target Org') RETURNING id").fetch_one(&pool).await.unwrap();

    let (status, _) = json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{target_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "support", "actions": ["view"] }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = json_request(
        router.clone(),
        "DELETE",
        &format!("/api/admin/users/{target_id}/permissions/{}", Uuid::new_v4()),
        Value::Null,
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{target_id}/memberships"),
        json!({ "org_id": org_id, "role": "member" }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = json_request(
        router,
        "DELETE",
        &format!("/api/admin/users/{target_id}/memberships/{org_id}"),
        Value::Null,
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn manage_scoped_staff_cannot_grant_a_permission_they_do_not_hold_themselves(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "staff@example.com").await;
    let staff_id = user_id_by_email(&pool, "staff@example.com").await;

    // Promote to user:[view,manage] only — no integrations.
    json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{staff_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "user", "actions": ["view", "manage"] }),
        Some(&admin_token),
    )
    .await;
    let staff_token = login_via_api(router.clone(), "staff@example.com").await;

    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;

    // Cannot self-escalate: staff doesn't hold integrations themselves.
    let (status, _) = json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{staff_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "integrations", "actions": ["manage"] }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Cannot grant it to someone else either.
    let (status, _) = json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{target_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "integrations", "actions": ["manage"] }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // But granting a resource+action they DO hold (user:view) to someone else succeeds.
    let (status, _) = json_request(
        router,
        "POST",
        &format!("/api/admin/users/{target_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "user", "actions": ["view"] }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_access_is_saved_as_areas_with_levels(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;

    let (status, catalog) = json_request(router.clone(), "GET", "/api/admin/permissions/catalog", Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(catalog["resources"].as_array().unwrap().iter().any(|r| r == "integrations"));
    assert_eq!(catalog["levels"], json!(["view", "write", "manage"]));

    let (status, grants) = json_request(
        router.clone(),
        "PUT",
        &format!("/api/admin/users/{target_id}/admin-access"),
        json!({ "access": [{ "resource": "integrations", "level": "write" }, { "resource": "support", "level": "view" }] }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let integrations = grants.as_array().unwrap().iter().find(|g| g["resource"] == "integrations").unwrap();
    assert_eq!(integrations["actions"], json!(["view", "write"]));

    // View on support lets them read it, not make keys; models they have no access to.
    let token = login_via_api(router.clone(), "target@example.com").await;
    let (status, _) = json_request(router.clone(), "GET", "/api/admin/support/articles", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = json_request(router.clone(), "POST", "/api/admin/support/keys", json!({ "name": "x" }), Some(&token)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = json_request(router.clone(), "GET", "/api/admin/settings/llm/models", Value::Null, Some(&token)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Saving again replaces the whole role.
    let (status, grants) = json_request(
        router.clone(),
        "PUT",
        &format!("/api/admin/users/{target_id}/admin-access"),
        json!({ "access": [{ "resource": "models", "level": "manage" }] }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(grants.as_array().unwrap().len(), 1);

    let (status, _) = json_request(
        router,
        "PUT",
        &format!("/api/admin/users/{target_id}/admin-access"),
        json!({ "access": [{ "resource": "billing", "level": "view" }] }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_access_cannot_go_beyond_what_the_saver_holds(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "staff@example.com").await;
    let staff_id = user_id_by_email(&pool, "staff@example.com").await;
    json_request(
        router.clone(),
        "PUT",
        &format!("/api/admin/users/{staff_id}/admin-access"),
        json!({ "access": [{ "resource": "user", "level": "manage" }, { "resource": "support", "level": "view" }] }),
        Some(&admin_token),
    )
    .await;
    let staff_token = login_via_api(router.clone(), "staff@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;

    let (status, _) = json_request(
        router.clone(),
        "PUT",
        &format!("/api/admin/users/{target_id}/admin-access"),
        json!({ "access": [{ "resource": "support", "level": "write" }] }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = json_request(
        router,
        "PUT",
        &format!("/api/admin/users/{target_id}/admin-access"),
        json!({ "access": [{ "resource": "support", "level": "view" }] }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_can_manage_user_projects_and_storage_files(pool: PgPool) {
    let state = test_state(pool.clone());
    let project_storage = state.project_storage.clone();
    let router = build_router(state);
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "owner@example.com").await;
    register_via_api(router.clone(), "other@example.com").await;
    let owner_id = user_id_by_email(&pool, "owner@example.com").await;
    let other_id = user_id_by_email(&pool, "other@example.com").await;

    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Owner Org') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id",
    )
    .bind(org_id)
    .bind(owner_id)
    .bind(Uuid::new_v4().to_string())
    .fetch_one(&pool)
    .await
    .unwrap();

    let project_id = Uuid::new_v4();
    sqlx::query("INSERT INTO projects (id, user_id, session_id, name, description, status) VALUES ($1, $2, $3, $4, $5, 'ready')")
        .bind(project_id)
        .bind(owner_id)
        .bind(session_id)
        .bind("Kasir App")
        .bind("POS untuk toko")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query("INSERT INTO project_files (project_id, path, content_type, size_bytes) VALUES ($1, 'index.html', 'text/html', 12)")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();
    project_storage
        .put_object(&format!("{project_id}/index.html"), "<h1>Hi</h1>", "text/html")
        .await
        .unwrap();

    let artifact_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO design_artifacts (id, session_id, agent_session_id, user_id, direction_id, version, manifest) \
         VALUES ($1, $2, $3, $4, 'd1', 1, '{}'::jsonb)",
    )
    .bind(artifact_id)
    .bind(session_id)
    .bind(Uuid::new_v4())
    .bind(owner_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO design_artifact_files (artifact_id, path, content_type, content) VALUES ($1, 'page.html', 'text/html', '<main>ok</main>')")
        .bind(artifact_id)
        .execute(&pool)
        .await
        .unwrap();

    let (status, detail) = json_request(router.clone(), "GET", &format!("/api/admin/users/{owner_id}"), Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(detail["created_at"].as_str().is_some());
    assert_eq!(detail["project_count"], 1);
    assert!(detail["plan_name"].as_str().is_some());

    let (status, projects_body) = json_request(router.clone(), "GET", &format!("/api/admin/users/{owner_id}/projects"), Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    let projects = projects_body["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["name"], "Kasir App");
    assert_eq!(projects[0]["file_count"], 1);

    let (status, _) = json_request(
        router.clone(),
        "PATCH",
        &format!("/api/admin/projects/{project_id}"),
        json!({ "name": "Warung POS", "description": "Updated" }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, storage_body) = json_request(router.clone(), "GET", &format!("/api/admin/users/{owner_id}/storage"), Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(storage_body["counts"]["project"], 1);
    assert_eq!(storage_body["counts"]["design_artifact"], 1);

    let file_uri = format!("/api/admin/users/{owner_id}/storage/file?source=project_store&key={project_id}/index.html");
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(&file_uri)
                .header("authorization", format!("Bearer {admin_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&bytes[..], b"<h1>Hi</h1>");

    let design_uri = format!("/api/admin/users/{owner_id}/storage/file?source=design_artifact_db&key=design-artifact/{artifact_id}/page.html");
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(&design_uri)
                .header("authorization", format!("Bearer {admin_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&bytes[..], b"<main>ok</main>");

    let other_uri = format!("/api/admin/users/{other_id}/storage/file?source=project_store&key={project_id}/index.html");
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(&other_uri)
                .header("authorization", format!("Bearer {admin_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let bad_uri = format!("/api/admin/users/{owner_id}/storage/file?source=project_store&key=../secret");
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(&bad_uri)
                .header("authorization", format!("Bearer {admin_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let (status, _) = json_request(router.clone(), "DELETE", &file_uri, Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = json_request(router.clone(), "DELETE", &format!("/api/admin/projects/{project_id}"), Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_users_includes_google_only_users(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;

    let google_user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO google_identities (user_id, google_sub, email) VALUES ($1, 'google-sub-1', 'google-only@example.com')")
        .bind(google_user_id)
        .execute(&pool)
        .await
        .unwrap();

    let (status, body) = json_request(router.clone(), "GET", "/api/admin/users", Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    let users = body["users"].as_array().unwrap();
    assert!(users.iter().any(|u| u["id"] == google_user_id.to_string() && u["email"] == "google-only@example.com"));

    let (status, searched) = json_request(router, "GET", "/api/admin/users?query=google-only", Value::Null, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(searched["total"], 1);
    assert_eq!(searched["users"][0]["email"], "google-only@example.com");
}

#[sqlx::test(migrations = "../../migrations")]
async fn people_area_staff_can_view_and_edit_users_without_managing_permissions(pool: PgPool) {
    let router = build_router(test_state(pool.clone()));
    let admin_token = register_admin_and_login(router.clone(), &pool, "admin@example.com").await;
    register_via_api(router.clone(), "people-staff@example.com").await;
    register_via_api(router.clone(), "target@example.com").await;
    let staff_id = user_id_by_email(&pool, "people-staff@example.com").await;
    let target_id = user_id_by_email(&pool, "target@example.com").await;
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal) VALUES ('Support Team', false) RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    let (status, _) = json_request(
        router.clone(),
        "PUT",
        &format!("/api/admin/users/{staff_id}/admin-access"),
        json!({ "access": [{ "resource": "people", "level": "write" }] }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{target_id}/permissions"),
        json!({ "scope_type": "admin", "org_id": null, "resource": "support", "actions": ["view"] }),
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let staff_token = login_via_api(router.clone(), "people-staff@example.com").await;

    let (status, list) = json_request(router.clone(), "GET", "/api/admin/users", Value::Null, Some(&staff_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(list["users"].as_array().unwrap().len() >= 3);

    let (status, detail) = json_request(router.clone(), "GET", &format!("/api/admin/users/{target_id}"), Value::Null, Some(&staff_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["permissions"], json!([]));

    let (status, updated) = json_request(
        router.clone(),
        "PUT",
        &format!("/api/admin/users/{target_id}/profile"),
        json!({ "display_name": "Updated By Staff", "username": "updated_staff" }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["display_name"], "Updated By Staff");
    assert_eq!(updated["permissions"], json!([]));

    let (status, _) = json_request(
        router.clone(),
        "POST",
        &format!("/api/admin/users/{target_id}/memberships"),
        json!({ "org_id": org_id, "role": "member" }),
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = json_request(
        router.clone(),
        "DELETE",
        &format!("/api/admin/users/{target_id}/memberships/{org_id}"),
        Value::Null,
        Some(&staff_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    assert_eq!(json_request(router.clone(), "GET", &format!("/api/admin/users/{target_id}/projects"), Value::Null, Some(&staff_token)).await.0, StatusCode::OK);
    assert_eq!(json_request(router.clone(), "GET", &format!("/api/admin/users/{target_id}/storage"), Value::Null, Some(&staff_token)).await.0, StatusCode::OK);
    assert_eq!(json_request(router.clone(), "GET", "/api/admin/orgs", Value::Null, Some(&staff_token)).await.0, StatusCode::OK);

    assert_eq!(
        json_request(
            router.clone(),
            "PUT",
            &format!("/api/admin/users/{target_id}/admin-access"),
            json!({ "access": [] }),
            Some(&staff_token),
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        json_request(
            router.clone(),
            "POST",
            &format!("/api/admin/users/{target_id}/permissions"),
            json!({ "scope_type": "admin", "org_id": null, "resource": "people", "actions": ["view"] }),
            Some(&staff_token),
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        json_request(
            router.clone(),
            "DELETE",
            &format!("/api/admin/users/{target_id}/permissions/{}", Uuid::new_v4()),
            Value::Null,
            Some(&staff_token),
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        json_request(router, "GET", "/api/admin/permissions/catalog", Value::Null, Some(&staff_token)).await.0,
        StatusCode::FORBIDDEN
    );
}

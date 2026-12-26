mod support;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use support::App;

#[sqlx::test(migrations = "../../migrations")]
async fn a_member_of_ones_own_is_renamed_and_given_a_new_look(pool: PgPool) {
    let app = App::new(pool.clone());
    let ana = app.person("ana@acme.test").await;
    let ben = app.person("ben@acme.test").await;
    let (status, made) = app.send("POST", "/api/agents", &ana, json!({ "name": "Kasir", "role": "Counts the day's sales", "tools": [] })).await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    let path = format!("/api/agents/{}", made["agent_type"].as_str().unwrap());

    let edit = json!({ "name": "Kasir Pagi", "role": "Counts the morning's sales", "shape": "flower5", "tone": "sky" });
    assert_eq!(app.send("PUT", &path, &ana, edit.clone()).await.0, StatusCode::OK);
    let (_, crew) = app.get("/api/agents", &ana).await;
    let member = crew["agents"].as_array().unwrap().iter().find(|a| a["name"] == "Kasir Pagi").cloned().unwrap();
    assert_eq!((member["shape"].clone(), member["tone"].clone()), (json!("flower5"), json!("sky")));
    let prompt: String = sqlx::query_scalar("SELECT system_prompt FROM dynamic_agents WHERE name = 'Kasir Pagi'").fetch_one(&pool).await.unwrap();
    assert!(prompt.contains("Kasir Pagi") && prompt.contains("morning's sales"), "{prompt}");

    assert_eq!(app.send("PUT", &path, &ben, edit.clone()).await.0, StatusCode::NOT_FOUND);
    assert_eq!(app.send("PUT", "/api/agents/money", &ana, edit).await.0, StatusCode::NOT_FOUND);
    assert_eq!(app.send("PUT", &path, &ana, json!({ "name": "Nomi" })).await.0, StatusCode::CONFLICT);
    assert_eq!(app.send("PUT", &path, &ana, json!({ "name": " " })).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(app.send("PUT", &path, &ana, json!({ "tone": "neon" })).await.0, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn what_a_member_remembers_is_the_persons_choice(pool: PgPool) {
    let app = App::new(pool);
    let ana = app.person("ana@acme.test").await;
    assert_eq!(app.get("/api/agents/money/uses", &ana).await.1["memory"], "all");
    assert_eq!(app.send("PUT", "/api/agents/money", &ana, json!({ "memory": "own" })).await.0, StatusCode::OK);
    let (_, uses) = app.get("/api/agents/money/uses", &ana).await;
    assert_eq!((uses["memory"].clone(), uses["learned"].clone()), (json!("own"), json!(0)));
    assert_eq!(app.get("/api/agents/chitchat/uses", &ana).await.1["memory"], "all");
    let (status, _) = app.send("PUT", "/api/agents/money", &ana, json!({ "memory": "some" })).await;
    assert!(status.is_client_error());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_skill_from_the_library_reaches_the_whole_crew_until_a_member_has_it_off(pool: PgPool) {
    let app = App::new(pool.clone());
    let ana = app.person("ana@acme.test").await;
    let (status, library) = app.get("/api/skills/library", &ana).await;
    assert_eq!(status, StatusCode::OK);
    assert!(library.as_array().unwrap().iter().all(|one| one["added"] == false && one["title"]["id"].as_str().is_some_and(|t| !t.is_empty())));
    assert!(app.get("/api/skills/library/invoices", &ana).await.1["text"].as_str().unwrap().starts_with("# Invoices"));

    let (status, added) = app.send("POST", "/api/skills/library/invoices", &ana, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{added}");
    assert_eq!(added["origin"], "library");
    assert_eq!(app.send("POST", "/api/skills/library/invoices", &ana, json!({})).await.1["error"], "name_taken");
    assert_eq!(app.send("POST", "/api/skills/library/nope", &ana, json!({})).await.0, StatusCode::NOT_FOUND);
    let added_now = app.get("/api/skills/library", &ana).await.1.as_array().unwrap().iter().find(|one| one["slug"] == "invoices").unwrap()["added"].clone();
    assert_eq!(added_now, true);
    assert_eq!(app.get("/api/agents/everyone/skills", &ana).await.1["mine"][0]["name"], "invoices");

    let mut conn = pool.acquire().await.unwrap();
    assert_eq!(nomi_tools_skills::store::index(&mut conn, ana.id, "money").await.unwrap().len(), 1);
    let id = added["id"].as_str().unwrap();
    let (_, uses) = app.send("PUT", "/api/agents/money/uses", &ana, json!({ "kind": "skill", "key": id, "on": false })).await;
    assert_eq!(uses["skills"][0]["on"], false);
    assert!(nomi_tools_skills::store::index(&mut conn, ana.id, "money").await.unwrap().is_empty());
    assert!(nomi_tools_skills::store::find_enabled(&mut conn, ana.id, "money", "invoices").await.unwrap().is_none());
    assert_eq!(nomi_tools_skills::store::index(&mut conn, ana.id, "coding").await.unwrap().len(), 1);

    let path = format!("/api/agents/everyone/skills/{id}");
    assert_eq!(app.send("PUT", &path, &ana, json!({ "enabled": false })).await.0, StatusCode::OK);
    assert!(nomi_tools_skills::store::index(&mut conn, ana.id, "coding").await.unwrap().is_empty());
    assert_eq!(app.send("DELETE", &path, &ana, json!({})).await.0, StatusCode::NO_CONTENT);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM user_agent_off").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0);
}

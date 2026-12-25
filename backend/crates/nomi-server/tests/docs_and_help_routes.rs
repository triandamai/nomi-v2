mod support;

use axum::http::StatusCode;
use serde_json::{json, Value};
use sqlx::PgPool;
use support::App;

fn titles(list: &Value) -> Vec<&str> {
    list.as_array().unwrap().iter().map(|one| one["title"].as_str().unwrap()).collect()
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_articles_put_in_the_documentation_are_public(pool: PgPool) {
    let app = App::new(pool);
    let admin = app.admin("admin@nomi.test").await;
    let ana = app.person("ana@acme.test").await;
    let path = "/api/admin/support/articles";
    let article = |title: &str, more: Value| {
        let mut body = json!({ "title": title, "body": "# Start\n\nPress **Publish** when it looks right.", "tags": [] });
        body.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        body
    };
    assert_eq!(app.send("POST", path, &ana, article("Mine", json!({ "in_docs": true }))).await.0, StatusCode::FORBIDDEN);
    let (status, private) = app.send("POST", path, &admin, article("Another product", json!({}))).await;
    assert_eq!((status, private["in_docs"].clone()), (StatusCode::CREATED, json!(false)));
    let (_, english) = app.send("POST", path, &admin, article("Publish your app", json!({ "in_docs": true, "section": "Build" }))).await;
    assert_eq!(english["slug"], "publish-your-app");
    let indonesian = article("Terbitkan aplikasimu", json!({ "in_docs": true, "section": "Bangun", "slug": "publish-your-app", "language": "id" }));
    assert_eq!(app.send("POST", path, &admin, indonesian.clone()).await.0, StatusCode::CREATED);
    assert_eq!(app.send("POST", path, &admin, indonesian).await.0, StatusCode::CONFLICT);
    app.send("POST", path, &admin, article("Draft", json!({ "in_docs": true, "published": false }))).await;
    app.send("POST", path, &admin, article("Invite people", json!({ "in_docs": true }))).await;

    let (_, list) = app.get("/api/docs", &ana).await;
    assert_eq!(titles(&list), ["Invite people", "Publish your app"]);
    assert_eq!(list[1]["excerpt"], "Press Publish when it looks right.");
    assert_eq!(titles(&app.get("/api/docs?lang=id", &ana).await.1), ["Invite people", "Terbitkan aplikasimu"]);
    assert_eq!(titles(&app.get("/api/docs?q=invite", &ana).await.1), ["Invite people"]);
    assert!(titles(&app.get("/api/docs?q=%26%7C!", &ana).await.1).is_empty());

    let public = axum::http::Request::builder().uri("/api/docs/publish-your-app?lang=id").body(axum::body::Body::empty()).unwrap();
    let (status, _, body) = app.raw(public).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<Value>(&body).unwrap()["title"], "Terbitkan aplikasimu");
    for hidden in [private["slug"].as_str().unwrap(), "draft"] {
        assert_eq!(app.get(&format!("/api/docs/{hidden}"), &ana).await.0, StatusCode::NOT_FOUND);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_person_writes_the_team_answers_and_it_lands_in_their_inbox(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@nomi.test").await;
    let ana = app.person("ana@acme.test").await;
    let ben = app.person("ben@acme.test").await;
    assert_eq!(app.send("POST", "/api/help", &ana, json!({ "kind": "problem", "body": "  " })).await.0, StatusCode::BAD_REQUEST);
    let (status, thread) = app.send("POST", "/api/help", &ana, json!({ "kind": "problem", "body": "My app won't open." })).await;
    assert_eq!((status, thread["status"].clone()), (StatusCode::CREATED, json!("open")), "{thread}");
    assert!(thread["from"].is_null());
    let id = thread["id"].as_str().unwrap();

    assert_eq!(app.get("/api/admin/support/messages", &ben).await.0, StatusCode::FORBIDDEN);
    let (_, waiting) = app.get("/api/admin/support/messages?status=open", &admin).await;
    assert_eq!(waiting[0]["from"]["email"], "ana@acme.test");
    let (_, answered) = app.send("POST", &format!("/api/admin/support/messages/{id}/reply"), &admin, json!({ "body": "Fixed. Try again?" })).await;
    assert_eq!(answered["status"], "answered");

    let (_, mine) = app.get("/api/help", &ana).await;
    let said: Vec<bool> = mine[0]["messages"].as_array().unwrap().iter().map(|one| one["from_team"].as_bool().unwrap()).collect();
    assert_eq!(said, [false, true]);
    let notice: (String, String, String) = sqlx::query_as("SELECT title, body, link FROM notifications WHERE user_id = $1 ORDER BY created_at DESC LIMIT 1").bind(ana.id).fetch_one(&pool).await.unwrap();
    assert_eq!(notice, ("The Nomi team replied".into(), "Fixed. Try again?".into(), "/settings/help".into()));

    let reply = format!("/api/help/{id}/replies");
    assert_eq!(app.send("POST", &reply, &ben, json!({ "body": "Me too" })).await.0, StatusCode::NOT_FOUND);
    assert_eq!(app.send("POST", &reply, &ana, json!({ "body": "Still broken" })).await.1["status"], "open");
    assert_eq!(app.send("POST", &format!("/api/admin/support/messages/{id}/close"), &admin, json!({})).await.1["status"], "closed");
    assert!(app.get("/api/help", &ben).await.1.as_array().unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn too_many_messages_in_an_hour_are_turned_away(pool: PgPool) {
    let app = App::new(pool);
    let ana = app.person("ana@acme.test").await;
    let new = json!({ "kind": "question", "body": "Hello?" });
    for _ in 0..20 {
        assert_eq!(app.send("POST", "/api/help", &ana, new.clone()).await.0, StatusCode::CREATED);
    }
    assert_eq!(app.send("POST", "/api/help", &ana, new).await.0, StatusCode::TOO_MANY_REQUESTS);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_message_can_carry_a_project_the_person_can_open(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@nomi.test").await;
    let ana = app.person("ana@acme.test").await;
    let ben = app.person("ben@acme.test").await;
    let (project, _) = app.project(&ana, "Kasir Kopi").await;
    let asked = json!({ "kind": "problem", "body": "Checkout does not open.", "project_id": project });

    assert_eq!(app.send("POST", "/api/help", &ben, asked.clone()).await.0, StatusCode::NOT_FOUND);
    let (status, thread) = app.send("POST", "/api/help", &ana, asked).await;
    assert_eq!(status, StatusCode::CREATED, "{thread}");
    assert_eq!(thread["project"], json!({ "id": project, "name": "Kasir Kopi" }));
    let (_, waiting) = app.get("/api/admin/support/messages?status=open", &admin).await;
    assert_eq!(waiting[0]["project"]["name"], "Kasir Kopi");

    sqlx::query("DELETE FROM projects WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    let (_, mine) = app.get("/api/help", &ana).await;
    assert_eq!((mine[0]["project"].clone(), mine[0]["messages"].as_array().unwrap().len()), (Value::Null, 1));
}

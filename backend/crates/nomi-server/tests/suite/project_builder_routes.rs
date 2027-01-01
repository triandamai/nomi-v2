//! End-to-end HTTP + PostgreSQL tests for the project builder routes:
//! General Settings, Skills, Roadmap, Personalize & Shared Memory, Files & Media,
//! Email, Branding & SEO, SEO Audit, Analytics, and Showcase screenshots/metadata.

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{state as test_state, App, Person};

const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01";
const JPEG_MAGIC: &[u8] = b"\xff\xd8\xff\xe0\x00\x10JFIF\x00\x01";
const WEBP_MAGIC: &[u8] = b"RIFF\x18\x00\x00\x00WEBPVP8 ";
const GIF_MAGIC: &[u8] = b"GIF89a\x01\x00\x01\x00";
const ICO_MAGIC: &[u8] = &[0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x10, 0x10];

async fn upload_raw(
    app: &App,
    uri: &str,
    who: &Person,
    content_type: &str,
    extra_headers: &[(&str, &str)],
    bytes: &[u8],
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method("POST")
        .uri(uri)
        .header("authorization", format!("Bearer {}", who.token))
        .header(header::CONTENT_TYPE, content_type);
    for (k, v) in extra_headers {
        builder = builder.header(*k, *v);
    }
    let (status, _, body) = app.raw(builder.body(Body::from(bytes.to_vec())).unwrap()).await;
    let parsed = if body.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&body).into_owned()))
    };
    (status, parsed)
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_settings_crud_validation_and_entitlements(pool: PgPool) {
    let app = App::new(pool.clone());
    let owner = app.person("settings-owner@example.com").await;
    let admin = app.admin("settings-admin@example.com").await;
    let stranger = app.person("settings-stranger@example.com").await;
    let (project, _) = app.project(&owner, "Warung Kopi Kita").await;
    let (second_project, _) = app.project(&owner, "Warung Kedua").await;
    let (admin_project, _) = app.project(&admin, "Admin App").await;

    let uri = format!("/api/projects/{project}/settings");
    let (status, body) = app.get(&uri, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["name"], "Warung Kopi Kita");
    assert_eq!(body["slug"], "warung-kopi-kita");
    assert_eq!(body["show_nomi_badge"], true);
    assert_eq!(body["analytics_mode"], "on");
    assert_eq!(body["notification_prefs"]["deploy_alerts"], true);

    let (status, _) = app.get(&uri, &stranger).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = app.send("PUT", &uri, &owner, json!({ "name": "   " })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.send("PUT", &uri, &owner, json!({ "name": "x".repeat(200) })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.send("PUT", &uri, &owner, json!({ "slug": "bad/slug!" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.send("PUT", &uri, &owner, json!({ "slug": "a".repeat(70) })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.send("PUT", &uri, &owner, json!({ "analytics_mode": "invalid" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.send("PUT", &uri, &owner, json!({ "show_nomi_badge": false })).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, updated) = app
        .send(
            "PUT",
            &uri,
            &owner,
            json!({
                "name": "Kopi Nusantara",
                "slug": "kopi-nusantara",
                "analytics_mode": "gdpr",
                "notification_prefs": {
                    "deploy_alerts": false,
                    "crew_questions": true,
                    "seo_audit_alerts": true
                }
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["name"], "Kopi Nusantara");
    assert_eq!(updated["slug"], "kopi-nusantara");
    assert_eq!(updated["analytics_mode"], "gdpr");
    assert_eq!(updated["notification_prefs"]["seo_audit_alerts"], true);

    let (status, _) = app
        .send(
            "PUT",
            &format!("/api/projects/{second_project}/settings"),
            &owner,
            json!({ "slug": "kopi-nusantara" }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, admin_updated) = app
        .send(
            "PUT",
            &format!("/api/projects/{admin_project}/settings"),
            &admin,
            json!({ "show_nomi_badge": false, "analytics_mode": "off" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(admin_updated["show_nomi_badge"], false);
    assert_eq!(admin_updated["analytics_mode"], "off");
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_skills_crud_and_validation(pool: PgPool) {
    let app = App::new(pool);
    let owner = app.person("skills-owner@example.com").await;
    let stranger = app.person("skills-stranger@example.com").await;
    let (project, _) = app.project(&owner, "Skills App").await;
    let base = format!("/api/projects/{project}/skills");

    let (status, empty) = app.get(&base, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty["skills"].as_array().unwrap().len(), 0);

    let (status, _) = app.get(&base, &stranger).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = app
        .send("POST", &base, &owner, json!({ "name": "   ", "instructions": "Do X" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &base, &owner, json!({ "name": "a".repeat(90), "instructions": "Do X" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &base, &owner, json!({ "name": "Valid", "description": "d".repeat(300), "instructions": "Do X" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &base, &owner, json!({ "name": "Valid", "target_agent": "nobody", "instructions": "Do X" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &base, &owner, json!({ "name": "Valid", "instructions": "   " }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &base, &owner, json!({ "name": "Valid", "instructions": "x".repeat(13_000) }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, first) = app
        .send(
            "POST",
            &base,
            &owner,
            json!({
                "name": "QRIS Guard",
                "description": "Verify Indonesian QRIS totals",
                "target_agent": "coding",
                "instructions": "Always validate IDR integer totals before rendering QRIS."
            }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(first["slug"], "qris-guard");
    assert_eq!(first["target_agent"], "koda");
    assert_eq!(first["enabled"], true);
    let first_id = first["id"].as_str().unwrap().to_string();

    let (status, second) = app
        .send(
            "POST",
            &base,
            &owner,
            json!({
                "name": "QRIS Guard",
                "target_agent": "sora",
                "instructions": "Keep QRIS badges high contrast.",
                "enabled": false
            }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(second["slug"], "qris-guard-2");
    assert_eq!(second["enabled"], false);

    let (status, list) = app.get(&base, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["skills"].as_array().unwrap().len(), 2);

    let (status, updated) = app
        .send(
            "PATCH",
            &format!("{base}/{first_id}"),
            &owner,
            json!({
                "name": "QRIS Strict Guard",
                "description": "Updated rule",
                "target_agent": "dana",
                "instructions": "Validate totals and currency.",
                "enabled": false
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["name"], "QRIS Strict Guard");
    assert_eq!(updated["target_agent"], "dana");
    assert_eq!(updated["enabled"], false);

    let (status, _) = app
        .send("PATCH", &format!("{base}/{}", Uuid::new_v4()), &owner, json!({ "enabled": true }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = app.call("DELETE", &format!("{base}/{first_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.call("DELETE", &format!("{base}/{first_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_roadmap_initiatives_and_milestones(pool: PgPool) {
    let app = App::new(pool);
    let owner = app.person("roadmap-owner@example.com").await;
    let (project, _) = app.project(&owner, "Roadmap App").await;
    let base = format!("/api/projects/{project}/roadmap");

    let (status, empty) = app.get(&base, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty["initiatives"].as_array().unwrap().len(), 0);

    let (status, _) = app
        .send("POST", &format!("{base}/initiatives"), &owner, json!({ "title": "" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &format!("{base}/initiatives"), &owner, json!({ "title": "t".repeat(200) }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &format!("{base}/initiatives"), &owner, json!({ "title": "Valid", "status": "bogus" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &format!("{base}/initiatives"), &owner, json!({ "title": "Valid", "product_notes": "n".repeat(11_000) }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, init) = app
        .send(
            "POST",
            &format!("{base}/initiatives"),
            &owner,
            json!({
                "title": "Launch Online Ordering",
                "status": "in_progress",
                "product_notes": "Focus on mobile checkout speed.",
                "engineering_notes": "Reuse Postgres order schema."
            }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let init_id = init["id"].as_str().unwrap().to_string();
    assert_eq!(init["position"], 0);

    let (status, _) = app
        .send(
            "POST",
            &format!("{base}/initiatives/{}/milestones", Uuid::new_v4()),
            &owner,
            json!({ "title": "Orphan" }),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, ms1) = app
        .send(
            "POST",
            &format!("{base}/initiatives/{init_id}/milestones"),
            &owner,
            json!({ "title": "Menu catalog", "status": "in_progress" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let ms1_id = ms1["id"].as_str().unwrap().to_string();

    let (status, ms2) = app
        .send(
            "POST",
            &format!("{base}/initiatives/{init_id}/milestones"),
            &owner,
            json!({ "title": "QRIS checkout" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let ms2_id = ms2["id"].as_str().unwrap().to_string();

    let (status, ms1_done) = app
        .send(
            "PATCH",
            &format!("{base}/milestones/{ms1_id}"),
            &owner,
            json!({ "title": "Menu catalog v1", "status": "completed" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ms1_done["status"], "completed");

    let (status, _) = app
        .send("PATCH", &format!("{base}/milestones/{}", Uuid::new_v4()), &owner, json!({ "status": "completed" }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, init_upd) = app
        .send(
            "PATCH",
            &format!("{base}/initiatives/{init_id}"),
            &owner,
            json!({
                "title": "Launch Ordering v1",
                "status": "completed",
                "product_notes": "Shipped to customers",
                "engineering_notes": "Monitored via analytics"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(init_upd["completed_count"], 1);
    assert_eq!(init_upd["total_count"], 2);
    assert_eq!(init_upd["milestones"].as_array().unwrap().len(), 2);

    let (status, _) = app
        .send("PATCH", &format!("{base}/initiatives/{}", Uuid::new_v4()), &owner, json!({ "title": "Nope" }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, overview) = app.get(&base, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(overview["initiatives"][0]["completed_count"], 1);
    assert_eq!(overview["initiatives"][0]["total_count"], 2);

    let (status, _) = app.call("DELETE", &format!("{base}/milestones/{ms2_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.call("DELETE", &format!("{base}/milestones/{ms2_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = app.call("DELETE", &format!("{base}/initiatives/{init_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.call("DELETE", &format!("{base}/initiatives/{init_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_personalize_and_memory_docs_with_history_and_restore(pool: PgPool) {
    let app = App::new(pool);
    let owner = app.person("memory-owner@example.com").await;
    let (project, _) = app.project(&owner, "Memory App").await;
    let personalize_uri = format!("/api/projects/{project}/personalize");
    let docs_uri = format!("/api/projects/{project}/memory/docs");

    let (status, initial) = app.get(&personalize_uri, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(initial["app"]["content"], "");

    for (scope, text) in [
        ("personal", "Keep copy concise in Bahasa Indonesia."),
        ("organization", "Always format currency as Rp."),
        ("app", "Coffee shop menu with daily specials."),
    ] {
        let (status, saved) = app
            .send("PUT", &personalize_uri, &owner, json!({ "scope": scope, "content": text }))
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(saved[scope]["content"], text);
    }

    let (status, _) = app
        .send("PUT", &personalize_uri, &owner, json!({ "scope": "invalid", "content": "x" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("PUT", &personalize_uri, &owner, json!({ "scope": "app", "content": "x".repeat(10_500) }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, docs_resp) = app.get(&docs_uri, &owner).await;
    assert_eq!(status, StatusCode::OK);
    let docs = docs_resp["docs"].as_array().unwrap();
    assert_eq!(docs.len(), 2);
    assert_eq!(docs[0]["filename"], "MEMORY.md");
    let default_memory_id = docs[0]["id"].as_str().unwrap().to_string();

    let (status, _) = app
        .call("DELETE", &format!("{docs_uri}/{default_memory_id}"), Some(&owner.token), None)
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = app
        .send("POST", &docs_uri, &owner, json!({ "scope": "personal", "filename": "x.md" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &docs_uri, &owner, json!({ "scope": "app", "filename": "../escape" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let too_many_lines = (0..80).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
    let (status, _) = app
        .send("POST", &docs_uri, &owner, json!({ "scope": "app", "filename": "big", "content": too_many_lines }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, created) = app
        .send(
            "POST",
            &docs_uri,
            &owner,
            json!({
                "scope": "app",
                "filename": "brand-guide",
                "content": "# Brand\nPrimary color is forest green."
            }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["filename"], "brand-guide.md");
    assert_eq!(created["line_count"], 2);
    let doc_id = created["id"].as_str().unwrap().to_string();

    let (status, _) = app
        .send("POST", &docs_uri, &owner, json!({ "scope": "app", "filename": "brand-guide.md", "content": "dup" }))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, updated) = app
        .send(
            "PUT",
            &format!("{docs_uri}/{doc_id}"),
            &owner,
            json!({ "content": "# Brand\nPrimary color is warm espresso." }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["content"], "# Brand\nPrimary color is warm espresso.");

    let (status, _) = app
        .send("PUT", &format!("{docs_uri}/{}", Uuid::new_v4()), &owner, json!({ "content": "missing" }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, history) = app.get(&format!("{docs_uri}/{doc_id}/history"), &owner).await;
    assert_eq!(status, StatusCode::OK);
    let revs = history["revisions"].as_array().unwrap();
    assert!(!revs.is_empty());
    let rev_id = revs[0]["id"].as_str().unwrap().to_string();

    let (status, _) = app.get(&format!("{docs_uri}/{}/history", Uuid::new_v4()), &owner).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, restored) = app
        .call(
            "POST",
            &format!("{docs_uri}/{doc_id}/restore/{rev_id}"),
            Some(&owner.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(restored["content"], "# Brand\nPrimary color is forest green.");

    let (status, _) = app
        .call(
            "POST",
            &format!("{docs_uri}/{doc_id}/restore/{}", Uuid::new_v4()),
            Some(&owner.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = app.call("DELETE", &format!("{docs_uri}/{doc_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.call("DELETE", &format!("{docs_uri}/{doc_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_media_folders_uploads_public_serving_and_deletes(pool: PgPool) {
    let app = App::new(pool);
    let owner = app.person("media-owner@example.com").await;
    let (project, _) = app.project(&owner, "Media App").await;
    let base = format!("/api/projects/{project}/media");

    let (status, empty) = app.get(&base, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty["count"], 0);

    let (status, folder) = app
        .send("POST", &format!("{base}/folders"), &owner, json!({ "name": "photos" }))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(folder["is_folder"], true);
    let folder_id = folder["id"].as_str().unwrap().to_string();

    let (status, _) = app
        .send("POST", &format!("{base}/folders"), &owner, json!({ "name": "photos" }))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = app
        .send("POST", &format!("{base}/folders"), &owner, json!({ "folder": "../bad", "name": "x" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = upload_raw(&app, &format!("{base}/upload"), &owner, "image/png", &[("x-file-name", "empty.png")], b"").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, img) = upload_raw(
        &app,
        &format!("{base}/upload"),
        &owner,
        "image/png",
        &[("x-file-name", "hero%20banner.png"), ("x-folder-path", "photos")],
        PNG_MAGIC,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(img["name"], "hero banner.png");
    assert_eq!(img["category"], "image");
    let img_id = img["id"].as_str().unwrap().to_string();

    let (status, svg) = upload_raw(
        &app,
        &format!("{base}/upload"),
        &owner,
        "image/svg+xml",
        &[("x-file-name", "logo.svg")],
        b"<svg xmlns='http://www.w3.org/2000/svg'></svg>",
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let svg_id = svg["id"].as_str().unwrap().to_string();

    let (status, doc) = upload_raw(
        &app,
        &format!("{base}/upload"),
        &owner,
        "application/pdf",
        &[("x-file-name", "menu.pdf")],
        b"%PDF-1.4 sample",
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let doc_id = doc["id"].as_str().unwrap().to_string();

    let (status, filtered) = app
        .get(&format!("{base}?folder=photos&category=image&q=hero"), &owner)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(filtered["count"], 1);
    assert!(filtered["total_bytes"].as_i64().unwrap() > 0);

    let pub_img_req = Request::builder()
        .method("GET")
        .uri(format!("/api/hooks/sites/{project}/media/{img_id}/hero%20banner.png"))
        .body(Body::empty())
        .unwrap();
    let (status, headers, bytes) = app.raw(pub_img_req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "image/png");
    assert_eq!(bytes, PNG_MAGIC);

    let pub_svg_req = Request::builder()
        .method("GET")
        .uri(format!("/api/hooks/sites/{project}/media/{svg_id}/logo.svg"))
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = app.raw(pub_svg_req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "application/octet-stream");

    let missing_req = Request::builder()
        .method("GET")
        .uri(format!("/api/hooks/sites/{project}/media/{}/missing.png", Uuid::new_v4()))
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = app.raw(missing_req).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = app
        .call("DELETE", &format!("{base}/{folder_id}"), Some(&owner.token), None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = app
        .send("POST", &format!("{base}/bulk-delete"), &owner, json!({ "ids": [svg_id, doc_id] }))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_file_uploads_in_parts_up_to_the_configured_size(pool: PgPool) {
    let app = App::new(pool);
    let owner = app.person("big-file-owner@example.com").await;
    let stranger = app.person("big-file-stranger@example.com").await;
    let (project, _) = app.project(&owner, "Big File App").await;
    let base = format!("/api/projects/{project}/media/upload");
    let init = json!({ "name": "promo video.mp4", "folder": "videos", "content_type": "video/mp4", "size_bytes": 55 * 1024 * 1024 });

    let (status, _) = app.send("POST", &format!("{base}/init"), &stranger, init.clone()).await;
    assert!(status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND, "{status}");
    let (status, _) = app
        .send("POST", &format!("{base}/init"), &owner, json!({ "name": "huge.mp4", "size_bytes": 500 * 1024 * 1024 + 1 }))
        .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    let (status, _) = app.send("POST", &format!("{base}/init"), &owner, json!({ "name": "empty.mp4", "size_bytes": 0 })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, started) = app.send("POST", &format!("{base}/init"), &owner, init).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    assert!(started["part_size"].as_u64().unwrap() >= 5 * 1024 * 1024);
    let upload_id = started["upload_id"].as_str().unwrap().to_string();
    let media_id = started["media_id"].as_str().unwrap().to_string();
    let part_headers = |n: &'static str| {
        vec![("x-upload-id", upload_id.clone()), ("x-part-number", n.to_string()), ("x-media-id", media_id.clone()), ("x-file-name", "promo%20video.mp4".to_string())]
    };
    let send_part = |n: &'static str, bytes: Vec<u8>| {
        let headers = part_headers(n);
        let app = &app;
        let owner = &owner;
        let uri = format!("{base}/part");
        async move {
            let borrowed: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
            upload_raw(app, &uri, owner, "application/octet-stream", &borrowed, &bytes).await
        }
    };

    let (status, _) = send_part("1", vec![0u8; 10 * 1024 * 1024 + 1]).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    let (status, second) = send_part("2", b"world!".to_vec()).await;
    assert_eq!(status, StatusCode::OK, "{second}");
    let (status, first) = send_part("1", b"hello ".to_vec()).await;
    assert_eq!(status, StatusCode::OK, "{first}");

    let (status, saved) = app
        .send(
            "POST",
            &format!("{base}/complete"),
            &owner,
            json!({ "upload_id": upload_id, "media_id": media_id, "name": "promo video.mp4", "folder": "videos", "content_type": "video/mp4", "parts": [second, first] }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{saved}");
    assert_eq!(saved["id"], media_id.as_str());
    assert_eq!(saved["name"], "promo video.mp4");
    assert_eq!(saved["folder"], "videos");
    assert_eq!(saved["category"], "media");
    assert_eq!(saved["size_bytes"], 12);

    let (status, listed) = app.get(&format!("/api/projects/{project}/media?folder=videos"), &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["count"], 1);
    assert_eq!(listed["max_file_bytes"], 500 * 1024 * 1024);
    let served = Request::builder()
        .method("GET")
        .uri(format!("/api/hooks/sites/{project}/media/{media_id}/promo%20video.mp4"))
        .body(Body::empty())
        .unwrap();
    let (status, _, bytes) = app.raw(served).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(&bytes[..], b"hello world!");

    let (status, again) = app.send("POST", &format!("{base}/init"), &owner, json!({ "name": "cancel.mp4", "size_bytes": 12 })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = app
        .send("POST", &format!("{base}/abort"), &owner, json!({ "upload_id": again["upload_id"], "media_id": again["media_id"], "name": "cancel.mp4" }))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, listed) = app.get(&format!("/api/projects/{project}/media"), &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert!(listed["items"].as_array().unwrap().iter().all(|item| item["name"] != "cancel.mp4"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_media_public_range_head_cors_and_video_mime(pool: PgPool) {
    let app = App::new(pool);
    let owner = app.person("video-owner@example.com").await;
    let (project, _) = app.project(&owner, "Video App").await;
    let base = format!("/api/projects/{project}/media");
    let payload: &[u8] = b"0123456789abcdef";

    let (status, vid) = upload_raw(
        &app,
        &format!("{base}/upload"),
        &owner,
        "application/octet-stream",
        &[("x-file-name", "banner.mp4")],
        payload,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(vid["category"], "media");
    assert_eq!(vid["content_type"], "video/mp4");
    let vid_id = vid["id"].as_str().unwrap();
    let uri = format!("/api/hooks/sites/{project}/media/{vid_id}/banner.mp4");

    let head_req = Request::builder().method("HEAD").uri(&uri).body(Body::empty()).unwrap();
    let (status, headers, body) = app.raw(head_req).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.is_empty());
    assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "video/mp4");
    assert_eq!(headers.get(header::CONTENT_LENGTH).unwrap(), "16");
    assert_eq!(headers.get(header::ACCEPT_RANGES).unwrap(), "bytes");
    assert_eq!(headers.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).unwrap(), "*");
    assert_eq!(headers.get("cross-origin-resource-policy").unwrap(), "cross-origin");

    let range_req = Request::builder()
        .method("GET")
        .uri(&uri)
        .header(header::RANGE, "bytes=0-3")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = app.raw(range_req).await;
    assert_eq!(status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(headers.get(header::CONTENT_RANGE).unwrap(), "bytes 0-3/16");
    assert_eq!(headers.get(header::ACCEPT_RANGES).unwrap(), "bytes");
    assert_eq!(headers.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).unwrap(), "*");
    assert_eq!(headers.get("cross-origin-resource-policy").unwrap(), "cross-origin");
    assert_eq!(&body[..], b"0123");

    let bad_range_req = Request::builder()
        .method("GET")
        .uri(&uri)
        .header(header::RANGE, "bytes=999-1000")
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = app.raw(bad_range_req).await;
    assert_eq!(status, StatusCode::RANGE_NOT_SATISFIABLE);
    assert_eq!(headers.get(header::CONTENT_RANGE).unwrap(), "bytes */16");
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_email_identities_sending_suppressions_and_csv(pool: PgPool) {
    let app = App::new(pool);
    let owner = app.person("email-owner@example.com").await;
    let (project, _) = app.project(&owner, "Email App").await;
    let base = format!("/api/projects/{project}/email");

    let (status, overview) = app.get(&base, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(overview["reputation"]["sent"], 0);

    let (status, _) = app
        .send("POST", &format!("{base}/identities"), &owner, json!({ "kind": "address", "value": "bad-email" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &format!("{base}/identities"), &owner, json!({ "kind": "domain", "value": "localhost" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &format!("{base}/identities"), &owner, json!({ "kind": "unknown", "value": "x" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, addr) = app
        .send("POST", &format!("{base}/identities"), &owner, json!({ "kind": "address", "value": "hello@warungkopi.id" }))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let addr_id = addr["id"].as_str().unwrap().to_string();

    let (status, _) = app
        .send("POST", &format!("{base}/identities"), &owner, json!({ "kind": "address", "value": "hello@warungkopi.id" }))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, domain) = app
        .send("POST", &format!("{base}/identities"), &owner, json!({ "kind": "domain", "value": "kopikita.id" }))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(domain["dns_records"].as_array().unwrap().len(), 4);
    let domain_id = domain["id"].as_str().unwrap().to_string();

    let (status, _) = app
        .send(
            "POST",
            &format!("{base}/send"),
            &owner,
            json!({ "from_address": "bad", "to_address": "user@example.com", "subject": "Hi", "body": "Body" }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send(
            "POST",
            &format!("{base}/send"),
            &owner,
            json!({ "from_address": "hello@warungkopi.id", "to_address": "user@example.com", "subject": "", "body": "Body" }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send(
            "POST",
            &format!("{base}/send"),
            &owner,
            json!({ "from_address": "hello@warungkopi.id", "to_address": "user@example.com", "subject": "Hi", "body": "" }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send(
            "POST",
            &format!("{base}/send"),
            &owner,
            json!({ "from_address": "hello@warungkopi.id", "to_address": "user@example.com", "subject": "Hi", "body": "Hello!" }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, verified) = app
        .call("POST", &format!("{base}/identities/{addr_id}/verify"), Some(&owner.token), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(verified["status"], "verified");

    let (status, _) = app
        .call("POST", &format!("{base}/identities/{}/verify", Uuid::new_v4()), Some(&owner.token), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, sent) = app
        .send(
            "POST",
            &format!("{base}/send"),
            &owner,
            json!({
                "from_address": "hello@warungkopi.id",
                "to_address": "customer@example.com",
                "subject": "Order Confirmed",
                "body": "Your iced coffee is ready!"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(sent["to_address"], "customer@example.com");

    let (status, _) = app
        .send("POST", &format!("{base}/suppressions"), &owner, json!({ "email": "not-valid" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &format!("{base}/suppressions"), &owner, json!({ "email": "blocked@example.com", "reason": "nope" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, sup) = app
        .send(
            "POST",
            &format!("{base}/suppressions"),
            &owner,
            json!({ "email": "blocked@example.com", "reason": "hard_bounce" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let sup_id = sup["id"].as_str().unwrap().to_string();

    let (status, _) = app
        .send(
            "POST",
            &format!("{base}/send"),
            &owner,
            json!({
                "from_address": "hello@warungkopi.id",
                "to_address": "blocked@example.com",
                "subject": "Should Block",
                "body": "Blocked recipient"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, imported) = app
        .send(
            "POST",
            &format!("{base}/suppressions/import"),
            &owner,
            json!({ "csv": "address,reason\nimported@example.com,unsubscribe\ninvalid-line\n" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(imported["imported"], 1);

    let export_req = Request::builder()
        .method("GET")
        .uri(format!("{base}/suppressions/export"))
        .header("authorization", format!("Bearer {}", owner.token))
        .body(Body::empty())
        .unwrap();
    let (status, headers, csv_bytes) = app.raw(export_req).await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.get(header::CONTENT_TYPE).unwrap().to_str().unwrap().contains("text/csv"));
    let csv_text = String::from_utf8(csv_bytes).unwrap();
    assert!(csv_text.contains("blocked@example.com,hard_bounce"));
    assert!(csv_text.contains("imported@example.com,unsubscribe"));

    let (status, populated) = app.get(&base, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(populated["identities"].as_array().unwrap().len(), 2);
    assert_eq!(populated["messages"].as_array().unwrap().len(), 2);
    assert_eq!(populated["suppressions"].as_array().unwrap().len(), 2);

    let (status, _) = app.call("DELETE", &format!("{base}/suppressions/{sup_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.call("DELETE", &format!("{base}/identities/{domain_id}"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_seo_branding_uploads_and_public_routes(pool: PgPool) {
    let app = App::new(pool);
    let owner = app.person("seo-owner@example.com").await;
    let admin = app.admin("seo-admin@example.com").await;
    let (project, _) = app.project(&owner, "SEO App").await;
    let (admin_project, _) = app.project(&admin, "Admin SEO App").await;

    let seo_uri = format!("/api/projects/{project}/seo");
    let branding_uri = format!("/api/projects/{project}/branding");

    let (status, seo) = app.get(&seo_uri, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(seo["twitter_card"], "summary_large_image");

    let (status, _) = app.send("PUT", &seo_uri, &owner, json!({ "twitter_card": "bad" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.send("PUT", &seo_uri, &owner, json!({ "branding_theme": "neon" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.send("PUT", &seo_uri, &owner, json!({ "branding_accent": "green" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.send("PUT", &seo_uri, &owner, json!({ "og_image_url": "ftp://bad" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.send("PUT", &seo_uri, &owner, json!({ "title": "t".repeat(150) })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, updated_seo) = app
        .send(
            "PUT",
            &seo_uri,
            &owner,
            json!({
                "title": "Warung Kopi Menu",
                "description": "Fresh Indonesian coffee delivered daily.",
                "og_title": "Warung Kopi",
                "og_description": "Order online now.",
                "twitter_card": "summary",
                "branding_theme": "dark",
                "branding_accent": "#16A34A"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated_seo["branding_accent"], "#16a34a");
    assert_eq!(updated_seo["branding_theme"], "dark");

    let (status, branding) = app.get(&branding_uri, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(branding["can_hide_badge"], false);

    let (status, _) = app
        .send("PUT", &branding_uri, &owner, json!({ "show_nomi_badge": false }))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, admin_branding) = app
        .send(
            "PUT",
            &format!("/api/projects/{admin_project}/branding"),
            &admin,
            json!({ "title": "Admin Brand", "show_nomi_badge": false }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(admin_branding["show_nomi_badge"], false);

    let banner_uri = format!("{seo_uri}/banner");
    let (status, _) = upload_raw(&app, &banner_uri, &owner, "text/plain", &[], b"hello").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = upload_raw(&app, &banner_uri, &owner, "image/png", &[], b"").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = upload_raw(&app, &banner_uri, &owner, "image/png", &[], b"not-png").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, banner) = upload_raw(&app, &banner_uri, &owner, "image/png", &[], PNG_MAGIC).await;
    assert_eq!(status, StatusCode::OK);
    let banner_url = banner["og_image_url"].as_str().unwrap();
    let banner_file = banner_url.rsplit('/').next().unwrap();

    let (status, headers, bytes) = app
        .raw(
            Request::builder()
                .method("GET")
                .uri(format!("/api/hooks/sites/{project}/og-image/{banner_file}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "image/png");
    assert_eq!(bytes, PNG_MAGIC);

    let (status, _, _) = app
        .raw(
            Request::builder()
                .method("GET")
                .uri(format!("/api/hooks/sites/{project}/og-image/not-a-uuid.png"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = app.call("DELETE", &banner_uri, Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let icon_uri = format!("{branding_uri}/icon");
    let (status, _) = upload_raw(&app, &icon_uri, &owner, "text/plain", &[], b"hi").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = upload_raw(&app, &icon_uri, &owner, "image/x-icon", &[], b"bad").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, icon) = upload_raw(&app, &icon_uri, &owner, "image/x-icon", &[], ICO_MAGIC).await;
    assert_eq!(status, StatusCode::OK);
    let icon_file = icon["favicon_url"].as_str().unwrap().rsplit('/').next().unwrap();

    let (status, headers, bytes) = app
        .raw(
            Request::builder()
                .method("GET")
                .uri(format!("/api/hooks/sites/{project}/favicon/{icon_file}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "image/x-icon");
    assert_eq!(bytes, ICO_MAGIC);

    let (status, _) = upload_raw(&app, &icon_uri, &owner, "image/jpeg", &[], JPEG_MAGIC).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = upload_raw(&app, &icon_uri, &owner, "image/webp", &[], WEBP_MAGIC).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = upload_raw(&app, &icon_uri, &owner, "image/gif", &[], GIF_MAGIC).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = app.call("DELETE", &icon_uri, Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_seo_audit_run_history_and_autopilot(pool: PgPool) {
    let state = test_state(pool.clone());
    let storage = state.project_storage.clone();
    let app = App::with_state(pool.clone(), state);
    let owner = app.person("audit-owner@example.com").await;
    let admin = app.admin("audit-admin@example.com").await;
    let (project, _) = app.project(&owner, "Audit App").await;
    let (admin_project, _) = app.project(&admin, "Admin Audit App").await;

    let html = "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Warung Kopi Nusantara</title><meta name=\"description\" content=\"Fresh specialty coffee daily.\"></head><body><main><h1>Warung Kopi</h1></main></body></html>";
    for pid in [project, admin_project] {
        storage
            .put_bytes(&nomi_agent_coding::files::project_file_key(pid, "index.html"), html.as_bytes().to_vec(), "text/html")
            .await
            .unwrap();
        sqlx::query("INSERT INTO project_files (project_id, path, size_bytes, content_type) VALUES ($1, 'index.html', $2, 'text/html')")
            .bind(pid)
            .bind(html.len() as i64)
            .execute(&pool)
            .await
            .unwrap();
    }

    let base = format!("/api/projects/{project}/seo/audit");
    let (status, initial) = app.get(&base, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert!(initial["latest"].is_null());

    let (status, _) = app
        .send("POST", &format!("{base}/run"), &owner, json!({ "audit_type": "invalid" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("POST", &format!("{base}/run"), &owner, json!({ "audit_type": "standard" }))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, ran) = app
        .send("POST", &format!("{base}/run"), &owner, json!({ "audit_type": "quick" }))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ran["latest"]["checks_total"], 34);
    assert_eq!(ran["latest"]["changes_summary"], "Initial audit");

    let (status, _) = app
        .send("PUT", &format!("{base}/autopilot"), &owner, json!({ "auto_fix_mode": "bogus" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("PUT", &format!("{base}/autopilot"), &owner, json!({ "standard_audit_enabled": true }))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, autopilot) = app
        .send(
            "PUT",
            &format!("{base}/autopilot"),
            &owner,
            json!({ "quick_audit_enabled": false, "auto_fix_mode": "off" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(autopilot["quick_audit_enabled"], false);
    assert_eq!(autopilot["auto_fix_mode"], "off");

    let admin_base = format!("/api/projects/{admin_project}/seo/audit");
    for _ in 0..2 {
        let (status, _) = app.send("POST", &format!("{admin_base}/run"), &admin, json!({ "audit_type": "quick" })).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (_, second) = app.get(&admin_base, &admin).await;
    assert_eq!(second["history"].as_array().unwrap().len(), 2);
    assert_eq!(second["latest"]["changes_summary"], "No changes");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_promise_we_cannot_keep_is_refused(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("seo-promise@example.com").await;
    let (project, _) = app.project(&admin, "Promises").await;
    let base = format!("/api/projects/{project}/seo/audit");
    for audit_type in ["standard", "comprehensive"] {
        let (status, body) = app.send("POST", &format!("{base}/run"), &admin, json!({ "audit_type": audit_type })).await;
        assert_eq!((status, body.to_string().contains("not_available")), (StatusCode::CONFLICT, true), "{audit_type}: {body}");
    }
    let promises = [
        json!({ "quick_audit_enabled": true }),
        json!({ "standard_audit_enabled": true }),
        json!({ "comprehensive_audit_enabled": true }),
        json!({ "auto_fix_mode": "all" }),
        json!({ "auto_publish_fixes": true }),
    ];
    for promise in promises {
        let (status, body) = app.send("PUT", &format!("{base}/autopilot"), &admin, promise.clone()).await;
        assert_eq!((status, body.to_string().contains("not_available")), (StatusCode::CONFLICT, true), "{promise}: {body}");
    }
    let off = json!({ "quick_audit_enabled": false, "standard_audit_enabled": false, "comprehensive_audit_enabled": false, "auto_fix_mode": "off", "auto_publish_fixes": false });
    let (status, settings) = app.send("PUT", &format!("{base}/autopilot"), &admin, off).await;
    assert_eq!((status, &settings["standard_audit_enabled"]), (StatusCode::OK, &json!(false)), "turning it off always works");
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_analytics_ranges_and_hit_aggregation(pool: PgPool) {
    let app = App::new(pool.clone());
    let owner = app.person("analytics-owner@example.com").await;
    let admin = app.admin("analytics-admin@example.com").await;
    let (project, _) = app.project(&owner, "Analytics App").await;
    let (admin_project, _) = app.project(&admin, "Admin Analytics App").await;

    for (kind, host, path, dur, vid, mins_ago) in [
        ("visit", Some("google.com"), Some("/"), None, Some("v1"), 120),
        ("pageview", None, Some("/"), None, Some("v1"), 120),
        ("pageview", None, Some("/menu"), None, Some("v1"), 118),
        ("visit", None, Some("/"), None, Some("v2"), 60),
        ("pageview", None, Some("/"), None, Some("v2"), 60),
        ("perf", None, Some("/"), Some(420), None, 30),
    ] {
        sqlx::query(
            "INSERT INTO site_hits (project_id, kind, referrer_host, path, duration_ms, visitor_id, at) \
             VALUES ($1, $2, $3, $4, $5, $6, now() - make_interval(mins => $7))",
        )
        .bind(project)
        .bind(kind)
        .bind(host)
        .bind(path)
        .bind(dur)
        .bind(vid)
        .bind(mins_ago)
        .execute(&pool)
        .await
        .unwrap();
    }

    let uri = format!("/api/projects/{project}/analytics");
    let (status, body) = app.get(&uri, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["range"], "7d");
    assert_eq!(body["visitors"], 2);
    assert_eq!(body["pageviews"], 3);
    assert_eq!(body["pages"][0]["path"], "/");

    let (status, h24) = app.get(&format!("{uri}?range=24h"), &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(h24["range"], "24h");

    let (status, _) = app.get(&format!("{uri}?range=invalid"), &owner).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.get(&format!("{uri}?range=30d"), &owner).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let admin_uri = format!("/api/projects/{admin_project}/analytics");
    let (status, d30) = app.get(&format!("{admin_uri}?range=30d"), &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(d30["range"], "30d");
    let (status, d90) = app.get(&format!("{admin_uri}?range=90d"), &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(d90["range"], "90d");
}

#[sqlx::test(migrations = "../../migrations")]
async fn project_showcase_extended_metadata_and_screenshots(pool: PgPool) {
    let app = App::new(pool);
    let owner = app.person("showcase-shots@example.com").await;
    let (project, _) = app.project(&owner, "Showcase Shots App").await;
    let base = format!("/api/projects/{project}/showcase");

    let (status, _) = app
        .send("PUT", &base, &owner, json!({ "showcase": false, "name": "n".repeat(121) }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("PUT", &base, &owner, json!({ "showcase": false, "subtitle": "s".repeat(200) }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app
        .send("PUT", &base, &owner, json!({ "showcase": false, "description": "d".repeat(5000) }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, updated) = app
        .send(
            "PUT",
            &base,
            &owner,
            json!({
                "showcase": false,
                "name": "Warung Kopi Showcase",
                "subtitle": "Fast mobile coffee menu",
                "category": "Food & Beverage",
                "description": "Order specialty iced coffee with QRIS.",
                "remixable": true
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["name"], "Warung Kopi Showcase");
    assert_eq!(updated["category"], "Food & Beverage");
    assert_eq!(updated["remixable"], true);

    let shots_uri = format!("{base}/screenshots");
    let (status, _) = upload_raw(&app, &shots_uri, &owner, "text/plain", &[], b"bad").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = upload_raw(&app, &shots_uri, &owner, "image/png", &[], b"").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = upload_raw(&app, &shots_uri, &owner, "image/png", &[], b"not-png").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, with_shot) = upload_raw(&app, &shots_uri, &owner, "image/png", &[], PNG_MAGIC).await;
    assert_eq!(status, StatusCode::CREATED);
    let shot = &with_shot["screenshots"][0];
    let shot_id = shot["id"].as_str().unwrap().to_string();
    let shot_file = shot["url"].as_str().unwrap().rsplit('/').next().unwrap();

    let (status, headers, bytes) = app
        .raw(
            Request::builder()
                .method("GET")
                .uri(format!("/api/hooks/sites/{project}/showcase/{shot_file}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "image/png");
    assert_eq!(bytes, PNG_MAGIC);

    let (status, _, _) = app
        .raw(
            Request::builder()
                .method("GET")
                .uri(format!("/api/hooks/sites/{project}/showcase/not-valid.png"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    for (ct, magic) in [
        ("image/jpeg", JPEG_MAGIC),
        ("image/webp", WEBP_MAGIC),
        ("image/gif", GIF_MAGIC),
        ("image/png", PNG_MAGIC),
        ("image/png", PNG_MAGIC),
    ] {
        let (status, _) = upload_raw(&app, &shots_uri, &owner, ct, &[], magic).await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (status, _) = upload_raw(&app, &shots_uri, &owner, "image/png", &[], PNG_MAGIC).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, after_delete) = app
        .call("DELETE", &format!("{shots_uri}/{shot_id}"), Some(&owner.token), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(after_delete["screenshots"].as_array().unwrap().len(), 5);
}

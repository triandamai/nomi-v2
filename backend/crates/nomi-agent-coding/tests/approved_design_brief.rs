//! The `design` setting is read through the process-wide settings cache and pool, so these tests
//! have a process of their own: a neighbour reading settings would borrow their connections. They
//! take turns in it, because each switches `design` for the whole process.

mod brief_support;

use brief_support::{agent, plan, said, seed, Seeded, BAKERY_PLAN};
use nomi_agent_core::SubAgent;
use sqlx::PgPool;
use uuid::Uuid;

static DESIGN_SETTING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn design(pool: &PgPool, on: bool) {
    let key: String = nomi_test_support::TEST_SETTINGS_KEY.iter().map(|b| format!("{b:02x}")).collect();
    std::env::set_var("SETTINGS_ENCRYPTION_KEY", key);
    nomi_settings::config::install(pool.clone());
    let admin: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    nomi_settings::config::set_agent_on(pool, nomi_agent_core::crew::DESIGN_AGENT_TYPE, on, admin).await.unwrap();
    nomi_settings::config::forget();
}

async fn handed_over(pool: &PgPool, seeded: &Seeded) {
    use nomi_agent_core::design_artifact::{self, DesignArtifact};
    use nomi_agent_core::design_handoff::{self, Package, Spec};
    use serde_json::json;
    let html = "<html><head><meta name=\"viewport\" content=\"width=device-width\"><title>Home</title></head><body><h1 data-design-id=\"hero\">Fresh at six</h1></body></html>";
    let artifact = DesignArtifact::parse(&json!({"direction_id": "editorial", "title": "Approved pass", "files": [{"path": "index.html", "content": html}, {"path": "styles.css", "content": "h1 { color: #B5532A }"}]})).unwrap();
    let spec = json!({
        "design_system": {"colors": [{"name": "Accent", "value": "#B5532A"}], "typography": [{"role": "Heading", "font": "Fraunces"}]},
        "sitemap": [{"path": "index.html", "title": "Home", "purpose": "Landing"}],
        "user_flows": [{"name": "Pre-order", "steps": ["Open Home", "Tap Order"]}],
        "pages": [{"path": "index.html", "purpose": "Landing", "sections": ["hero"]}],
        "components": [{"id": "hero", "name": "Hero", "description": "Headline over a photo"}],
        "responsive": ["One column under 720px"],
        "accessibility": ["Contrast at least 4.5:1"],
        "decisions": [{"decision": "Serif headings", "reason": "Warmth"}]
    });
    let mut conn = pool.acquire().await.unwrap();
    let version = design_artifact::save(&mut conn, seeded.session_id, Uuid::new_v4(), seeded.user_id, None, &artifact).await.unwrap();
    let package = Package {
        spec: Spec::parse(&spec, &artifact.manifest).unwrap(),
        artifact_version: version,
        direction_id: "editorial".into(),
        studio_link: format!("/chat/{}/design?version={version}", seeded.session_id),
        published_url: None,
        brief_version: None,
        brief: None,
        feedback: vec![],
    };
    assert_eq!(design_handoff::save(&mut conn, seeded.session_id, Uuid::new_v4(), seeded.user_id, &package).await.unwrap(), 1);
    assert_eq!(design_handoff::latest(&mut conn, seeded.session_id).await.unwrap(), Some((1, package)), "it is kept as it was written");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_pictures_of_an_approved_design_come_along_into_the_app(pool: PgPool) {
    let _my_turn = DESIGN_SETTING.lock().await;
    use nomi_agent_core::{design_artifact, design_images};
    let kept_in = std::env::temp_dir().join(format!("nomi-design-pictures-{}", Uuid::new_v4()));
    std::env::set_var("ATTACHMENTS_DIR", &kept_in);
    let seeded = seed(&pool).await;
    design(&pool, true).await;
    handed_over(&pool, &seeded).await;
    let here = design_images::new_file_name("image/jpeg");
    let gone = design_images::new_file_name("image/jpeg");
    nomi_storage::blob::attachment_store().put_bytes(&design_images::key(seeded.session_id, &here), b"a loaf of bread".to_vec(), "image/jpeg").await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let version = design_artifact::latest(&mut conn, seeded.session_id).await.unwrap().unwrap().0;
    sqlx::query("UPDATE design_artifact_files f SET content = content || $3 FROM design_artifacts a WHERE a.id = f.artifact_id AND a.session_id = $1 AND a.version = $2 AND f.path = 'index.html'")
        .bind(seeded.session_id)
        .bind(version)
        .bind(format!("<img src=\"_images/{here}\"><img src=\"_images/{gone}\">"))
        .execute(&pool)
        .await
        .unwrap();

    let koda = agent();
    let messages = vec![said(&format!("Project {}: build the approved design", seeded.project_id))];
    let brief = koda.domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.expect("a brief");
    let in_the_app: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 AND path LIKE '%images/%'").bind(seeded.project_id).fetch_all(&pool).await.unwrap();
    assert_eq!(in_the_app, [format!("static/images/{here}")]);
    assert!(brief.contains(&format!("src=\"/images/{here}\"")), "Koda reads the address it has in the app");
    assert!(brief.contains(&format!("_images/{gone}")), "a picture that's gone isn't promised");

    let version = |pool: PgPool| async move { sqlx::query_scalar::<_, i64>("SELECT files_version FROM projects WHERE id = $1").bind(seeded.project_id).fetch_one(&pool).await.unwrap() };
    let before = version(pool.clone()).await;
    koda.domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.expect("a brief");
    assert_eq!(version(pool.clone()).await, before, "they are copied once");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_approved_design_is_in_the_brief_where_design_is_rolled_out(pool: PgPool) {
    let _my_turn = DESIGN_SETTING.lock().await;
    let seeded = seed(&pool).await;
    plan(&pool, &seeded, seeded.rena, "Bakery site", 1, BAKERY_PLAN).await;
    let messages = vec![said(&format!("Project {}: build the approved design", seeded.project_id))];
    let mut conn = pool.acquire().await.unwrap();

    design(&pool, true).await;
    let before = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.expect("a brief");
    assert!(!before.contains("The approved design"), "nothing was handed over yet");

    handed_over(&pool, &seeded).await;
    let brief = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.expect("a brief");
    assert!(brief.contains("## The approved design\n") && brief.contains("# Design handoff (version 1)\nApproved preview: version 1 of direction editorial"), "{brief}");
    assert!(brief.contains("- Accent: #B5532A") && brief.contains("## Responsive rules\n- One column under 720px"));
    assert!(brief.contains("#### index.html\n") && brief.contains("Fresh at six") && brief.contains("#### styles.css\nh1 { color: #B5532A }"), "the approved preview's own files");
    assert!(brief.contains("Bakery site") && brief.contains("Done when"), "Rena's plan is still there");
    assert!(brief.find("Bakery site").unwrap() < brief.find("## The approved design").unwrap(), "after the plan");

    design(&pool, false).await;
    let off = agent().domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &messages).await.expect("a brief");
    assert_eq!(off, before, "with Design off the brief is what it always was");
}

//! A closed account's content is erased 30 days after it was closed: every table that holds
//! something of theirs is classified (erase, keep or anonymise), the erasure runs in one
//! transaction per account, and the stored files and published apps go after it commits.

/// The server tests' shared helpers.
#[path = "../../nomi-server/tests/support/mod.rs"]
mod support;

use std::path::PathBuf;

use chrono::{Duration, Utc};
use nomi_storage::blob::BlobStore;
use nomi_storage::ProjectStore;
use nomi_worker::account_erasure::{self as erasure, Fate, Stores, Summary, CLASSIFICATION, ERASE_STEPS, GUARDED_EDGES};
use serde_json::json;
use sqlx::PgPool;
use support::{App, Person};
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const PASSWORD: &str = "correct-password";
const EMBEDDING_DIMENSIONS: usize = 1536;

fn temp_root(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("nomi-erasure-{tag}-{}", Uuid::new_v4()))
}

fn stores(root: &std::path::Path) -> Stores {
    Stores {
        blobs: BlobStore::Disk(root.join("blobs")),
        projects: ProjectStore::at(root.join("projects")),
        http: reqwest::Client::new(),
        shipyard: None,
    }
}

async fn org_of(pool: &PgPool, person: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT org_id FROM memberships WHERE user_id = $1 AND status = 'active' ORDER BY created_at LIMIT 1")
        .bind(person)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn exec(pool: &PgPool, sql: &str, person: Uuid) {
    sqlx::query(sql).bind(person).execute(pool).await.unwrap_or_else(|e| panic!("{sql}: {e}"));
}

async fn count(pool: &PgPool, sql: &str, person: Uuid) -> i64 {
    sqlx::query_scalar(sql).bind(person).fetch_one(pool).await.unwrap_or_else(|e| panic!("{sql}: {e}"))
}

/// What one person's account holds: a chat with a crew, files, money, memory, a published
/// project, billing records, and the stored files behind them.
struct Filled {
    session: Uuid,
    project: Uuid,
    blob_keys: Vec<String>,
    project_keys: Vec<String>,
}

async fn put_blob(store: &BlobStore, key: &str) {
    store.put_bytes(key, b"stored".to_vec(), "application/octet-stream").await.unwrap();
}

async fn fill(pool: &PgPool, stores: &Stores, person: Uuid, org: Uuid) -> Filled {
    let identity: Uuid = sqlx::query_scalar("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'web', $2) RETURNING id")
        .bind(person)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id, title) VALUES ($1, 'web', $2, $3, 'Laporan keuangan Agustus') RETURNING id")
        .bind(org)
        .bind(Uuid::new_v4().to_string())
        .bind(person)
        .fetch_one(pool)
        .await
        .unwrap();
    let voice = format!("voice/{person}/{}.mp3", Uuid::new_v4());
    let message: Uuid = sqlx::query_scalar("INSERT INTO messages (session_id, sender_channel_identity_id, content, content_blocks) VALUES ($1, $2, 'Total belanja Rp 249.000', $3) RETURNING id")
        .bind(session)
        .bind(identity)
        .bind(json!([{ "kind": "voice", "url": format!("/{voice}") }]))
        .fetch_one(pool)
        .await
        .unwrap();
    let agent_session: Uuid = sqlx::query_scalar("INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status) VALUES ($1, $2, 'money', 'completed') RETURNING id")
        .bind(session)
        .bind(identity)
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO agent_events (session_id, agent_session_id, sender_channel_identity_id, event_type, payload) VALUES ($1, $2, $3, 'tool_call', '{}')")
        .bind(session)
        .bind(agent_session)
        .bind(identity)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text) VALUES ($1, $2, 'catat belanja')")
        .bind(session)
        .bind(identity)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO approval_resumes (message_id, decision) VALUES ($1, 'approve')").bind(message).execute(pool).await.unwrap();
    let plan_key = format!("plans/{agent_session}/1.md");
    sqlx::query("INSERT INTO agent_plans (session_id, agent_session_id, user_id, title, version, content_s3_key) VALUES ($1, $2, $3, 'Rencana', 1, $4)")
        .bind(session)
        .bind(agent_session)
        .bind(person)
        .bind(&plan_key)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO agent_delegations (session_id, user_id, requesting_agent_type, target_agent_type, task) VALUES ($1, $2, 'supervisor', 'money', 'hitung')")
        .bind(session)
        .bind(person)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO scheduled_jobs (session_id, user_id, created_by_agent_type, target_agent_type, label, prompt, run_at) VALUES ($1, $2, 'reminders', 'reminders', 'Bayar listrik', 'ingatkan', now())")
        .bind(session)
        .bind(person)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO chat_episodes (session_id, position, starts_at, ends_at, message_count, title, summary) VALUES ($1, 0, now(), now(), 1, 'Belanja', 'Belanja bulanan')")
        .bind(session)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO message_feedback (message_id, user_id, rating) VALUES ($1, $2, 'up')").bind(message).bind(person).execute(pool).await.unwrap();

    let attachment = Uuid::new_v4();
    let attachment_key = format!("attachments/{person}/{attachment}");
    let preview_key = format!("attachments/{person}/{attachment}.preview.jpg");
    sqlx::query("INSERT INTO attachments (id, user_id, session_id, message_id, name, mime, kind, size_bytes, storage_key, preview_key) VALUES ($1, $2, $3, $4, 'bca-sep-2026.pdf', 'application/pdf', 'pdf', 6, $5, $6)")
        .bind(attachment)
        .bind(person)
        .bind(session)
        .bind(message)
        .bind(&attachment_key)
        .bind(&preview_key)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO chat_file_notes (attachment_id, session_id, message_id) VALUES ($1, $2, $3)")
        .bind(attachment)
        .bind(session)
        .bind(message)
        .execute(pool)
        .await
        .unwrap();
    let avatar = format!("avatars/{person}/{}.png", Uuid::new_v4());
    let orphan = format!("attachments/{person}/{}", Uuid::new_v4());
    let media = format!("project-media/{}/kopi.jpg", Uuid::new_v4());
    let blob_keys = vec![attachment_key, preview_key, voice, plan_key, avatar, orphan, media.clone()];
    for key in &blob_keys {
        put_blob(&stores.blobs, key).await;
    }

    let transaction: Uuid = sqlx::query_scalar("INSERT INTO money_transactions (user_id, occurred_at, amount_cents, category, description) VALUES ($1, now(), 24900000, 'belanja', 'Superindo') RETURNING id")
        .bind(person)
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO money_transaction_items (transaction_id, user_id, name, amount_cents) VALUES ($1, $2, 'Beras 5 kg', 7500000)")
        .bind(transaction)
        .bind(person)
        .execute(pool)
        .await
        .unwrap();
    let vector = format!("[{}]", vec!["0"; EMBEDDING_DIMENSIONS].join(","));
    sqlx::query("INSERT INTO memory_items (user_id, content, embedding, source_message_id) VALUES ($1, 'Budi suka kopi', $2::vector, $3)")
        .bind(person)
        .bind(&vector)
        .bind(message)
        .execute(pool)
        .await
        .unwrap();
    for sql in [
        "INSERT INTO money_budgets (user_id, category, monthly_limit_cents) VALUES ($1, 'belanja', 300000000)",
        "INSERT INTO memory_profiles (user_id, text) VALUES ($1, 'Tinggal di Bandung')",
        "INSERT INTO user_personality (user_id, description) VALUES ($1, 'Santai')",
        "INSERT INTO user_personality_versions (user_id, version, description) VALUES ($1, 1, 'Santai')",
        "INSERT INTO user_agent_souls (user_id, agent_type, current_version) VALUES ($1, 'money', 1)",
        "INSERT INTO user_agent_soul_versions (user_id, agent_type, version, text) VALUES ($1, 'money', 1, 'Hemat')",
        "INSERT INTO user_agent_skills (user_id, agent_type, name, description, text, origin) VALUES ($1, 'money', 'Pajak', 'PPh 21', 'hitung pajak', 'typed')",
        "INSERT INTO web_push_subscriptions (user_id, endpoint, p256dh, auth) VALUES ($1, 'https://push.example.test/' || $1::text, 'k', 'a')",
        "INSERT INTO devices (user_id, platform, app_version) VALUES ($1, 'android', '1.0.0')",
        "INSERT INTO notifications (user_id, kind, title, body) VALUES ($1, 'account', 'Halo', 'Selamat datang')",
        "INSERT INTO llm_usage (user_id, source, model_label, provider, model_id, input_tokens, output_tokens, session_id) \
           SELECT $1, 'nomi', 'Claude', 'anthropic', 'claude', 10, 20, id FROM sessions WHERE user_id = $1 LIMIT 1",
        "INSERT INTO embedding_usage (user_id, provider, model_id, tokens) VALUES ($1, 'openai', 'text-embedding-3-small', 5)",
        "INSERT INTO dynamic_agents (name, system_prompt, intent_label, intent_description, created_by, owner_user_id) VALUES ('Akuntan', 'p', 'pajak-' || $1::text, 'pajak', $1, $1)",
        "INSERT INTO agent_records (agent_type, user_id, collection, data) VALUES ('health', $1, 'sleep', '{}')",
        "INSERT INTO workspace_activity (user_id, service, summary) VALUES ($1, 'gmail', 'Membaca email')",
        "INSERT INTO mcp_servers (user_id, name, url) VALUES ($1, 'Notes', 'https://mcp.example.test')",
        "INSERT INTO quota_alerts (user_id, month, level) VALUES ($1, '2026-08', 'warning')",
        "INSERT INTO plan_waitlist (user_id, plan_id) SELECT $1, id FROM plans WHERE slug = 'pro'",
        "INSERT INTO design_artifacts (session_id, agent_session_id, user_id, direction_id, version, manifest) \
           SELECT session_id, id, $1, 'a', 1, '{}' FROM agent_sessions WHERE session_id IN (SELECT id FROM sessions WHERE user_id = $1) LIMIT 1",
        "INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary) \
           VALUES ('user', $1, 'general', 'design', 'direction_win', 'Prefer warm editorial surfaces')",
        // Billing, kept for tax records.
        "INSERT INTO user_subscriptions (user_id, plan_id) SELECT $1, id FROM plans WHERE slug = 'pro'",
        "INSERT INTO subscription_changes (user_id, plan_id) SELECT $1, id FROM plans WHERE slug = 'pro'",
        "INSERT INTO payments (user_id, plan_id, term_months, kind, base_amount, amount, currency, status) SELECT $1, id, 1, 'new', 249000, 249000, 'IDR', 'paid' FROM plans WHERE slug = 'pro'",
        "INSERT INTO billing_notices (user_id, kind, paid_until) VALUES ($1, 'reminder', now())",
        "INSERT INTO referral_codes (user_id, code) VALUES ($1, 'R' || replace($1::text, '-', ''))",
    ] {
        exec(pool, sql, person).await;
    }

    let project: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, org_id, shipyard_app) VALUES ($1, $2, 'Warung Budi', $3, $4) RETURNING id")
        .bind(person)
        .bind(session)
        .bind(org)
        .bind(format!("warung-{}", &person.to_string()[..8]))
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO project_files (project_id, path, size_bytes) VALUES ($1, 'index.html', 6)").bind(project).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO project_media_files (project_id, folder, name, is_folder, content_type, category, size_bytes, storage_key, public_url, uploaded_by) VALUES ($1, '', 'kopi.jpg', false, 'image/jpeg', 'image', 6, $2, '/kopi.jpg', $3)")
        .bind(project)
        .bind(&media)
        .bind(person)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO app_pictures (batch_id, project_id, session_id, user_id, paid_by, path, prompt, alt, shape, state) VALUES (gen_random_uuid(), $1, $2, $3, $3, 'static/kopi.jpg', 'Es kopi susu di meja kayu', 'Es kopi susu', '4:3', 'made')")
        .bind(project)
        .bind(session)
        .bind(person)
        .execute(pool)
        .await
        .unwrap();
    let project_keys = vec![format!("{project}/index.html"), format!("publishes/{project}/1.zip"), format!("versions/{project}/abc")];
    for key in &project_keys {
        stores.projects.put_bytes(key, b"<h1/>".to_vec(), "text/html").await.unwrap();
    }
    Filled { session, project, blob_keys, project_keys }
}

/// Closes the account the way the app does, then moves the closing `days_ago` into the past.
async fn close(app: &App, person: &Person, days_ago: i64) {
    let (status, body) = app.send("DELETE", "/api/account", person, json!({ "password": PASSWORD })).await;
    assert_eq!(status, 204, "closing {}: {body}", person.email);
    sqlx::query("UPDATE users SET deleted_at = now() - make_interval(days => $2) WHERE id = $1")
        .bind(person.id)
        .bind(days_ago as i32)
        .execute(&app.pool)
        .await
        .unwrap();
}

async fn erased_at(pool: &PgPool, person: Uuid) -> Option<chrono::DateTime<Utc>> {
    sqlx::query_scalar("SELECT erased_at FROM users WHERE id = $1").bind(person).fetch_one(pool).await.unwrap()
}

async fn exists(store: &BlobStore, key: &str) -> bool {
    store.get_bytes(key).await.unwrap().is_some()
}

async fn project_exists(store: &ProjectStore, key: &str) -> bool {
    store.get_bytes(key).await.unwrap().is_some()
}

/// Rows left for `person` in every table classified ERASE.
async fn erase_rows_left(pool: &PgPool, person: Uuid) -> Vec<String> {
    let mut left = Vec::new();
    for entry in CLASSIFICATION.iter().filter(|c| c.fate == Fate::Erase) {
        let sql = format!("SELECT count(*) FROM {} WHERE {} = $1", entry.table, entry.column);
        if count(pool, &sql, person).await > 0 {
            left.push(format!("{}.{}", entry.table, entry.column));
        }
    }
    left
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_account_closed_31_days_ago_is_erased_and_billing_is_kept(pool: PgPool) {
    let root = temp_root("erase");
    let stores = stores(&root);
    let app = App::new(pool.clone());
    let budi = app.person("budi.santoso@example.co.id").await;
    let siti = app.person("siti.rahma@example.co.id").await;
    let budi_org = org_of(&pool, budi.id).await;
    let siti_org = org_of(&pool, siti.id).await;
    let budi_data = fill(&pool, &stores, budi.id, budi_org).await;
    let siti_data = fill(&pool, &stores, siti.id, siti_org).await;
    sqlx::query("INSERT INTO referrals (referee_user_id, referrer_user_id) VALUES ($1, $2)").bind(budi.id).bind(siti.id).execute(&pool).await.unwrap();
    let coupon: Uuid = sqlx::query_scalar("INSERT INTO coupons (code, discount_kind, discount_value) VALUES ('HEMAT10', 'percent', 10) RETURNING id").fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO coupon_redemptions (coupon_id, user_id, payment_id) SELECT $1, user_id, id FROM payments WHERE user_id = $2")
        .bind(coupon)
        .bind(budi.id)
        .execute(&pool)
        .await
        .unwrap();
    close(&app, &budi, 31).await;

    let summary = erasure::run_once(&pool, &stores, Utc::now()).await.unwrap();
    assert_eq!(summary.erased, 1, "{summary:?}");
    assert_eq!(summary.failed, 0);

    assert_eq!(erase_rows_left(&pool, budi.id).await, Vec::<String>::new(), "rows left in ERASE tables");
    assert!(erased_at(&pool, budi.id).await.is_some());
    for table in ["messages", "agent_sessions", "agent_events", "turn_jobs", "chat_episodes", "chat_file_notes"] {
        assert_eq!(count(&pool, &format!("SELECT count(*) FROM {table} WHERE session_id = $1"), budi_data.session).await, 0, "{table}");
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM approval_resumes WHERE $1::uuid IS NOT NULL", budi.id).await, 1, "only Siti's approval is left");
    assert_eq!(count(&pool, "SELECT count(*) FROM projects WHERE id = $1", budi_data.project).await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM project_files WHERE project_id = $1", budi_data.project).await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM sessions WHERE id = $1", budi_data.session).await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM organizations WHERE id = $1 AND name = 'Closed workspace' AND created_by IS NULL", budi_org).await, 1);

    // Kept: billing and tax records.
    for table in ["payments", "user_subscriptions", "subscription_changes", "coupon_redemptions", "referral_codes", "billing_notices"] {
        assert_eq!(count(&pool, &format!("SELECT count(*) FROM {table} WHERE user_id = $1"), budi.id).await, 1, "{table} is kept");
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM referrals WHERE referee_user_id = $1", budi.id).await, 1);
    // Anonymised: usage counts stay for the totals, without the chat or (embeddings) the person.
    assert_eq!(count(&pool, "SELECT count(*) FROM llm_usage WHERE user_id = $1 AND session_id IS NULL", budi.id).await, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM embedding_usage WHERE user_id = $1", budi.id).await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM embedding_usage WHERE user_id IS NULL", budi.id).await, 1);

    // The stored files and the published app go after the commit; the app waits for Shipyard.
    for key in &budi_data.blob_keys {
        assert!(!exists(&stores.blobs, key).await, "{key} should be erased");
    }
    for key in &budi_data.project_keys {
        assert!(!project_exists(&stores.projects, key).await, "{key} should be erased");
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM erasure_cleanups WHERE kind = 'shipyard_app' AND org_key = $1::uuid::text", budi_org).await, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM erasure_cleanups WHERE kind <> 'shipyard_app' AND $1::uuid IS NOT NULL", budi.id).await, 0);

    // Someone else's account is untouched.
    assert!(erased_at(&pool, siti.id).await.is_none());
    assert_eq!(count(&pool, "SELECT count(*) FROM messages WHERE session_id = $1", siti_data.session).await, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM memory_items WHERE user_id = $1", siti.id).await, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM embedding_usage WHERE user_id = $1", siti.id).await, 1);
    for key in &siti_data.blob_keys {
        assert!(exists(&stores.blobs, key).await, "{key} belongs to someone else");
    }
    for key in &siti_data.project_keys {
        assert!(project_exists(&stores.projects, key).await, "{key} belongs to someone else");
    }

    // A second run finds nothing to do.
    let again = erasure::run_once(&pool, &stores, Utc::now()).await.unwrap();
    assert_eq!(again, Summary::default());
    let _ = tokio::fs::remove_dir_all(root).await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_accounts_closed_more_than_30_days_ago_are_erased(pool: PgPool) {
    let root = temp_root("window");
    let stores = stores(&root);
    let app = App::new(pool.clone());
    let old = app.person("lama@example.co.id").await;
    let recent = app.person("baru@example.co.id").await;
    let open = app.person("aktif@example.co.id").await;
    let mut sessions = Vec::new();
    for person in [&old, &recent, &open] {
        let org = org_of(&pool, person.id).await;
        sessions.push((person.id, fill(&pool, &stores, person.id, org).await));
    }
    close(&app, &old, 31).await;
    close(&app, &recent, 29).await;

    let summary = erasure::run_once(&pool, &stores, Utc::now()).await.unwrap();
    assert_eq!(summary.erased, 1);
    assert!(erased_at(&pool, old.id).await.is_some());
    for (person, filled) in &sessions[1..] {
        assert!(erased_at(&pool, *person).await.is_none());
        assert_eq!(count(&pool, "SELECT count(*) FROM messages WHERE session_id = $1", filled.session).await, 1);
        assert_eq!(count(&pool, "SELECT count(*) FROM money_transactions WHERE user_id = $1", *person).await, 1);
        for key in &filled.blob_keys {
            assert!(exists(&stores.blobs, key).await, "{key}");
        }
    }
    // The 29-day account is erased once its 30 days are up.
    let later = erasure::run_once(&pool, &stores, Utc::now() + Duration::days(2)).await.unwrap();
    assert_eq!(later.erased, 1);
    assert!(erased_at(&pool, recent.id).await.is_some());
    assert!(erased_at(&pool, open.id).await.is_none());
    let _ = tokio::fs::remove_dir_all(root).await;
}

/// A project in a workspace that lives on stays with it, with its chat; the person's private
/// chats in that workspace are erased.
#[sqlx::test(migrations = "../../migrations")]
async fn a_project_in_a_living_shared_workspace_stays(pool: PgPool) {
    let root = temp_root("shared");
    let stores = stores(&root);
    let app = App::new(pool.clone());
    let siti = app.person("siti@example.co.id").await;
    let budi = app.person("budi@example.co.id").await;
    let shared = org_of(&pool, siti.id).await;
    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'member', 'active')").bind(shared).bind(budi.id).execute(&pool).await.unwrap();
    // Budi's own workspace (with a project there), and a private chat in Siti's workspace.
    let own = fill(&pool, &stores, budi.id, org_of(&pool, budi.id).await).await;
    let private: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id) VALUES ($1, 'web', $2, $3) RETURNING id")
        .bind(shared)
        .bind(Uuid::new_v4().to_string())
        .bind(budi.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO messages (session_id, content) VALUES ($1, 'Gaji saya bulan ini')").bind(private).execute(&pool).await.unwrap();
    // Budi's project in the shared workspace, with its chat (which the workspace works in).
    let identity: Uuid = sqlx::query_scalar("SELECT id FROM channel_identities WHERE user_id = $1 LIMIT 1").bind(budi.id).fetch_one(&pool).await.unwrap();
    let project_chat: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id) VALUES ($1, 'web', $2, $3) RETURNING id")
        .bind(shared)
        .bind(Uuid::new_v4().to_string())
        .bind(budi.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, 'Tambahkan halaman menu')")
        .bind(project_chat)
        .bind(identity)
        .execute(&pool)
        .await
        .unwrap();
    let kept_file = format!("attachments/{}/{}", budi.id, Uuid::new_v4());
    sqlx::query("INSERT INTO attachments (user_id, session_id, name, mime, kind, size_bytes, storage_key) VALUES ($1, $2, 'menu.png', 'image/png', 'image', 6, $3)")
        .bind(budi.id)
        .bind(project_chat)
        .bind(&kept_file)
        .execute(&pool)
        .await
        .unwrap();
    put_blob(&stores.blobs, &kept_file).await;
    let shared_project: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, org_id) VALUES ($1, $2, 'Menu Warung', $3) RETURNING id")
        .bind(budi.id)
        .bind(project_chat)
        .bind(shared)
        .fetch_one(&pool)
        .await
        .unwrap();
    close(&app, &budi, 31).await;

    let summary = erasure::run_once(&pool, &stores, Utc::now()).await.unwrap();
    assert_eq!(summary.erased, 1, "{summary:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM projects WHERE id = $1", shared_project).await, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM messages WHERE session_id = $1", project_chat).await, 1);
    assert!(exists(&stores.blobs, &kept_file).await, "a file in the workspace's project chat stays");
    // His private chat in the shared workspace, and everything in his own workspace, are gone.
    for session in [private, own.session] {
        assert_eq!(count(&pool, "SELECT count(*) FROM sessions WHERE id = $1", session).await, 0);
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM projects WHERE id = $1", own.project).await, 0);
    // Files of erased chats go one by one (a kept file shares their folder); the avatar's folder goes whole.
    for key in own.blob_keys[..5].iter().chain(own.blob_keys.last()) {
        assert!(!exists(&stores.blobs, key).await, "{key}");
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM app_pictures WHERE project_id = $1", own.project).await, 0);
    // The channel identity his kept messages point at is stripped of the channel's id for him.
    assert_eq!(count(&pool, "SELECT count(*) FROM channel_identities WHERE id = $1 AND channel_user_id = 'erased-' || id::text", identity).await, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM organizations WHERE id = $1 AND name <> 'Closed workspace'", shared).await, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM memberships WHERE user_id = $1", budi.id).await, 0);
    let _ = tokio::fs::remove_dir_all(root).await;
}

/// A step that fails rolls the whole account back: nothing is half-erased, and the next pass
/// tries again.
#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_erasure_changes_nothing_and_is_retried(pool: PgPool) {
    let root = temp_root("rollback");
    let stores = stores(&root);
    let app = App::new(pool.clone());
    let budi = app.person("budi@example.co.id").await;
    let filled = fill(&pool, &stores, budi.id, org_of(&pool, budi.id).await).await;
    close(&app, &budi, 31).await;
    // A table someone added without classifying it, holding a row of the chat.
    sqlx::query("CREATE TABLE unclassified_notes (session_id UUID NOT NULL REFERENCES sessions(id))").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO unclassified_notes VALUES ($1)").bind(filled.session).execute(&pool).await.unwrap();

    let summary = erasure::run_once(&pool, &stores, Utc::now()).await.unwrap();
    assert_eq!(summary, Summary { failed: 1, ..Summary::default() });
    assert!(erased_at(&pool, budi.id).await.is_none());
    assert_eq!(count(&pool, "SELECT count(*) FROM money_transactions WHERE user_id = $1", budi.id).await, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM erasure_cleanups WHERE $1::uuid IS NOT NULL", budi.id).await, 0);
    for key in &filled.blob_keys {
        assert!(exists(&stores.blobs, key).await, "{key} stays while its rows do");
    }

    sqlx::query("DROP TABLE unclassified_notes").execute(&pool).await.unwrap();
    let retried = erasure::run_once(&pool, &stores, Utc::now()).await.unwrap();
    assert_eq!(retried.erased, 1);
    assert!(erased_at(&pool, budi.id).await.is_some());
    let _ = tokio::fs::remove_dir_all(root).await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_file_that_cant_be_removed_is_retried_later(pool: PgPool) {
    let root = temp_root("blob-retry");
    tokio::fs::create_dir_all(&root).await.unwrap();
    // A file where the store's folder should be: every removal under it fails.
    let blocked = root.join("blocked");
    tokio::fs::write(&blocked, b"not a folder").await.unwrap();
    let broken = Stores {
        blobs: BlobStore::Disk(blocked.clone()),
        projects: ProjectStore::at(blocked.clone()),
        http: reqwest::Client::new(),
        shipyard: None,
    };
    sqlx::query("INSERT INTO erasure_cleanups (kind, target) VALUES ('blob', 'attachments/x/1'), ('blob_prefix', 'voice/x/'), ('project_prefix', 'p1')")
        .execute(&pool)
        .await
        .unwrap();

    let summary = erasure::run_once(&pool, &broken, Utc::now()).await.unwrap();
    assert_eq!(summary, Summary { cleanup_failed: 3, ..Summary::default() });
    let waiting: Vec<(i32, bool, bool)> = sqlx::query_as("SELECT attempts, retry_at > now(), last_error IS NOT NULL FROM erasure_cleanups")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(waiting, vec![(1, true, true); 3]);
    // Not due yet: the next pass leaves them alone.
    assert_eq!(erasure::run_once(&pool, &broken, Utc::now()).await.unwrap(), Summary::default());

    sqlx::query("UPDATE erasure_cleanups SET retry_at = now() - interval '1 second'").execute(&pool).await.unwrap();
    let fixed = stores(&root);
    let summary = erasure::run_once(&pool, &fixed, Utc::now()).await.unwrap();
    assert_eq!(summary, Summary { cleaned: 3, ..Summary::default() });
    assert_eq!(count(&pool, "SELECT count(*) FROM erasure_cleanups WHERE $1::uuid IS NOT NULL", Uuid::nil()).await, 0);
    let _ = tokio::fs::remove_dir_all(root).await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn published_apps_are_deleted_on_shipyard(pool: PgPool) {
    let server = MockServer::start().await;
    let org = Uuid::new_v4();
    Mock::given(method("DELETE")).and(path(format!("/orgs/{org}/apps/warung"))).respond_with(ResponseTemplate::new(200).set_body_json(json!({}))).mount(&server).await;
    // The backend app was never made: gone already counts as deleted.
    Mock::given(method("DELETE"))
        .and(path(format!("/orgs/{org}/apps/warung-backend")))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({ "error": "not found" })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE")).and(path(format!("/orgs/{org}/apps/rusak"))).respond_with(ResponseTemplate::new(500).set_body_json(json!({ "error": "down" }))).mount(&server).await;
    sqlx::query("INSERT INTO erasure_cleanups (kind, target, org_key) VALUES ('shipyard_app', 'warung', $1), ('shipyard_app', 'rusak', $1)")
        .bind(org.to_string())
        .execute(&pool)
        .await
        .unwrap();
    let root = temp_root("shipyard");

    // Without Shipyard set up, the apps wait.
    assert_eq!(erasure::run_once(&pool, &stores(&root), Utc::now()).await.unwrap(), Summary::default());

    let mut with_shipyard = stores(&root);
    with_shipyard.shipyard = Some(nomi_shipyard::ShipyardConfig { base_url: server.uri(), key: "test-key".into(), reveal_key: None, webhook_secret: None });
    let summary = erasure::run_once(&pool, &with_shipyard, Utc::now()).await.unwrap();
    assert_eq!(summary, Summary { cleaned: 1, cleanup_failed: 1, ..Summary::default() });
    let left: Vec<(String, i32)> = sqlx::query_as("SELECT target, attempts FROM erasure_cleanups").fetch_all(&pool).await.unwrap();
    assert_eq!(left, vec![("rusak".to_string(), 1)]);
}

async fn demo_visitor(pool: &PgPool, days_ago: i64) -> (Uuid, Uuid) {
    let person: Uuid = sqlx::query_scalar("INSERT INTO users (is_playground, created_at) VALUES (true, now() - make_interval(days => $1::int)) RETURNING id")
        .bind(days_ago)
        .fetch_one(pool)
        .await
        .unwrap();
    let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal, created_by) VALUES ('Demo', true, $1) RETURNING id").bind(person).fetch_one(pool).await.unwrap();
    sqlx::query("INSERT INTO memberships (org_id, user_id, role) VALUES ($1, $2, 'owner')").bind(org).bind(person).execute(pool).await.unwrap();
    exec(pool, "INSERT INTO playground_visitors (user_id, ip_hash) VALUES ($1, 'hash')", person).await;
    (person, org)
}

#[sqlx::test(migrations = "../../migrations")]
async fn demo_visitors_are_erased_once_their_week_is_up(pool: PgPool) {
    let root = temp_root("demo");
    let stores = stores(&root);
    let (old, old_org) = demo_visitor(&pool, 8).await;
    let (fresh, _) = demo_visitor(&pool, 6).await;
    let filled = fill(&pool, &stores, old, old_org).await;

    let summary = erasure::run_once(&pool, &stores, Utc::now()).await.unwrap();
    assert_eq!(summary.erased, 1);
    assert!(erased_at(&pool, old).await.is_some());
    assert_eq!(count(&pool, "SELECT count(*) FROM messages WHERE session_id = $1", filled.session).await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM projects WHERE id = $1", filled.project).await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM playground_visitors WHERE user_id = $1", old).await, 0);
    assert!(erased_at(&pool, fresh).await.is_none());
    assert_eq!(count(&pool, "SELECT count(*) FROM playground_visitors WHERE user_id = $1", fresh).await, 1);
    let _ = tokio::fs::remove_dir_all(root).await;
}

/// Another pass holding the lock (a second worker process) means this one does nothing.
#[sqlx::test(migrations = "../../migrations")]
async fn a_pass_already_running_elsewhere_is_left_alone(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@example.co.id").await;
    close(&app, &budi, 31).await;
    let mut other = pool.acquire().await.unwrap();
    sqlx::query("SELECT pg_advisory_lock($1)").bind(erasure::PASS_LOCK).execute(&mut *other).await.unwrap();
    let root = temp_root("lock");
    assert_eq!(erasure::run_once(&pool, &stores(&root), Utc::now()).await.unwrap(), Summary::default());
    assert!(erased_at(&pool, budi.id).await.is_none());
    sqlx::query("SELECT pg_advisory_unlock($1)").bind(erasure::PASS_LOCK).execute(&mut *other).await.unwrap();
    assert_eq!(erasure::run_once(&pool, &stores(&root), Utc::now()).await.unwrap().erased, 1);
}

/// Every column that points at `users(id)` is classified, so a new table can't be skipped by
/// erasure without someone deciding what happens to it.
#[sqlx::test(migrations = "../../migrations")]
async fn every_table_referencing_users_is_classified(pool: PgPool) {
    let referencing: Vec<(String, String)> = sqlx::query_as(
        "SELECT c.conrelid::regclass::text, a.attname::text FROM pg_constraint c \
         JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = ANY(c.conkey) \
         WHERE c.contype = 'f' AND c.confrelid = 'users'::regclass ORDER BY 1, 2",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let unclassified: Vec<String> = referencing
        .iter()
        .filter(|(table, column)| !CLASSIFICATION.iter().any(|c| c.table == table && c.column == column))
        .map(|(table, column)| format!("{table}.{column}"))
        .collect();
    assert!(
        unclassified.is_empty(),
        "these columns reference users(id) but aren't in account_erasure::CLASSIFICATION (decide erase, keep or anonymise, and add an ERASE_STEPS entry when erasing): {unclassified:?}"
    );
    // And nothing classified is stale.
    for c in CLASSIFICATION {
        let found: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = $1 AND column_name = $2)")
            .bind(c.table)
            .bind(c.column)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(found, "{}.{} is classified but doesn't exist", c.table, c.column);
        assert!(!c.why.trim().is_empty(), "{}.{} needs a reason", c.table, c.column);
        if c.fate == Fate::Erase {
            assert!(ERASE_STEPS.iter().any(|s| s.table == c.table), "{} is classified ERASE but no step erases it", c.table);
        }
    }
}

/// Every foreign key into a table the erasure deletes from either cascades (or sets null), or its
/// table is erased first: a new table pointing at a chat, message or project can't make the
/// erasure fail.
#[sqlx::test(migrations = "../../migrations")]
async fn erase_steps_run_in_foreign_key_order(pool: PgPool) {
    let first_delete = |table: &str| ERASE_STEPS.iter().position(|s| s.table == table && s.sql.trim_start().starts_with("DELETE"));
    let blocking: Vec<(String, String)> = sqlx::query_as(
        "SELECT DISTINCT c.conrelid::regclass::text, c.confrelid::regclass::text FROM pg_constraint c \
         WHERE c.contype = 'f' AND c.confdeltype IN ('a', 'r') AND c.conrelid <> c.confrelid ORDER BY 1, 2",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let mut out_of_order = Vec::new();
    for (child, parent) in blocking {
        let Some(parent_step) = first_delete(&parent) else { continue };
        if GUARDED_EDGES.contains(&(child.as_str(), parent.as_str())) {
            continue;
        }
        match first_delete(&child) {
            Some(child_step) if child_step < parent_step => {}
            _ => out_of_order.push(format!("{child} -> {parent}")),
        }
    }
    assert!(out_of_order.is_empty(), "rows in these tables would block erasing their parent: {out_of_order:?}");
}

/// The loop erases on its first pass, then waits the hour.
#[sqlx::test(migrations = "../../migrations")]
async fn the_loop_erases_on_its_first_pass(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@example.co.id").await;
    close(&app, &budi, 31).await;
    let run = erasure::run(pool.clone(), reqwest::Client::new(), ProjectStore::at(temp_root("loop")), None);
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), run).await;
    assert!(erased_at(&pool, budi.id).await.is_some());
}

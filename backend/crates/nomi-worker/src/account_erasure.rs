//! Erases a closed account's content once it can no longer be restored (30 days after closing,
//! `nomi_auth::closed_account`), as the Privacy Policy promises. Every hour: each account closed
//! that long ago and not yet erased is erased in one transaction (its rows in foreign-key order,
//! then `users.erased_at`), which also queues what lives outside the database (stored files, a
//! project's files, a published app) in `erasure_cleanups`. Those are removed after the commit,
//! so the database never points at a file that's gone; a removal that fails is tried again later.
//!
//! What happens to each table that points at a person is decided in [`CLASSIFICATION`]: ERASE,
//! KEEP (billing and tax records, consent evidence, and rows that belong to a workspace that lives
//! on or to Nomi's admins) or ANONYMISE. A test fails when a table pointing at `users(id)` isn't
//! classified, and another when a step would break a foreign key.
//!
//! Workspaces that closed with the account, and the projects the person owned in them, are
//! erased. A project in a workspace that lives on stays with that workspace, with its chat (the
//! workspace works in it); the person's private chats there are erased.

use std::time::Duration;

use chrono::{DateTime, Utc};
use nomi_shipyard::manifest::BACKEND_SUFFIX;
use nomi_shipyard::{Shipyard, ShipyardConfig, ShipyardError};
use nomi_storage::blob::BlobStore;
use nomi_storage::ProjectStore;
use sqlx::PgPool;
use uuid::Uuid;

pub use nomi_auth::closed_account::GRACE_DAYS;

/// How often the worker looks.
pub const INTERVAL: Duration = Duration::from_secs(60 * 60);
/// Accounts erased in one pass, each in its own transaction.
const ACCOUNTS_PER_PASS: i64 = 25;
/// Outside-the-database removals worked in one pass.
const CLEANUPS_PER_PASS: i64 = 200;
/// The first wait after a failed removal, doubled each time up to [`RETRY_CAP_SECS`].
const RETRY_BASE_SECS: i64 = 5 * 60;
const RETRY_CAP_SECS: i64 = 24 * 60 * 60;

/// The Postgres advisory lock one pass holds ("nomierase"), so two processes running this loop
/// never erase the same account or remove the same file at once.
pub const PASS_LOCK: i64 = 0x6e6f_6d69_6572_6173;

/// What happens to a column pointing at a person when their account is erased.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    /// The rows go.
    Erase,
    /// The rows stay as they are, for the reason given.
    Keep,
    /// The rows stay without what ties them to the person or their content.
    Anonymise,
}

/// One classified column.
#[derive(Debug, Clone, Copy)]
pub struct Classified {
    pub table: &'static str,
    pub column: &'static str,
    pub fate: Fate,
    pub why: &'static str,
}

const fn erase(table: &'static str, column: &'static str, why: &'static str) -> Classified {
    Classified { table, column, fate: Fate::Erase, why }
}
const fn keep(table: &'static str, column: &'static str, why: &'static str) -> Classified {
    Classified { table, column, fate: Fate::Keep, why }
}
const fn anonymise(table: &'static str, column: &'static str, why: &'static str) -> Classified {
    Classified { table, column, fate: Fate::Anonymise, why }
}

const PERSONAL: &str = "the person's own data";
const BILLING: &str = "billing record: kept 10 years for tax (UU KUP), with the account id only";
const WHO_DID_IT: &str = "who did something on a row that isn't theirs (a workspace's or Nomi's admin's); the id no longer leads to a name";
const ADMIN: &str = "set by a Nomi admin in admin settings";

/// Every column that points at `users(id)`, plus the person-keyed ones without a foreign key.
/// A test fails when a new one is missing.
pub const CLASSIFICATION: &[Classified] = &[
    // Sign-in and devices.
    erase("web_credentials", "user_id", "email and password: sign-in, gone with the account"),
    erase("google_identities", "user_id", "Google sign-in"),
    erase("google_sign_in_states", "user_id", "sign-in in progress"),
    erase("sign_in_challenges", "user_id", "emailed codes"),
    erase("password_resets", "user_id", "password resets"),
    erase("refresh_tokens", "user_id", "sessions, revoked at closing"),
    erase("devices", "user_id", "phones and their push tokens"),
    erase("web_push_subscriptions", "user_id", "browser pushes"),
    erase("channel_identities", "user_id", "chat channel ids (anonymised instead while a workspace's kept chat still shows their messages)"),
    // Profile, settings and preferences.
    erase("user_profiles", "user_id", PERSONAL),
    erase("user_onboarding", "user_id", PERSONAL),
    erase("user_preferences", "user_id", PERSONAL),
    erase("user_home_visits", "user_id", PERSONAL),
    erase("product_events", "user_id", "in-app UI analytics events tied to the account"),
    erase("user_llm_selections", "user_id", PERSONAL),
    erase("user_model_visibility", "user_id", PERSONAL),
    erase("llm_provider_connections", "user_id", "their own model keys (one an admin's model runs on stays until an admin moves it)"),
    erase("user_permissions", "user_id", "their access grants"),
    erase("tool_permission_rules", "user_id", PERSONAL),
    erase("mcp_servers", "user_id", PERSONAL),
    erase("mcp_oauth_states", "user_id", PERSONAL),
    erase("notifications", "user_id", "their inbox"),
    erase("notification_settings", "user_id", "how each kind of notification reaches them"),
    erase("data_exports", "user_id", "copies of their data they asked for (and the stored zips)"),
    erase("email_unsubscribe_tokens", "user_id", "one-click unsubscribe token for their emails"),
    erase("quota_alerts", "user_id", "usage warnings sent to them"),
    erase("plan_waitlist", "user_id", "interest in a plan; not a purchase"),
    erase("waitlist_entries", "user_id", "a place on the waiting list, under the person's email"),
    erase("waitlist_entries", "joined_user_id", "a place on the waiting list, under the person's email"),
    erase("playground_visitors", "user_id", "where a no-login demo visit came from, hashed"),
    // Memory, personality and the crew they shaped.
    erase("memory_items", "user_id", "memories"),
    erase("memory_profiles", "user_id", "memory profile"),
    erase("memory_settings", "user_id", PERSONAL),
    erase("memory_upkeep", "user_id", PERSONAL),
    erase("memory_jobs", "user_id", PERSONAL),
    erase("user_personality", "user_id", PERSONAL),
    erase("user_personality_versions", "user_id", PERSONAL),
    erase("user_agent_settings", "user_id", PERSONAL),
    erase("user_agent_permissions", "user_id", PERSONAL),
    erase("user_agent_souls", "user_id", PERSONAL),
    erase("user_agent_soul_versions", "user_id", PERSONAL),
    erase("user_agent_skills", "user_id", PERSONAL),
    erase("user_agent_off", "user_id", PERSONAL),
    erase("app_connections", "user_id", "apps they connected (and the sign-ins the connector keeps)"),
    erase("help_threads", "user_id", "messages to the team"),
    erase("help_messages", "user_id", "messages to the team"),
    keep("help_messages", "sent_by", ADMIN),
    erase("gen_ui_sources", "user_id", PERSONAL),
    erase("dynamic_agents", "owner_user_id", "crew members they made"),
    keep("dynamic_agents", "created_by", "a crew member an admin made for everyone (theirs go by owner_user_id)"),
    erase("agent_records", "user_id", "what the crew keeps for them (health, records)"),
    // Money.
    erase("money_transactions", "user_id", "their spending"),
    erase("money_transaction_items", "user_id", "their spending"),
    erase("money_budgets", "user_id", "their budgets"),
    erase("mock_transactions", "user_id", "demo spending (no foreign key)"),
    // Chats and what happens in them (a project chat a living workspace keeps stays with it).
    erase("sessions", "user_id", "chats, except a project chat a living workspace keeps"),
    erase("agent_delegations", "user_id", "crew hand-offs in their chats"),
    erase("agent_plans", "user_id", "plans in their chats (and their stored copy)"),
    erase("scheduled_jobs", "user_id", "their automations"),
    erase("agent_stop_requests", "user_id", PERSONAL),
    erase("session_tool_decisions", "user_id", PERSONAL),
    erase("reminders", "user_id", "their reminders"),
    erase("message_feedback", "user_id", "ratings they gave"),
    erase("background_tasks", "user_id", "work the crew did for them"),
    erase("chat_shares", "created_by", "links they shared"),
    erase("preview_shares", "created_by", "links they shared"),
    erase("attachments", "user_id", "their files and voice notes (and the stored files)"),
    erase("attachment_uploads", "user_id", "uploads in progress"),
    erase("design_briefs", "user_id", PERSONAL),
    erase("design_direction_sets", "user_id", PERSONAL),
    erase("design_artifacts", "user_id", PERSONAL),
    erase("design_feedback", "user_id", PERSONAL),
    erase("design_approvals", "user_id", PERSONAL),
    erase("design_handoffs", "user_id", PERSONAL),
    erase("design_reviews", "user_id", PERSONAL),
    erase("design_memory_lessons", "user_id", PERSONAL),
    keep("sessions", "model_set_by", WHO_DID_IT),
    keep("session_personality", "set_by", WHO_DID_IT),
    // Connected apps.
    erase("workspace_connections", "user_id", "connected Google account"),
    erase("workspace_oauth_states", "user_id", PERSONAL),
    erase("workspace_activity", "user_id", PERSONAL),
    erase("github_connections", "user_id", "connected GitHub"),
    erase("github_oauth_states", "user_id", PERSONAL),
    erase("health_connections", "user_id", "connected health app"),
    // Workspaces and projects.
    erase("memberships", "user_id", "their places in workspaces"),
    keep("memberships", "invited_by", WHO_DID_IT),
    erase("org_invites", "invited_by", "invites they sent (they hold the invitee's address)"),
    erase("org_invites", "used_by", "invites they used (they hold their address)"),
    anonymise("organizations", "created_by", "cleared on the workspaces that closed with them; a workspace that lives on keeps who made it"),
    anonymise("organizations", "closed_with_account", "cleared when erased"),
    erase("projects", "user_id", "projects they owned in the workspaces that closed with them; one in a living workspace stays with it"),
    erase("project_members", "user_id", "their places on projects"),
    keep("project_members", "added_by", WHO_DID_IT),
    erase("project_presence", "user_id", PERSONAL),
    keep("workspace_brand_kits", "created_by", WHO_DID_IT),
    keep("crew_memory_documents", "updated_by", WHO_DID_IT),
    keep("crew_memory_revisions", "saved_by", WHO_DID_IT),
    keep("crew_personalize_instructions", "updated_by", WHO_DID_IT),
    keep("project_media_files", "uploaded_by", WHO_DID_IT),
    keep("app_pictures", "user_id", WHO_DID_IT),
    keep("app_pictures", "paid_by", WHO_DID_IT),
    keep("project_roadmap_initiatives", "created_by", WHO_DID_IT),
    keep("project_skills", "created_by", WHO_DID_IT),
    erase("project_preview_comments", "author_id", "preview comments they wrote"),
    keep("project_preview_comments", "resolved_by", WHO_DID_IT),
    keep("project_issues", "created_by", WHO_DID_IT),
    keep("project_issues", "queued_by", WHO_DID_IT),
    keep("project_publishes", "created_by", WHO_DID_IT),
    keep("publish_preparations", "created_by", WHO_DID_IT),
    keep("project_versions", "user_id", WHO_DID_IT),
    keep("project_hand_edits", "user_id", WHO_DID_IT),
    keep("project_secrets", "updated_by", WHO_DID_IT),
    keep("project_domains", "created_by", WHO_DID_IT),
    keep("project_databases", "created_by", WHO_DID_IT),
    keep("agent_permissions", "decided_by", WHO_DID_IT),
    keep("publish_requests", "requested_by", "a living workspace's project history (the erased projects' go with them)"),
    keep("publish_requests", "decided_by", WHO_DID_IT),
    keep("project_transfer_requests", "requested_by", "a living workspace's project history (the erased projects' go with them)"),
    keep("project_transfer_requests", "decided_by", WHO_DID_IT),
    keep("sandbox_sessions", "user_id", WHO_DID_IT),
    // Billing: kept for tax (UU KUP), pointing at the account id only.
    keep("payments", "user_id", BILLING),
    keep("coupon_redemptions", "user_id", BILLING),
    keep("user_subscriptions", "user_id", BILLING),
    keep("user_subscriptions", "updated_by", BILLING),
    keep("subscription_changes", "user_id", BILLING),
    keep("subscription_changes", "changed_by", BILLING),
    keep("billing_notices", "user_id", BILLING),
    keep("referral_codes", "user_id", "billing record: the code a discounted payment names"),
    keep("referrals", "referee_user_id", "billing record: a referral discount or reward on a payment"),
    keep("referrals", "referrer_user_id", "billing record: a referral discount or reward on a payment"),
    keep("legal_acceptances", "user_id", "evidence of consent under UU PDP (no foreign key)"),
    // Usage: the counts stay for Nomi's cost totals; nothing ties them to the person's content.
    anonymise("llm_usage", "user_id", "tokens and cost per call stay for Nomi's model-cost and per-plan totals; the link to the chat is dropped (session_id)"),
    anonymise("llm_usage", "actor_user_id", "tokens and cost per call stay for Nomi's model-cost totals; actor attribution is cleared on account erasure"),
    anonymise("embedding_usage", "user_id", "token counts stay for the totals, without the account"),
    // Nomi's admin settings.
    keep("provider_settings", "updated_by", ADMIN),
    keep("admin_llm_models", "updated_by", ADMIN),
    keep("user_permissions", "granted_by", ADMIN),
    keep("notification_broadcasts", "sent_by", ADMIN),
    keep("kb_articles", "created_by", ADMIN),
    keep("support_keys", "created_by", ADMIN),
    keep("maintenance", "updated_by", ADMIN),
    keep("llm_provider_connections", "updated_by", ADMIN),
    keep("relay_connection", "updated_by", ADMIN),
    keep("shared_dev_relay", "updated_by", ADMIN),
    keep("shared_production_relay", "updated_by", ADMIN),
    keep("google_setup", "updated_by", ADMIN),
    keep("app_config", "updated_by", ADMIN),
    keep("app_scaffolds", "updated_by", ADMIN),
    keep("system_soul_versions", "updated_by", ADMIN),
    keep("coupons", "created_by", ADMIN),
    keep("platform_access", "changed_by", ADMIN),
    keep("waitlist_settings", "updated_by", ADMIN),
    keep("waitlist_campaigns", "created_by", ADMIN),
];

/// Builds the sets the steps work from, `$1` being the account. Workspaces closed with it (or,
/// for accounts closed before that was recorded, closed ones nobody else is active in); the
/// projects the person owned in them; their chats, less a project chat a project that stays
/// lives in.
const SETUP: &[&str] = &[
    "CREATE TEMP TABLE erase_orgs (id UUID PRIMARY KEY) ON COMMIT DROP",
    "INSERT INTO erase_orgs SELECT o.id FROM organizations o WHERE o.closed_with_account = $1 \
     UNION SELECT o.id FROM organizations o WHERE o.deleted_at IS NOT NULL \
       AND EXISTS (SELECT 1 FROM memberships m WHERE m.org_id = o.id AND m.user_id = $1) \
       AND NOT EXISTS (SELECT 1 FROM memberships x WHERE x.org_id = o.id AND x.user_id <> $1 AND x.status = 'active')",
    "CREATE TEMP TABLE erase_projects (id UUID PRIMARY KEY, org_id UUID NOT NULL, shipyard_app TEXT) ON COMMIT DROP",
    "INSERT INTO erase_projects SELECT p.id, p.org_id, p.shipyard_app FROM projects p WHERE p.user_id = $1 AND p.org_id IN (SELECT id FROM erase_orgs)",
    "CREATE TEMP TABLE candidate_sessions (id UUID PRIMARY KEY) ON COMMIT DROP",
    "INSERT INTO candidate_sessions SELECT s.id FROM sessions s WHERE s.user_id = $1 OR (s.user_id IS NULL AND s.org_id IN (SELECT id FROM erase_orgs)) \
     UNION SELECT p.session_id FROM projects p WHERE p.id IN (SELECT id FROM erase_projects)",
    "CREATE TEMP TABLE kept_sessions (id UUID PRIMARY KEY) ON COMMIT DROP",
    "INSERT INTO kept_sessions SELECT c.id FROM candidate_sessions c \
     WHERE EXISTS (SELECT 1 FROM projects p WHERE p.session_id = c.id AND NOT EXISTS (SELECT 1 FROM erase_projects e WHERE e.id = p.id)) \
        OR EXISTS (SELECT 1 FROM project_issues i WHERE i.session_id = c.id AND NOT EXISTS (SELECT 1 FROM erase_projects e WHERE e.id = i.project_id))",
    "CREATE TEMP TABLE erase_sessions (id UUID PRIMARY KEY) ON COMMIT DROP",
    "INSERT INTO erase_sessions SELECT id FROM candidate_sessions EXCEPT SELECT id FROM kept_sessions",
    "CREATE TEMP TABLE kept_identities (id UUID PRIMARY KEY) ON COMMIT DROP",
];

/// One step of erasing an account: `sql`, with `$1` the account when it uses it.
#[derive(Debug, Clone, Copy)]
pub struct Step {
    pub table: &'static str,
    pub sql: &'static str,
}

const fn step(table: &'static str, sql: &'static str) -> Step {
    Step { table, sql }
}

/// Foreign keys a step keeps safe in its own SQL rather than by order (it leaves the rows that
/// would break them): (child, parent).
pub const GUARDED_EDGES: &[(&str, &str)] = &[
    // A model connection an admin's model runs on isn't deleted.
    ("admin_llm_models", "llm_provider_connections"),
];

/// Erasing an account, in foreign-key order; `$1` is the account. A chat a living workspace keeps
/// (`kept_sessions`) keeps what's in it.
pub const ERASE_STEPS: &[Step] = &[
    // What lives outside the database, queued before its rows go (removed after the commit).
    step(
        "erasure_cleanups",
        "INSERT INTO erasure_cleanups (kind, target) SELECT DISTINCT 'blob', k FROM attachments a, LATERAL (VALUES (a.storage_key), (a.preview_key)) v(k) \
         WHERE k IS NOT NULL AND ((a.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions ks WHERE ks.id = a.session_id)) \
           OR a.session_id IN (SELECT id FROM erase_sessions))",
    ),
    step(
        "erasure_cleanups",
        "INSERT INTO erasure_cleanups (kind, target) SELECT DISTINCT 'blob', content_s3_key FROM agent_plans p WHERE content_s3_key IS NOT NULL \
         AND (p.session_id IN (SELECT id FROM erase_sessions) OR (p.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions ks WHERE ks.id = p.session_id)))",
    ),
    // Voice recordings the crew read out in their chats (`/voice/...` in a message's blocks).
    step(
        "erasure_cleanups",
        "INSERT INTO erasure_cleanups (kind, target) SELECT DISTINCT 'blob', 'voice/' || v[1] \
         FROM messages m, regexp_matches(m.content_blocks::text, '\"/voice/([^\"]+)\"', 'g') AS v \
         WHERE m.session_id IN (SELECT id FROM erase_sessions) AND m.content_blocks IS NOT NULL \
           AND NOT EXISTS (SELECT 1 FROM messages k JOIN kept_sessions ks ON ks.id = k.session_id WHERE strpos(k.content_blocks::text, '/voice/' || v[1]) > 0)",
    ),
    step(
        "erasure_cleanups",
        "INSERT INTO erasure_cleanups (kind, target) SELECT DISTINCT 'blob', storage_key FROM project_media_files \
         WHERE storage_key IS NOT NULL AND project_id IN (SELECT id FROM erase_projects)",
    ),
    step(
        "erasure_cleanups",
        "INSERT INTO erasure_cleanups (kind, target) SELECT 'project_prefix', v.prefix FROM erase_projects e, \
         LATERAL (VALUES (e.id::text), ('publishes/' || e.id::text), ('artifacts/' || e.id::text), ('versions/' || e.id::text)) v(prefix)",
    ),
    step(
        "erasure_cleanups",
        "INSERT INTO erasure_cleanups (kind, target, org_key) SELECT 'shipyard_app', shipyard_app, org_id::text FROM erase_projects WHERE shipyard_app IS NOT NULL",
    ),
    step(
        "erasure_cleanups",
        "INSERT INTO erasure_cleanups (kind, target) SELECT 'blob_prefix', 'brand-kits/' || id::text || '/' FROM erase_orgs",
    ),
    // The chats' contents, then the chats.
    step("approval_resumes", "DELETE FROM approval_resumes WHERE message_id IN (SELECT id FROM messages WHERE session_id IN (SELECT id FROM erase_sessions))"),
    step(
        "agent_events",
        "DELETE FROM agent_events WHERE session_id IN (SELECT id FROM erase_sessions) \
         OR agent_session_id IN (SELECT id FROM agent_sessions WHERE session_id IN (SELECT id FROM erase_sessions)) \
         OR (session_id IS NULL AND sender_channel_identity_id IN (SELECT id FROM channel_identities WHERE user_id = $1))",
    ),
    step("agent_sessions", "DELETE FROM agent_sessions WHERE session_id IN (SELECT id FROM erase_sessions)"),
    step("turn_jobs", "DELETE FROM turn_jobs WHERE session_id IN (SELECT id FROM erase_sessions)"),
    step(
        "agent_delegations",
        "DELETE FROM agent_delegations t WHERE t.session_id IN (SELECT id FROM erase_sessions) \
         OR (t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id))",
    ),
    step(
        "agent_plans",
        "DELETE FROM agent_plans t WHERE t.session_id IN (SELECT id FROM erase_sessions) \
         OR (t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id))",
    ),
    step("scheduled_jobs", "DELETE FROM scheduled_jobs WHERE user_id = $1 OR session_id IN (SELECT id FROM erase_sessions)"),
    step(
        "agent_stop_requests",
        "DELETE FROM agent_stop_requests t WHERE t.session_id IN (SELECT id FROM erase_sessions) \
         OR (t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id))",
    ),
    step(
        "session_tool_decisions",
        "DELETE FROM session_tool_decisions t WHERE t.session_id IN (SELECT id FROM erase_sessions) \
         OR (t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id))",
    ),
    step("reminders", "DELETE FROM reminders WHERE user_id = $1 OR session_id IN (SELECT id FROM erase_sessions)"),
    step(
        "attachments",
        "DELETE FROM attachments t WHERE t.session_id IN (SELECT id FROM erase_sessions) \
         OR (t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id))",
    ),
    step("messages", "DELETE FROM messages WHERE session_id IN (SELECT id FROM erase_sessions)"),
    step("project_preview_comments", "DELETE FROM project_preview_comments WHERE author_id = $1 OR project_id IN (SELECT id FROM erase_projects)"),
    step("projects", "DELETE FROM projects WHERE id IN (SELECT id FROM erase_projects)"),
    step("sessions", "DELETE FROM sessions WHERE id IN (SELECT id FROM erase_sessions)"),
    // What the person keeps elsewhere in Nomi.
    step(
        "background_tasks",
        "DELETE FROM background_tasks t WHERE t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id)",
    ),
    step("design_briefs", "DELETE FROM design_briefs t WHERE t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id)"),
    step(
        "design_direction_sets",
        "DELETE FROM design_direction_sets t WHERE t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id)",
    ),
    step("design_artifacts", "DELETE FROM design_artifacts t WHERE t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id)"),
    step("design_feedback", "DELETE FROM design_feedback t WHERE t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id)"),
    step("design_approvals", "DELETE FROM design_approvals t WHERE t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id)"),
    step("design_handoffs", "DELETE FROM design_handoffs t WHERE t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id)"),
    step("design_reviews", "DELETE FROM design_reviews t WHERE t.user_id = $1 AND NOT EXISTS (SELECT 1 FROM kept_sessions k WHERE k.id = t.session_id)"),
    step("design_memory_lessons", "DELETE FROM design_memory_lessons WHERE user_id = $1"),
    step("chat_shares", "DELETE FROM chat_shares WHERE created_by = $1"),
    step("preview_shares", "DELETE FROM preview_shares WHERE created_by = $1"),
    step("message_feedback", "DELETE FROM message_feedback WHERE user_id = $1"),
    step("attachment_uploads", "DELETE FROM attachment_uploads WHERE user_id = $1"),
    step("memory_items", "DELETE FROM memory_items WHERE user_id = $1"),
    step("memory_profiles", "DELETE FROM memory_profiles WHERE user_id = $1"),
    step("memory_settings", "DELETE FROM memory_settings WHERE user_id = $1"),
    step("memory_upkeep", "DELETE FROM memory_upkeep WHERE user_id = $1"),
    step("memory_jobs", "DELETE FROM memory_jobs WHERE user_id = $1"),
    step("money_transaction_items", "DELETE FROM money_transaction_items WHERE user_id = $1"),
    step("money_transactions", "DELETE FROM money_transactions WHERE user_id = $1"),
    step("money_budgets", "DELETE FROM money_budgets WHERE user_id = $1"),
    step("mock_transactions", "DELETE FROM mock_transactions WHERE user_id = $1"),
    step("user_personality_versions", "DELETE FROM user_personality_versions WHERE user_id = $1"),
    step("user_personality", "DELETE FROM user_personality WHERE user_id = $1"),
    step("user_agent_settings", "DELETE FROM user_agent_settings WHERE user_id = $1"),
    step("user_agent_permissions", "DELETE FROM user_agent_permissions WHERE user_id = $1"),
    step("user_agent_soul_versions", "DELETE FROM user_agent_soul_versions WHERE user_id = $1"),
    step("user_agent_souls", "DELETE FROM user_agent_souls WHERE user_id = $1"),
    step("user_agent_skills", "DELETE FROM user_agent_skills WHERE user_id = $1"),
    step("user_agent_off", "DELETE FROM user_agent_off WHERE user_id = $1"),
    step("erasure_cleanups", "INSERT INTO erasure_cleanups (kind, target) SELECT 'app_connection', connection_id FROM app_connections WHERE user_id = $1"),
    step("help_messages", "DELETE FROM help_messages WHERE user_id = $1"),
    step("help_threads", "DELETE FROM help_threads WHERE user_id = $1"),
    step("app_connections", "DELETE FROM app_connections WHERE user_id = $1"),
    step("gen_ui_sources", "DELETE FROM gen_ui_sources WHERE user_id = $1"),
    step("dynamic_agents", "DELETE FROM dynamic_agents WHERE owner_user_id = $1"),
    step("agent_records", "DELETE FROM agent_records WHERE user_id = $1"),
    step("user_llm_selections", "DELETE FROM user_llm_selections WHERE user_id = $1"),
    step(
        "llm_provider_connections",
        "DELETE FROM llm_provider_connections c WHERE c.user_id = $1 AND NOT EXISTS (SELECT 1 FROM admin_llm_models a WHERE a.connection_id = c.id)",
    ),
    step("user_model_visibility", "DELETE FROM user_model_visibility WHERE user_id = $1"),
    step("user_permissions", "DELETE FROM user_permissions WHERE user_id = $1"),
    step("tool_permission_rules", "DELETE FROM tool_permission_rules WHERE user_id = $1"),
    step("mcp_oauth_states", "DELETE FROM mcp_oauth_states WHERE user_id = $1"),
    step("mcp_servers", "DELETE FROM mcp_servers WHERE user_id = $1"),
    step("user_preferences", "DELETE FROM user_preferences WHERE user_id = $1"),
    step("user_profiles", "DELETE FROM user_profiles WHERE user_id = $1"),
    step("user_onboarding", "DELETE FROM user_onboarding WHERE user_id = $1"),
    step("user_home_visits", "DELETE FROM user_home_visits WHERE user_id = $1"),
    step("product_events", "DELETE FROM product_events WHERE user_id = $1"),
    step("notifications", "DELETE FROM notifications WHERE user_id = $1"),
    step("notification_settings", "DELETE FROM notification_settings WHERE user_id = $1"),
    // "Download my data" zips: their folder goes after the commit, their rows now.
    step("erasure_cleanups", "INSERT INTO erasure_cleanups (kind, target) SELECT 'blob_prefix', 'exports/' || $1::text || '/' WHERE EXISTS (SELECT 1 FROM data_exports WHERE user_id = $1)"),
    step("data_exports", "DELETE FROM data_exports WHERE user_id = $1"),
    step("quota_alerts", "DELETE FROM quota_alerts WHERE user_id = $1"),
    step("plan_waitlist", "DELETE FROM plan_waitlist WHERE user_id = $1"),
    step("waitlist_entries", "DELETE FROM waitlist_entries WHERE user_id = $1 OR joined_user_id = $1"),
    step("playground_visitors", "DELETE FROM playground_visitors WHERE user_id = $1"),
    step("workspace_connections", "DELETE FROM workspace_connections WHERE user_id = $1"),
    step("workspace_oauth_states", "DELETE FROM workspace_oauth_states WHERE user_id = $1"),
    step("workspace_activity", "DELETE FROM workspace_activity WHERE user_id = $1"),
    step("github_connections", "DELETE FROM github_connections WHERE user_id = $1"),
    step("github_oauth_states", "DELETE FROM github_oauth_states WHERE user_id = $1"),
    step("health_connections", "DELETE FROM health_connections WHERE user_id = $1"),
    step("web_push_subscriptions", "DELETE FROM web_push_subscriptions WHERE user_id = $1"),
    step("devices", "DELETE FROM devices WHERE user_id = $1"),
    step("refresh_tokens", "DELETE FROM refresh_tokens WHERE user_id = $1"),
    step("sign_in_challenges", "DELETE FROM sign_in_challenges WHERE user_id = $1"),
    step("password_resets", "DELETE FROM password_resets WHERE user_id = $1"),
    step("google_sign_in_states", "DELETE FROM google_sign_in_states WHERE user_id = $1"),
    step("google_identities", "DELETE FROM google_identities WHERE user_id = $1"),
    step("web_credentials", "DELETE FROM web_credentials WHERE user_id = $1"),
    step("email_unsubscribe_tokens", "DELETE FROM email_unsubscribe_tokens WHERE user_id = $1"),
    // Their chat identities: a workspace's kept chat may still show their messages, so those
    // identities only lose the channel's id for them; the rest go. Looked for only in the chats
    // of workspaces they were in, the only ones they could write in.
    step(
        "kept_identities",
        "INSERT INTO kept_identities SELECT c.id FROM channel_identities c WHERE c.user_id = $1 AND ( \
           EXISTS (SELECT 1 FROM messages m JOIN sessions s ON s.id = m.session_id \
                   WHERE m.sender_channel_identity_id = c.id AND s.org_id IN (SELECT org_id FROM memberships WHERE user_id = $1)) \
           OR EXISTS (SELECT 1 FROM agent_sessions a WHERE a.sender_channel_identity_id = c.id) \
           OR EXISTS (SELECT 1 FROM agent_events e JOIN sessions s ON s.id = e.session_id \
                   WHERE e.sender_channel_identity_id = c.id AND s.org_id IN (SELECT org_id FROM memberships WHERE user_id = $1)))",
    ),
    step(
        "channel_identities",
        "UPDATE channel_identities SET channel_user_id = 'erased-' || id::text WHERE id IN (SELECT id FROM kept_identities)",
    ),
    step("channel_identities", "DELETE FROM channel_identities WHERE user_id = $1 AND id NOT IN (SELECT id FROM kept_identities)"),
    // Their places in workspaces and projects.
    step("project_presence", "DELETE FROM project_presence WHERE user_id = $1"),
    step("project_members", "DELETE FROM project_members WHERE user_id = $1"),
    step("org_invites", "DELETE FROM org_invites WHERE invited_by = $1 OR used_by = $1 OR org_id IN (SELECT id FROM erase_orgs)"),
    step("workspace_brand_kits", "DELETE FROM workspace_brand_kits WHERE org_id IN (SELECT id FROM erase_orgs)"),
    step("memberships", "DELETE FROM memberships WHERE user_id = $1"),
    // What stays, without them.
    step(
        "organizations",
        "UPDATE organizations SET name = 'Closed workspace', created_by = NULL, closed_with_account = NULL WHERE id IN (SELECT id FROM erase_orgs)",
    ),
    step("embedding_usage", "UPDATE embedding_usage SET user_id = NULL WHERE user_id = $1"),
    step("llm_usage", "UPDATE llm_usage SET actor_user_id = NULL WHERE actor_user_id = $1"),
    // llm_usage keeps its rows; the erased chats' foreign key already set their session_id to null.
    // Files left in their folders once nothing kept points at them.
    step("erasure_cleanups", "INSERT INTO erasure_cleanups (kind, target) SELECT 'blob_prefix', 'avatars/' || $1::text || '/'"),
    step(
        "erasure_cleanups",
        "INSERT INTO erasure_cleanups (kind, target) SELECT 'blob_prefix', 'attachments/' || $1::text || '/' \
         WHERE NOT EXISTS (SELECT 1 FROM attachments WHERE user_id = $1)",
    ),
    step(
        "erasure_cleanups",
        "INSERT INTO erasure_cleanups (kind, target) SELECT 'blob_prefix', 'voice/' || $1::text || '/' \
         WHERE NOT EXISTS (SELECT 1 FROM messages k JOIN kept_sessions ks ON ks.id = k.session_id \
                           WHERE strpos(k.content_blocks::text, '/voice/' || $1::text || '/') > 0)",
    ),
    step(
        "users",
        "UPDATE users SET erased_at = now(), is_platform_admin = false, active_org_id = NULL, recent_activity = NULL, recent_activity_at = NULL WHERE id = $1",
    ),
];

/// Where the files erasure removes live, and how to reach the app host.
#[derive(Clone)]
pub struct Stores {
    pub blobs: BlobStore,
    pub projects: ProjectStore,
    pub http: reqwest::Client,
    /// Published apps wait in the queue while this is `None`.
    pub shipyard: Option<ShipyardConfig>,
}

/// What one pass did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// Accounts erased.
    pub erased: usize,
    /// Accounts whose erasure failed (rolled back; tried again next pass).
    pub failed: usize,
    /// Files, folders and apps removed.
    pub cleaned: usize,
    /// Removals that failed (tried again later).
    pub cleanup_failed: usize,
}

pub async fn run(pool: PgPool, http: reqwest::Client, projects: ProjectStore, shipyard: Option<ShipyardConfig>) {
    tracing::info!("account erasure: started");
    loop {
        // The attachment store can change when an admin saves storage settings, so it's read each pass.
        let stores = Stores { blobs: nomi_storage::blob::attachment_store(), projects: projects.clone(), http: http.clone(), shipyard: shipyard.clone() };
        match run_once(&pool, &stores, Utc::now()).await {
            Ok(summary) if summary != Summary::default() => tracing::info!(?summary, "account erasure: pass done"),
            Ok(_) => {}
            Err(e) => tracing::error!(error = %e, "account erasure: pass failed"),
        }
        tokio::time::sleep(INTERVAL).await;
    }
}

/// One pass at `now`, unless another process is in the middle of one: then nothing.
pub async fn run_once(pool: &PgPool, stores: &Stores, now: DateTime<Utc>) -> Result<Summary, sqlx::Error> {
    let mut lock = pool.acquire().await?;
    let held: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)").bind(PASS_LOCK).fetch_one(&mut *lock).await?;
    if !held {
        return Ok(Summary::default());
    }
    let result = pass(pool, stores, now).await;
    sqlx::query("SELECT pg_advisory_unlock($1)").bind(PASS_LOCK).execute(&mut *lock).await?;
    result
}

async fn pass(pool: &PgPool, stores: &Stores, now: DateTime<Utc>) -> Result<Summary, sqlx::Error> {
    let cutoff = now - chrono::Duration::days(i64::from(GRACE_DAYS));
    let due: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE deleted_at <= $1 AND erased_at IS NULL ORDER BY deleted_at LIMIT $2")
        .bind(cutoff)
        .bind(ACCOUNTS_PER_PASS)
        .fetch_all(pool)
        .await?;
    let demos = close_finished_demos(pool, now).await?;
    let mut summary = Summary::default();
    for (user_id, cutoff) in demos.into_iter().chain(due.into_iter().map(|user_id| (user_id, cutoff))) {
        match erase_account(pool, user_id, cutoff).await {
            Ok(true) => {
                tracing::info!(%user_id, "account erasure: closed account erased");
                summary.erased += 1;
            }
            Ok(false) => {}
            Err(e) => {
                tracing::error!(%user_id, error = %e, "account erasure: erasing an account failed; nothing was changed, will retry");
                summary.failed += 1;
            }
        }
    }
    let (cleaned, cleanup_failed) = drain(pool, stores).await?;
    summary.cleaned = cleaned;
    summary.cleanup_failed = cleanup_failed;
    Ok(summary)
}

async fn close_finished_demos(pool: &PgPool, now: DateTime<Utc>) -> Result<Vec<(Uuid, DateTime<Utc>)>, sqlx::Error> {
    let keep_days = nomi_usage::playground::Settings::saved(pool).await?.keep_days;
    sqlx::query_as(
        "WITH finished AS ( \
             UPDATE users SET deleted_at = COALESCE(deleted_at, $1) WHERE id IN ( \
                 SELECT id FROM users WHERE is_playground AND erased_at IS NULL AND created_at <= $1 - make_interval(days => $2::int) \
                 ORDER BY created_at LIMIT $3) \
             RETURNING id, deleted_at), \
         closed AS ( \
             UPDATE organizations o SET deleted_at = COALESCE(o.deleted_at, f.deleted_at), closed_with_account = f.id \
             FROM finished f WHERE o.created_by = f.id AND o.is_personal) \
         SELECT id, deleted_at FROM finished",
    )
    .bind(now)
    .bind(keep_days)
    .bind(ACCOUNTS_PER_PASS)
    .fetch_all(pool)
    .await
}

/// Erases one account closed at or before `cutoff`, in one transaction. `false` when it no longer
/// needs it (restored meanwhile, or erased by another pass).
pub async fn erase_account(pool: &PgPool, user_id: Uuid, cutoff: DateTime<Utc>) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    // The row lock keeps a sign-in from restoring the account while it's being erased.
    let due: Option<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE id = $1 AND deleted_at <= $2 AND erased_at IS NULL FOR UPDATE")
        .bind(user_id)
        .bind(cutoff)
        .fetch_optional(&mut *tx)
        .await?;
    if due.is_none() {
        return Ok(false);
    }
    let statements = SETUP.iter().copied().chain(ERASE_STEPS.iter().map(|s| s.sql));
    for sql in statements {
        let query = sqlx::query(sql);
        let query = if sql.contains("$1") { query.bind(user_id) } else { query };
        query.execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(true)
}

/// Works off the removals that are due: `(removed, failed)`.
async fn drain(pool: &PgPool, stores: &Stores) -> Result<(usize, usize), sqlx::Error> {
    let due: Vec<(i64, String, String, Option<String>, i32)> = sqlx::query_as(
        "SELECT id, kind, target, org_key, attempts FROM erasure_cleanups WHERE retry_at IS NULL OR retry_at <= now() ORDER BY id LIMIT $1",
    )
    .bind(CLEANUPS_PER_PASS)
    .fetch_all(pool)
    .await?;
    let (mut cleaned, mut failed) = (0, 0);
    for (id, kind, target, org_key, attempts) in due {
        let Some(result) = remove(stores, &kind, &target, org_key.as_deref()).await else { continue };
        match result {
            Ok(()) => {
                sqlx::query("DELETE FROM erasure_cleanups WHERE id = $1").bind(id).execute(pool).await?;
                cleaned += 1;
            }
            Err(e) => {
                tracing::warn!(%kind, %target, error = %e, "account erasure: removing failed; will retry");
                sqlx::query(
                    "UPDATE erasure_cleanups SET attempts = attempts + 1, retry_at = now() + make_interval(secs => $2), last_error = $3 WHERE id = $1",
                )
                .bind(id)
                .bind(retry_after(attempts) as f64)
                .bind(e)
                .execute(pool)
                .await?;
                failed += 1;
            }
        }
    }
    Ok((cleaned, failed))
}

/// Seconds to wait after a removal failed for the `attempts + 1`th time.
fn retry_after(attempts: i32) -> i64 {
    let doublings = attempts.clamp(0, 16) as u32;
    RETRY_BASE_SECS.saturating_mul(1 << doublings).min(RETRY_CAP_SECS)
}

/// Removes one queued thing. `None` when it can't be tried yet (no app host set up).
async fn remove(stores: &Stores, kind: &str, target: &str, org_key: Option<&str>) -> Option<Result<(), String>> {
    let result = match kind {
        "blob" => stores.blobs.delete(target).await.map_err(|e| e.to_string()),
        "blob_prefix" => stores.blobs.delete_prefix(target).await.map_err(|e| e.to_string()),
        "project_prefix" => stores.projects.delete_prefix(target).await.map_err(|e| e.to_string()),
        "app_connection" => {
            let connector = nomi_tools_apps::Connector::current().await.filter(|c| c.can_connect())?;
            connector.disconnect(target).await.map_err(|e| e.to_string())
        }
        "shipyard_app" => {
            let config = stores.shipyard.as_ref()?;
            delete_app(&stores.http, config, org_key.unwrap_or_default(), target).await
        }
        other => Err(format!("unknown cleanup kind {other}")),
    };
    Some(result)
}

/// Deletes a published app and the backend app beside it, with their data; one already gone is
/// deleted.
async fn delete_app(http: &reqwest::Client, config: &ShipyardConfig, org: &str, app: &str) -> Result<(), String> {
    let client = Shipyard::new(http, config);
    for name in [app.to_string(), format!("{app}{BACKEND_SUFFIX}")] {
        match client.delete_app(org, &name).await {
            Ok(_) | Err(ShipyardError::NotFound(_)) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_back_off_up_to_a_day() {
        assert_eq!(retry_after(0), RETRY_BASE_SECS);
        assert_eq!(retry_after(1), 2 * RETRY_BASE_SECS);
        assert_eq!(retry_after(40), RETRY_CAP_SECS);
        assert_eq!(retry_after(-1), RETRY_BASE_SECS);
    }

    #[test]
    fn project_files_are_queued_under_the_prefixes_projects_use() {
        let queued = ERASE_STEPS.iter().find(|s| s.sql.contains("'project_prefix'")).unwrap();
        assert!(queued.sql.contains(&format!("'{}/' || e.id::text", nomi_agent_coding::files::VERSION_BLOBS_PREFIX)));
        for prefix in ["publishes", "artifacts"] {
            assert!(queued.sql.contains(&format!("'{prefix}/' || e.id::text")), "{prefix}");
        }
    }

    #[test]
    fn every_column_is_classified_once() {
        let mut seen = std::collections::HashSet::new();
        for c in CLASSIFICATION {
            assert!(seen.insert((c.table, c.column)), "{}.{} is classified twice", c.table, c.column);
        }
    }
}

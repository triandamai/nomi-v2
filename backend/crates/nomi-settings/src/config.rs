//! Nomi's configuration as set in Admin → Configuration: attachments, file storage, Google,
//! GitHub, email, the agent loop, Relay and app domains. Most fields have the environment variable
//! they replace, which stays the fallback for anything not saved here; a field without one is only
//! ever read from here. Secrets are encrypted with the settings key and never
//! shown back. The server and the worker read the saved values (cached for a few seconds), so a
//! save takes effect without a restart.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::crypto::{decrypt, encrypt, parse_key};

/// How long a process trusts what it last read before reading again: how soon a save made in
/// one process (the server) reaches another (the worker).
pub const CACHE_SECONDS: u64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    /// A whole number above zero.
    Number,
    /// A whole number where zero is a choice of its own: none.
    Count,
    /// Encrypted, and never shown back.
    Secret,
    Choice(&'static [&'static str]),
    /// A domain name such as `nomi.app`: saved lowercased, without a trailing dot.
    Domain,
    /// Comma-separated domain names such as `nomi.build,partner.id`.
    DomainList,
}

#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    /// The environment variable it replaces, and falls back to. `None`: saved here or unset.
    pub env: Option<&'static str>,
    pub kind: Kind,
}

#[derive(Debug)]
pub struct SectionDef {
    pub name: &'static str,
    pub fields: &'static [Field],
}

const fn field(name: &'static str, env: &'static str, kind: Kind) -> Field {
    Field { name, env: Some(env), kind }
}

/// A field with no environment variable behind it: only what's saved in Admin → Configuration.
const fn saved_only(name: &'static str, kind: Kind) -> Field {
    Field { name, env: None, kind }
}

impl Field {
    /// What `env` has for this field's variable, trimmed; `None` when it has no variable.
    fn from_env(&self, env: &impl Fn(&str) -> Option<String>) -> Option<String> {
        self.env.and_then(env).map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
    }
}

pub const ATTACHMENTS: SectionDef = SectionDef {
    name: "attachments",
    fields: &[
        field("max_file_mb", "ATTACHMENT_MAX_FILE_MB", Kind::Number),
        field("max_video_mb", "ATTACHMENT_MAX_VIDEO_MB", Kind::Number),
        field("max_message_mb", "ATTACHMENT_MAX_MESSAGE_MB", Kind::Number),
        field("max_files", "ATTACHMENT_MAX_FILES", Kind::Number),
        field("quota_mb", "ATTACHMENT_QUOTA_MB", Kind::Number),
        field("max_project_file_mb", "PROJECT_FILE_MAX_MB", Kind::Number),
    ],
};

pub const STORAGE: SectionDef = SectionDef {
    name: "storage",
    fields: &[
        field("bucket", "S3_BUCKET", Kind::Text),
        field("region", "S3_REGION", Kind::Text),
        field("access_key_id", "AWS_ACCESS_KEY_ID", Kind::Text),
        field("secret_access_key", "AWS_SECRET_ACCESS_KEY", Kind::Secret),
        field("endpoint_url", "S3_ENDPOINT_URL", Kind::Text),
        field("public_url_base", "S3_PUBLIC_URL_BASE", Kind::Text),
    ],
};

pub const GOOGLE: SectionDef = SectionDef {
    name: "google",
    fields: &[
        field("client_id", "GOOGLE_CLIENT_ID", Kind::Text),
        field("client_secret", "GOOGLE_CLIENT_SECRET", Kind::Secret),
        field("redirect_uri", "GOOGLE_REDIRECT_URI", Kind::Text),
        field("signin_redirect_uri", "GOOGLE_SIGNIN_REDIRECT_URI", Kind::Text),
        field("ios_client_id", "GOOGLE_IOS_CLIENT_ID", Kind::Text),
        field("android_client_id", "GOOGLE_ANDROID_CLIENT_ID", Kind::Text),
        field("desktop_client_id", "GOOGLE_DESKTOP_CLIENT_ID", Kind::Text),
    ],
};

/// Nomi's GitHub OAuth app, for people to connect GitHub and push a project to a repository.
/// Without it they can still connect with a token of their own.
pub const GITHUB: SectionDef = SectionDef {
    name: "github",
    fields: &[
        field("client_id", "GITHUB_CLIENT_ID", Kind::Text),
        field("client_secret", "GITHUB_CLIENT_SECRET", Kind::Secret),
        field("redirect_uri", "GITHUB_REDIRECT_URI", Kind::Text),
    ],
};

pub const SMTP_SECURITY: &[&str] = &["starttls", "tls", "none"];

pub const SMTP: SectionDef = SectionDef {
    name: "smtp",
    fields: &[
        field("host", "SMTP_HOST", Kind::Text),
        field("port", "SMTP_PORT", Kind::Number),
        field("username", "SMTP_USERNAME", Kind::Text),
        field("password", "SMTP_PASSWORD", Kind::Secret),
        field("security", "SMTP_SECURITY", Kind::Choice(SMTP_SECURITY)),
        field("from", "MAIL_FROM", Kind::Text),
    ],
};

pub const BUILD_ORDERS: &[&str] = &["relay", "build_first"];
pub const LAUNCH_GROUPS: &[&str] = &["staff", "playground", "waitlist", "everyone"];

pub const AGENT_LOOP: SectionDef = SectionDef {
    name: "agent_loop",
    fields: &[
        field("turn_concurrency", "TURN_CONCURRENCY", Kind::Number),
        field("build_concurrency", "BUILD_CONCURRENCY", Kind::Number),
        field("requests_per_provider", "MODEL_REQUESTS_AT_ONCE", Kind::Number),
        field("turn_time_limit_secs", "TURN_TIME_LIMIT_SECS", Kind::Number),
        field("delegation_time_limit_secs", "DELEGATION_TIME_LIMIT_SECS", Kind::Number),
        // How many of a project's issues the crew works at once (issue board → Ready to dev).
        saved_only("issues_per_project", Kind::Number),
        field("build_order", "NEW_PROJECT_BUILD_ORDER", Kind::Choice(BUILD_ORDERS)),
        field("build_first_for", "BUILD_FIRST_FOR", Kind::Choice(LAUNCH_GROUPS)),
    ],
};

/// Where the images a project's own Relay runs are: the repository of Relay's and its functions
/// runtime's images in Shipyard's registry (`<host>/<prefix>/relay`), PostgREST's full image and
/// the tag the first two are run at.
pub const RELAY: SectionDef = SectionDef {
    name: "relay",
    fields: &[
        field("relay_image", "RELAY_IMAGE", Kind::Text),
        field("functions_image", "RELAY_FUNCTIONS_IMAGE", Kind::Text),
        field("postgrest_image", "RELAY_POSTGREST_IMAGE", Kind::Text),
        field("version", "RELAY_IMAGE_VERSION", Kind::Text),
        field("sdk_package", "RELAY_SDK_PACKAGE", Kind::Text),
        field("sdk_version", "RELAY_SDK_VERSION", Kind::Text),
        field("cli_package", "RELAY_CLI_PACKAGE", Kind::Text),
        field("cli_version", "RELAY_CLI_VERSION", Kind::Text),
        field("shared_dev_url", "RELAY_SHARED_DEV_URL", Kind::Text),
        field("shared_dev_control_key", "RELAY_SHARED_DEV_CONTROL_KEY", Kind::Secret),
    ],
};

/// The domain every app Nomi publishes is addressed under: `<name>.<apps_base_domain>`. Only
/// set here; unset, Shipyard picks the address under its own apps domain, as before.
pub const DOMAINS: SectionDef = SectionDef {
    name: "domains",
    fields: &[saved_only("apps_base_domain", Kind::Domain)],
};

/// The payment providers Nomi can take payments through, by the name `PAYMENT`'s `provider` saves.
pub const PAYMENT_PROVIDERS: &[&str] = &["xendit", "doku"];

/// Which provider new payments go through. Unset: the first of `PAYMENT_PROVIDERS` that is set
/// up. A payment already made stays with the provider it was made with.
pub const PAYMENT: SectionDef = SectionDef {
    name: "payment",
    fields: &[field("provider", "PAYMENT_PROVIDER", Kind::Choice(PAYMENT_PROVIDERS))],
};

pub const XENDIT: SectionDef = SectionDef {
    name: "xendit",
    fields: &[
        field("secret_key", "XENDIT_SECRET_KEY", Kind::Secret),
        field("webhook_token", "XENDIT_WEBHOOK_TOKEN", Kind::Secret),
        field("public_key", "XENDIT_PUBLIC_KEY", Kind::Text),
        field("base_url", "XENDIT_BASE_URL", Kind::Text),
        // Rupiah to the dollar, for showing spend (kept in dollars) in rupiah.
        field("usd_to_idr", "USD_TO_IDR", Kind::Number),
    ],
};

/// DOKU Checkout (DOKU dashboard → Integration → API Keys). `base_url` is
/// `https://api-sandbox.doku.com` for the sandbox; `notification_path` is the path of the
/// notification URL set in DOKU's dashboard, when it isn't `/api/payments/doku/webhook`.
pub const DOKU: SectionDef = SectionDef {
    name: "doku",
    fields: &[
        field("client_id", "DOKU_CLIENT_ID", Kind::Text),
        field("secret_key", "DOKU_SECRET_KEY", Kind::Secret),
        field("base_url", "DOKU_BASE_URL", Kind::Text),
        field("notification_path", "DOKU_NOTIFICATION_PATH", Kind::Text),
    ],
};

/// Paid plans: the referral reward, when renewal invoices go out and how long a lapsed plan is
/// kept. All saved here only; unset, the server's defaults apply.
pub const BILLING: SectionDef = SectionDef {
    name: "billing",
    fields: &[
        // The discount, in percent, a referred person gets on their first payment.
        saved_only("referee_discount_percent", Kind::Number),
        // Days added to the referrer's plan when the person they referred pays.
        saved_only("referrer_bonus_days", Kind::Number),
        // How many days before the paid period ends the renewal invoice is issued.
        saved_only("renewal_days_before", Kind::Number),
        // Days a lapsed plan is kept before the person falls back to the default plan.
        saved_only("grace_days", Kind::Number),
        // How long an invoice can be paid, in hours.
        saved_only("invoice_hours", Kind::Number),
    ],
};

/// The server-side sandbox runtime (boat.dev). `enabled` is the kill switch: anything but "on"
/// (including nothing saved) keeps every project on the in-browser WebContainer runtime.
pub const SANDBOX: SectionDef = SectionDef {
    name: "sandbox",
    fields: &[
        saved_only("enabled", Kind::Choice(&["off", "on"])),
        saved_only("provider", Kind::Choice(SANDBOX_PROVIDERS)),
        saved_only("boat_enabled", Kind::Choice(&["off", "on"])),
        field("api_base", "BOAT_API_BASE", Kind::Text),
        field("api_key", "BOAT_API_KEY", Kind::Secret),
        saved_only("fly_enabled", Kind::Choice(&["off", "on"])),
        field("fly_api_base", "FLY_SPRITES_API_BASE", Kind::Text),
        field("fly_api_token", "FLY_SPRITES_API_TOKEN", Kind::Secret),
        saved_only("fly_egress_domains", Kind::DomainList),
        saved_only("fly_image", Kind::Text),
        saved_only("size", Kind::Choice(&["small", "default", "large"])),
        saved_only("idle_stop_secs", Kind::Number),
        // The provider-side auto-stop; boat.dev's free trial takes 7200 (two hours) at most.
        saved_only("auto_stop_secs", Kind::Number),
        saved_only("rollout", Kind::Choice(&["off", "allowlist", "percent", "all"])),
        // Comma-separated user ids, for the `allowlist` rollout.
        saved_only("rollout_allowlist", Kind::Text),
        // 1 to 100, for the `percent` rollout.
        saved_only("rollout_percent", Kind::Number),
        saved_only("starts_per_minute", Kind::Number),
        saved_only("starts_per_hour", Kind::Number),
        saved_only("monthly_minutes_per_user", Kind::Number),
        // What the hourly sweep does with provider sandboxes no project owns: only log them
        // (`dry_run`, the default) or delete them (`delete`).
        saved_only("reaper_mode", Kind::Choice(&["dry_run", "delete"])),
        saved_only("lanes", Kind::Number),
        saved_only("warm_min", Kind::Count),
    ],
};

/// The shared Sumopod PostgreSQL instance, where every app gets databases of its own. SSR uses the
/// transaction pooler; schema changes and migrations use the direct connection. Published apps use
/// the `prod_` addresses once the direct one is set, and development's until then.
pub const SUMOPOD: SectionDef = SectionDef {
    name: "sumopod",
    fields: &[
        field(
            "dev_transaction_pooler_url",
            "SUMOPOD_DEV_TRANSACTION_POOLER_URL",
            Kind::Secret,
        ),
        field("dev_direct_url", "SUMOPOD_DEV_DIRECT_URL", Kind::Secret),
        field(
            "prod_transaction_pooler_url",
            "SUMOPOD_PROD_TRANSACTION_POOLER_URL",
            Kind::Secret,
        ),
        field("prod_direct_url", "SUMOPOD_PROD_DIRECT_URL", Kind::Secret),
    ],
};

pub const PLAYGROUND: SectionDef = SectionDef {
    name: "playground",
    fields: &[
        saved_only("enabled", Kind::Choice(&["off", "on"])),
        saved_only("model", Kind::Text),
        saved_only("token_budget", Kind::Number),
        saved_only("sessions_per_address", Kind::Number),
        saved_only("keep_days", Kind::Number),
    ],
};

pub const COMMUNITY: SectionDef = SectionDef { name: "community", fields: &[field("discord_url", "NOMI_DISCORD_URL", Kind::Text)] };

pub const SUPPORT_FEATURE: SectionDef = SectionDef {
    name: "support_feature",
    fields: &[
        saved_only("mode", Kind::Choice(&["off", "whitelist", "on"])),
        saved_only("whitelist", Kind::Text),
    ],
};

pub const HOSTING_PROVIDERS: &[&str] = &["shipyard", "cloudflare", "fly", "cloud_run"];

/// Where published user-built Nomi apps run (`shipyard`, `cloudflare` Workers for Platforms, or
/// `fly` Machines, or Google `cloud_run`). Relay and Postgres of apps on Cloud Run are at Google too
/// once the database server there and the shared production Relay are set up; otherwise on Shipyard.
pub const HOSTING: SectionDef = SectionDef {
    name: "hosting",
    fields: &[
        field("provider", "APP_HOSTING_PROVIDER", Kind::Choice(HOSTING_PROVIDERS)),
        field("share_domain", "SHARE_DOMAIN", Kind::Domain),
        field("cf_account_id", "CF_APPS_ACCOUNT_ID", Kind::Text),
        field("cf_api_token", "CF_APPS_API_TOKEN", Kind::Secret),
        field("cf_dispatch_namespace", "CF_APPS_DISPATCH_NAMESPACE", Kind::Text),
        field("cf_kv_namespace_id", "CF_APPS_KV_NAMESPACE_ID", Kind::Text),
        field("cf_zone_id", "CF_APPS_ZONE_ID", Kind::Text),
        field("cf_api_base", "CF_APPS_API_BASE", Kind::Text),
        field("fly_api_token", "FLY_APPS_API_TOKEN", Kind::Secret),
        field("fly_org_slug", "FLY_APPS_ORG_SLUG", Kind::Text),
        field("fly_region", "FLY_APPS_REGION", Kind::Text),
        field("fly_app_prefix", "FLY_APPS_PREFIX", Kind::Text),
        field("fly_runtime_image", "FLY_APPS_RUNTIME_IMAGE", Kind::Text),
        field("fly_memory_mb", "FLY_APPS_MEMORY_MB", Kind::Number),
        field("fly_api_base", "FLY_APPS_API_BASE", Kind::Text),
        field("gcp_service_account_key", "GCP_APPS_SERVICE_ACCOUNT_KEY", Kind::Secret),
        field("gcp_region", "GCP_APPS_REGION", Kind::Text),
        field("gcp_image_repository", "GCP_APPS_IMAGE_REPOSITORY", Kind::Text),
        field("gcp_memory_mb", "GCP_APPS_MEMORY_MB", Kind::Number),
        field("gcp_max_instances", "GCP_APPS_MAX_INSTANCES", Kind::Number),
        field("gcp_runtime_image", "GCP_APPS_RUNTIME_IMAGE", Kind::Text),
        field("gcp_api_base", "GCP_APPS_API_BASE", Kind::Text),
        field("gcp_sql_admin_url", "GCP_APPS_SQL_ADMIN_URL", Kind::Secret),
        field("gcp_sql_private_host", "GCP_APPS_SQL_PRIVATE_HOST", Kind::Text),
        field("gcp_vpc_network", "GCP_APPS_VPC_NETWORK", Kind::Text),
        saved_only("gcp_max_apps", Kind::Number),
        saved_only("gcp_publishes_per_day", Kind::Number),
    ],
};

pub const BUILD_RUNNER_KINDS: &[&str] = &["boat", "fly", "shipyard", "cloud_build"];

/// Which sandbox build runner executes `npm install && npm run build` when publishing user apps,
/// and which fallback runners are enabled.
pub const BUILD_RUNNER: SectionDef = SectionDef {
    name: "build_runner",
    fields: &[
        field("primary", "APP_BUILD_RUNNER_PRIMARY", Kind::Choice(BUILD_RUNNER_KINDS)),
        saved_only("boat_enabled", Kind::Choice(&["off", "on"])),
        saved_only("fly_enabled", Kind::Choice(&["off", "on"])),
        saved_only("shipyard_enabled", Kind::Choice(&["off", "on"])),
        field("timeout_secs", "APP_BUILD_TIMEOUT_SECS", Kind::Number),
        field("shipyard_builder_url", "SHIPYARD_BUILD_RUNNER_URL", Kind::Text),
        field("shipyard_builder_key", "SHIPYARD_BUILD_RUNNER_KEY", Kind::Secret),
        field("shipyard_registry_url", "SHIPYARD_REGISTRY_URL", Kind::Domain),
        field("shipyard_registry_key", "SHIPYARD_REGISTRY_KEY", Kind::Secret),
        saved_only("shipyard_registry_repository", Kind::Text),
        saved_only("cloud_build_enabled", Kind::Choice(&["off", "on"])),
        field("cloud_build_bucket", "CLOUD_BUILD_BUCKET", Kind::Text),
        field("cloud_build_region", "CLOUD_BUILD_REGION", Kind::Text),
    ],
};

pub const DEFAULT_AUTH_ALLOWED_DOMAINS: &str = "nomi.build";

/// Controls whether new user registration and sign-in are paused except for allowed email domains.
pub const AUTH_ACCESS: SectionDef = SectionDef {
    name: "auth_access",
    fields: &[
        field("disable_registration", "AUTH_DISABLE_REGISTRATION", Kind::Choice(&["off", "on"])),
        field("disable_login", "AUTH_DISABLE_LOGIN", Kind::Choice(&["off", "on"])),
        field("allowed_domains", "AUTH_ALLOWED_DOMAINS", Kind::DomainList),
    ],
};

pub const OPEN_CONNECTOR: SectionDef = SectionDef {
    name: "open_connector",
    fields: &[field("url", "OPEN_CONNECTOR_URL", Kind::Text), field("api_key", "OPEN_CONNECTOR_API_KEY", Kind::Secret)],
};

/// The built-in crew members an admin switched off for everyone (Admin → Agents): `off` is their
/// agent types, comma-separated. Nothing saved: every member is on. Not one of `SECTIONS`: it
/// has its own page, not a form in Admin → Configuration.
pub const CREW: SectionDef = SectionDef { name: "crew", fields: &[saved_only("off", Kind::Text)] };

/// The field of `CREW` that lists the members switched off.
const CREW_OFF: &str = "off";

pub const SECTIONS: [&SectionDef; 21] = [
    &ATTACHMENTS,
    &STORAGE,
    &GOOGLE,
    &GITHUB,
    &OPEN_CONNECTOR,
    &SMTP,
    &AGENT_LOOP,
    &RELAY,
    &DOMAINS,
    &PAYMENT,
    &XENDIT,
    &DOKU,
    &BILLING,
    &SANDBOX,
    &SUMOPOD,
    &PLAYGROUND,
    &SUPPORT_FEATURE,
    &COMMUNITY,
    &HOSTING,
    &BUILD_RUNNER,
    &AUTH_ACCESS,
];

pub fn section_named(name: &str) -> Option<&'static SectionDef> {
    SECTIONS.into_iter().find(|s| s.name == name)
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{0}")]
    Invalid(String),
    #[error("secrets can't be saved: SETTINGS_ENCRYPTION_KEY isn't set")]
    NoKey,
    #[error(transparent)]
    Db(#[from] sqlx::Error),
}

/// What's saved for one section, before the environment fills the gaps.
#[derive(Debug, Clone)]
pub struct Saved {
    def: &'static SectionDef,
    values: BTreeMap<&'static str, String>,
}

impl Saved {
    /// Every field: the saved value, or else what `env` has for its variable.
    pub fn with_env(self, env: impl Fn(&str) -> Option<String>) -> Section {
        let mut values = BTreeMap::new();
        for field in self.def.fields {
            let value = self.values.get(field.name).cloned().or_else(|| field.from_env(&env));
            if let Some(value) = value {
                values.insert(field.name, value);
            }
        }
        Section { values }
    }
}

/// One section's values as the code uses them: saved, else from the environment.
#[derive(Debug, Clone, Default)]
pub struct Section {
    values: BTreeMap<&'static str, String>,
}

impl Section {
    pub fn from_pairs(pairs: impl IntoIterator<Item = (&'static str, impl Into<String>)>) -> Self {
        Self { values: pairs.into_iter().map(|(k, v)| (k, v.into())).collect() }
    }

    pub fn get(&self, field: &str) -> Option<String> {
        self.values.get(field).cloned()
    }

    /// A number field, when set to a whole number above zero.
    pub fn number(&self, field: &str) -> Option<u64> {
        self.values.get(field).and_then(|v| v.trim().parse().ok()).filter(|n| *n > 0)
    }
}

fn process_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// The settings key from the environment, read on use like the other admin settings.
pub fn settings_key() -> Option<[u8; 32]> {
    std::env::var("SETTINGS_ENCRYPTION_KEY").ok().and_then(|hex| parse_key(&hex))
}

/// What's saved for `def`. Without `key`, secrets are skipped (and the environment's used).
pub async fn load(db: impl sqlx::PgExecutor<'_>, key: Option<&[u8; 32]>, def: &'static SectionDef) -> Result<Saved, sqlx::Error> {
    let rows: Vec<(String, Option<String>, Option<Vec<u8>>)> =
        sqlx::query_as("SELECT field, value, value_encrypted FROM app_config WHERE section = $1").bind(def.name).fetch_all(db).await?;
    let mut values = BTreeMap::new();
    for (name, value, sealed) in rows {
        let Some(field) = def.fields.iter().find(|f| f.name == name) else { continue };
        let value = match (value, sealed, key) {
            (Some(value), _, _) => Some(value),
            (None, Some(sealed), Some(key)) => decrypt(key, &sealed).ok(),
            _ => None,
        };
        if let Some(value) = value {
            values.insert(field.name, value);
        }
    }
    Ok(Saved { def, values })
}

fn check(field: &Field, value: &str) -> Result<(), ConfigError> {
    let fail = |why: &str| Err(ConfigError::Invalid(format!("{}: {why}", field.name)));
    match field.kind {
        Kind::Number if !value.parse::<u64>().is_ok_and(|n| n > 0) => fail("use a whole number above 0"),
        Kind::Count if value.parse::<u32>().is_err() => fail("use a whole number, or 0 for none"),
        Kind::Choice(choices) if !choices.contains(&value) => fail(&format!("use one of {}", choices.join(", "))),
        Kind::Domain if !is_domain(value) => fail("use a domain name such as apps.example.com, without https:// or a path"),
        Kind::DomainList => {
            for part in value.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                if !is_domain(part) {
                    return fail("use comma-separated domain names such as nomi.build, partner.id, without https:// or a path");
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The longest domain name DNS allows, and the longest label in one.
const DOMAIN_MAX: usize = 253;
const LABEL_MAX: usize = 63;

/// A domain name of two or more labels, each `a-z 0-9 -` not starting or ending with `-`, and not
/// an IP address.
fn is_domain(value: &str) -> bool {
    let labels: Vec<&str> = value.split('.').collect();
    let label_ok = |l: &&str| {
        !l.is_empty() && l.len() <= LABEL_MAX && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    value.len() <= DOMAIN_MAX
        && labels.len() >= 2
        && labels.iter().all(label_ok)
        && !labels.last().is_some_and(|tld| tld.bytes().all(|b| b.is_ascii_digit()))
}

fn normalize_domain_list(value: &str) -> String {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for part in value.split(',') {
        let cleaned = part.trim().trim_start_matches('@').trim_end_matches('.').to_lowercase();
        if !cleaned.is_empty() && seen.insert(cleaned.clone()) {
            out.push(cleaned);
        }
    }
    out.join(",")
}

/// Parses a comma-separated domain list, defaulting to `[DEFAULT_AUTH_ALLOWED_DOMAINS]` when empty.
pub fn parse_domain_list(value: Option<&str>) -> Vec<String> {
    let normalized = value.map(normalize_domain_list).unwrap_or_default();
    if normalized.is_empty() {
        vec![DEFAULT_AUTH_ALLOWED_DOMAINS.to_string()]
    } else {
        normalized.split(',').map(str::to_string).collect()
    }
}

/// `value` as it's saved: a domain lowercased, without a trailing dot; anything else as given.
fn normalize(field: &Field, value: &str) -> String {
    match field.kind {
        Kind::Domain => value.trim_end_matches('.').to_lowercase(),
        Kind::DomainList => normalize_domain_list(value),
        _ => value.to_string(),
    }
}

/// Saves `changes` to `def`, all or nothing. An empty value removes the saved one (the
/// environment applies again), except for a secret, where empty keeps what's saved.
pub async fn save(pool: &PgPool, key: &[u8; 32], def: &'static SectionDef, changes: &BTreeMap<String, String>, user: Uuid) -> Result<(), ConfigError> {
    let mut checked = Vec::new();
    for (name, value) in changes {
        let field = def.fields.iter().find(|f| f.name == name).ok_or_else(|| ConfigError::Invalid(format!("{name} isn't part of {}", def.name)))?;
        let value = normalize(field, value.trim());
        if !value.is_empty() {
            check(field, &value)?;
        }
        checked.push((field, value));
    }
    let mut tx = pool.begin().await?;
    for (field, value) in checked {
        let value = value.as_str();
        match (value.is_empty(), field.kind) {
            (true, Kind::Secret) => {}
            (true, _) => {
                sqlx::query("DELETE FROM app_config WHERE section = $1 AND field = $2").bind(def.name).bind(field.name).execute(&mut *tx).await?;
            }
            (false, kind) => {
                let (plain, sealed) = if kind == Kind::Secret { (None, Some(encrypt(key, value))) } else { (Some(value.to_string()), None) };
                sqlx::query(
                    "INSERT INTO app_config (section, field, value, value_encrypted, updated_by) VALUES ($1, $2, $3, $4, $5) \
                     ON CONFLICT (section, field) DO UPDATE SET value = $3, value_encrypted = $4, updated_by = $5, updated_at = now()",
                )
                .bind(def.name)
                .bind(field.name)
                .bind(plain)
                .bind(sealed)
                .bind(user)
                .execute(&mut *tx)
                .await?;
            }
        }
    }
    tx.commit().await?;
    forget();
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Saved,
    Environment,
    None,
}

/// One field as the admin page shows it: never a secret's value.
#[derive(Debug, Serialize)]
pub struct FieldView {
    pub name: &'static str,
    pub env: Option<&'static str>,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<&'static str>,
    pub value: Option<String>,
    pub set: bool,
    pub source: Source,
}

pub async fn view(pool: &PgPool, key: Option<&[u8; 32]>, def: &'static SectionDef, env: impl Fn(&str) -> Option<String>) -> Result<Vec<FieldView>, sqlx::Error> {
    let saved = load(pool, key, def).await?;
    // A secret saved under a key this process can't read still counts as saved.
    let sealed: Vec<String> =
        sqlx::query_scalar("SELECT field FROM app_config WHERE section = $1 AND value_encrypted IS NOT NULL").bind(def.name).fetch_all(pool).await?;
    Ok(def
        .fields
        .iter()
        .map(|field| {
            let from_env = field.from_env(&env);
            let saved_value = saved.values.get(field.name);
            let source = if saved_value.is_some() || sealed.iter().any(|s| s == field.name) {
                Source::Saved
            } else if from_env.is_some() {
                Source::Environment
            } else {
                Source::None
            };
            let secret = field.kind == Kind::Secret;
            FieldView {
                name: field.name,
                env: field.env,
                kind: match field.kind {
                    Kind::Text => "text",
                    Kind::Number | Kind::Count => "number",
                    Kind::Secret => "secret",
                    Kind::Choice(_) => "choice",
                    Kind::Domain => "domain",
                    Kind::DomainList => "text",
                },
                choices: match field.kind {
                    Kind::Choice(choices) => choices.to_vec(),
                    _ => Vec::new(),
                },
                value: if secret { None } else { saved_value.cloned().or(from_env) },
                set: source != Source::None,
                source,
            }
        })
        .collect())
}

fn pool_slot() -> &'static RwLock<Option<PgPool>> {
    static POOL: OnceLock<RwLock<Option<PgPool>>> = OnceLock::new();
    POOL.get_or_init(|| RwLock::new(None))
}

#[derive(Default)]
struct Cache {
    read: HashMap<&'static str, (Instant, Section)>,
    /// How many times it was dropped: a read that began before the last time is out of date.
    dropped: u64,
}

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(Mutex::default)
}

/// Where `current` reads saved values from: the server and the worker call this once at start.
pub fn install(pool: PgPool) {
    *pool_slot().write().unwrap_or_else(|e| e.into_inner()) = Some(pool);
}

/// Drops what this process cached, so the next read sees the database. A read already on its way
/// isn't kept either: it may have found the values from before a change.
pub fn forget() {
    let mut cache = cache().lock().unwrap_or_else(|e| e.into_inner());
    cache.read.clear();
    cache.dropped += 1;
}

/// `def` as the code should use it now: saved values (when `install` was called), else the
/// process environment. Never fails: a database that can't be read means the values last read,
/// else the environment.
pub async fn current(def: &'static SectionDef) -> Section {
    current_through(installed(), def).await
}

/// `current` for code that has a pool of its own at hand, so it never leans on the installed one.
pub async fn current_in(pool: &PgPool, def: &'static SectionDef) -> Section {
    current_through(Some(pool.clone()), def).await
}

async fn current_through(pool: Option<PgPool>, def: &'static SectionDef) -> Section {
    let (last, dropped) = match last_read(def.name) {
        LastRead::Trusted(section) => return section,
        LastRead::MineToRefresh(section, dropped) => (Some(section), dropped),
        LastRead::Never(dropped) => (None, dropped),
    };
    let saved = match pool {
        Some(pool) => load(&pool, settings_key().as_ref(), def).await.ok(),
        None => None,
    };
    remember(def, saved, last, dropped)
}

/// `current` for code that already holds a connection: reading through the pool there waits for a
/// second one, and on a full pool nobody gets it.
pub async fn current_on(conn: &mut sqlx::PgConnection, def: &'static SectionDef) -> Result<Section, sqlx::Error> {
    let (last, dropped) = match last_read(def.name) {
        LastRead::Trusted(section) => return Ok(section),
        LastRead::MineToRefresh(section, dropped) => (Some(section), dropped),
        LastRead::Never(dropped) => (None, dropped),
    };
    let saved = match installed() {
        Some(_) => Some(load(conn, settings_key().as_ref(), def).await?),
        None => None,
    };
    Ok(remember(def, saved, last, dropped))
}

fn installed() -> Option<PgPool> {
    pool_slot().read().unwrap_or_else(|e| e.into_inner()).clone()
}

fn remember(def: &'static SectionDef, saved: Option<Saved>, last: Option<Section>, dropped: u64) -> Section {
    let section = match (saved, last) {
        (Some(saved), _) => saved.with_env(process_env),
        (None, Some(last)) => last,
        (None, None) => Saved { def, values: BTreeMap::new() }.with_env(process_env),
    };
    let mut cache = cache().lock().unwrap_or_else(|e| e.into_inner());
    if cache.dropped == dropped {
        cache.read.insert(def.name, (Instant::now(), section.clone()));
    }
    section
}

/// What the cache holds, and its `dropped` when the caller is to read the database.
enum LastRead {
    Trusted(Section),
    MineToRefresh(Section, u64),
    Never(u64),
}

fn last_read(name: &str) -> LastRead {
    let mut cache = cache().lock().unwrap_or_else(|e| e.into_inner());
    let dropped = cache.dropped;
    let Some((read_at, section)) = cache.read.get_mut(name) else { return LastRead::Never(dropped) };
    if read_at.elapsed() < Duration::from_secs(CACHE_SECONDS) {
        return LastRead::Trusted(section.clone());
    }
    *read_at = Instant::now();
    LastRead::MineToRefresh(section.clone(), dropped)
}

/// The project runs in the user's browser (WebContainer).
pub const RUNTIME_BROWSER: &str = "browser";
/// The project runs in a server-side sandbox.
pub const RUNTIME_SANDBOX: &str = "sandbox";

/// The percentage that means everyone.
const PERCENT_MAX: u8 = 100;
/// The share of users a percentage rollout is spread over.
const PERCENT_BUCKETS: u32 = 100;

/// Who gets a feature that is being rolled out (the sandbox runtime).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rollout {
    Off,
    Allowlist(Vec<Uuid>),
    Percent(u8),
    All,
}

impl Rollout {
    /// Parses a section's `rollout` (`All` when left at the default while the section's switch
    /// is on).
    pub fn from_section(section: &Section) -> Self {
        match section.get("rollout").as_deref() {
            Some("all") | None => Rollout::All,
            Some("allowlist") => Rollout::Allowlist(
                section.get("rollout_allowlist").unwrap_or_default().split(',').filter_map(|id| id.trim().parse().ok()).collect(),
            ),
            Some("percent") => Rollout::Percent(section.number("rollout_percent").map_or(0, |p| p.min(u64::from(PERCENT_MAX)) as u8)),
            _ => Rollout::Off,
        }
    }

    /// Whether `user_id` is in. A percentage uses the first bytes of the id, so a user stays in
    /// (or out) as the percentage is raised or lowered.
    pub fn includes(&self, user_id: Uuid) -> bool {
        match self {
            Rollout::Off => false,
            Rollout::All => true,
            Rollout::Allowlist(ids) => ids.contains(&user_id),
            Rollout::Percent(percent) => {
                let bytes = user_id.as_bytes();
                let bucket = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) % PERCENT_BUCKETS;
                bucket < u32::from(*percent)
            }
        }
    }
}

/// The members `section` (the `crew` section) has switched off for everyone.
pub fn agents_off(section: &Section) -> BTreeSet<String> {
    section.get(CREW_OFF).unwrap_or_default().split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect()
}

/// `agents_off` for what is saved now.
pub async fn agents_off_now() -> BTreeSet<String> {
    agents_off(&current(&CREW).await)
}

/// Whether the crew member `agent_type` is on for everyone (the default) as saved now.
pub async fn agent_on(agent_type: &str) -> bool {
    !agents_off_now().await.contains(agent_type)
}

/// `off` with `agent_type` switched on or off, as the `crew` section saves it.
pub fn with_agent(mut off: BTreeSet<String>, agent_type: &str, on: bool) -> String {
    if on {
        off.remove(agent_type);
    } else {
        off.insert(agent_type.to_string());
    }
    off.into_iter().collect::<Vec<_>>().join(",")
}

/// Switches the crew member `agent_type` on or off for everyone (Admin → Agents).
pub async fn set_agent_on(pool: &PgPool, agent_type: &str, on: bool, user: Uuid) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let saved: Option<String> =
        sqlx::query_scalar("SELECT value FROM app_config WHERE section = $1 AND field = $2 FOR UPDATE").bind(CREW.name).bind(CREW_OFF).fetch_optional(&mut *tx).await?.flatten();
    let off = saved.unwrap_or_default().split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect();
    let value = with_agent(off, agent_type, on);
    if value.is_empty() {
        sqlx::query("DELETE FROM app_config WHERE section = $1 AND field = $2").bind(CREW.name).bind(CREW_OFF).execute(&mut *tx).await?;
    } else {
        sqlx::query(
            "INSERT INTO app_config (section, field, value, updated_by) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (section, field) DO UPDATE SET value = $3, value_encrypted = NULL, updated_by = $4, updated_at = now()",
        )
        .bind(CREW.name)
        .bind(CREW_OFF)
        .bind(&value)
        .bind(user)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    forget();
    Ok(())
}

const SANDBOX_PROVIDERS: &[&str] = &["boat", "fly"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxProvider {
    Boat,
    Fly,
}

const DEFAULT_SANDBOX_PROVIDER: SandboxProvider = SandboxProvider::Boat;

impl SandboxProvider {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "boat" => Some(Self::Boat),
            "fly" => Some(Self::Fly),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Boat => "boat",
            Self::Fly => "fly",
        }
    }

    fn switch(self) -> &'static str {
        match self {
            Self::Boat => "boat_enabled",
            Self::Fly => "fly_enabled",
        }
    }

    fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Boat => &["api_key"],
            Self::Fly => &["fly_api_token"],
        }
    }
}

impl std::fmt::Display for SandboxProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

pub fn sandbox_provider(section: &Section) -> SandboxProvider {
    section.get("provider").as_deref().and_then(SandboxProvider::from_name).unwrap_or(DEFAULT_SANDBOX_PROVIDER)
}

pub fn sandbox_fields_missing(section: &Section) -> Vec<&'static str> {
    sandbox_provider(section).fields().iter().copied().filter(|field| section.get(field).is_none_or(|value| value.trim().is_empty())).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxSetup {
    Ready,
    Off,
    Missing { fields: Vec<&'static str> },
}

pub fn sandbox_setup(section: &Section) -> SandboxSetup {
    let provider = sandbox_provider(section);
    if section.get("enabled").as_deref() != Some("on") || section.get(provider.switch()).as_deref() == Some("off") {
        return SandboxSetup::Off;
    }
    let mut fields = sandbox_fields_missing(section);
    if provider == SandboxProvider::Fly
        && section.get("fly_egress_domains").is_none_or(|value| value.trim().is_empty())
    {
        fields.push("fly_egress_domains");
    }
    match fields {
        fields if fields.is_empty() => SandboxSetup::Ready,
        fields => SandboxSetup::Missing { fields },
    }
}

pub async fn build_first_is_on() -> bool {
    current(&AGENT_LOOP).await.get("build_order").as_deref() == Some("build_first")
}

pub async fn new_project_build_order(db: impl sqlx::PgExecutor<'_>, user_id: Uuid) -> Result<&'static str, sqlx::Error> {
    build_order_from(&current(&AGENT_LOOP).await, db, user_id).await
}

/// The build order `section` (the `agent_loop` section) gives `user_id`'s new projects.
pub async fn build_order_from(section: &Section, db: impl sqlx::PgExecutor<'_>, user_id: Uuid) -> Result<&'static str, sqlx::Error> {
    if section.get("build_order").as_deref() != Some("build_first") {
        return Ok("relay");
    }
    let included = match section.get("build_first_for").as_deref() {
        Some(group @ ("staff" | "playground" | "waitlist")) => {
            sqlx::query_scalar("SELECT nomi_in_launch_group($1, $2)").bind(user_id).bind(group).fetch_one(db).await?
        }
        _ => true,
    };
    Ok(if included { "build_first" } else { "relay" })
}

pub async fn new_project_runtime(user_id: Uuid) -> &'static str {
    runtime_for_section(&current(&SANDBOX).await, user_id)
}

fn runtime_for_section(section: &Section, user_id: Uuid) -> &'static str {
    if sandbox_setup(section) == SandboxSetup::Ready && Rollout::from_section(section).includes(user_id) {
        RUNTIME_SANDBOX
    } else {
        RUNTIME_BROWSER
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HostingProvider {
    #[default]
    Shipyard,
    Cloudflare,
    Fly,
    CloudRun,
}

impl HostingProvider {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "shipyard" => Some(Self::Shipyard),
            "cloudflare" => Some(Self::Cloudflare),
            "fly" => Some(Self::Fly),
            "cloud_run" => Some(Self::CloudRun),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Shipyard => "shipyard",
            Self::Cloudflare => "cloudflare",
            Self::Fly => "fly",
            Self::CloudRun => "cloud_run",
        }
    }
}

pub fn hosting_provider(section: &Section) -> HostingProvider {
    section
        .get("provider")
        .as_deref()
        .and_then(HostingProvider::from_name)
        .unwrap_or_default()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildRunnerKind {
    Boat,
    Fly,
    Shipyard,
    CloudBuild,
}

impl BuildRunnerKind {
    pub const ALL: [Self; 4] = [Self::Boat, Self::Fly, Self::Shipyard, Self::CloudBuild];

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "boat" => Some(Self::Boat),
            "fly" => Some(Self::Fly),
            "shipyard" => Some(Self::Shipyard),
            "cloud_build" => Some(Self::CloudBuild),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Boat => "boat",
            Self::Fly => "fly",
            Self::Shipyard => "shipyard",
            Self::CloudBuild => "cloud_build",
        }
    }

    pub fn switch(self) -> &'static str {
        match self {
            Self::Boat => "boat_enabled",
            Self::Fly => "fly_enabled",
            Self::Shipyard => "shipyard_enabled",
            Self::CloudBuild => "cloud_build_enabled",
        }
    }

    /// Whether it builds without anyone having switched it on.
    fn on_by_default(self) -> bool {
        self != Self::CloudBuild
    }
}

impl std::fmt::Display for BuildRunnerKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// Ordered chain of enabled build runners: `primary` first (default `Boat`), followed by the
/// remaining runners in `[Boat, Fly, Shipyard, CloudBuild]` fallback order, skipping any runner
/// explicitly switched `"off"`. Cloud Build takes part once it's primary or switched `"on"`.
pub fn build_runner_order(section: &Section) -> Vec<BuildRunnerKind> {
    let primary = section
        .get("primary")
        .as_deref()
        .and_then(BuildRunnerKind::from_name)
        .unwrap_or(BuildRunnerKind::Boat);

    let mut candidates = vec![primary];
    for kind in BuildRunnerKind::ALL {
        if !candidates.contains(&kind) {
            candidates.push(kind);
        }
    }
    candidates
        .into_iter()
        .filter(|kind| match section.get(kind.switch()).as_deref() {
            Some("off") => false,
            Some("on") => true,
            _ => *kind == primary || kind.on_by_default(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_field_has_a_unique_name_and_variable() {
        let mut envs: Vec<&str> = SECTIONS.iter().flat_map(|s| s.fields.iter().filter_map(|f| f.env)).collect();
        let count = envs.len();
        envs.sort();
        envs.dedup();
        assert_eq!(envs.len(), count);
        for section in SECTIONS {
            assert_eq!(section_named(section.name).map(|s| s.name), Some(section.name));
        }
    }

    #[test]
    fn the_apps_base_domain_comes_only_from_what_is_saved() {
        let saved = Saved { def: &DOMAINS, values: BTreeMap::new() };
        let section = saved.with_env(|_| Some("from-env.example.com".to_string()));
        assert_eq!(section.get("apps_base_domain"), None);
    }

    #[test]
    fn a_domain_is_saved_lowercased_and_must_be_a_bare_domain_name() {
        let field = &DOMAINS.fields[0];
        assert_eq!(normalize(field, "Nomi.App."), "nomi.app");
        for good in ["nomi.app", "apps.nomi.dev", "a-b.example.co.uk"] {
            assert!(check(field, good).is_ok(), "{good}");
        }
        for bad in ["nomi", "https://nomi.app", "nomi.app/x", "-nomi.app", "nomi..app", "*.nomi.app", "10.0.0.1", "no mi.app"] {
            assert!(check(field, bad).is_err(), "{bad}");
        }
    }

    fn crew(off: Option<&str>) -> Section {
        Saved { def: &CREW, values: off.map(|v| ("off", v.to_string())).into_iter().collect() }.with_env(|_| None)
    }

    #[test]
    fn every_member_is_on_until_an_admin_switches_it_off() {
        assert!(agents_off(&crew(None)).is_empty(), "nothing saved: everyone is on");
        let off = agents_off(&crew(Some("design, money,,")));
        assert_eq!(off.iter().map(String::as_str).collect::<Vec<_>>(), ["design", "money"]);
    }

    #[test]
    fn switching_a_member_keeps_the_others_as_they_were() {
        let off = agents_off(&crew(Some("money")));
        assert_eq!(with_agent(off.clone(), "design", false), "design,money");
        assert_eq!(with_agent(off.clone(), "money", true), "", "nobody off: nothing is saved");
        assert_eq!(with_agent(off, "money", false), "money", "switching off twice changes nothing");
    }

    #[test]
    fn the_crew_switches_are_not_a_form_in_configuration() {
        assert!(section_named(CREW.name).is_none());
        assert!(section_named("design").is_none(), "Sora has no configuration of her own");
    }

    #[test]
    fn sandbox_rollout_defaults_to_all_when_unset_and_respects_explicit_off() {
        let unset = Saved { def: &SANDBOX, values: BTreeMap::new() }.with_env(|_| None);
        assert_eq!(Rollout::from_section(&unset), Rollout::All);

        let off = Saved {
            def: &SANDBOX,
            values: BTreeMap::from([("rollout", "off".to_string())]),
        }
        .with_env(|_| None);
        assert_eq!(Rollout::from_section(&off), Rollout::Off);
    }

    fn sandbox_section(pairs: &[(&'static str, &'static str)]) -> Section {
        Section::from_pairs(pairs.iter().copied())
    }

    #[test]
    fn every_sandbox_provider_names_its_own_switch_and_fields() {
        for name in SANDBOX_PROVIDERS {
            let provider = SandboxProvider::from_name(name).expect("a listed provider has a variant");
            assert_eq!(provider.name(), *name);
            assert!(SANDBOX.fields.iter().any(|field| field.name == provider.switch()), "{provider} has no switch in SANDBOX");
            assert!(!provider.fields().is_empty(), "{provider} lists no fields");
            for required in provider.fields() {
                assert!(SANDBOX.fields.iter().any(|field| field.name == *required), "{provider} needs {required}, which is not a field of SANDBOX");
            }
        }
    }

    #[test]
    fn new_project_runtime_uses_the_active_providers_fields() {
        let user = Uuid::new_v4();
        let boat = sandbox_section(&[("enabled", "on"), ("provider", "boat"), ("api_key", "boat-key")]);
        assert_eq!(runtime_for_section(&boat, user), RUNTIME_SANDBOX);
        let boat_default = sandbox_section(&[("enabled", "on"), ("api_key", "boat-key")]);
        assert_eq!(runtime_for_section(&boat_default, user), RUNTIME_SANDBOX, "boat is the provider when none is chosen");
        let boat_no_key = sandbox_section(&[("enabled", "on"), ("provider", "boat")]);
        assert_eq!(runtime_for_section(&boat_no_key, user), RUNTIME_BROWSER);

        let fly = sandbox_section(&[
            ("enabled", "on"),
            ("provider", "fly"),
            ("fly_api_token", "fm2_tok"),
            ("fly_egress_domains", "registry.npmjs.org"),
        ]);
        assert_eq!(runtime_for_section(&fly, user), RUNTIME_SANDBOX);
        let fly_no_token = sandbox_section(&[("enabled", "on"), ("provider", "fly")]);
        assert_eq!(runtime_for_section(&fly_no_token, user), RUNTIME_BROWSER);
    }

    #[test]
    fn nirvana_is_gone_and_a_saved_choice_of_it_reads_as_the_default() {
        assert!(!SANDBOX_PROVIDERS.contains(&"nirvana"));
        assert!(!BUILD_RUNNER_KINDS.contains(&"nirvana"));
        assert!(SANDBOX.fields.iter().chain(BUILD_RUNNER.fields).all(|field| !field.name.contains("nirvana")));
        let saved = sandbox_section(&[("enabled", "on"), ("provider", "nirvana"), ("api_key", "boat-key")]);
        assert_eq!(sandbox_provider(&saved), SandboxProvider::Boat);
        assert_eq!(build_runner_order(&Section::from_pairs([("primary", "nirvana")]))[0], BuildRunnerKind::Boat);
    }

    #[test]
    fn a_provider_switched_off_is_off_not_missing_its_fields() {
        let boat_off = sandbox_section(&[("enabled", "on"), ("provider", "boat"), ("boat_enabled", "off")]);
        assert_eq!(sandbox_setup(&boat_off), SandboxSetup::Off);

        let kill_switch = sandbox_section(&[("enabled", "off"), ("provider", "fly"), ("fly_api_token", "fm2_tok"), ("fly_egress_domains", "registry.npmjs.org")]);
        assert_eq!(sandbox_setup(&kill_switch), SandboxSetup::Off);

        let fly_off = sandbox_section(&[("enabled", "on"), ("provider", "fly"), ("fly_enabled", "off")]);
        assert_eq!(sandbox_setup(&fly_off), SandboxSetup::Off);

        let fly_missing = sandbox_section(&[("enabled", "on"), ("provider", "fly")]);
        assert_eq!(
            sandbox_setup(&fly_missing),
            SandboxSetup::Missing { fields: vec!["fly_api_token", "fly_egress_domains"] }
        );
    }

    #[test]
    fn fly_sprites_requires_an_admin_configured_egress_allowlist() {
        let no_allowlist = sandbox_section(&[("enabled", "on"), ("provider", "fly"), ("fly_api_token", "fm2_tok")]);
        assert_eq!(
            sandbox_setup(&no_allowlist),
            SandboxSetup::Missing { fields: vec!["fly_egress_domains"] }
        );

        let allowlisted = sandbox_section(&[
            ("enabled", "on"),
            ("provider", "fly"),
            ("fly_api_token", "fm2_tok"),
            ("fly_egress_domains", "registry.npmjs.org,github.com"),
        ]);
        assert_eq!(sandbox_setup(&allowlisted), SandboxSetup::Ready);
    }

    #[test]
    fn the_rollout_keeps_a_ready_sandbox_from_a_new_project() {
        let user = Uuid::new_v4();
        let rollout_off = sandbox_section(&[("enabled", "on"), ("provider", "boat"), ("api_key", "boat-key"), ("rollout", "off")]);
        assert_eq!(runtime_for_section(&rollout_off, user), RUNTIME_BROWSER);
    }

    #[test]
    fn build_runner_registry_fields_are_secret_scoped_and_saved() {
        let section = section_named("build_runner").expect("build runner config is registered");
        let host = section.fields.iter().find(|field| field.name == "shipyard_registry_url").unwrap();
        let key = section.fields.iter().find(|field| field.name == "shipyard_registry_key").unwrap();
        let repo = section.fields.iter().find(|field| field.name == "shipyard_registry_repository").unwrap();
        assert_eq!(host.env, Some("SHIPYARD_REGISTRY_URL"));
        assert_eq!(key.env, Some("SHIPYARD_REGISTRY_KEY"));
        assert_eq!(key.kind, Kind::Secret);
        assert_eq!(repo.env, None);
    }

    #[test]
    fn hosting_and_build_runner_sections_order_primary_and_fallbacks() {
        let default_hosting = Section::default();
        assert_eq!(hosting_provider(&default_hosting), HostingProvider::Shipyard);
        let cf_hosting = Section::from_pairs([("provider", "cloudflare")]);
        assert_eq!(hosting_provider(&cf_hosting), HostingProvider::Cloudflare);
        assert_eq!(hosting_provider(&cf_hosting).name(), "cloudflare");
        let fly_hosting = Section::from_pairs([("provider", "fly")]);
        assert_eq!(hosting_provider(&fly_hosting), HostingProvider::Fly);
        assert_eq!(hosting_provider(&fly_hosting).name(), "fly");
        assert_eq!(HostingProvider::Shipyard.name(), "shipyard");
        let cloud_run = Section::from_pairs([("provider", "cloud_run")]);
        assert_eq!(hosting_provider(&cloud_run), HostingProvider::CloudRun);
        assert_eq!(HostingProvider::CloudRun.name(), "cloud_run");
        let key = HOSTING.fields.iter().find(|f| f.name == "gcp_service_account_key").expect("Google's key is set in Admin");
        assert_eq!(key.kind, Kind::Secret);
        assert_eq!(HostingProvider::from_name("unknown"), None);

        let default_runners = Section::default();
        assert_eq!(
            build_runner_order(&default_runners),
            vec![
                BuildRunnerKind::Boat,
                BuildRunnerKind::Fly,
                BuildRunnerKind::Shipyard,
            ]
        );

        let shipyard_primary = Section::from_pairs([
            ("primary", "shipyard"),
            ("boat_enabled", "off"),
        ]);
        assert_eq!(
            build_runner_order(&shipyard_primary),
            vec![
                BuildRunnerKind::Shipyard,
                BuildRunnerKind::Fly,
            ]
        );
        assert_eq!(BuildRunnerKind::Fly.to_string(), "fly");
        assert_eq!(BuildRunnerKind::Shipyard.to_string(), "shipyard");
        assert_eq!(BuildRunnerKind::from_name("unknown"), None);

        for name in BUILD_RUNNER_KINDS {
            let kind = BuildRunnerKind::from_name(name).unwrap();
            assert!(BUILD_RUNNER.fields.iter().any(|f| f.name == kind.switch()));
        }
    }

    #[test]
    fn cloud_build_builds_once_chosen_and_falls_back_to_the_others() {
        use BuildRunnerKind::{Boat, CloudBuild, Fly, Shipyard};
        let order = |saved: &[(&'static str, &str)]| build_runner_order(&Section::from_pairs(saved.iter().copied()));
        assert_eq!(order(&[("primary", "cloud_build")]), [CloudBuild, Boat, Fly, Shipyard]);
        assert_eq!(order(&[("cloud_build_enabled", "on")]), [Boat, Fly, Shipyard, CloudBuild]);
        assert_eq!(order(&[("primary", "cloud_build"), ("cloud_build_enabled", "off")]), [Boat, Fly, Shipyard]);
    }

    #[test]
    fn auth_access_section_exists_with_expected_fields_and_env_fallbacks() {
        let section = section_named("auth_access").expect("auth_access must be registered in SECTIONS");
        assert_eq!(DEFAULT_AUTH_ALLOWED_DOMAINS, "nomi.build");
        let reg = section.fields.iter().find(|f| f.name == "disable_registration").expect("disable_registration field");
        assert_eq!(reg.env, Some("AUTH_DISABLE_REGISTRATION"));
        assert_eq!(reg.kind, Kind::Choice(&["off", "on"]));
        let login = section.fields.iter().find(|f| f.name == "disable_login").expect("disable_login field");
        assert_eq!(login.env, Some("AUTH_DISABLE_LOGIN"));
        assert_eq!(login.kind, Kind::Choice(&["off", "on"]));
        let domains = section.fields.iter().find(|f| f.name == "allowed_domains").expect("allowed_domains field");
        assert_eq!(domains.env, Some("AUTH_ALLOWED_DOMAINS"));
        assert_eq!(domains.kind, Kind::DomainList);
    }

    #[test]
    fn sumopod_development_connections_are_admin_managed_secrets() {
        let section = section_named("sumopod").expect("Sumopod must be configurable in Admin");
        let pooler = section
            .fields
            .iter()
            .find(|field| field.name == "dev_transaction_pooler_url")
            .expect("transaction pooler URL field");
        assert_eq!(pooler.env, Some("SUMOPOD_DEV_TRANSACTION_POOLER_URL"));
        assert_eq!(pooler.kind, Kind::Secret);

        let direct = section
            .fields
            .iter()
            .find(|field| field.name == "dev_direct_url")
            .expect("direct connection URL field");
        assert_eq!(direct.env, Some("SUMOPOD_DEV_DIRECT_URL"));
        assert_eq!(direct.kind, Kind::Secret);
    }

    #[test]
    fn domain_list_normalizes_validates_and_defaults_to_nomi_build() {
        let field = AUTH_ACCESS.fields.iter().find(|f| f.name == "allowed_domains").expect("allowed_domains field");
        assert_eq!(normalize(field, " @Nomi.Build, partner.id., nomi.build , "), "nomi.build,partner.id");
        for good in ["nomi.build", "nomi.build,partner.id", "apps.example.co.uk"] {
            assert!(check(field, good).is_ok(), "{good}");
        }
        for bad in ["https://nomi.build", "nomi", "-nomi.build", "*.nomi.build", "nomi.build/x", "10.0.0.1", "nomi.build partner.id"] {
            assert!(check(field, bad).is_err(), "{bad}");
        }
        assert_eq!(parse_domain_list(None), vec!["nomi.build"]);
        assert_eq!(parse_domain_list(Some("")), vec!["nomi.build"]);
        assert_eq!(parse_domain_list(Some(" , , ")), vec!["nomi.build"]);
        assert_eq!(parse_domain_list(Some(" @Nomi.Build, partner.id. ")), vec!["nomi.build", "partner.id"]);
    }
}

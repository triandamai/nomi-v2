//! What the server and the worker take from Admin → Configuration at start. Most settings are
//! read on use (attachments, Google, email, the agent loop); file storage is set up once, so a
//! change to it applies the next time Nomi starts.

use nomi_settings::config;
use serde_json::json;

/// S3 as saved in Admin → Configuration, field by field over the environment's `S3_*` and
/// `AWS_*`; `None` keeps files on disk.
pub async fn storage() -> Option<nomi_storage::S3Config> {
    let storage = config::current(&config::STORAGE).await;
    nomi_storage::build_from(|field| storage.get(field)).await
}

/// The domain every published app is addressed under (Admin → Configuration → Domains), with no
/// environment fallback; `None` leaves the address to Shipyard's own apps domain.
pub async fn apps_base_domain() -> Option<String> {
    config::current(&config::DOMAINS).await.get("apps_base_domain")
}

/// Pool-isolated read of `DOMAINS.apps_base_domain` (safe across parallel `sqlx::test` pools).
pub async fn apps_base_domain_for(pool: &sqlx::PgPool) -> Option<String> {
    match config::load(pool, None, &config::DOMAINS).await {
        Ok(saved) => saved.with_env(|k| std::env::var(k).ok()).get("apps_base_domain"),
        Err(_) => apps_base_domain().await,
    }
}

pub fn auth_access_from_section(section: &config::Section) -> nomi_auth::access::AuthAccessPolicy {
    let disable_registration = section.get("disable_registration").as_deref() == Some("on");
    let disable_login = section.get("disable_login").as_deref() == Some("on");
    let allowed_domains = config::parse_domain_list(section.get("allowed_domains").as_deref());
    nomi_auth::access::AuthAccessPolicy::new(disable_registration, disable_login, allowed_domains)
}

/// Pool-isolated read of `AUTH_ACCESS` merged with process env vars (no shared cache so toggles
/// take effect immediately across replicas and parallel `sqlx::test` pools stay isolated).
pub async fn auth_access_for(pool: &sqlx::PgPool) -> nomi_auth::access::AuthAccessPolicy {
    match config::load(pool, None, &config::AUTH_ACCESS).await {
        Ok(saved) => auth_access_from_section(&saved.with_env(|k| std::env::var(k).ok())),
        Err(error) => {
            tracing::warn!(error = %error, "failed to load auth_access config; falling back to environment");
            let mut pairs = Vec::new();
            if let Ok(v) = std::env::var("AUTH_DISABLE_REGISTRATION") {
                pairs.push(("disable_registration", v));
            }
            if let Ok(v) = std::env::var("AUTH_DISABLE_LOGIN") {
                pairs.push(("disable_login", v));
            }
            if let Ok(v) = std::env::var("AUTH_ALLOWED_DOMAINS") {
                pairs.push(("allowed_domains", v));
            }
            auth_access_from_section(&config::Section::from_pairs(pairs))
        }
    }
}

/// Xendit payment gateway configuration as saved in Admin → Configuration or environment.
pub async fn xendit_config() -> Option<nomi_payment::xendit::XenditConfig> {
    let xendit = config::current(&config::XENDIT).await;
    let secret_key = xendit.get("secret_key")?;
    Some(nomi_payment::xendit::XenditConfig {
        api_key: secret_key,
        webhook_token: xendit.get("webhook_token"),
        base_url: xendit.get("base_url"),
    })
}

/// DOKU Checkout as saved in Admin → Configuration or the environment; `None` until both the
/// client id and the secret key are set.
pub async fn doku_config() -> Option<nomi_payment::doku::DokuConfig> {
    let doku = config::current(&config::DOKU).await;
    Some(nomi_payment::doku::DokuConfig {
        client_id: doku.get("client_id")?,
        secret_key: doku.get("secret_key")?,
        base_url: doku.get("base_url"),
        notification_path: doku.get("notification_path"),
    })
}

/// The provider chosen in Admin → Configuration → Payment, if one is.
pub async fn chosen_payment_provider() -> Option<nomi_payment::PaymentProviderKind> {
    config::current(&config::PAYMENT).await.get("provider").and_then(|name| nomi_payment::PaymentProviderKind::from_name(&name))
}

/// Paid plans' settings as saved in Admin → Configuration → Billing, with the defaults filled in.
pub async fn billing_config() -> nomi_usage::billing::BillingConfig {
    nomi_usage::billing::config().await
}

/// boat.dev's API when `api_base` isn't set.
const DEFAULT_API_BASE: &str = "https://boat.dev/api/v1";
/// How long a sandbox may sit idle before it is stopped, in seconds.
pub(crate) const DEFAULT_IDLE_STOP_SECS: u64 = 600;
/// How long the provider lets a sandbox run before stopping it by itself, in seconds, when the
/// admin sets none: two hours, the most boat.dev allows on its free trial. A running sandbox
/// has it pushed out again, so a longer one only bounds leaks more loosely.
pub const DEFAULT_AUTO_STOP_SECS: u64 = 2 * 60 * 60;
/// The shortest auto-stop accepted; a smaller saved value is raised to it, so the extension
/// margin stays many liveness passes long.
pub const MIN_AUTO_STOP_SECS: u64 = 60 * 60;
/// Sandbox starts allowed per minute, under boat.dev's own limit of 12.
const DEFAULT_STARTS_PER_MINUTE: u32 = 10;
/// Sandbox starts allowed per hour, under boat.dev's own limit of 60.
const DEFAULT_STARTS_PER_HOUR: u32 = 50;
pub const DEFAULT_LANES: u32 = 32;
const DEFAULT_WARM_MIN: u32 = 3;
/// Sandbox minutes a user may use per month.
const DEFAULT_MONTHLY_MINUTES_PER_USER: u32 = 600;

pub use config::Rollout;

/// What the orphan sweep does with a provider sandbox no project owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReaperMode {
    /// Only log what would be deleted.
    #[default]
    DryRun,
    /// Delete it.
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SandboxBackend {
    #[default]
    Boat,
    Nirvana { vm_id: String, image: String },
    Fly { image: Option<String> },
}

impl SandboxBackend {
    pub fn name(&self) -> &'static str {
        match self {
            SandboxBackend::Boat => "boat",
            SandboxBackend::Nirvana { .. } => "nirvana",
            SandboxBackend::Fly { .. } => "fly",
        }
    }
}

/// The sandbox runtime as saved in Admin -> Configuration -> Sandbox.
#[derive(Clone)]
pub struct SandboxConfig {
    pub backend: SandboxBackend,
    pub api_base: String,
    pub api_key: String,
    /// Admin's restricted HTTPS destinations for Fly Sprites; absent only while the worker is
    /// winding down existing sandboxes because Fly is not ready to create or resume.
    pub network_policy: Option<nomi_sandbox::NetworkPolicy>,
    pub size: nomi_sandbox::Size,
    pub idle_stop_secs: u64,
    /// The provider-side auto-stop asked on every create, resume and extension, in seconds.
    pub auto_stop_secs: u64,
    pub rollout: Rollout,
    pub starts_per_minute: u32,
    pub starts_per_hour: u32,
    pub monthly_minutes_per_user: u32,
    pub reaper_mode: ReaperMode,
    pub lanes: u32,
    pub warm_min: u32,
}

// The key never reaches a log.
impl std::fmt::Debug for SandboxConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SandboxConfig").field("backend", &self.backend).field("api_base", &self.api_base).field("api_key", &"<redacted>").field("size", &self.size).field("rollout", &self.rollout).finish_non_exhaustive()
    }
}

pub async fn new_people_a_day() -> Option<i64> {
    sandbox_config().await.map(|sandboxes| i64::from(sandboxes.starts_per_hour))
}

/// The sandbox settings, or `None` (use WebContainer) unless the switch is on, the active
/// provider is enabled, and its key is set.
pub async fn sandbox_config() -> Option<SandboxConfig> {
    let section = config::current(&config::SANDBOX).await;
    let mut cfg = sandbox_from_section(&section)?;
    reach_development_server(&mut cfg, &config::current(&config::SUMOPOD).await);
    reach_relay_server(&mut cfg, &config::current(&config::RELAY).await);
    Some(cfg)
}

/// Parses a Relay base URL into a Fly egress allowlist rule for public HTTPS hosts.
pub fn relay_egress_rule(raw_url: &str) -> Option<serde_json::Value> {
    let url = reqwest::Url::parse(raw_url.trim()).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty()
        || !host.contains('.')
        || host.parse::<std::net::IpAddr>().is_ok()
        || host == "localhost"
        || [".localhost", ".internal", ".local", ".lan", ".home.arpa"].iter().any(|suffix| host.ends_with(suffix))
    {
        return None;
    }
    Some(json!({ "domain": host, "port": url.port().unwrap_or(443) }))
}

/// Adds a Relay HTTPS host to an existing egress allowlist without creating one when absent.
pub fn allow_egress_url(cfg: &mut SandboxConfig, raw_url: &str) {
    let Some(policy) = cfg.network_policy.as_mut() else { return };
    let Some(rule) = relay_egress_rule(raw_url) else { return };
    if !policy.rules.contains(&rule) {
        policy.rules.push(rule);
    }
}

fn reach_relay_server(cfg: &mut SandboxConfig, relay: &config::Section) {
    if let Some(url) = relay.get("shared_dev_url") {
        allow_egress_url(cfg, &url);
    }
    if let Ok(url) = std::env::var(nomi_relay_client::ENV_CONTROL_URL) {
        allow_egress_url(cfg, &url);
    }
}

/// Lets workspaces with an allowlist reach the shared development server, on its database ports
/// only. A domain rule covers web traffic, so this takes the provider's address rules.
fn reach_development_server(cfg: &mut SandboxConfig, shared: &config::Section) {
    let Some(policy) = cfg.network_policy.as_mut() else { return };
    for field in ["dev_transaction_pooler_url", "dev_direct_url"] {
        let Some(url) = shared.get(field).and_then(|raw| crate::app_database::checked(&raw)) else { continue };
        let Some(host) = url.host_str() else { continue };
        let rule = json!({ "address": host.to_lowercase(), "protocol": "tcp", "port": url.port().unwrap_or(5432) });
        if !policy.rules.contains(&rule) {
            policy.rules.push(rule);
        }
    }
}

/// The settings in `section` whatever its switches say, to test them before they are turned on, or
/// the fields still empty.
pub fn sandbox_to_test(section: &config::Section, shared: &config::Section) -> Result<SandboxConfig, Vec<&'static str>> {
    let mut missing = config::sandbox_fields_missing(section);
    if config::sandbox_provider(section) == config::SandboxProvider::Fly && section.get("fly_egress_domains").is_none_or(|domains| domains.trim().is_empty()) {
        missing.push("fly_egress_domains");
    }
    let mut cfg = parse_sandbox(section).filter(|_| missing.is_empty()).ok_or(missing)?;
    reach_development_server(&mut cfg, shared);
    Ok(cfg)
}

/// The provider the settings name, signed in with their key.
pub fn build_sandbox_provider(cfg: &SandboxConfig, http_client: &reqwest::Client) -> std::sync::Arc<dyn nomi_sandbox::SandboxProvider> {
    match &cfg.backend {
        SandboxBackend::Boat => std::sync::Arc::new(nomi_sandbox::BoatProvider::new(nomi_sandbox::BoatConfig { base_url: cfg.api_base.clone(), api_key: cfg.api_key.clone() }, http_client.clone())),
        SandboxBackend::Nirvana { vm_id, image } => std::sync::Arc::new(nomi_sandbox::NirvanaProvider::new(
            nomi_sandbox::NirvanaConfig { base_url: cfg.api_base.clone(), api_key: cfg.api_key.clone(), sandbox_vm_id: vm_id.clone(), image: image.clone() },
            http_client.clone(),
        )),
        SandboxBackend::Fly { image } => std::sync::Arc::new(nomi_sandbox::FlySpritesProvider::new(
            nomi_sandbox::FlySpritesConfig {
                base_url: cfg.api_base.clone(),
                api_token: cfg.api_key.clone(),
                image: image.clone(),
            },
            http_client.clone(),
        )),
    }
}

fn sandbox_from_section(section: &config::Section) -> Option<SandboxConfig> {
    if config::sandbox_setup(section) != config::SandboxSetup::Ready {
        return None;
    }
    parse_sandbox(section)
}

/// The sandbox settings whatever the switch says, or `None` when no key is saved. The worker
/// uses it to keep winding sandboxes down after the switch is turned off: with the switch off
/// it may only stop and delete, never create or resume.
pub async fn sandbox_credentials() -> Option<SandboxConfig> {
    parse_sandbox(&config::current(&config::SANDBOX).await)
}

fn parse_backend(section: &config::Section) -> Option<(SandboxBackend, String, String)> {
    if !config::sandbox_fields_missing(section).is_empty() {
        return None;
    }
    match config::sandbox_provider(section) {
        config::SandboxProvider::Nirvana => {
            let backend = SandboxBackend::Nirvana {
                vm_id: section.get("nirvana_vm_id")?,
                image: section.get("nirvana_image").filter(|i| !i.trim().is_empty()).unwrap_or_else(|| nomi_sandbox::nirvana::DEFAULT_IMAGE.to_string()),
            };
            let base = section.get("nirvana_api_base").unwrap_or_else(|| nomi_sandbox::nirvana::DEFAULT_API_BASE.to_string());
            Some((backend, base, section.get("nirvana_api_key")?))
        }
        config::SandboxProvider::Fly => {
            let image = section
                .get("fly_image")
                .map(|i| i.trim().to_string())
                .filter(|i| !i.is_empty());
            let base = section
                .get("fly_api_base")
                .map(|b| b.trim().to_string())
                .filter(|b| !b.is_empty())
                .unwrap_or_else(|| nomi_sandbox::fly_sprites::DEFAULT_API_BASE.to_string());
            Some((SandboxBackend::Fly { image }, base, section.get("fly_api_token")?))
        }
        config::SandboxProvider::Boat => Some((SandboxBackend::Boat, section.get("api_base").unwrap_or_else(|| DEFAULT_API_BASE.to_string()), section.get("api_key")?)),
    }
}

fn parse_sandbox(section: &config::Section) -> Option<SandboxConfig> {
    let (backend, api_base, api_key) = parse_backend(section)?;
    let network_policy = match &backend {
        SandboxBackend::Fly { .. } => section
            .get("fly_egress_domains")
            .filter(|domains| !domains.trim().is_empty())
            .map(|domains| nomi_sandbox::NetworkPolicy {
                rules: config::parse_domain_list(Some(&domains))
                    .into_iter()
                    .map(|domain| json!({ "domain": domain, "port": 443 }))
                    .collect(),
            }),
        _ => None,
    };
    let size = match section.get("size").as_deref() {
        Some("default") => nomi_sandbox::Size::Default,
        Some("large") => nomi_sandbox::Size::Large,
        _ => nomi_sandbox::Size::Small,
    };
    let rollout = Rollout::from_section(section);
    let count = |field: &str, default: u32| section.number(field).map_or(default, |n| u32::try_from(n).unwrap_or(u32::MAX));
    Some(SandboxConfig {
        backend,
        api_base,
        api_key,
        network_policy,
        size,
        idle_stop_secs: section.number("idle_stop_secs").unwrap_or(DEFAULT_IDLE_STOP_SECS),
        auto_stop_secs: section.number("auto_stop_secs").unwrap_or(DEFAULT_AUTO_STOP_SECS).max(MIN_AUTO_STOP_SECS),
        rollout,
        starts_per_minute: count("starts_per_minute", DEFAULT_STARTS_PER_MINUTE),
        starts_per_hour: count("starts_per_hour", DEFAULT_STARTS_PER_HOUR),
        monthly_minutes_per_user: count("monthly_minutes_per_user", DEFAULT_MONTHLY_MINUTES_PER_USER),
        reaper_mode: if section.get("reaper_mode").as_deref() == Some("delete") { ReaperMode::Delete } else { ReaperMode::DryRun },
        lanes: count("lanes", DEFAULT_LANES),
        // Zero is a choice here: keep none waiting.
        warm_min: section.get("warm_min").and_then(|n| n.trim().parse().ok()).unwrap_or(DEFAULT_WARM_MIN),
    })
}

/// Whether `user_id` can use org-level Support keys according to Admin → Configuration → Support
/// feature (`mode`: `off` | `whitelist` | `on`, `whitelist`: comma-separated user UUIDs).
pub fn support_feature_enabled_for_section(section: &config::Section, user_id: uuid::Uuid) -> bool {
    match section.get("mode").as_deref() {
        Some("on") => true,
        Some("whitelist") => section
            .get("whitelist")
            .unwrap_or_default()
            .split(',')
            .filter_map(|id| id.trim().parse::<uuid::Uuid>().ok())
            .any(|id| id == user_id),
        _ => false,
    }
}

pub async fn support_feature_enabled_for(user_id: uuid::Uuid) -> bool {
    let section = config::current(&config::SUPPORT_FEATURE).await;
    support_feature_enabled_for_section(&section, user_id)
}

pub async fn support_feature_enabled_for_pool(pool: &sqlx::PgPool, settings_key: &[u8; 32], user_id: uuid::Uuid) -> bool {
    match config::load(pool, Some(settings_key), &config::SUPPORT_FEATURE).await {
        Ok(saved) => {
            let section = saved.with_env(|key| std::env::var(key).ok());
            support_feature_enabled_for_section(&section, user_id)
        }
        Err(_) => support_feature_enabled_for(user_id).await,
    }
}

pub async fn community_url() -> Option<String> {
    let url = config::current(&config::COMMUNITY).await.get("discord_url")?.trim().to_string();
    url.starts_with("https://").then_some(url)
}

pub const DEFAULT_BUILD_TIMEOUT_SECS: u64 = 300;

/// Active app hosting provider chosen in Admin → Configuration → Hosting (`shipyard` by default).
pub async fn hosting_provider() -> config::HostingProvider {
    let section = config::current(&config::HOSTING).await;
    config::hosting_provider(&section)
}

pub fn cloudflare_from_section(
    section: &config::Section,
    require_active_provider: bool,
) -> Option<nomi_cloudflare::CloudflareAppsConfig> {
    if require_active_provider && config::hosting_provider(section) != config::HostingProvider::Cloudflare {
        return None;
    }
    let account_id = section.get("cf_account_id")?.trim().to_string();
    let api_token = section.get("cf_api_token")?.trim().to_string();
    if account_id.is_empty() || api_token.is_empty() {
        return None;
    }
    let dispatch_namespace = section
        .get("cf_dispatch_namespace")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| nomi_cloudflare::DEFAULT_DISPATCH_NAMESPACE.to_string());
    let mut cfg = nomi_cloudflare::CloudflareAppsConfig::new(account_id, api_token, dispatch_namespace);
    if let Some(base) = section.get("cf_api_base").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        cfg = cfg.with_api_base(base);
    }
    cfg.kv_namespace_id = section.get("cf_kv_namespace_id").map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    cfg.zone_id = section.get("cf_zone_id").map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    Some(cfg)
}

/// Cloudflare Workers for Platforms configuration when `hosting.provider == "cloudflare"` and
/// credentials are set.
pub async fn cloudflare_hosting_config() -> Option<nomi_cloudflare::CloudflareAppsConfig> {
    let section = config::current(&config::HOSTING).await;
    cloudflare_from_section(&section, true)
}

/// Cloudflare credentials whenever saved (even if future publishes are switched back to Shipyard),
/// used to manage/delete/rollback apps already deployed on Cloudflare.
pub async fn cloudflare_credentials() -> Option<nomi_cloudflare::CloudflareAppsConfig> {
    let section = config::current(&config::HOSTING).await;
    cloudflare_from_section(&section, false)
}

pub fn fly_from_section(
    section: &config::Section,
    require_active_provider: bool,
) -> Option<nomi_fly::FlyAppsConfig> {
    if require_active_provider && config::hosting_provider(section) != config::HostingProvider::Fly {
        return None;
    }
    let api_token = section.get("fly_api_token")?.trim().to_string();
    let org_slug = section.get("fly_org_slug")?.trim().to_string();
    if api_token.is_empty() || org_slug.is_empty() {
        return None;
    }
    let mut cfg = nomi_fly::FlyAppsConfig::new(api_token, org_slug);
    if let Some(region) = section.get("fly_region") {
        cfg = cfg.with_region(region);
    }
    if let Some(prefix) = section.get("fly_app_prefix") {
        cfg = cfg.with_app_prefix(prefix);
    }
    if let Some(image) = section.get("fly_runtime_image") {
        cfg = cfg.with_runtime_image(image);
    }
    if let Some(mem) = section.number("fly_memory_mb") {
        cfg = cfg.with_memory_mb(mem);
    }
    if let Some(base) = section.get("fly_api_base").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        cfg = cfg.with_api_base(base);
    }
    Some(cfg)
}

pub async fn fly_hosting_config() -> Option<nomi_fly::FlyAppsConfig> {
    let section = config::current(&config::HOSTING).await;
    fly_from_section(&section, true)
}

pub async fn fly_credentials() -> Option<nomi_fly::FlyAppsConfig> {
    let section = config::current(&config::HOSTING).await;
    fly_from_section(&section, false)
}

/// Cloud Run as Admin → Configuration → Hosting has it, whichever hosting new apps get: an app
/// already there is still managed there. `None` until its key and image repository are set.
pub fn cloud_run_from_section(section: &config::Section) -> Option<nomi_cloudrun::CloudRunConfig> {
    let text = |field: &str| section.get(field).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    let key = nomi_cloudrun::ServiceAccountKey::parse(&text("gcp_service_account_key")?).ok()?;
    let region = text("gcp_region").unwrap_or_else(|| nomi_cloudrun::DEFAULT_REGION.to_string());
    let mut cfg = nomi_cloudrun::CloudRunConfig::new(key, &region, &text("gcp_image_repository")?);
    if let Some(memory) = section.number("gcp_memory_mb").filter(|mb| *mb >= nomi_cloudrun::DEFAULT_MEMORY_MB) {
        cfg.memory_mb = memory;
    }
    if let Some(most) = section.number("gcp_max_instances").filter(|n| *n >= 1) {
        cfg.max_instances = most;
    }
    if let Some(image) = text("gcp_runtime_image") {
        cfg.runtime_image = image;
    }
    if let Some(base) = text("gcp_api_base") {
        cfg = cfg.with_api_base(base);
    }
    Some(cfg)
}

pub async fn cloud_run_for(pool: &sqlx::PgPool, settings_key: Option<&[u8; 32]>) -> Option<nomi_cloudrun::CloudRunConfig> {
    match config::load(pool, settings_key, &config::HOSTING).await {
        Ok(saved) => cloud_run_from_section(&saved.with_env(|k| std::env::var(k).ok())),
        Err(_) => None,
    }
}

/// How much publishing to Cloud Run an operator allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct CloudRunLimits {
    pub max_apps: i64,
    /// By one project, in any 24 hours.
    pub publishes_per_day: i64,
}

/// Google gives a project 100 service accounts and each app takes one; the rest are the operator's.
const DEFAULT_MAX_APPS: u64 = 90;
const DEFAULT_PUBLISHES_PER_DAY: u64 = 50;

pub fn cloud_run_limits_from_section(section: &config::Section) -> CloudRunLimits {
    let limit = |field: &str, default: u64| section.number(field).filter(|n| *n >= 1).unwrap_or(default).try_into().unwrap_or(i64::MAX);
    CloudRunLimits { max_apps: limit("gcp_max_apps", DEFAULT_MAX_APPS), publishes_per_day: limit("gcp_publishes_per_day", DEFAULT_PUBLISHES_PER_DAY) }
}

pub async fn cloud_run_limits_for(pool: &sqlx::PgPool, settings_key: Option<&[u8; 32]>) -> CloudRunLimits {
    match config::load(pool, settings_key, &config::HOSTING).await {
        Ok(saved) => cloud_run_limits_from_section(&saved.with_env(|_| None)),
        Err(_) => CloudRunLimits { max_apps: DEFAULT_MAX_APPS as i64, publishes_per_day: DEFAULT_PUBLISHES_PER_DAY as i64 },
    }
}

#[derive(Debug, Clone)]
pub struct BuildRunnerSettings {
    pub order: Vec<config::BuildRunnerKind>,
    pub timeout_secs: u64,
    pub shipyard_builder_url: Option<String>,
    pub shipyard_builder_key: Option<String>,
    pub shipyard_registry_url: Option<String>,
    pub shipyard_registry_key: Option<String>,
    pub shipyard_registry_repository: Option<String>,
}

pub fn build_runner_from_section(section: &config::Section) -> BuildRunnerSettings {
    BuildRunnerSettings {
        order: config::build_runner_order(section),
        timeout_secs: section.number("timeout_secs").unwrap_or(DEFAULT_BUILD_TIMEOUT_SECS),
        shipyard_builder_url: section.get("shipyard_builder_url").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
        shipyard_builder_key: section.get("shipyard_builder_key").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
        shipyard_registry_url: section.get("shipyard_registry_url").map(|s| s.trim().trim_end_matches('/').to_string()).filter(|s| !s.is_empty()),
        shipyard_registry_key: section.get("shipyard_registry_key").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
        shipyard_registry_repository: section.get("shipyard_registry_repository").map(|s| s.trim().trim_matches('/').to_string()).filter(|s| !s.is_empty()),
    }
}

pub async fn build_runner_settings() -> BuildRunnerSettings {
    let section = config::current(&config::BUILD_RUNNER).await;
    build_runner_from_section(&section)
}

pub fn boat_credentials_from_sandbox(section: &config::Section) -> Option<(String, String, nomi_sandbox::Size)> {
    let key = section.get("api_key")?.trim().to_string();
    if key.is_empty() {
        return None;
    }
    let base = section.get("api_base").unwrap_or_else(|| DEFAULT_API_BASE.to_string());
    let size = match section.get("size").as_deref() {
        Some("default") => nomi_sandbox::Size::Default,
        Some("large") => nomi_sandbox::Size::Large,
        _ => nomi_sandbox::Size::Small,
    };
    Some((base, key, size))
}

pub async fn boat_runner_credentials() -> Option<(String, String, nomi_sandbox::Size)> {
    let section = config::current(&config::SANDBOX).await;
    boat_credentials_from_sandbox(&section)
}

pub fn nirvana_credentials_from_sandbox(section: &config::Section) -> Option<(String, String, String, String)> {
    let key = section.get("nirvana_api_key")?.trim().to_string();
    let vm_id = section.get("nirvana_vm_id")?.trim().to_string();
    if key.is_empty() || vm_id.is_empty() {
        return None;
    }
    let base = section
        .get("nirvana_api_base")
        .unwrap_or_else(|| nomi_sandbox::nirvana::DEFAULT_API_BASE.to_string());
    let image = section
        .get("nirvana_image")
        .filter(|i| !i.trim().is_empty())
        .unwrap_or_else(|| nomi_sandbox::nirvana::DEFAULT_IMAGE.to_string());
    Some((base, key, vm_id, image))
}

pub fn fly_credentials_from_sandbox(
    section: &config::Section,
) -> Option<(String, String, Option<String>, nomi_sandbox::Size)> {
    let token = section.get("fly_api_token")?.trim().to_string();
    if token.is_empty() {
        return None;
    }
    let base = section
        .get("fly_api_base")
        .map(|b| b.trim().to_string())
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| nomi_sandbox::fly_sprites::DEFAULT_API_BASE.to_string());
    let image = section
        .get("fly_image")
        .map(|i| i.trim().to_string())
        .filter(|i| !i.is_empty());
    let size = match section.get("size").as_deref() {
        Some("default") => nomi_sandbox::Size::Default,
        Some("large") => nomi_sandbox::Size::Large,
        _ => nomi_sandbox::Size::Small,
    };
    Some((base, token, image, size))
}

pub async fn fly_runner_credentials() -> Option<(String, String, Option<String>, nomi_sandbox::Size)> {
    let section = config::current(&config::SANDBOX).await;
    fly_credentials_from_sandbox(&section)
}

pub async fn hosting_provider_for(
    pool: &sqlx::PgPool,
    settings_key: Option<&[u8; 32]>,
) -> config::HostingProvider {
    match config::load(pool, settings_key, &config::HOSTING).await {
        Ok(saved) => config::hosting_provider(&saved.with_env(|k| std::env::var(k).ok())),
        Err(_) => hosting_provider().await,
    }
}

pub async fn cloudflare_hosting_for(
    pool: &sqlx::PgPool,
    settings_key: Option<&[u8; 32]>,
) -> Option<nomi_cloudflare::CloudflareAppsConfig> {
    let key_fallback = config::settings_key();
    let key = settings_key.or(key_fallback.as_ref());
    match config::load(pool, key, &config::HOSTING).await {
        Ok(saved) => cloudflare_from_section(&saved.with_env(|k| std::env::var(k).ok()), true),
        Err(_) => cloudflare_hosting_config().await,
    }
}

pub async fn cloudflare_credentials_for(
    pool: &sqlx::PgPool,
    settings_key: Option<&[u8; 32]>,
) -> Option<nomi_cloudflare::CloudflareAppsConfig> {
    let key_fallback = config::settings_key();
    let key = settings_key.or(key_fallback.as_ref());
    match config::load(pool, key, &config::HOSTING).await {
        Ok(saved) => cloudflare_from_section(&saved.with_env(|k| std::env::var(k).ok()), false),
        Err(_) => cloudflare_credentials().await,
    }
}

pub async fn fly_hosting_for(
    pool: &sqlx::PgPool,
    settings_key: Option<&[u8; 32]>,
) -> Option<nomi_fly::FlyAppsConfig> {
    let key_fallback = config::settings_key();
    let key = settings_key.or(key_fallback.as_ref());
    match config::load(pool, key, &config::HOSTING).await {
        Ok(saved) => fly_from_section(&saved.with_env(|k| std::env::var(k).ok()), true),
        Err(_) => fly_hosting_config().await,
    }
}

pub async fn fly_credentials_for(
    pool: &sqlx::PgPool,
    settings_key: Option<&[u8; 32]>,
) -> Option<nomi_fly::FlyAppsConfig> {
    let key_fallback = config::settings_key();
    let key = settings_key.or(key_fallback.as_ref());
    match config::load(pool, key, &config::HOSTING).await {
        Ok(saved) => fly_from_section(&saved.with_env(|k| std::env::var(k).ok()), false),
        Err(_) => fly_credentials().await,
    }
}

pub async fn build_runner_settings_for(
    pool: &sqlx::PgPool,
    settings_key: Option<&[u8; 32]>,
) -> BuildRunnerSettings {
    let key_fallback = config::settings_key();
    let key = settings_key.or(key_fallback.as_ref());
    match config::load(pool, key, &config::BUILD_RUNNER).await {
        Ok(saved) => build_runner_from_section(&saved.with_env(|k| std::env::var(k).ok())),
        Err(_) => build_runner_settings().await,
    }
}

pub async fn boat_runner_credentials_for(
    pool: Option<&sqlx::PgPool>,
    settings_key: Option<&[u8; 32]>,
) -> Option<(String, String, nomi_sandbox::Size)> {
    if let Some(pool) = pool {
        let key_fallback = config::settings_key();
        let key = settings_key.or(key_fallback.as_ref());
        if let Ok(saved) = config::load(pool, key, &config::SANDBOX).await {
            return boat_credentials_from_sandbox(&saved.with_env(|k| std::env::var(k).ok()));
        }
    }
    boat_runner_credentials().await
}

pub async fn nirvana_runner_credentials_for(
    pool: Option<&sqlx::PgPool>,
    settings_key: Option<&[u8; 32]>,
) -> Option<(String, String, String, String)> {
    if let Some(pool) = pool {
        let key_fallback = config::settings_key();
        let key = settings_key.or(key_fallback.as_ref());
        if let Ok(saved) = config::load(pool, key, &config::SANDBOX).await {
            return nirvana_credentials_from_sandbox(&saved.with_env(|k| std::env::var(k).ok()));
        }
    }
    nirvana_runner_credentials().await
}

pub async fn nirvana_runner_credentials() -> Option<(String, String, String, String)> {
    let section = config::current(&config::SANDBOX).await;
    nirvana_credentials_from_sandbox(&section)
}

pub async fn fly_runner_credentials_for(
    pool: Option<&sqlx::PgPool>,
    settings_key: Option<&[u8; 32]>,
) -> Option<(String, String, Option<String>, nomi_sandbox::Size)> {
    if let Some(pool) = pool {
        let key_fallback = config::settings_key();
        let key = settings_key.or(key_fallback.as_ref());
        if let Ok(saved) = config::load(pool, key, &config::SANDBOX).await {
            return fly_credentials_from_sandbox(&saved.with_env(|k| std::env::var(k).ok()));
        }
    }
    fly_runner_credentials().await
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn support_feature_respects_off_whitelist_and_on() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        assert!(!support_feature_enabled_for_section(&config::Section::from_pairs([("", ""); 0]), a));
        assert!(!support_feature_enabled_for_section(&config::Section::from_pairs([("mode", "off")]), a));
        assert!(support_feature_enabled_for_section(&config::Section::from_pairs([("mode", "on")]), a));
        let wl = config::Section::from_pairs([("mode", "whitelist"), ("whitelist", &a.to_string())]);
        assert!(support_feature_enabled_for_section(&wl, a));
        assert!(!support_feature_enabled_for_section(&wl, b));
    }

    #[test]
    fn rollout_includes_matches_allowlist_and_percent() {
        let a = Uuid::from_bytes([0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let b = Uuid::from_bytes([0, 0, 0, 80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(!Rollout::Off.includes(a));
        assert!(Rollout::All.includes(b));
        assert!(Rollout::Allowlist(vec![a]).includes(a));
        assert!(!Rollout::Allowlist(vec![a]).includes(b));
        assert!(Rollout::Percent(10).includes(a));
        assert!(!Rollout::Percent(10).includes(b));
        assert!(!Rollout::Percent(0).includes(a));
        assert!(Rollout::Percent(100).includes(b));
    }

    #[test]
    fn sandbox_respects_per_provider_enabled_switch() {
        let boat_off = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "boat"),
            ("boat_enabled", "off"),
            ("api_key", "boat-key"),
        ]);
        assert!(sandbox_from_section(&boat_off).is_none());

        let boat_on = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "boat"),
            ("boat_enabled", "on"),
            ("api_key", "boat-key"),
        ]);
        assert_eq!(sandbox_from_section(&boat_on).unwrap().backend, SandboxBackend::Boat);

        let nirvana_off = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "nirvana"),
            ("nirvana_enabled", "off"),
            ("nirvana_api_key", "nirvana-key"),
            ("nirvana_vm_id", "vm-1"),
        ]);
        assert!(sandbox_from_section(&nirvana_off).is_none());

        let nirvana_on_while_boat_off = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "nirvana"),
            ("boat_enabled", "off"),
            ("nirvana_enabled", "on"),
            ("nirvana_api_key", "nirvana-key"),
            ("nirvana_vm_id", "vm-1"),
        ]);
        let cfg = sandbox_from_section(&nirvana_on_while_boat_off).unwrap();
        assert_eq!(cfg.backend.name(), "nirvana");
        assert_eq!(cfg.api_key, "nirvana-key");

        let fly_off = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "fly"),
            ("fly_enabled", "off"),
            ("fly_api_token", "fm2_tok"),
        ]);
        assert!(sandbox_from_section(&fly_off).is_none());

        let fly_on = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "fly"),
            ("fly_enabled", "on"),
            ("fly_api_token", "fm2_tok"),
            ("fly_egress_domains", "registry.npmjs.org,github.com"),
            ("fly_image", "ubuntu:24.04"),
        ]);
        let fly_cfg = sandbox_from_section(&fly_on).unwrap();
        assert_eq!(fly_cfg.backend.name(), "fly");
        assert_eq!(fly_cfg.api_key, "fm2_tok");
        assert_eq!(fly_cfg.api_base, nomi_sandbox::fly_sprites::DEFAULT_API_BASE);
        assert_eq!(
            fly_cfg.network_policy,
            Some(nomi_sandbox::NetworkPolicy {
                rules: vec![
                    json!({ "domain": "registry.npmjs.org", "port": 443 }),
                    json!({ "domain": "github.com", "port": 443 }),
                ],
            })
        );
    }

    #[test]
    fn a_fly_workspace_may_reach_the_shared_development_server_and_nothing_more_of_it() {
        let fly = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "fly"),
            ("fly_enabled", "on"),
            ("fly_api_token", "fm2_tok"),
            ("fly_egress_domains", "registry.npmjs.org"),
        ]);
        let shared = config::Section::from_pairs([
            ("dev_transaction_pooler_url", "postgres://admin:pw@db.sumopod.test:6543/shared"),
            ("dev_direct_url", "postgres://admin:pw@db.sumopod.test/shared"),
        ]);
        let npm = json!({ "domain": "registry.npmjs.org", "port": 443 });
        let mut cfg = sandbox_from_section(&fly).unwrap();
        reach_development_server(&mut cfg, &shared);
        assert_eq!(
            cfg.network_policy.unwrap().rules,
            [
                npm.clone(),
                json!({ "address": "db.sumopod.test", "protocol": "tcp", "port": 6543 }),
                json!({ "address": "db.sumopod.test", "protocol": "tcp", "port": 5432 }),
            ]
        );

        let mut without = sandbox_from_section(&fly).unwrap();
        reach_development_server(&mut without, &config::Section::default());
        assert_eq!(without.network_policy.unwrap().rules, [npm]);
        let mut closed = parse_sandbox(&config::Section::from_pairs([("enabled", "on"), ("provider", "fly"), ("fly_api_token", "t")])).unwrap();
        reach_development_server(&mut closed, &shared);
        assert!(closed.network_policy.is_none(), "it never stands in for the allowlist an operator has to save");
    }

    #[test]
    fn a_fly_workspace_may_reach_the_relay_server_over_https() {
        let fly = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "fly"),
            ("fly_enabled", "on"),
            ("fly_api_token", "fm2_tok"),
            ("fly_egress_domains", "registry.npmjs.org"),
        ]);
        let npm = json!({ "domain": "registry.npmjs.org", "port": 443 });
        let mut cfg = sandbox_from_section(&fly).unwrap();
        allow_egress_url(&mut cfg, "https://nomi-dev-relay.nomi.app/p/demo/");
        allow_egress_url(&mut cfg, "https://NOMI-DEV-RELAY.NOMI.APP");
        allow_egress_url(&mut cfg, "http://nomi-dev-relay.nomi.app");
        allow_egress_url(&mut cfg, "https://localhost:8443");
        allow_egress_url(&mut cfg, "https://127.0.0.1");
        allow_egress_url(&mut cfg, "https://relay.internal");
        allow_egress_url(&mut cfg, "https://relay.local");
        allow_egress_url(&mut cfg, "https://10.0.0.5");
        assert_eq!(
            cfg.network_policy.unwrap().rules,
            [
                npm,
                json!({ "domain": "nomi-dev-relay.nomi.app", "port": 443 }),
            ]
        );

        let mut closed = parse_sandbox(&config::Section::from_pairs([("enabled", "on"), ("provider", "fly"), ("fly_api_token", "t")])).unwrap();
        allow_egress_url(&mut closed, "https://nomi-dev-relay.nomi.app");
        assert!(closed.network_policy.is_none(), "it never stands in for the allowlist an operator has to save");

        assert_eq!(relay_egress_rule("https://relay.example.com:8443/path"), Some(json!({ "domain": "relay.example.com", "port": 8443 })));
        assert_eq!(relay_egress_rule("https://relay.lan"), None);
        assert_eq!(relay_egress_rule("https://relay.home.arpa"), None);
        assert_eq!(relay_egress_rule("https://sub.localhost"), None);
        assert_eq!(relay_egress_rule("https://singlelabel"), None);
    }

    #[test]
    fn fly_credentials_remain_available_to_stop_workspaces_without_an_egress_policy() {
        let fly_without_policy = config::Section::from_pairs([
            ("enabled", "on"),
            ("provider", "fly"),
            ("fly_api_token", "fm2_tok"),
        ]);

        assert!(sandbox_from_section(&fly_without_policy).is_none());
        let credentials = parse_sandbox(&fly_without_policy).expect("the worker can still stop Fly Sprites");
        assert_eq!(credentials.api_key, "fm2_tok");
        assert!(credentials.network_policy.is_none());
    }

    #[test]
    fn cloudflare_and_build_runner_parse_sections_cleanly() {
        let cf_off = config::Section::from_pairs([
            ("provider", "shipyard"),
            ("cf_account_id", "acc-1"),
            ("cf_api_token", "tok-1"),
        ]);
        assert!(cloudflare_from_section(&cf_off, true).is_none());
        assert!(cloudflare_from_section(&cf_off, false).is_some());

        let cf_on = config::Section::from_pairs([
            ("provider", "cloudflare"),
            ("cf_account_id", "acc-1"),
            ("cf_api_token", "tok-1"),
            ("cf_kv_namespace_id", "kv-1"),
            ("cf_zone_id", "zone-1"),
        ]);
        let parsed = cloudflare_from_section(&cf_on, true).unwrap();
        assert_eq!(parsed.account_id, "acc-1");
        assert_eq!(parsed.dispatch_namespace, "nomi-apps-prod");
        assert_eq!(parsed.kv_namespace_id.as_deref(), Some("kv-1"));
        assert_eq!(parsed.zone_id.as_deref(), Some("zone-1"));

        let fly_off = config::Section::from_pairs([
            ("provider", "shipyard"),
            ("fly_api_token", "fm2_tok"),
            ("fly_org_slug", "personal"),
        ]);
        assert!(fly_from_section(&fly_off, true).is_none());
        assert!(fly_from_section(&fly_off, false).is_some());

        let fly_on = config::Section::from_pairs([
            ("provider", "fly"),
            ("fly_api_token", "fm2_tok"),
            ("fly_org_slug", "acme"),
            ("fly_region", "nrt"),
            ("fly_app_prefix", "nomi-prod"),
            ("fly_memory_mb", "512"),
        ]);
        let fly_parsed = fly_from_section(&fly_on, true).unwrap();
        assert_eq!(fly_parsed.org_slug, "acme");
        assert_eq!(fly_parsed.region, "nrt");
        assert_eq!(fly_parsed.app_prefix, "nomi-prod");
        assert_eq!(fly_parsed.memory_mb, 512);

        let br = build_runner_from_section(&config::Section::from_pairs([
            ("primary", "shipyard"),
            ("boat_enabled", "off"),
            ("timeout_secs", "420"),
            ("shipyard_builder_url", "https://builder.shipyard.test"),
        ]));
        assert_eq!(
            br.order,
            vec![
                config::BuildRunnerKind::Shipyard,
                config::BuildRunnerKind::Nirvana,
                config::BuildRunnerKind::Fly,
            ]
        );
        assert_eq!(br.timeout_secs, 420);
        assert_eq!(br.shipyard_builder_url.as_deref(), Some("https://builder.shipyard.test"));

        let sb = config::Section::from_pairs([
            ("api_key", "boat-k"),
            ("nirvana_api_key", "nirv-k"),
            ("nirvana_vm_id", "vm-9"),
            ("fly_api_token", "fm2_sb"),
        ]);
        assert!(boat_credentials_from_sandbox(&sb).is_some());
        assert!(nirvana_credentials_from_sandbox(&sb).is_some());
        assert!(fly_credentials_from_sandbox(&sb).is_some());
    }
}

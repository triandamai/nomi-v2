//! What the server and the worker take from Admin → Configuration at start. Most settings are
//! read on use (attachments, Google, email, the agent loop); file storage is set up once, so a
//! change to it applies the next time Nomi starts.

use nomi_settings::config;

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
}

impl SandboxBackend {
    pub fn name(&self) -> &'static str {
        match self {
            SandboxBackend::Boat => "boat",
            SandboxBackend::Nirvana { .. } => "nirvana",
        }
    }
}

/// The sandbox runtime as saved in Admin -> Configuration -> Sandbox.
#[derive(Clone)]
pub struct SandboxConfig {
    pub backend: SandboxBackend,
    pub api_base: String,
    pub api_key: String,
    pub size: nomi_sandbox::Size,
    pub idle_stop_secs: u64,
    /// The provider-side auto-stop asked on every create, resume and extension, in seconds.
    pub auto_stop_secs: u64,
    pub rollout: Rollout,
    pub starts_per_minute: u32,
    pub starts_per_hour: u32,
    pub monthly_minutes_per_user: u32,
    pub reaper_mode: ReaperMode,
}

// The key never reaches a log.
impl std::fmt::Debug for SandboxConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SandboxConfig").field("backend", &self.backend).field("api_base", &self.api_base).field("api_key", &"<redacted>").field("size", &self.size).field("rollout", &self.rollout).finish_non_exhaustive()
    }
}

/// The sandbox settings, or `None` (use WebContainer) unless the switch is on, the active
/// provider is enabled, and its key is set.
pub async fn sandbox_config() -> Option<SandboxConfig> {
    let section = config::current(&config::SANDBOX).await;
    sandbox_from_section(&section)
}

fn sandbox_from_section(section: &config::Section) -> Option<SandboxConfig> {
    if section.get("enabled").as_deref() != Some("on") {
        return None;
    }
    let provider_flag = if section.get("provider").as_deref() == Some("nirvana") { "nirvana_enabled" } else { "boat_enabled" };
    if section.get(provider_flag).as_deref() == Some("off") {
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
    if section.get("provider").as_deref() == Some("nirvana") {
        let backend = SandboxBackend::Nirvana {
            vm_id: section.get("nirvana_vm_id").filter(|id| !id.trim().is_empty())?,
            image: section.get("nirvana_image").filter(|i| !i.trim().is_empty()).unwrap_or_else(|| nomi_sandbox::nirvana::DEFAULT_IMAGE.to_string()),
        };
        let base = section.get("nirvana_api_base").unwrap_or_else(|| nomi_sandbox::nirvana::DEFAULT_API_BASE.to_string());
        return Some((backend, base, section.get("nirvana_api_key")?));
    }
    Some((SandboxBackend::Boat, section.get("api_base").unwrap_or_else(|| DEFAULT_API_BASE.to_string()), section.get("api_key")?))
}

fn parse_sandbox(section: &config::Section) -> Option<SandboxConfig> {
    let (backend, api_base, api_key) = parse_backend(section)?;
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
        size,
        idle_stop_secs: section.number("idle_stop_secs").unwrap_or(DEFAULT_IDLE_STOP_SECS),
        auto_stop_secs: section.number("auto_stop_secs").unwrap_or(DEFAULT_AUTO_STOP_SECS).max(MIN_AUTO_STOP_SECS),
        rollout,
        starts_per_minute: count("starts_per_minute", DEFAULT_STARTS_PER_MINUTE),
        starts_per_hour: count("starts_per_hour", DEFAULT_STARTS_PER_HOUR),
        monthly_minutes_per_user: count("monthly_minutes_per_user", DEFAULT_MONTHLY_MINUTES_PER_USER),
        reaper_mode: if section.get("reaper_mode").as_deref() == Some("delete") { ReaperMode::Delete } else { ReaperMode::DryRun },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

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
    }
}

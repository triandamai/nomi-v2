//! Which browser origins may call a project's backend. Dev answers Nomi's previews and the
//! builder's own machine; production answers anyone, since row-level security is what protects
//! the data (as with every anon key) and Relay has no per-project origins yet.

use relay_core::Env;

const LOCAL_HOSTS: [&str; 2] = ["localhost", "127.0.0.1"];

fn host_of(origin: &str) -> Option<&str> {
    let rest = origin.strip_prefix("https://").or_else(|| origin.strip_prefix("http://"))?;
    rest.split(['/', ':']).next().filter(|h| !h.is_empty())
}

fn matches_origin(host: &str, entry: &str) -> bool {
    let normalized = entry.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return false;
    }
    if normalized.starts_with("http://") || normalized.starts_with("https://") {
        return host_of(&normalized).is_some_and(|entry_host| host == entry_host);
    }
    let suffix = match normalized.rsplit_once(':') {
        Some((before, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => before,
        _ => normalized.as_str(),
    };
    !suffix.is_empty() && host.ends_with(suffix)
}

/// `preview_origins` are host suffixes like `.preview.nomi.app` or `-preview.nomi.app`, or full origins.
pub fn allowed(env: Env, origin: &str, preview_origins: &[String]) -> bool {
    match env {
        Env::Production => true,
        Env::Dev => {
            let Some(host) = host_of(origin).map(str::to_ascii_lowercase) else { return false };
            LOCAL_HOSTS.contains(&host.as_str())
                || host.ends_with(".localhost")
                || preview_origins.iter().any(|entry| matches_origin(&host, entry))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use relay_core::Env;

    const PREVIEWS: &[&str] = &[".preview.nomi.test"];

    fn previews() -> Vec<String> {
        PREVIEWS.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn dev_answers_nomis_previews_and_localhost_only() {
        assert!(allowed(Env::Dev, "https://abc.preview.nomi.test", &previews()));
        assert!(allowed(Env::Dev, "http://localhost:5173", &previews()));
        assert!(allowed(Env::Dev, "http://127.0.0.1:4173", &previews()));
        assert!(!allowed(Env::Dev, "https://evil.test", &previews()));
        assert!(!allowed(Env::Dev, "https://preview.nomi.test.evil.test", &previews()));
        assert!(!allowed(Env::Dev, "https://localhost.evil.test", &previews()));
    }

    #[test]
    fn production_answers_any_origin() {
        assert!(allowed(Env::Production, "https://bakery.example", &previews()));
    }

    #[test]
    fn dev_allows_fly_preview_suffixes_sprite_hosts_and_wildcard_localhost() {
        let origins = vec![
            "-preview.nomi.build".to_string(),
            "-preview-staging.nomi.build".to_string(),
            ".sprites.app".to_string(),
            "-preview.nomi.test:8443".to_string(),
            "https://app.example.com".to_string(),
        ];
        assert!(allowed(Env::Dev, "https://11111111222233334444555555555555-preview.nomi.build", &origins));
        assert!(allowed(Env::Dev, "https://11111111222233334444555555555555-preview-staging.nomi.build", &origins));
        assert!(allowed(Env::Dev, "https://nomi-abc.sprites.app", &origins));
        assert!(allowed(Env::Dev, "http://11111111222233334444555555555555.localhost:5173", &[]));
        assert!(allowed(Env::Dev, "https://11111111222233334444555555555555-PREVIEW.NOMI.BUILD", &origins));
        assert!(allowed(Env::Dev, "https://11111111222233334444555555555555-preview.nomi.test", &origins));
        assert!(allowed(Env::Dev, "https://app.example.com", &origins));
        assert!(!allowed(Env::Dev, "https://evil.app.example.com", &origins));
        assert!(!allowed(Env::Dev, "https://localhost.evil.test", &origins));
        assert!(!allowed(Env::Dev, "https://abc-preview.nomi.build.evil.test", &origins));
    }
}

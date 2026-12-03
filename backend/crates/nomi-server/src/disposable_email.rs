//! Blocks sign-ups from disposable/throwaway email providers (YOPmail, Mailinator, Guerrilla Mail,
//! etc.) to prevent free-tier abuse. Enabled by default so production is protected automatically;
//! set `AUTH_BLOCK_DISPOSABLE_EMAILS=off` in staging or local development to allow test inboxes.

/// Known disposable/throwaway email domains (lowercase). Subdomains are matched too.
const DISPOSABLE_DOMAINS: &[&str] = &[
    // YOPmail and its official alternate domains
    "yopmail.com",
    "yopmail.fr",
    "yopmail.net",
    "cool.fr.nf",
    "jetable.fr.nf",
    "courriel.fr.nf",
    "moncourrier.fr.nf",
    "monemail.fr.nf",
    "monmail.fr.nf",
    "nospam.ze.tc",
    "mega.zik.dj",
    "speed.1s.fr",
    // Major disposable email services
    "mailinator.com",
    "guerrillamail.com",
    "guerrillamail.net",
    "guerrillamail.org",
    "guerrillamail.de",
    "guerrillamail.biz",
    "guerrillamailblock.com",
    "sharklasers.com",
    "grr.la",
    "pokemail.net",
    "spam4.me",
    "10minutemail.com",
    "10minutemail.net",
    "tempmail.com",
    "temp-mail.org",
    "temp-mail.io",
    "tmpmail.org",
    "tmpmail.net",
    "trashmail.com",
    "trashmail.me",
    "trashmail.net",
    "dispostable.com",
    "maildrop.cc",
    "getnada.com",
    "nada.email",
    "mohmal.com",
    "fakeinbox.com",
    "throwawaymail.com",
    "mailnesia.com",
    "mytemp.email",
    "emailondeck.com",
    "mintemail.com",
    "getairmail.com",
    "harakirimail.com",
    "discard.email",
    "tempail.com",
    "burnermail.io",
    "inboxkitten.com",
    "mailsac.com",
    "moakt.com",
    "tmailor.com",
    "tempinbox.com",
    "tempmailo.com",
    "emailfake.com",
    "generator.email",
    "crazymailing.com",
    "fakemail.net",
    "dropmail.me",
    "1secmail.com",
    "1secmail.org",
    "1secmail.net",
];

/// On by default; set `AUTH_BLOCK_DISPOSABLE_EMAILS=off` (or `false`/`0`) in staging/dev.
pub fn blocking_enabled() -> bool {
    !std::env::var("AUTH_BLOCK_DISPOSABLE_EMAILS")
        .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "off" | "false" | "0"))
}

fn extra_domains_from_env() -> Vec<String> {
    std::env::var("AUTH_EXTRA_BLOCKED_EMAIL_DOMAINS")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().trim_end_matches('.').to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

fn domain_matches(domain: &str, blocked: &str) -> bool {
    domain == blocked || domain.strip_suffix(blocked).is_some_and(|prefix| prefix.ends_with('.'))
}

fn is_disposable_domain(domain: &str, extra: &[String]) -> bool {
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    if domain.is_empty() {
        return false;
    }
    DISPOSABLE_DOMAINS.iter().any(|&b| domain_matches(&domain, b))
        || extra.iter().any(|b| domain_matches(&domain, b))
}

/// Whether `email` should be refused on sign-up because it uses a disposable email provider.
pub fn is_blocked(email: &str) -> bool {
    if !blocking_enabled() {
        return false;
    }
    let Some((_, domain)) = email.trim().rsplit_once('@') else {
        return false;
    };
    let extra = extra_domains_from_env();
    is_disposable_domain(domain, &extra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_yopmail_aliases_and_subdomains() {
        assert!(is_disposable_domain("yopmail.com", &[]));
        assert!(is_disposable_domain("YOPMAIL.COM", &[]));
        assert!(is_disposable_domain("yopmail.fr", &[]));
        assert!(is_disposable_domain("sub.yopmail.com", &[]));
        assert!(is_disposable_domain("cool.fr.nf", &[]));
        assert!(is_disposable_domain("mailinator.com", &[]));
        assert!(is_disposable_domain("1secmail.org", &[]));
    }

    #[test]
    fn allows_regular_and_similar_suffix_domains() {
        assert!(!is_disposable_domain("gmail.com", &[]));
        assert!(!is_disposable_domain("nomi.build", &[]));
        assert!(!is_disposable_domain("notyopmail.com", &[]));
        assert!(!is_disposable_domain("example.com", &[]));
    }

    #[test]
    fn blocks_extra_configured_domains() {
        let extra = vec!["throwaway.test".to_string()];
        assert!(is_disposable_domain("throwaway.test", &extra));
        assert!(is_disposable_domain("mail.throwaway.test", &extra));
        assert!(!is_disposable_domain("other.test", &extra));
    }
}

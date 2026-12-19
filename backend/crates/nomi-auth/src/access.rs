use std::collections::BTreeSet;

pub const DEFAULT_ALLOWED_DOMAINS: &[&str] = &["nomi.build"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthAccessPolicy {
    pub disable_registration: bool,
    pub disable_login: bool,
    pub allowed_domains: Vec<String>,
}

fn normalize_domains(domains: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for raw in domains {
        for part in raw.split(',') {
            let cleaned = part.trim().trim_start_matches('@').trim_end_matches('.').to_lowercase();
            if !cleaned.is_empty() && seen.insert(cleaned.clone()) {
                out.push(cleaned);
            }
        }
    }
    if out.is_empty() {
        DEFAULT_ALLOWED_DOMAINS.iter().map(|d| (*d).to_string()).collect()
    } else {
        out
    }
}

impl AuthAccessPolicy {
    pub fn open() -> Self {
        Self::new(false, false, Vec::new())
    }

    pub fn new(disable_registration: bool, disable_login: bool, allowed_domains: impl IntoIterator<Item = String>) -> Self {
        Self {
            disable_registration,
            disable_login,
            allowed_domains: normalize_domains(allowed_domains),
        }
    }

    pub fn allows_email(&self, email: &str) -> bool {
        let trimmed = email.trim().to_lowercase();
        let mut parts = trimmed.split('@');
        let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
            return false;
        };
        if local.is_empty() || domain.is_empty() || local.chars().any(char::is_whitespace) || domain.chars().any(char::is_whitespace) {
            return false;
        }
        self.allowed_domains.iter().any(|allowed| allowed == domain)
    }

    pub fn blocks_registration(&self, email: &str) -> bool {
        self.disable_registration && !self.allows_email(email)
    }

    pub fn blocks_login(&self, email: &str) -> bool {
        self.disable_login && !self.allows_email(email)
    }

    pub fn blocks_both(&self, email: &str) -> bool {
        self.disable_registration && self.disable_login && !self.allows_email(email)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_policy_allows_registration_and_login_for_everyone() {
        let policy = AuthAccessPolicy::open();
        assert_eq!(policy.allowed_domains, vec!["nomi.build"]);
        assert!(!policy.blocks_registration("user@example.com"));
        assert!(!policy.blocks_login("user@example.com"));
        assert!(!policy.blocks_both("user@example.com"));
    }

    #[test]
    fn allows_email_matches_exact_domain_case_and_whitespace_insensitively() {
        let policy = AuthAccessPolicy::new(true, true, vec![" @Nomi.Build. ".to_string(), "partner.id".to_string()]);
        assert!(policy.allows_email("alice@nomi.build"));
        assert!(policy.allows_email(" ALICE@NOMI.BUILD "));
        assert!(policy.allows_email("ops@partner.id"));
    }

    #[test]
    fn allows_email_rejects_spoofed_subdomains_and_malformed_addresses() {
        let policy = AuthAccessPolicy::new(true, true, Vec::new());
        for bad in [
            "alice@evil-nomi.build",
            "alice@sub.nomi.build",
            "alice@nomi.build.",
            "a@b@nomi.build",
            "@nomi.build",
            "alice@",
            "not-an-email",
            "a b@nomi.build",
        ] {
            assert!(!policy.allows_email(bad), "expected {bad} to be rejected");
        }
    }

    #[test]
    fn empty_allowed_domains_defaults_to_nomi_build() {
        let policy = AuthAccessPolicy::new(true, true, vec!["  ".to_string()]);
        assert_eq!(policy.allowed_domains, vec!["nomi.build"]);
        assert!(policy.allows_email("team@nomi.build"));
        assert!(!policy.allows_email("outsider@gmail.com"));
    }

    #[test]
    fn flag_combinations_block_only_disabled_flows_for_non_allowed_emails() {
        let reg_only = AuthAccessPolicy::new(true, false, Vec::new());
        assert!(reg_only.blocks_registration("new@gmail.com"));
        assert!(!reg_only.blocks_login("new@gmail.com"));
        assert!(!reg_only.blocks_both("new@gmail.com"));
        assert!(!reg_only.blocks_registration("team@nomi.build"));

        let login_only = AuthAccessPolicy::new(false, true, Vec::new());
        assert!(!login_only.blocks_registration("new@gmail.com"));
        assert!(login_only.blocks_login("new@gmail.com"));
        assert!(!login_only.blocks_both("new@gmail.com"));
        assert!(!login_only.blocks_login("team@nomi.build"));

        let both = AuthAccessPolicy::new(true, true, Vec::new());
        assert!(both.blocks_registration("new@gmail.com"));
        assert!(both.blocks_login("new@gmail.com"));
        assert!(both.blocks_both("new@gmail.com"));
        assert!(!both.blocks_registration("team@nomi.build"));
        assert!(!both.blocks_login("team@nomi.build"));
        assert!(!both.blocks_both("team@nomi.build"));
    }
}

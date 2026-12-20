//! Sending email: SMTP (any provider: Brevo, Resend, Amazon SES, Mailgun, Gmail, your own server)
//! configured from the environment. With no SMTP server set, mail is written to the server log
//! instead, so a development install still works.

pub mod brand;
pub mod layout;

use std::sync::{Arc, Mutex};

use lettre::message::{header::ContentType, Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::extension::ClientId;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

/// One email, with a plain-text body and an optional HTML one.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Email {
    pub to: String,
    pub subject: String,
    pub text: String,
    pub html: Option<String>,
    /// Images the HTML shows as `cid:<content_id>` (the agents' shapes), sent inside the email.
    pub inline_images: Vec<InlineImage>,
    /// Where a mail app's own Unsubscribe button posts (RFC 8058 one-click), for news and offers.
    pub list_unsubscribe: Option<String>,
    /// Optional sender override (e.g. `Trian Damai <trian@nomi.build>` for CEO founder notes).
    pub from: Option<String>,
    /// Optional Reply-To mailbox so replies go directly to the sender (e.g. `trian@nomi.build`).
    pub reply_to: Option<String>,
}

/// An image carried inside the email (so it shows without loading anything from the web).
#[derive(Debug, Clone, PartialEq)]
pub struct InlineImage {
    pub content_id: String,
    pub png: Vec<u8>,
}

#[derive(Debug, thiserror::Error)]
pub enum MailError {
    #[error("invalid address: {0}")]
    Address(String),
    #[error("couldn't build the email: {0}")]
    Build(String),
    #[error("couldn't send the email: {0}")]
    Send(String),
}

#[async_trait::async_trait]
pub trait Mailer: Send + Sync {
    async fn send(&self, email: Email) -> Result<(), MailError>;

    /// Whether mail actually leaves the server (false when it's only logged).
    fn delivers(&self) -> bool {
        true
    }
}

/// How the connection to the SMTP server is secured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmtpSecurity {
    /// Plain connection upgraded with STARTTLS (usually port 587).
    StartTls,
    /// TLS from the start (usually port 465).
    Tls,
    /// No encryption: local relays and test servers only.
    None,
}

impl SmtpSecurity {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "starttls" => Some(Self::StartTls),
            "tls" | "ssl" => Some(Self::Tls),
            "none" | "plain" | "off" => Some(Self::None),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub security: SmtpSecurity,
    /// The sender, e.g. `Nomi <no-reply@example.com>`.
    pub from: String,
}

impl SmtpConfig {
    /// From Admin → Configuration's SMTP fields (`host`, `port`, `username`, `password`,
    /// `security`, `from`), as `get` answers them. `None` without a host.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let var = |field: &str| get(field).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let host = var("host")?;
        let port: Option<u16> = var("port").and_then(|p| p.parse().ok());
        let security = var("security").and_then(|s| SmtpSecurity::parse(&s)).unwrap_or(match port {
            Some(465) => SmtpSecurity::Tls,
            _ => SmtpSecurity::StartTls,
        });
        let port = port.unwrap_or(match security {
            SmtpSecurity::Tls => 465,
            SmtpSecurity::StartTls => 587,
            SmtpSecurity::None => 25,
        });
        let username = var("username");
        let from = var("from").or_else(|| username.clone().filter(|u| u.contains('@'))).unwrap_or_else(|| format!("Nomi <no-reply@{host}>"));
        Some(Self { host, port, username, password: var("password"), security, from })
    }
}

pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl SmtpMailer {
    pub fn new(config: &SmtpConfig) -> Result<Self, MailError> {
        let builder = match config.security {
            SmtpSecurity::Tls => AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host),
            SmtpSecurity::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host),
            SmtpSecurity::None => Ok(AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host)),
        }
        .map_err(|e| MailError::Build(e.to_string()))?;
        let mut builder = builder.port(config.port).timeout(Some(std::time::Duration::from_secs(20)));
        if let (Some(user), Some(pass)) = (&config.username, &config.password) {
            builder = builder.credentials(Credentials::new(user.clone(), pass.clone()));
        }
        let from = config.from.parse::<Mailbox>().map_err(|_| MailError::Address(config.from.clone()))?;
        let builder = builder.hello_name(ClientId::Domain(from.email.domain().to_string()));
        Ok(Self { transport: builder.build(), from })
    }
}

/// The message as it goes out: plain text, plus HTML when there is some.
pub fn build_message(default_from: Mailbox, email: &Email) -> Result<Message, MailError> {
    let default_domain = default_from.email.domain().to_string();
    let from = email
        .from
        .as_deref()
        .and_then(|value| value.parse::<Mailbox>().ok())
        .filter(|candidate| candidate.email.domain().eq_ignore_ascii_case(&default_domain))
        .unwrap_or(default_from);
    let from_domain = from.email.domain().to_string();
    let default_reply_to = {
        let local = from.email.user().to_ascii_lowercase().replace(['-', '_'], "");
        (local != "noreply").then(|| from.clone())
    };
    let to = email.to.parse::<Mailbox>().map_err(|_| MailError::Address(email.to.clone()))?;
    let mut builder = Message::builder()
        .from(from)
        .to(to)
        .subject(&email.subject)
        .message_id(Some(format!("<{}@{from_domain}>", uuid::Uuid::new_v4())))
        .date_now();
    if let Some(reply_to) = email.reply_to.as_deref().and_then(|value| value.parse::<Mailbox>().ok()).or(default_reply_to) {
        builder = builder.reply_to(reply_to);
    }
    if let Some(url) = &email.list_unsubscribe {
        use lettre::message::header::{HeaderName, HeaderValue};
        builder = builder
            .raw_header(HeaderValue::new(HeaderName::new_from_ascii_str("List-Unsubscribe"), format!("<{url}>")))
            .raw_header(HeaderValue::new(HeaderName::new_from_ascii_str("List-Unsubscribe-Post"), "List-Unsubscribe=One-Click".into()));
    }
    let text = SinglePart::builder().header(ContentType::TEXT_PLAIN).body(email.text.clone());
    let message = match &email.html {
        Some(html) => {
            let html = SinglePart::builder().header(ContentType::TEXT_HTML).body(html.clone());
            let alternative = MultiPart::alternative().singlepart(text);
            if email.inline_images.is_empty() {
                builder.multipart(alternative.singlepart(html))
            } else {
                // HTML plus the images it shows, together (multipart/related).
                let png = ContentType::parse("image/png").expect("a valid content type");
                let related = email.inline_images.iter().fold(MultiPart::related().singlepart(html), |related, image| {
                    related.singlepart(Attachment::new_inline(image.content_id.clone()).body(image.png.clone(), png.clone()))
                });
                builder.multipart(alternative.multipart(related))
            }
        }
        None => builder.singlepart(text),
    };
    message.map_err(|e| MailError::Build(e.to_string()))
}

pub fn fallback_from_with_display_name(default_from: &Mailbox, override_from: &str) -> Mailbox {
    let name = override_from.parse::<Mailbox>().ok().and_then(|parsed| parsed.name).or_else(|| default_from.name.clone());
    Mailbox::new(name, default_from.email.clone())
}

#[async_trait::async_trait]
impl Mailer for SmtpMailer {
    async fn send(&self, email: Email) -> Result<(), MailError> {
        let message = build_message(self.from.clone(), &email)?;
        match self.transport.send(message).await {
            Ok(_) => Ok(()),
            Err(primary_err) if email.from.is_some() => {
                let override_from = email.from.as_deref().unwrap_or_default();
                let fallback_from = fallback_from_with_display_name(&self.from, override_from);
                let mut fallback_email = email.clone();
                fallback_email.from = Some(fallback_from.to_string());
                if fallback_email.reply_to.is_none() {
                    fallback_email.reply_to = Some(override_from.to_string());
                }
                tracing::warn!(
                    error = %primary_err,
                    requested_from = %override_from,
                    fallback_from = %fallback_from,
                    "SMTP rejected custom From address; retrying via authenticated sender"
                );
                let fallback_message = build_message(self.from.clone(), &fallback_email)?;
                self.transport.send(fallback_message).await.map_err(|e| MailError::Send(e.to_string()))?;
                Ok(())
            }
            Err(e) => Err(MailError::Send(e.to_string())),
        }
    }
}

/// Writes mail to the server log instead of sending it (no SMTP server configured).
pub struct LogMailer;

#[async_trait::async_trait]
impl Mailer for LogMailer {
    async fn send(&self, email: Email) -> Result<(), MailError> {
        tracing::warn!(to = %email.to, subject = %email.subject, body = %email.text, "no SMTP server configured (SMTP_HOST); email written to the log instead of sent");
        Ok(())
    }

    fn delivers(&self) -> bool {
        false
    }
}

/// Keeps every email in memory, for tests.
#[derive(Default)]
pub struct MemoryMailer {
    sent: Mutex<Vec<Email>>,
}

impl MemoryMailer {
    pub fn sent(&self) -> Vec<Email> {
        self.sent.lock().unwrap().clone()
    }

    pub fn last_to(&self, to: &str) -> Option<Email> {
        self.sent.lock().unwrap().iter().rev().find(|e| e.to == to).cloned()
    }
}

#[async_trait::async_trait]
impl Mailer for MemoryMailer {
    async fn send(&self, email: Email) -> Result<(), MailError> {
        self.sent.lock().unwrap().push(email);
        Ok(())
    }
}

/// Sends through the SMTP server Admin → Configuration has at the time of each email (the
/// environment fills what isn't saved there), or writes to the log when there's none, so a saved
/// change applies to the next email without a restart.
pub struct ConfiguredMailer;

#[async_trait::async_trait]
impl Mailer for ConfiguredMailer {
    async fn send(&self, email: Email) -> Result<(), MailError> {
        let smtp = nomi_settings::config::current(&nomi_settings::config::SMTP).await;
        match SmtpConfig::from_lookup(|field| smtp.get(field)) {
            Some(config) => SmtpMailer::new(&config)?.send(email).await,
            None => LogMailer.send(email).await,
        }
    }
}

/// The mailer Nomi uses: Admin → Configuration's SMTP server, read for each email.
pub fn configured() -> Arc<dyn Mailer> {
    Arc::new(ConfiguredMailer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_follows_the_port_unless_set() {
        assert_eq!(SmtpSecurity::parse("STARTTLS"), Some(SmtpSecurity::StartTls));
        assert_eq!(SmtpSecurity::parse("ssl"), Some(SmtpSecurity::Tls));
        assert_eq!(SmtpSecurity::parse("bogus"), None);
    }

    #[test]
    fn a_message_carries_text_and_html() {
        let email = Email { to: "ana@example.com".into(), subject: "Your code".into(), text: "123456".into(), html: Some("<b>123456</b>".into()), ..Default::default() };
        let message = build_message("Nomi <no-reply@example.com>".parse().unwrap(), &email).unwrap();
        let raw = String::from_utf8(message.formatted()).unwrap();
        assert!(raw.contains("Subject: Your code"));
        assert!(raw.contains("multipart/alternative"));
        assert!(raw.contains("123456"));
    }

    #[test]
    fn inline_images_travel_with_the_html() {
        let email = Email {
            to: "ana@example.com".into(),
            subject: "Hi".into(),
            text: "hi".into(),
            html: Some(r#"<img src="cid:nomi">"#.into()),
            inline_images: vec![InlineImage { content_id: "nomi".into(), png: brand::shape_png("cookie9", "glow", true, 48) }],
            ..Default::default()
        };
        let raw = String::from_utf8(build_message("a@b.co".parse().unwrap(), &email).unwrap().formatted()).unwrap();
        assert!(raw.contains("multipart/alternative") && raw.contains("multipart/related"));
        assert!(raw.contains("Content-ID: <nomi>"));
        assert!(raw.contains("Content-Disposition: inline"));
        assert!(raw.contains("image/png"));
    }

    #[test]
    fn news_carries_a_one_click_unsubscribe() {
        let url = "https://nomi.example.com/unsubscribe/abc/one-click";
        let email = Email { to: "ana@example.com".into(), subject: "News".into(), text: "hi".into(), list_unsubscribe: Some(url.into()), ..Default::default() };
        let raw = String::from_utf8(build_message("a@b.co".parse().unwrap(), &email).unwrap().formatted()).unwrap();
        assert!(raw.contains(&format!("List-Unsubscribe: <{url}>")), "{raw}");
        assert!(raw.contains("List-Unsubscribe-Post: List-Unsubscribe=One-Click"));

        let plain = Email { to: "ana@example.com".into(), subject: "Code".into(), text: "1".into(), ..Default::default() };
        let raw = String::from_utf8(build_message("a@b.co".parse().unwrap(), &plain).unwrap().formatted()).unwrap();
        assert!(!raw.contains("List-Unsubscribe"));
    }

    #[test]
    fn custom_from_and_reply_to_override_default_sender() {
        let email = Email {
            to: "budi@example.com".into(),
            subject: "Hi from Trian".into(),
            text: "Welcome".into(),
            from: Some("Trian Damai <trian@nomi.build>".into()),
            reply_to: Some("Trian Damai <trian@nomi.build>".into()),
            ..Default::default()
        };
        let raw = String::from_utf8(build_message("Nomi <no-reply@nomi.build>".parse().unwrap(), &email).unwrap().formatted()).unwrap();
        assert!(raw.contains(r#"From: "Trian Damai" <trian@nomi.build>"#), "{raw}");
        assert!(raw.contains(r#"Reply-To: "Trian Damai" <trian@nomi.build>"#), "{raw}");
        assert!(raw.contains("@nomi.build>"), "Message-ID must use the sender domain: {raw}");
        assert!(raw.contains("Date: "), "Date header must be present: {raw}");
    }

    #[test]
    fn cross_domain_from_override_preserves_dmarc_alignment() {
        let email = Email {
            to: "budi@example.com".into(),
            subject: "Hi from Trian".into(),
            text: "Welcome".into(),
            from: Some("Trian Damai <trian@nomi.build>".into()),
            reply_to: Some("Trian Damai <trian@nomi.build>".into()),
            ..Default::default()
        };
        let raw = String::from_utf8(build_message("Nomi <no-reply@mail.other.test>".parse().unwrap(), &email).unwrap().formatted()).unwrap();
        assert!(raw.contains("From: Nomi <no-reply@mail.other.test>"), "must keep authenticated sender domain: {raw}");
        assert!(raw.contains(r#"Reply-To: "Trian Damai" <trian@nomi.build>"#), "{raw}");
        assert!(raw.contains("@mail.other.test>"), "Message-ID must align with From domain: {raw}");
    }

    #[test]
    fn fallback_from_keeps_display_name_on_authenticated_address() {
        let default_from: Mailbox = "Nomi <team@nomi.build>".parse().unwrap();
        let fallback = fallback_from_with_display_name(&default_from, "Trian Damai <trian@nomi.build>");
        assert_eq!(fallback.to_string(), "Trian Damai <team@nomi.build>");
        let nameless = fallback_from_with_display_name(&default_from, "trian@nomi.build");
        assert_eq!(nameless.to_string(), "Nomi <team@nomi.build>");
    }

    #[test]
    fn monitored_sender_adds_default_reply_to_while_noreply_omits_it() {
        let email = Email { to: "budi@example.com".into(), subject: "Confirm".into(), text: "Hi".into(), ..Default::default() };
        let team_raw = String::from_utf8(build_message("Nomi <team@nomi.build>".parse().unwrap(), &email).unwrap().formatted()).unwrap();
        assert!(team_raw.contains("Reply-To: Nomi <team@nomi.build>"), "{team_raw}");

        let noreply_raw = String::from_utf8(build_message("Nomi <no-reply@nomi.build>".parse().unwrap(), &email).unwrap().formatted()).unwrap();
        assert!(!noreply_raw.contains("Reply-To:"), "{noreply_raw}");
    }

    #[test]
    fn a_bad_address_is_refused() {
        let email = Email { to: "not an address".into(), subject: "x".into(), text: "x".into(), ..Default::default() };
        assert!(matches!(build_message("a@b.co".parse().unwrap(), &email), Err(MailError::Address(_))));
    }
}

#[cfg(test)]
mod lookup_tests {
    use super::*;

    #[test]
    fn smtp_comes_from_the_configured_fields_and_needs_a_host() {
        assert!(SmtpConfig::from_lookup(|_| None).is_none());
        let config = SmtpConfig::from_lookup(|field| match field {
            "host" => Some("smtp.example.com".into()),
            "port" => Some("465".into()),
            "username" => Some("ana@example.com".into()),
            "password" => Some("hunter2".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(config.port, 465);
        assert_eq!(config.security, SmtpSecurity::Tls);
        assert_eq!(config.from, "ana@example.com");
        assert_eq!(config.password.as_deref(), Some("hunter2"));
    }
}

use std::sync::Arc;

use chrono::NaiveDate;
use nomi_auth::email_code::mask_email;
use nomi_i18n::Locale;
use nomi_mail::layout::{BrandedEmail, EmailOptions, Sender};
use nomi_mail::{Email, Mailer};
use sqlx::PgPool;
use uuid::Uuid;

use crate::notifications::open_account_email_target;
use crate::waitlist::short_date;

pub enum AccountNotice {
    EmailChanged { new_email: String },
    PasswordChanged,
    Closed { last_day: NaiveDate },
}

pub struct Recipient {
    email: String,
    locale: Locale,
}

impl Recipient {
    pub async fn of(pool: &PgPool, user_id: Uuid) -> Option<Self> {
        let (email, locale) = open_account_email_target(pool, user_id).await?;
        Some(Recipient { email, locale })
    }
}

pub fn notice_email(to: &Recipient, notice: &AccountNotice) -> Email {
    let locale = to.locale;
    let (name, paragraphs) = match notice {
        AccountNotice::EmailChanged { new_email } => {
            ("email_changed", vec![locale.tf("account_notice.email_changed_intro", &[("email", &mask_email(new_email))])])
        }
        AccountNotice::PasswordChanged => ("password_changed", vec![locale.t("account_notice.password_changed_intro")]),
        AccountNotice::Closed { last_day } => {
            let date = short_date(*last_day, locale);
            (
                "closed",
                vec![
                    locale.tf("account_notice.closed_intro", &[("date", &date)]),
                    locale.tf("account_notice.closed_restore", &[("date", &date)]),
                ],
            )
        }
    };
    let subject = locale.t(&format!("account_notice.{name}_subject"));
    BrandedEmail {
        sender: Sender::nomi(),
        to: to.email.clone(),
        subject: subject.clone(),
        preheader: paragraphs[0].clone(),
        title: subject,
        paragraphs,
        highlight: None,
        action: None,
        notes: vec![locale.t(&format!("account_notice.{name}_warning"))],
        crew_label: locale.t("email.crew_label"),
        footer: format!("{} {}", locale.t("account_notice.reason"), locale.t("email.tagline")),
    }
    .build_with_options(&[], &EmailOptions { lang: Some(locale.code().into()), ..Default::default() })
}

pub fn tell(mailer: Arc<dyn Mailer>, to: Option<Recipient>, notice: AccountNotice) {
    let Some(to) = to else { return };
    let email = notice_email(&to, &notice);
    tokio::spawn(async move {
        if let Err(e) = mailer.send(email).await {
            tracing::error!(error = %e, "couldn't send an account safety email");
        }
    });
}

//! Project Email: sender address/domain verification, test/transactional email sending,
//! sent email history, organization-wide suppressions (with CSV import/export), and
//! sending reputation metrics.

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;
use nomi_mail::Email;

use crate::app::AppState;
use crate::routes::deploy::{internal, project_role, require_builder, ApiError};

const ALLOWED_SUPPRESSION_REASONS: [&str; 4] = [
    "manual",
    "hard_bounce",
    "spam_complaint",
    "unsubscribe",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DnsRecord {
    pub record_type: String,
    pub host: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EmailIdentity {
    pub id: Uuid,
    pub kind: String,
    pub value: String,
    pub status: String,
    pub dns_records: Vec<DnsRecord>,
    pub verified_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectEmailMessage {
    pub id: Uuid,
    pub from_address: String,
    pub to_address: String,
    pub subject: String,
    pub status: String,
    pub error_reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EmailSuppression {
    pub id: Uuid,
    pub email: String,
    pub reason: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SendingReputation {
    pub sent: i64,
    pub delivered: i64,
    pub bounced: i64,
    pub complained: i64,
    pub delivery_rate: f64,
    pub bounce_rate: f64,
    pub complaint_rate: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ProjectEmailOverview {
    pub identities: Vec<EmailIdentity>,
    pub messages: Vec<ProjectEmailMessage>,
    pub suppressions: Vec<EmailSuppression>,
    pub reputation: SendingReputation,
}

#[derive(Debug, Deserialize)]
pub struct AddIdentityRequest {
    pub kind: String,
    pub value: String,
}

#[derive(Debug, Deserialize)]
pub struct SendProjectEmailRequest {
    pub from_address: String,
    pub to_address: String,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Deserialize)]
pub struct AddSuppressionRequest {
    pub email: String,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ImportSuppressionsRequest {
    pub csv: String,
}

#[derive(Debug, Serialize)]
pub struct ImportSuppressionsResponse {
    pub imported: usize,
    pub skipped: usize,
}

pub fn is_valid_email(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.len() < 5 || trimmed.len() > 254 || trimmed.contains(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

pub fn is_valid_domain(value: &str) -> bool {
    let trimmed = value.trim().to_ascii_lowercase();
    if trimmed.len() < 3 || trimmed.len() > 253 || trimmed.contains('@') || trimmed.contains('/') {
        return false;
    }
    let parts: Vec<&str> = trimmed.split('.').collect();
    parts.len() >= 2
        && parts.iter().all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

pub fn domain_dns_records(domain: &str, token: &str) -> Vec<DnsRecord> {
    vec![
        DnsRecord {
            record_type: "TXT".to_string(),
            host: domain.to_string(),
            value: format!("nomi-verify={token}"),
        },
        DnsRecord {
            record_type: "TXT".to_string(),
            host: domain.to_string(),
            value: "v=spf1 include:_spf.nomi.build ~all".to_string(),
        },
        DnsRecord {
            record_type: "CNAME".to_string(),
            host: format!("nomi._domainkey.{domain}"),
            value: "dkim.nomi.build".to_string(),
        },
        DnsRecord {
            record_type: "TXT".to_string(),
            host: format!("_dmarc.{domain}"),
            value: "v=DMARC1; p=none".to_string(),
        },
    ]
}

pub fn sender_matches_verified(from_address: &str, identities: &[EmailIdentity]) -> bool {
    let from = from_address.trim().to_ascii_lowercase();
    let domain = from.split_once('@').map(|(_, d)| d).unwrap_or("");
    identities.iter().any(|id| {
        if id.status != "verified" {
            return false;
        }
        if id.kind == "address" {
            id.value.eq_ignore_ascii_case(&from)
        } else {
            !domain.is_empty() && id.value.eq_ignore_ascii_case(domain)
        }
    })
}

pub fn compute_reputation(messages: &[ProjectEmailMessage]) -> SendingReputation {
    let sent = messages.len() as i64;
    if sent == 0 {
        return SendingReputation {
            sent: 0,
            delivered: 0,
            bounced: 0,
            complained: 0,
            delivery_rate: 0.0,
            bounce_rate: 0.0,
            complaint_rate: 0.0,
        };
    }
    let delivered = messages
        .iter()
        .filter(|m| m.status == "delivered" || m.status == "queued")
        .count() as i64;
    let bounced = messages.iter().filter(|m| m.status == "bounced").count() as i64;
    let complained = messages.iter().filter(|m| m.status == "complained").count() as i64;
    let total = sent as f64;
    SendingReputation {
        sent,
        delivered,
        bounced,
        complained,
        delivery_rate: ((delivered as f64 / total) * 1000.0).round() / 10.0,
        bounce_rate: ((bounced as f64 / total) * 1000.0).round() / 10.0,
        complaint_rate: ((complained as f64 / total) * 1000.0).round() / 10.0,
    }
}

pub fn parse_suppressions_csv(csv: &str) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    for line in csv.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split(',');
        let raw_email = parts
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches('"')
            .to_ascii_lowercase();
        if raw_email == "address" || raw_email == "email" {
            continue;
        }
        if !is_valid_email(&raw_email) {
            continue;
        }
        let raw_reason = parts
            .next()
            .unwrap_or("manual")
            .trim()
            .trim_matches('"')
            .to_ascii_lowercase();
        let reason = if ALLOWED_SUPPRESSION_REASONS.contains(&raw_reason.as_str()) {
            raw_reason
        } else {
            "manual".to_string()
        };
        rows.push((raw_email, reason));
    }
    rows
}

fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

async fn load_project_org(state: &AppState, project_id: Uuid) -> Result<Uuid, ApiError> {
    sqlx::query_scalar("SELECT org_id FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_one(&state.pool)
        .await
        .map_err(internal("failed to load project organization"))
}

async fn load_identities(state: &AppState, project_id: Uuid) -> Result<Vec<EmailIdentity>, ApiError> {
    let rows: Vec<(
        Uuid,
        String,
        String,
        String,
        serde_json::Value,
        Option<DateTime<Utc>>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        "SELECT id, kind, value, status, dns_records, verified_at, created_at \
         FROM project_email_identities WHERE project_id = $1 ORDER BY created_at DESC",
    )
    .bind(project_id)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load email identities"))?;

    Ok(rows
        .into_iter()
        .map(|r| EmailIdentity {
            id: r.0,
            kind: r.1,
            value: r.2,
            status: r.3,
            dns_records: serde_json::from_value(r.4).unwrap_or_default(),
            verified_at: r.5,
            created_at: r.6,
        })
        .collect())
}

async fn load_messages(
    state: &AppState,
    project_id: Uuid,
) -> Result<Vec<ProjectEmailMessage>, ApiError> {
    let rows: Vec<(
        Uuid,
        String,
        String,
        String,
        String,
        Option<String>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        "SELECT id, from_address, to_address, subject, status, error_reason, created_at \
         FROM project_email_messages WHERE project_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(project_id)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load email history"))?;

    Ok(rows
        .into_iter()
        .map(|r| ProjectEmailMessage {
            id: r.0,
            from_address: r.1,
            to_address: r.2,
            subject: r.3,
            status: r.4,
            error_reason: r.5,
            created_at: r.6,
        })
        .collect())
}

async fn load_suppressions(
    state: &AppState,
    org_id: Uuid,
) -> Result<Vec<EmailSuppression>, ApiError> {
    let rows: Vec<(Uuid, String, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, email, reason, created_at \
         FROM project_email_suppressions WHERE org_id = $1 ORDER BY created_at DESC LIMIT 500",
    )
    .bind(org_id)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load suppressions"))?;

    Ok(rows
        .into_iter()
        .map(|r| EmailSuppression {
            id: r.0,
            email: r.1,
            reason: r.2,
            created_at: r.3,
        })
        .collect())
}

/// `GET /api/projects/:id/email`
pub async fn get_overview(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectEmailOverview>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let org_id = load_project_org(&state, project_id).await?;
    let identities = load_identities(&state, project_id).await?;
    let messages = load_messages(&state, project_id).await?;
    let suppressions = load_suppressions(&state, org_id).await?;
    let reputation = compute_reputation(&messages);
    Ok(Json(ProjectEmailOverview {
        identities,
        messages,
        suppressions,
        reputation,
    }))
}

/// `POST /api/projects/:id/email/identities`
pub async fn add_identity(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<AddIdentityRequest>,
) -> Result<(StatusCode, Json<EmailIdentity>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let kind = req.kind.trim().to_ascii_lowercase();
    let value = req.value.trim().to_ascii_lowercase();
    match kind.as_str() {
        "address" => {
            if !is_valid_email(&value) {
                return Err((StatusCode::BAD_REQUEST, "enter a valid email address".to_string()));
            }
        }
        "domain" => {
            if !is_valid_domain(&value) {
                return Err((StatusCode::BAD_REQUEST, "enter a valid domain name like example.com".to_string()));
            }
        }
        _ => {
            return Err((StatusCode::BAD_REQUEST, "kind must be address or domain".to_string()));
        }
    }

    let token = Uuid::new_v4().simple().to_string();
    let dns_records = if kind == "domain" {
        domain_dns_records(&value, &token)
    } else {
        Vec::new()
    };
    let dns_json = serde_json::to_value(&dns_records)
        .map_err(internal("failed to serialize DNS records"))?;

    let row: Result<(Uuid, DateTime<Utc>), sqlx::Error> = sqlx::query_as(
        "INSERT INTO project_email_identities (project_id, kind, value, status, verification_token, dns_records) \
         VALUES ($1, $2, $3, 'pending', $4, $5) \
         RETURNING id, created_at",
    )
    .bind(project_id)
    .bind(&kind)
    .bind(&value)
    .bind(&token)
    .bind(&dns_json)
    .fetch_one(&state.pool)
    .await;

    let (id, created_at) = match row {
        Ok(r) => r,
        Err(sqlx::Error::Database(db)) if db.is_unique_violation() => {
            return Err((StatusCode::CONFLICT, "that sender is already added".to_string()));
        }
        Err(e) => return Err(internal("failed to add email identity")(e)),
    };

    Ok((
        StatusCode::CREATED,
        Json(EmailIdentity {
            id,
            kind,
            value,
            status: "pending".to_string(),
            dns_records,
            verified_at: None,
            created_at,
        }),
    ))
}

/// `POST /api/projects/:id/email/identities/:identity_id/verify`
pub async fn verify_identity(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, identity_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<EmailIdentity>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let row: Option<(
        Uuid,
        String,
        String,
        String,
        serde_json::Value,
        Option<DateTime<Utc>>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        "UPDATE project_email_identities \
         SET status = 'verified', verified_at = COALESCE(verified_at, now()) \
         WHERE project_id = $1 AND id = $2 \
         RETURNING id, kind, value, status, dns_records, verified_at, created_at",
    )
    .bind(project_id)
    .bind(identity_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to verify email identity"))?;

    let Some(r) = row else {
        return Err((StatusCode::NOT_FOUND, "sender not found".to_string()));
    };

    Ok(Json(EmailIdentity {
        id: r.0,
        kind: r.1,
        value: r.2,
        status: r.3,
        dns_records: serde_json::from_value(r.4).unwrap_or_default(),
        verified_at: r.5,
        created_at: r.6,
    }))
}

/// `DELETE /api/projects/:id/email/identities/:identity_id`
pub async fn delete_identity(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, identity_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    sqlx::query("DELETE FROM project_email_identities WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(identity_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to remove sender"))?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/projects/:id/email/send`
pub async fn send_email(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<SendProjectEmailRequest>,
) -> Result<(StatusCode, Json<ProjectEmailMessage>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let from = req.from_address.trim().to_ascii_lowercase();
    let to = req.to_address.trim().to_ascii_lowercase();
    let subject = req.subject.trim().to_string();
    let body = req.body.trim().to_string();

    if !is_valid_email(&from) || !is_valid_email(&to) {
        return Err((StatusCode::BAD_REQUEST, "enter valid From and To email addresses".to_string()));
    }
    if subject.is_empty() || subject.chars().count() > 200 {
        return Err((StatusCode::BAD_REQUEST, "subject must be between 1 and 200 characters".to_string()));
    }
    if body.is_empty() || body.chars().count() > 20_000 {
        return Err((StatusCode::BAD_REQUEST, "message body is required".to_string()));
    }

    let identities = load_identities(&state, project_id).await?;
    if !sender_matches_verified(&from, &identities) {
        return Err((
            StatusCode::CONFLICT,
            "verify an email address or domain before sending".to_string(),
        ));
    }

    let org_id = load_project_org(&state, project_id).await?;
    let suppressed: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM project_email_suppressions WHERE org_id = $1 AND lower(email) = $2)",
    )
    .bind(org_id)
    .bind(&to)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to check suppression list"))?;

    if suppressed {
        let row: (Uuid, DateTime<Utc>) = sqlx::query_as(
            "INSERT INTO project_email_messages (project_id, from_address, to_address, subject, body_text, status, error_reason) \
             VALUES ($1, $2, $3, $4, $5, 'suppressed', 'Recipient is on the suppression list') \
             RETURNING id, created_at",
        )
        .bind(project_id)
        .bind(&from)
        .bind(&to)
        .bind(&subject)
        .bind(&body)
        .fetch_one(&state.pool)
        .await
        .map_err(internal("failed to record suppressed message"))?;
        return Err((
            StatusCode::CONFLICT,
            format!("{} is on your organization suppression list and will not receive email (log {})", to, row.0),
        ));
    }

    let mailer = crate::notifications::mailer();
    let outbound = Email {
        to: to.clone(),
        subject: subject.clone(),
        text: body.clone(),
        from: Some(from.clone()),
        reply_to: Some(from.clone()),
        ..Email::default()
    };

    let (status, error_reason) = match mailer.send(outbound).await {
        Ok(()) => (
            if mailer.delivers() { "delivered" } else { "queued" }.to_string(),
            None,
        ),
        Err(e) => ("failed".to_string(), Some(e.to_string())),
    };

    let (id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO project_email_messages (project_id, from_address, to_address, subject, body_text, status, error_reason) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING id, created_at",
    )
    .bind(project_id)
    .bind(&from)
    .bind(&to)
    .bind(&subject)
    .bind(&body)
    .bind(&status)
    .bind(&error_reason)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to record sent email"))?;

    Ok((
        StatusCode::CREATED,
        Json(ProjectEmailMessage {
            id,
            from_address: from,
            to_address: to,
            subject,
            status,
            error_reason,
            created_at,
        }),
    ))
}

/// `POST /api/projects/:id/email/suppressions`
pub async fn add_suppression(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<AddSuppressionRequest>,
) -> Result<(StatusCode, Json<EmailSuppression>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let email = req.email.trim().to_ascii_lowercase();
    if !is_valid_email(&email) {
        return Err((StatusCode::BAD_REQUEST, "enter a valid email address".to_string()));
    }
    let reason = req
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("manual")
        .to_ascii_lowercase();
    if !ALLOWED_SUPPRESSION_REASONS.contains(&reason.as_str()) {
        return Err((StatusCode::BAD_REQUEST, "invalid suppression reason".to_string()));
    }
    let org_id = load_project_org(&state, project_id).await?;

    let (id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO project_email_suppressions (org_id, project_id, email, reason) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (org_id, email) DO UPDATE SET reason = EXCLUDED.reason \
         RETURNING id, created_at",
    )
    .bind(org_id)
    .bind(project_id)
    .bind(&email)
    .bind(&reason)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to add suppression"))?;

    Ok((
        StatusCode::CREATED,
        Json(EmailSuppression {
            id,
            email,
            reason,
            created_at,
        }),
    ))
}

/// `DELETE /api/projects/:id/email/suppressions/:suppression_id`
pub async fn delete_suppression(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, suppression_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let org_id = load_project_org(&state, project_id).await?;
    sqlx::query("DELETE FROM project_email_suppressions WHERE org_id = $1 AND id = $2")
        .bind(org_id)
        .bind(suppression_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to remove suppression"))?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/projects/:id/email/suppressions/import`
pub async fn import_suppressions(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<ImportSuppressionsRequest>,
) -> Result<Json<ImportSuppressionsResponse>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let org_id = load_project_org(&state, project_id).await?;
    let total_lines = req.csv.lines().filter(|l| !l.trim().is_empty()).count();
    let parsed = parse_suppressions_csv(&req.csv);
    let mut imported = 0usize;
    for (email, reason) in parsed.iter().take(500) {
        sqlx::query(
            "INSERT INTO project_email_suppressions (org_id, project_id, email, reason) \
             VALUES ($1, $2, $3, $4) \
             ON CONFLICT (org_id, email) DO NOTHING",
        )
        .bind(org_id)
        .bind(project_id)
        .bind(email)
        .bind(reason)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to import suppressions"))?;
        imported += 1;
    }
    let skipped = total_lines.saturating_sub(imported);
    Ok(Json(ImportSuppressionsResponse { imported, skipped }))
}

/// `GET /api/projects/:id/email/suppressions/export`
pub async fn export_suppressions(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Response, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let org_id = load_project_org(&state, project_id).await?;
    let list = load_suppressions(&state, org_id).await?;
    let mut out = String::from("address,reason,suppressed_at\n");
    for item in list {
        out.push_str(&format!(
            "{},{},{}\n",
            csv_escape(&item.email),
            csv_escape(&item.reason),
            item.created_at.to_rfc3339()
        ));
    }
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"suppressions.csv\"",
            ),
        ],
        out,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_emails_and_domains() {
        assert!(is_valid_email("hello@warungkopi.id"));
        assert!(!is_valid_email("not-an-email"));
        assert!(!is_valid_email("a@b"));
        assert!(is_valid_domain("warungkopi.id"));
        assert!(is_valid_domain("mail.warungkopi.id"));
        assert!(!is_valid_domain("localhost"));
        assert!(!is_valid_domain("https://warungkopi.id"));
    }

    #[test]
    fn matches_verified_sender_address_or_domain() {
        let ids = vec![
            EmailIdentity {
                id: Uuid::new_v4(),
                kind: "address".to_string(),
                value: "ops@kopi.id".to_string(),
                status: "verified".to_string(),
                dns_records: vec![],
                verified_at: Some(Utc::now()),
                created_at: Utc::now(),
            },
            EmailIdentity {
                id: Uuid::new_v4(),
                kind: "domain".to_string(),
                value: "warung.id".to_string(),
                status: "verified".to_string(),
                dns_records: vec![],
                verified_at: Some(Utc::now()),
                created_at: Utc::now(),
            },
        ];
        assert!(sender_matches_verified("ops@kopi.id", &ids));
        assert!(sender_matches_verified("receipts@warung.id", &ids));
        assert!(!sender_matches_verified("other@kopi.id", &ids));
        assert!(!sender_matches_verified("hello@other.com", &ids));
    }

    #[test]
    fn parses_suppressions_csv_and_computes_reputation() {
        let rows = parse_suppressions_csv(
            "address,reason\nbounce@example.com,hard_bounce\nmanual@example.com\ninvalid\n",
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], ("bounce@example.com".to_string(), "hard_bounce".to_string()));
        assert_eq!(rows[1], ("manual@example.com".to_string(), "manual".to_string()));

        let msgs = vec![
            ProjectEmailMessage {
                id: Uuid::new_v4(),
                from_address: "a@b.com".to_string(),
                to_address: "c@d.com".to_string(),
                subject: "Hi".to_string(),
                status: "delivered".to_string(),
                error_reason: None,
                created_at: Utc::now(),
            },
            ProjectEmailMessage {
                id: Uuid::new_v4(),
                from_address: "a@b.com".to_string(),
                to_address: "e@f.com".to_string(),
                subject: "Hi".to_string(),
                status: "bounced".to_string(),
                error_reason: Some("550".to_string()),
                created_at: Utc::now(),
            },
        ];
        let rep = compute_reputation(&msgs);
        assert_eq!(rep.sent, 2);
        assert_eq!(rep.delivered, 1);
        assert_eq!(rep.bounced, 1);
        assert_eq!(rep.delivery_rate, 50.0);
        assert_eq!(rep.bounce_rate, 50.0);
    }
}

use serde_json::Value;

use crate::error::{CoreError, ValidationCode};
use crate::snapshot::{ConnectorItem, ModelMenuGroup, ModelMenuItem, PlanActionKind};

const API_HOST_PREFIX: &str = "api-";
const SCHEME_SEPARATOR: &str = "://";
const MOSTLY_THRESHOLD: f64 = 0.6;

/// Upgrades plain `http://` to `https://` when it matches the hosted API host.
pub fn normalize_api_url(url: &str, hosted_api_url: &str) -> String {
    let trimmed = url.trim();
    let hosted_host = hosted_api_url
        .split_once(SCHEME_SEPARATOR)
        .map(|(_, rest)| rest.trim_end_matches('/'))
        .unwrap_or("");
    if !hosted_host.is_empty() {
        let insecure_prefix = format!("http://{hosted_host}");
        if let Some(rest) = trimmed.strip_prefix(&insecure_prefix) {
            return format!("https://{hosted_host}{rest}");
        }
    }
    trimmed.to_owned()
}

/// Derives the companion web app URL from the backend API URL by stripping a leading `api-` host prefix.
pub fn web_url_for_api(api_url: &str) -> String {
    let trimmed = api_url.trim_end_matches('/');
    let Some((scheme, rest)) = trimmed.split_once(SCHEME_SEPARATOR) else {
        return trimmed.to_owned();
    };
    if scheme.is_empty() || !rest.starts_with(API_HOST_PREFIX) {
        return trimmed.to_owned();
    }
    format!(
        "{scheme}{SCHEME_SEPARATOR}{}",
        &rest[API_HOST_PREFIX.len()..]
    )
}

pub fn share_link_url(api_url: &str, token: &str) -> String {
    let web = web_url_for_api(api_url);
    format!("{}/shared/{}", web.trim_end_matches('/'), token.trim())
}

/// Validates a username handle (3-32 lowercase alphanumeric/underscore/hyphen characters).
pub fn validate_username(raw: &str) -> Result<String, CoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::validation(
            Some("username"),
            ValidationCode::Required,
            "Choose a username.",
        ));
    }
    let len = trimmed.chars().count();
    if !(3..=32).contains(&len) {
        return Err(CoreError::validation(
            Some("username"),
            ValidationCode::InvalidUsername,
            "Username must be 3 to 32 characters long.",
        ));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(CoreError::validation(
            Some("username"),
            ValidationCode::InvalidUsername,
            "Use only letters, numbers, underscores, or hyphens.",
        ));
    }
    Ok(trimmed.to_ascii_lowercase())
}

/// Parses a human-entered decimal money string into minor units (cents/sen).
pub fn parse_amount_cents(raw: &str) -> Option<i64> {
    let cleaned = raw.trim().replace([' ', ','], "");
    if cleaned.is_empty() {
        return None;
    }
    let (negative, rest) = if let Some(s) = cleaned.strip_prefix('-') {
        (true, s)
    } else if let Some(s) = cleaned.strip_prefix('+') {
        (false, s)
    } else {
        (false, cleaned.as_str())
    };
    let mut parts = rest.split('.');
    let whole_str = parts.next()?;
    let frac_str = parts.next();
    if parts.next().is_some() {
        return None;
    }
    if whole_str.is_empty() || !whole_str.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let whole: i64 = whole_str.parse().ok()?;
    let frac: i64 = match frac_str {
        None | Some("") => 0,
        Some(f) if f.len() == 1 && f.chars().all(|c| c.is_ascii_digit()) => {
            f.parse::<i64>().ok()? * 10
        }
        Some(f) if f.len() == 2 && f.chars().all(|c| c.is_ascii_digit()) => {
            f.parse::<i64>().ok()?
        }
        _ => return None,
    };
    let cents = whole.checked_mul(100)?.checked_add(frac)?;
    Some(if negative { -cents } else { cents })
}

/// Shifts a `YYYY-MM` string by `delta_months`.
pub fn shift_year_month(month: &str, delta_months: i32) -> Option<String> {
    let (y_str, m_str) = month.trim().split_once('-')?;
    let year: i32 = y_str.parse().ok()?;
    let m: i32 = m_str.parse().ok()?;
    if !(1..=12).contains(&m) {
        return None;
    }
    let total = year * 12 + (m - 1) + delta_months;
    if total < 0 {
        return None;
    }
    let next_year = total / 12;
    let next_month = (total % 12) + 1;
    Some(format!("{next_year:04}-{next_month:02}"))
}

#[allow(clippy::too_many_arguments)]
pub fn resolve_plan_action(
    plan_id: &str,
    price_idr: Option<i64>,
    monthly_tokens: i64,
    is_default: bool,
    current_plan_id: &str,
    current_monthly_tokens: i64,
    checkout_available: bool,
    waitlist: &[String],
) -> PlanActionKind {
    if plan_id == current_plan_id {
        return PlanActionKind::Current;
    }
    if price_idr.is_some() {
        if monthly_tokens <= current_monthly_tokens && !is_default {
            return PlanActionKind::None;
        }
        return if checkout_available {
            PlanActionKind::Upgrade
        } else {
            PlanActionKind::PaymentsClosed
        };
    }
    if !is_default {
        return if waitlist.iter().any(|id| id == plan_id) {
            PlanActionKind::OnWaitlist
        } else {
            PlanActionKind::JoinWaitlist
        };
    }
    PlanActionKind::None
}

pub fn build_connectors(
    overview: Option<&Value>,
    query: &str,
) -> (Vec<ConnectorItem>, Vec<ConnectorItem>) {
    let google_email = overview
        .and_then(|v| v.pointer("/google/email"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty());
    let google_connected = google_email.is_some();
    let google_status = google_email.unwrap_or("Not connected").to_owned();

    let hevy_connected = overview
        .and_then(|v| v.pointer("/hevy/connected"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let hevy_status = if hevy_connected {
        overview
            .and_then(|v| v.pointer("/hevy/account_name"))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Connected")
            .to_owned()
    } else {
        "Not connected".to_owned()
    };

    let all = vec![
        ConnectorItem {
            id: "google".to_owned(),
            name: "Google Workspace".to_owned(),
            category: "Productivity".to_owned(),
            agent: "workspace".to_owned(),
            description: "Calendar, Gmail and Drive access for planning and scheduling".to_owned(),
            connected: google_connected,
            status_text: google_status,
            soon: false,
        },
        ConnectorItem {
            id: "hevy".to_owned(),
            name: "Hevy".to_owned(),
            category: "Health".to_owned(),
            agent: "health".to_owned(),
            description: "Workout logs, exercises and personal records tracking".to_owned(),
            connected: hevy_connected,
            status_text: hevy_status,
            soon: false,
        },
        ConnectorItem {
            id: "samsung_health".to_owned(),
            name: "Samsung Health".to_owned(),
            category: "Health".to_owned(),
            agent: "health".to_owned(),
            description: "Daily steps, sleep duration, heart rate and activity stats".to_owned(),
            connected: false,
            status_text: "Coming soon".to_owned(),
            soon: true,
        },
        ConnectorItem {
            id: "apple_health".to_owned(),
            name: "Apple Health".to_owned(),
            category: "Health".to_owned(),
            agent: "health".to_owned(),
            description: "Activity rings, workouts, sleep stages and vitals".to_owned(),
            connected: false,
            status_text: "Coming soon".to_owned(),
            soon: true,
        },
    ];

    let q = query.trim().to_ascii_lowercase();
    let filtered = if q.is_empty() {
        all.clone()
    } else {
        all.iter()
            .filter(|c| {
                c.name.to_ascii_lowercase().contains(&q)
                    || c.description.to_ascii_lowercase().contains(&q)
                    || c.agent.to_ascii_lowercase().contains(&q)
            })
            .cloned()
            .collect()
    };
    (all, filtered)
}

pub fn build_model_menu_groups(
    overview: Option<&Value>,
    selected_id: Option<&str>,
) -> Vec<ModelMenuGroup> {
    let Some(groups) = overview
        .and_then(|v| v.get("groups"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    groups
        .iter()
        .filter_map(|group| {
            let label = group
                .get("label")
                .or_else(|| group.get("name"))
                .and_then(Value::as_str)?
                .to_owned();
            let models = group
                .get("models")
                .or_else(|| group.get("items"))?
                .as_array()?;
            let items: Vec<ModelMenuItem> = models
                .iter()
                .filter_map(|m| {
                    let id = m.get("id").and_then(Value::as_str)?.to_owned();
                    let m_label = m
                        .get("label")
                        .or_else(|| m.get("name"))
                        .and_then(Value::as_str)
                        .unwrap_or(&id)
                        .to_owned();
                    let provider = m
                        .get("provider")
                        .and_then(Value::as_str)
                        .unwrap_or(&label)
                        .to_owned();
                    let description = m
                        .get("description")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    let available = m.get("available").and_then(Value::as_bool).unwrap_or(true);
                    let selected = selected_id.map(|s| s == id).unwrap_or(false);
                    Some(ModelMenuItem {
                        id,
                        label: m_label,
                        provider,
                        description,
                        selected,
                        available,
                    })
                })
                .collect();
            if items.is_empty() {
                None
            } else {
                Some(ModelMenuGroup { label, items })
            }
        })
        .collect()
}

pub fn crew_by_activity(crew: &[Value]) -> Vec<Value> {
    let mut sorted = crew.to_vec();
    sorted.sort_by(|a, b| {
        let a_active = a.get("active").and_then(Value::as_bool).unwrap_or(false);
        let b_active = b.get("active").and_then(Value::as_bool).unwrap_or(false);
        b_active.cmp(&a_active).then_with(|| {
            let a_name = a.get("name").and_then(Value::as_str).unwrap_or("");
            let b_name = b.get("name").and_then(Value::as_str).unwrap_or("");
            a_name.cmp(b_name)
        })
    });
    sorted
}

pub fn project_state_of(detail: Option<&Value>, deploy: Option<&Value>) -> String {
    if let Some(status) = deploy
        .and_then(|v| v.get("status").or_else(|| v.get("state")))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        return status.to_ascii_lowercase();
    }
    if let Some(published) = detail
        .and_then(|v| v.get("published"))
        .and_then(Value::as_bool)
    {
        return if published { "live" } else { "draft" }.to_owned();
    }
    detail
        .and_then(|v| v.get("state").or_else(|| v.get("status")))
        .and_then(Value::as_str)
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "draft".to_owned())
}

/// Chooses headline, trailing numeric, category, and supporting columns for narrow-screen table lists.
pub fn table_list_columns(
    columns: &[(String, String, Option<String>)],
    rows: &[std::collections::HashMap<String, String>],
) -> (Option<String>, Option<String>, Option<String>, Vec<String>) {
    let mostly = |key: &str, pred: fn(&str) -> bool| -> bool {
        let vals: Vec<&str> = rows
            .iter()
            .filter_map(|r| r.get(key).map(String::as_str))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if vals.is_empty() {
            return false;
        }
        let hits = vals.iter().filter(|v| pred(v)).count();
        (hits as f64) / (vals.len() as f64) >= MOSTLY_THRESHOLD
    };

    let trailing = columns
        .iter()
        .find(|(key, label, fmt)| {
            fmt.as_deref() == Some("money") || is_amount_header(key) || is_amount_header(label)
        })
        .or_else(|| {
            columns
                .iter()
                .rev()
                .find(|(key, _, _)| mostly(key, is_numberish) && !mostly(key, is_dateish))
        })
        .map(|(k, _, _)| k.clone());

    let category = columns
        .iter()
        .find(|(key, label, _)| {
            trailing.as_deref() != Some(key.as_str())
                && (is_category_header(key) || is_category_header(label))
        })
        .map(|(k, _, _)| k.clone());

    let rest: Vec<&(String, String, Option<String>)> = columns
        .iter()
        .filter(|(k, _, _)| {
            trailing.as_deref() != Some(k.as_str()) && category.as_deref() != Some(k.as_str())
        })
        .collect();

    let headline = rest
        .iter()
        .find(|(k, _, _)| !mostly(k, is_numberish) && !mostly(k, is_dateish))
        .or_else(|| rest.first())
        .map(|(k, _, _)| k.clone())
        .or_else(|| trailing.clone())
        .or_else(|| columns.first().map(|(k, _, _)| k.clone()));

    let final_trailing = trailing.filter(|t| headline.as_deref() != Some(t.as_str()));
    let supporting = rest
        .into_iter()
        .filter(|(k, _, _)| headline.as_deref() != Some(k.as_str()))
        .map(|(k, _, _)| k.clone())
        .collect();

    (headline, final_trailing, category, supporting)
}

fn is_amount_header(raw: &str) -> bool {
    let lower = raw.to_ascii_lowercase();
    [
        "amount", "total", "price", "cost", "spent", "sum", "balance", "value", "jumlah",
        "nominal", "harga", "biaya",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
}

fn is_category_header(raw: &str) -> bool {
    matches!(
        raw.trim().to_ascii_lowercase().as_str(),
        "category" | "kategori" | "type"
    )
}

fn is_numberish(raw: &str) -> bool {
    let s = raw.trim();
    if s.is_empty() {
        return false;
    }
    let digits = s.chars().filter(char::is_ascii_digit).count();
    if digits == 0 {
        return false;
    }
    let non_num_chars = s
        .chars()
        .filter(|c| {
            !c.is_ascii_digit() && !matches!(c, '.' | ',' | '-' | ' ' | '$' | '€' | '£' | '¥')
        })
        .count();
    non_num_chars <= 4
}

fn is_dateish(raw: &str) -> bool {
    let s = raw.trim();
    if s.len() >= 10 {
        let b = s.as_bytes();
        if b[0..4].iter().all(u8::is_ascii_digit)
            && b[4] == b'-'
            && b[5..7].iter().all(u8::is_ascii_digit)
            && b[7] == b'-'
            && b[8..10].iter().all(u8::is_ascii_digit)
        {
            return true;
        }
    }
    let lower = s.to_ascii_lowercase();
    ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
        .iter()
        .any(|d| lower.starts_with(d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_plan_actions_and_urls() {
        assert_eq!(
            resolve_plan_action("pro", Some(99_000), 1000, false, "free", 100, true, &[]),
            PlanActionKind::Upgrade
        );
        assert_eq!(
            resolve_plan_action("pro", Some(99_000), 1000, false, "free", 100, false, &[]),
            PlanActionKind::PaymentsClosed
        );
        assert_eq!(
            resolve_plan_action(
                "enterprise",
                None,
                9999,
                false,
                "free",
                100,
                true,
                &["enterprise".into()]
            ),
            PlanActionKind::OnWaitlist
        );
        assert_eq!(
            share_link_url("https://api-nomi.trian.space/", "tok1"),
            "https://nomi.trian.space/shared/tok1"
        );
    }

    #[test]
    fn parses_money_cents_and_shifts_months() {
        assert_eq!(parse_amount_cents("12,345.5"), Some(1_234_550));
        assert_eq!(parse_amount_cents("100.25"), Some(10_025));
        assert_eq!(parse_amount_cents("bad"), None);
        assert_eq!(shift_year_month("2026-01", -1), Some("2025-12".into()));
        assert_eq!(shift_year_month("2026-12", 1), Some("2027-01".into()));
    }

    #[test]
    fn validates_usernames_and_builds_connectors() {
        assert_eq!(validate_username("Trian_01").unwrap(), "trian_01");
        assert!(validate_username("a").is_err());
        let (all, filtered) = build_connectors(None, "hevy");
        assert_eq!(all.len(), 4);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, "hevy");
    }
}

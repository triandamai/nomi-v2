//! What a published site's Monitor says beyond Shipyard's traffic: where visits come from, the
//! forms sent, and whether it stayed up.
//!
//! - Publishing to production puts a small script in the site's HTML pages (`with_beacon`) that
//!   reports each arrival with its referrer, and each form sent, to `POST /api/hooks/sites/:id`.
//!   Moving between the site's own pages isn't an arrival, so it isn't reported.
//! - The worker opens each live app's address every few minutes (`probe_due`) and keeps whether
//!   it answered.
//! - `extras` adds `sources`, `form_sends` and `uptime` to the metrics answer: null where nothing
//!   was ever reported or looked at, never a made-up 0.

use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_shipyard::MetricsRange;

use crate::app::AppState;

/// The marker on the injected script, so a page is never given it twice.
const BEACON_MARKER: &str = "data-nomi-visits";
/// Where the site reports, under Nomi's public address.
const BEACON_PATH: &str = "/hooks/sites";
/// The largest report taken; a real one is well under this.
const MAX_REPORT_BYTES: usize = 2048;
/// The longest referrer host kept.
const MAX_HOST_LEN: usize = 253;
/// How often each live app's address is opened.
pub const PROBE_EVERY: Duration = Duration::from_secs(5 * 60);
/// How long the address has to answer.
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);
/// How many apps one worker pass opens.
const PROBE_BATCH: i64 = 20;
/// Answers from this status up count as down.
const DOWN_FROM_STATUS: u16 = 500;
/// How long reports and looks are kept.
const RETENTION_DAYS: i32 = 30;
const HOUR_SECS: f64 = 3600.0;
const DAY_SECS: f64 = 24.0 * HOUR_SECS;
const WEEK_SECS: f64 = 7.0 * DAY_SECS;

/// The longest path kept from a beacon report.
const MAX_PATH_LEN: usize = 256;
/// The longest visitor session id kept.
const MAX_VISITOR_LEN: usize = 64;
/// The longest client error message or event name kept.
const MAX_MESSAGE_LEN: usize = 240;
/// Maximum load duration accepted (10 minutes in ms).
const MAX_DURATION_MS: i32 = 600_000;

/// The script put before `</head>`: reports arrivals (with referrer), initial and SPA pageviews,
/// form submissions, page load timing, uncaught client errors / unhandled rejections, and exposes
/// `window.__nomiAnalytics.track(name, path)` for custom events from Koda-scaffolded apps.
/// A beacon whose body has no type carries no content type, so it needs no CORS preflight and
/// isn't taken for a cross-site form post by the web app that forwards it.
pub fn snippet(report_url: &str) -> String {
    let url = serde_json::to_string(report_url).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        "<script {BEACON_MARKER}>(function(){{var u={url},ec=0,lp='';function vid(){{try{{var k='__nomi_vid',v=sessionStorage.getItem(k);if(!v){{v=Math.random().toString(36).slice(2)+Date.now().toString(36);sessionStorage.setItem(k,v)}}return v}}catch(e){{return ''}}}}var v=vid();function s(k,x){{try{{var b=Object.assign({{k:k,r:document.referrer,h:location.hostname,p:location.pathname,v:v}},x||{{}});navigator.sendBeacon(u,new Blob([JSON.stringify(b)]))}}catch(e){{}}}}function pv(){{var p=location.pathname||'/';if(p===lp)return;lp=p;s('p',{{p:p}})}}s('v');pv();var ps=history.pushState;if(ps){{history.pushState=function(){{var r=ps.apply(this,arguments);pv();return r}}}}window.addEventListener('popstate',pv);document.addEventListener('submit',function(){{s('f')}},true);window.addEventListener('load',function(){{setTimeout(function(){{try{{var n=performance.getEntriesByType&&performance.getEntriesByType('navigation')[0];if(n){{var d=Math.round((n.loadEventEnd||n.domContentLoadedEventEnd||0)-n.startTime);if(d>0)s('l',{{d:d}})}}}}catch(e){{}}}},0)}});window.addEventListener('error',function(e){{if(ec>=10)return;ec++;s('e',{{m:String(e.message||'Script error').slice(0,240)}})}});window.addEventListener('unhandledrejection',function(e){{if(ec>=10)return;ec++;var r=e.reason;s('e',{{m:String((r&&r.message)||r||'Unhandled rejection').slice(0,240)}})}});window.__nomiAnalytics={{track:function(n,p){{if(n)s('c',{{m:String(n).slice(0,120),p:p||location.pathname}})}}}}}})();</script>"
    )
}

/// Where `project_id`'s site reports, when Nomi's public address is known.
pub fn report_url(project_id: Uuid) -> Option<String> {
    crate::public_url::app_url().map(|base| format!("{base}{BEACON_PATH}/{project_id}"))
}

/// Puts the script in every HTML page that has a `</head>` and doesn't have it yet (outside
/// `node_modules`). Returns how many pages were given it.
pub fn with_beacon(files: &mut [(String, Vec<u8>)], report_url: &str) -> usize {
    let script = snippet(report_url);
    let mut given = 0;
    for (path, bytes) in files.iter_mut() {
        if !path.ends_with(".html") || path.split('/').any(|part| part == "node_modules") {
            continue;
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        if text.contains(BEACON_MARKER) {
            continue;
        }
        let Some(at) = text.to_ascii_lowercase().find("</head>") else {
            continue;
        };
        let mut out = String::with_capacity(text.len() + script.len());
        out.push_str(&text[..at]);
        out.push_str(&script);
        out.push_str(&text[at..]);
        *bytes = out.into_bytes();
        given += 1;
    }
    given
}

#[derive(Deserialize)]
struct Report {
    /// `v` arrival, `p` pageview, `f` form sent, `l` page load perf, `e` client error, `c` custom event.
    k: String,
    #[serde(default)]
    r: String,
    #[serde(default)]
    h: String,
    #[serde(default)]
    p: String,
    #[serde(default)]
    v: String,
    #[serde(default)]
    d: Option<i32>,
    #[serde(default)]
    m: String,
}

fn host_of(url: &str) -> Option<String> {
    let host = reqwest::Url::parse(url).ok()?.host_str()?.to_lowercase();
    (!host.is_empty() && host.len() <= MAX_HOST_LEN).then_some(host)
}

fn clean_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let path = trimmed.split(['?', '#']).next().unwrap_or(trimmed);
    let clipped: String = path.chars().take(MAX_PATH_LEN).collect();
    (!clipped.is_empty()).then_some(clipped)
}

fn clean_bounded(raw: &str, max: usize) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.chars().take(max).collect())
}

/// `POST /api/hooks/sites/:project_id`: a published site's report, unauthenticated (it's the
/// visitor's browser). Always 204, so a bad report teaches nothing.
pub async fn report(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
    body: Bytes,
) -> StatusCode {
    if body.len() > MAX_REPORT_BYTES {
        return StatusCode::NO_CONTENT;
    }
    let Ok(report) = serde_json::from_slice::<Report>(&body) else {
        return StatusCode::NO_CONTENT;
    };
    let referrer = host_of(&report.r);
    let path = clean_path(&report.p);
    let visitor_id = clean_bounded(&report.v, MAX_VISITOR_LEN);
    let (kind, duration_ms, error_message) = match report.k.as_str() {
        "v" => {
            // A move between the site's own pages isn't an arrival.
            if referrer
                .as_deref()
                .is_some_and(|r| r.eq_ignore_ascii_case(report.h.trim()))
            {
                return StatusCode::NO_CONTENT;
            }
            ("visit", None, None)
        }
        "p" => ("pageview", None, None),
        "f" => ("form", None, None),
        "l" => {
            let Some(ms) = report.d.filter(|d| *d > 0 && *d <= MAX_DURATION_MS) else {
                return StatusCode::NO_CONTENT;
            };
            ("perf", Some(ms), None)
        }
        "e" => {
            let Some(msg) = clean_bounded(&report.m, MAX_MESSAGE_LEN) else {
                return StatusCode::NO_CONTENT;
            };
            ("error", None, Some(msg))
        }
        "c" => {
            let Some(name) = clean_bounded(&report.m, 120) else {
                return StatusCode::NO_CONTENT;
            };
            ("event", None, Some(name))
        }
        _ => return StatusCode::NO_CONTENT,
    };
    let result = sqlx::query(
        "INSERT INTO site_hits (project_id, kind, referrer_host, path, duration_ms, visitor_id, error_message) \
         SELECT id, $2, $3, $4, $5, $6, $7 FROM projects WHERE id = $1 AND (shipyard_app IS NOT NULL OR cf_script_name IS NOT NULL)",
    )
    .bind(project_id)
    .bind(kind)
    .bind(if kind == "visit" { referrer } else { None })
    .bind(path)
    .bind(duration_ms)
    .bind(visitor_id)
    .bind(error_message)
    .execute(&state.pool)
    .await;
    if let Err(e) = result {
        tracing::warn!(error = %e, %project_id, "couldn't keep a site's report");
    }
    StatusCode::NO_CONTENT
}

/// The source a referrer's host is shown as: the big ones by name, the rest by host.
pub fn source_name(host: Option<&str>) -> String {
    let Some(host) = host
        .map(|h| h.trim_start_matches("www.").to_lowercase())
        .filter(|h| !h.is_empty())
    else {
        return "Direct".to_string();
    };
    let is = |names: &[&str]| {
        names
            .iter()
            .any(|n| host == *n || host.ends_with(&format!(".{n}")))
    };
    let named = if is(&["instagram.com"]) {
        "Instagram"
    } else if host.starts_with("google.") || host.contains(".google.") {
        "Google search"
    } else if is(&["whatsapp.com", "whatsapp.net", "wa.me"]) {
        "WhatsApp"
    } else if is(&["facebook.com", "fb.com", "fb.me"]) {
        "Facebook"
    } else if is(&["t.co", "twitter.com", "x.com"]) {
        "X"
    } else if is(&["tiktok.com"]) {
        "TikTok"
    } else if is(&["linkedin.com", "lnkd.in"]) {
        "LinkedIn"
    } else if is(&["bing.com"]) {
        "Bing search"
    } else if is(&["duckduckgo.com"]) {
        "DuckDuckGo"
    } else {
        return host;
    };
    named.to_string()
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Source {
    pub name: String,
    pub share: f64,
}

/// Visits grouped by source, largest share first.
pub fn group_sources(counts: &[(Option<String>, i64)]) -> Vec<Source> {
    let total: i64 = counts.iter().map(|(_, n)| n).sum();
    if total == 0 {
        return Vec::new();
    }
    let mut grouped: Vec<(String, i64)> = Vec::new();
    for (host, n) in counts {
        let name = source_name(host.as_deref());
        match grouped.iter_mut().find(|(g, _)| *g == name) {
            Some((_, sum)) => *sum += n,
            None => grouped.push((name, *n)),
        }
    }
    grouped.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    grouped
        .into_iter()
        .map(|(name, n)| Source {
            name,
            share: n as f64 / total as f64,
        })
        .collect()
}

fn range_secs(range: MetricsRange) -> f64 {
    match range {
        MetricsRange::Hour => HOUR_SECS,
        MetricsRange::Day => DAY_SECS,
        MetricsRange::Week => WEEK_SECS,
    }
}

#[derive(Serialize, Debug, PartialEq)]
pub struct TopPage {
    pub path: String,
    pub views: i64,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct ClientErrorSummary {
    pub message: String,
    pub path: Option<String>,
    pub count: i64,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

/// `sources`, `form_sends`, `uptime`, `pageviews`, `unique_visitors`, `top_pages`,
/// `client_error_count`, `client_errors`, and `p95_load_ms` over `range`, as Nomi measured them.
pub async fn extras(
    pool: &PgPool,
    project_id: Uuid,
    range: MetricsRange,
) -> Result<Value, sqlx::Error> {
    let secs = range_secs(range);
    let reported: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM site_hits WHERE project_id = $1)")
            .bind(project_id)
            .fetch_one(pool)
            .await?;
    let (
        sources,
        form_sends,
        pageviews,
        unique_visitors,
        top_pages,
        client_error_count,
        client_errors,
        p95_load_ms,
    ) = if reported {
        let counts: Vec<(Option<String>, i64)> = sqlx::query_as(
            "SELECT referrer_host, count(*) FROM site_hits WHERE project_id = $1 AND kind = 'visit' \
             AND at > now() - make_interval(secs => $2) GROUP BY referrer_host",
        )
        .bind(project_id)
        .bind(secs)
        .fetch_all(pool)
        .await?;
        let forms: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM site_hits WHERE project_id = $1 AND kind = 'form' \
             AND at > now() - make_interval(secs => $2)",
        )
        .bind(project_id)
        .bind(secs)
        .fetch_one(pool)
        .await?;
        let pv_count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM site_hits WHERE project_id = $1 AND kind = 'pageview' \
             AND at > now() - make_interval(secs => $2)",
        )
        .bind(project_id)
        .bind(secs)
        .fetch_one(pool)
        .await?;
        let visit_count: i64 = counts.iter().map(|(_, n)| *n).sum();
        let distinct_visitors: i64 = sqlx::query_scalar(
            "SELECT count(DISTINCT visitor_id) FROM site_hits \
             WHERE project_id = $1 AND kind IN ('visit', 'pageview') AND visitor_id IS NOT NULL \
               AND at > now() - make_interval(secs => $2)",
        )
        .bind(project_id)
        .bind(secs)
        .fetch_one(pool)
        .await?;
        let effective_pageviews = if pv_count > 0 { pv_count } else { visit_count };
        let effective_visitors = if distinct_visitors > 0 {
            distinct_visitors
        } else {
            visit_count
        };
        let pages_rows: Vec<(String, i64)> = sqlx::query_as(
            "SELECT COALESCE(NULLIF(path, ''), '/') AS p, count(*) AS c FROM site_hits \
             WHERE project_id = $1 AND kind = 'pageview' AND at > now() - make_interval(secs => $2) \
             GROUP BY p ORDER BY c DESC, p ASC LIMIT 10",
        )
        .bind(project_id)
        .bind(secs)
        .fetch_all(pool)
        .await?;
        let pages: Vec<TopPage> = pages_rows
            .into_iter()
            .map(|(path, views)| TopPage { path, views })
            .collect();
        let error_total: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM site_hits WHERE project_id = $1 AND kind = 'error' \
             AND at > now() - make_interval(secs => $2)",
        )
        .bind(project_id)
        .bind(secs)
        .fetch_one(pool)
        .await?;
        let error_rows: Vec<(String, Option<String>, i64, chrono::DateTime<chrono::Utc>)> =
            sqlx::query_as(
                "SELECT error_message, path, count(*), max(at) FROM site_hits \
                 WHERE project_id = $1 AND kind = 'error' AND error_message IS NOT NULL \
                   AND at > now() - make_interval(secs => $2) \
                 GROUP BY error_message, path ORDER BY count(*) DESC, max(at) DESC LIMIT 10",
            )
            .bind(project_id)
            .bind(secs)
            .fetch_all(pool)
            .await?;
        let errors: Vec<ClientErrorSummary> = error_rows
            .into_iter()
            .map(|(message, path, count, last_seen)| ClientErrorSummary {
                message,
                path,
                count,
                last_seen,
            })
            .collect();
        let p95_load: Option<f64> = sqlx::query_scalar(
            "SELECT percentile_cont(0.95) WITHIN GROUP (ORDER BY duration_ms) FROM site_hits \
             WHERE project_id = $1 AND kind = 'perf' AND duration_ms IS NOT NULL \
               AND at > now() - make_interval(secs => $2)",
        )
        .bind(project_id)
        .bind(secs)
        .fetch_one(pool)
        .await?;
        let p95_val = p95_load
            .map(|v| json!(v.round() as i64))
            .unwrap_or(Value::Null);
        (
            json!(group_sources(&counts)),
            json!(forms),
            json!(effective_pageviews),
            json!(effective_visitors),
            json!(pages),
            json!(error_total),
            json!(errors),
            p95_val,
        )
    } else {
        (
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
        )
    };
    let (up, total, since): (i64, i64, Option<chrono::DateTime<chrono::Utc>>) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE up AND checked_at > now() - make_interval(secs => $2)), \
                count(*) FILTER (WHERE checked_at > now() - make_interval(secs => $2)), min(checked_at) \
         FROM site_uptime_checks WHERE project_id = $1",
    )
    .bind(project_id)
    .bind(secs)
    .fetch_one(pool)
    .await?;
    let uptime = if total > 0 {
        json!({ "share": up as f64 / total as f64, "since": since })
    } else {
        Value::Null
    };
    Ok(json!({
        "sources": sources,
        "form_sends": form_sends,
        "uptime": uptime,
        "pageviews": pageviews,
        "unique_visitors": unique_visitors,
        "top_pages": top_pages,
        "client_error_count": client_error_count,
        "client_errors": client_errors,
        "p95_load_ms": p95_load_ms,
    }))
}

/// Fills in what Shipyard's or Cloudflare's own answer doesn't carry.
pub fn merge(metrics: &mut Value, extras: Value) {
    let (Value::Object(target), Value::Object(extras)) = (metrics, extras) else {
        return;
    };
    let fallback_visitors = extras.get("unique_visitors").cloned().filter(|v| !v.is_null());
    let fallback_p95 = extras.get("p95_load_ms").cloned().filter(|v| !v.is_null());
    for (key, value) in extras {
        if target.get(&key).is_none_or(Value::is_null) {
            target.insert(key, value);
        }
    }
    if let Some(Value::Object(totals)) = target.get_mut("totals") {
        if totals.get("visitors").is_none_or(Value::is_null) {
            if let Some(v) = fallback_visitors {
                totals.insert("visitors".to_string(), v);
            }
        }
        if totals.get("p95_ms").is_none_or(Value::is_null) {
            if let Some(p) = fallback_p95 {
                totals.insert("p95_ms".to_string(), p);
            }
        }
    }
}

/// The worker's pass: opens the address of each live app not looked at in the last
/// `PROBE_EVERY`, and keeps whether it answered. Returns how many it opened.
pub async fn probe_due(pool: &PgPool, http: &reqwest::Client) -> usize {
    let due: Vec<(Uuid, String)> = match sqlx::query_as(
        "SELECT p.id, lp.url FROM projects p \
         JOIN LATERAL (SELECT url FROM project_publishes WHERE project_id = p.id AND environment = 'production' \
                       AND status = 'succeeded' AND url IS NOT NULL ORDER BY created_at DESC LIMIT 1) lp ON true \
         WHERE (p.shipyard_app IS NOT NULL OR p.cf_script_name IS NOT NULL) \
           AND NOT EXISTS (SELECT 1 FROM site_uptime_checks c WHERE c.project_id = p.id AND c.checked_at > now() - make_interval(secs => $1)) \
         LIMIT $2",
    )
    .bind(PROBE_EVERY.as_secs_f64())
    .bind(PROBE_BATCH)
    .fetch_all(pool)
    .await
    {
        Ok(due) => due,
        Err(e) => {
            tracing::warn!(error = %e, "uptime: couldn't list the apps due a look");
            return 0;
        }
    };
    for (project_id, url) in &due {
        let status = match http.get(url).timeout(PROBE_TIMEOUT).send().await {
            Ok(response) => Some(response.status().as_u16()),
            Err(_) => None,
        };
        let up = status.is_some_and(|s| s < DOWN_FROM_STATUS);
        if let Err(e) = sqlx::query(
            "INSERT INTO site_uptime_checks (project_id, up, status) VALUES ($1, $2, $3)",
        )
        .bind(project_id)
        .bind(up)
        .bind(status.map(i32::from))
        .execute(pool)
        .await
        {
            tracing::warn!(error = %e, %project_id, "uptime: couldn't keep a look");
        }
    }
    let _ = sqlx::query(
        "DELETE FROM site_uptime_checks WHERE checked_at < now() - make_interval(days => $1)",
    )
    .bind(RETENTION_DAYS)
    .execute(pool)
    .await;
    let _ = sqlx::query("DELETE FROM site_hits WHERE at < now() - make_interval(days => $1)")
        .bind(RETENTION_DAYS)
        .execute(pool)
        .await;
    due.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn referrers_group_into_sources() {
        assert_eq!(source_name(None), "Direct");
        assert_eq!(source_name(Some("l.instagram.com")), "Instagram");
        assert_eq!(source_name(Some("www.google.co.id")), "Google search");
        assert_eq!(source_name(Some("wa.me")), "WhatsApp");
        assert_eq!(source_name(Some("m.facebook.com")), "Facebook");
        assert_eq!(source_name(Some("www.kompas.com")), "kompas.com");
        let grouped = group_sources(&[
            (Some("l.instagram.com".into()), 2),
            (Some("instagram.com".into()), 1),
            (None, 1),
        ]);
        assert_eq!(
            grouped,
            vec![
                Source {
                    name: "Instagram".into(),
                    share: 0.75
                },
                Source {
                    name: "Direct".into(),
                    share: 0.25
                }
            ]
        );
        assert!(group_sources(&[]).is_empty());
    }

    #[test]
    fn pages_get_the_script_once() {
        let mut files = vec![
            (
                "index.html".to_string(),
                b"<html><HEAD><title>a</title></HEAD><body></body></html>".to_vec(),
            ),
            ("about/index.html".to_string(), b"<p>no head</p>".to_vec()),
            (
                "node_modules/x/index.html".to_string(),
                b"<head></head>".to_vec(),
            ),
            ("app.js".to_string(), b"</head>".to_vec()),
        ];
        assert_eq!(
            with_beacon(&mut files, "https://nomi.test/hooks/sites/1"),
            1
        );
        let page = String::from_utf8(files[0].1.clone()).unwrap();
        assert!(
            page.contains("\"https://nomi.test/hooks/sites/1\"")
                && page.contains("window.__nomiAnalytics")
                && page.contains("unhandledrejection")
                && page.ends_with("</HEAD><body></body></html>"),
            "{page}"
        );
        assert_eq!(
            with_beacon(&mut files, "https://nomi.test/hooks/sites/1"),
            0,
            "never twice"
        );
    }

    #[test]
    fn shipyards_own_numbers_win() {
        let mut metrics = json!({ "totals": { "visitors": null, "p95_ms": null }, "uptime": { "share": 1.0 } });
        merge(
            &mut metrics,
            json!({
                "sources": [],
                "uptime": null,
                "form_sends": 2,
                "unique_visitors": 14,
                "p95_load_ms": 310
            }),
        );
        assert_eq!(metrics["uptime"], json!({ "share": 1.0 }));
        assert_eq!(metrics["form_sends"], json!(2));
        assert_eq!(metrics["totals"]["visitors"], json!(14));
        assert_eq!(metrics["totals"]["p95_ms"], json!(310));
    }

    #[test]
    fn clean_path_strips_query_and_fragment() {
        assert_eq!(clean_path("/pricing?ref=x#top"), Some("/pricing".to_string()));
        assert_eq!(clean_path("   "), None);
    }
}

//! Project Analytics: visitor behavior, pageviews, bounce rate, average duration, time series,
//! top pages, and referrer breakdown powered by `site_hits`.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{internal, project_role, ApiError};
use crate::routes::project_seo::user_plan_info;
use crate::routes::site_visits::source_name;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalyticsRange {
    Hours24,
    Days7,
    Days30,
    Days90,
}

impl AnalyticsRange {
    pub fn parse(raw: Option<&str>) -> Option<Self> {
        match raw.unwrap_or("7d").trim().to_ascii_lowercase().as_str() {
            "24h" | "1d" => Some(Self::Hours24),
            "7d" => Some(Self::Days7),
            "30d" => Some(Self::Days30),
            "90d" => Some(Self::Days90),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Hours24 => "24h",
            Self::Days7 => "7d",
            Self::Days30 => "30d",
            Self::Days90 => "90d",
        }
    }

    pub fn is_extended(self) -> bool {
        matches!(self, Self::Days30 | Self::Days90)
    }

    pub fn window_secs(self) -> i64 {
        match self {
            Self::Hours24 => 24 * 3600,
            Self::Days7 => 7 * 24 * 3600,
            Self::Days30 => 30 * 24 * 3600,
            Self::Days90 => 90 * 24 * 3600,
        }
    }

    pub fn bucket_count(self) -> usize {
        match self {
            Self::Hours24 => 8,
            Self::Days7 => 8,
            Self::Days30 => 10,
            Self::Days90 => 10,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct AnalyticsQuery {
    pub range: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AnalyticsSeriesPoint {
    pub timestamp: DateTime<Utc>,
    pub label: String,
    pub visitors: i64,
    pub pageviews: i64,
    pub bounce_rate: f64,
    pub avg_duration_secs: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AnalyticsPageRow {
    pub path: String,
    pub views: i64,
    pub visitors: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AnalyticsReferrerRow {
    pub name: String,
    pub visitors: i64,
    pub share: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ProjectAnalyticsOverview {
    pub range: String,
    pub visitors: i64,
    pub pageviews: i64,
    pub bounce_rate: f64,
    pub avg_duration_secs: i64,
    pub series: Vec<AnalyticsSeriesPoint>,
    pub pages: Vec<AnalyticsPageRow>,
    pub referrers: Vec<AnalyticsReferrerRow>,
    pub can_use_extended_ranges: bool,
    pub plan_slug: String,
    pub plan_name: String,
}

#[derive(Debug, Clone)]
pub struct HitSample {
    pub kind: String,
    pub referrer_host: Option<String>,
    pub path: Option<String>,
    pub duration_ms: Option<i32>,
    pub visitor_id: Option<String>,
    pub at: DateTime<Utc>,
}

fn format_bucket_label(ts: DateTime<Utc>, range: AnalyticsRange) -> String {
    match range {
        AnalyticsRange::Hours24 => ts.format("%b %-d, %-I %p").to_string(),
        AnalyticsRange::Days7 => ts.format("%b %-d, %-I %p").to_string(),
        AnalyticsRange::Days30 | AnalyticsRange::Days90 => ts.format("%b %-d").to_string(),
    }
}

pub fn aggregate_hits(
    hits: &[HitSample],
    range: AnalyticsRange,
    now: DateTime<Utc>,
) -> (
    i64,
    i64,
    f64,
    i64,
    Vec<AnalyticsSeriesPoint>,
    Vec<AnalyticsPageRow>,
    Vec<AnalyticsReferrerRow>,
) {
    let window_secs = range.window_secs();
    let start = now - Duration::seconds(window_secs);
    let buckets = range.bucket_count();
    let step_secs = (window_secs as f64 / (buckets.saturating_sub(1).max(1) as f64)).max(1.0);

    let mut pageview_total = 0i64;
    let mut visit_total = 0i64;
    let mut visitor_hits: std::collections::HashMap<String, (i64, DateTime<Utc>, DateTime<Utc>)> =
        std::collections::HashMap::new();
    let mut page_map: std::collections::HashMap<String, (i64, std::collections::HashSet<String>)> =
        std::collections::HashMap::new();
    let mut ref_map: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    let mut perf_durations_ms: Vec<i64> = Vec::new();

    let mut bucket_pv = vec![0i64; buckets];
    let mut bucket_visits = vec![0i64; buckets];
    let mut bucket_visitors: Vec<std::collections::HashSet<String>> =
        (0..buckets).map(|_| std::collections::HashSet::new()).collect();
    let mut bucket_visitor_counts: Vec<std::collections::HashMap<String, i64>> =
        (0..buckets).map(|_| std::collections::HashMap::new()).collect();

    for hit in hits {
        if hit.at < start || hit.at > now {
            continue;
        }
        let offset = (hit.at - start).num_seconds().max(0) as f64;
        let idx = ((offset / step_secs).floor() as usize).min(buckets - 1);

        if hit.kind == "perf" {
            if let Some(ms) = hit.duration_ms {
                if ms > 0 {
                    perf_durations_ms.push(ms as i64);
                }
            }
            continue;
        }

        if hit.kind == "visit" {
            visit_total += 1;
            bucket_visits[idx] += 1;
            let src = source_name(hit.referrer_host.as_deref());
            *ref_map.entry(src).or_insert(0) += 1;
        }

        if hit.kind == "pageview" {
            pageview_total += 1;
            bucket_pv[idx] += 1;
            let path = hit
                .path
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("/")
                .to_string();
            let entry = page_map
                .entry(path)
                .or_insert_with(|| (0, std::collections::HashSet::new()));
            entry.0 += 1;
            if let Some(vid) = hit.visitor_id.as_deref().filter(|s| !s.is_empty()) {
                entry.1.insert(vid.to_string());
            }
        }

        if hit.kind == "visit" || hit.kind == "pageview" {
            if let Some(vid) = hit.visitor_id.as_deref().filter(|s| !s.is_empty()) {
                bucket_visitors[idx].insert(vid.to_string());
                if hit.kind == "pageview" {
                    *bucket_visitor_counts[idx].entry(vid.to_string()).or_insert(0) += 1;
                }
                let entry = visitor_hits
                    .entry(vid.to_string())
                    .or_insert((0, hit.at, hit.at));
                if hit.kind == "pageview" {
                    entry.0 += 1;
                }
                if hit.at < entry.1 {
                    entry.1 = hit.at;
                }
                if hit.at > entry.2 {
                    entry.2 = hit.at;
                }
            }
        }
    }

    let effective_pageviews = if pageview_total > 0 {
        pageview_total
    } else {
        visit_total
    };
    let effective_visitors = if !visitor_hits.is_empty() {
        visitor_hits.len() as i64
    } else {
        visit_total
    };

    let bounce_rate = if !visitor_hits.is_empty() {
        let single = visitor_hits.values().filter(|(pv, _, _)| *pv <= 1).count() as f64;
        ((single / visitor_hits.len() as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    let session_durations: Vec<i64> = visitor_hits
        .values()
        .map(|(_, first, last)| (*last - *first).num_seconds().max(0))
        .filter(|s| *s > 0)
        .collect();
    let avg_duration_secs = if !session_durations.is_empty() {
        session_durations.iter().sum::<i64>() / session_durations.len() as i64
    } else if !perf_durations_ms.is_empty() {
        (perf_durations_ms.iter().sum::<i64>() / perf_durations_ms.len() as i64) / 1000
    } else {
        0
    };

    let mut series = Vec::with_capacity(buckets);
    for i in 0..buckets {
        let ts = start + Duration::seconds((i as f64 * step_secs).round() as i64);
        let pv = if bucket_pv[i] > 0 {
            bucket_pv[i]
        } else {
            bucket_visits[i]
        };
        let vis = if !bucket_visitors[i].is_empty() {
            bucket_visitors[i].len() as i64
        } else {
            bucket_visits[i]
        };
        let b_rate = if !bucket_visitor_counts[i].is_empty() {
            let single = bucket_visitor_counts[i]
                .values()
                .filter(|c| **c <= 1)
                .count() as f64;
            ((single / bucket_visitor_counts[i].len() as f64) * 1000.0).round() / 10.0
        } else {
            0.0
        };
        series.push(AnalyticsSeriesPoint {
            timestamp: ts,
            label: format_bucket_label(ts, range),
            visitors: vis,
            pageviews: pv,
            bounce_rate: b_rate,
            avg_duration_secs: if vis > 0 { avg_duration_secs } else { 0 },
        });
    }

    let mut pages: Vec<AnalyticsPageRow> = page_map
        .into_iter()
        .map(|(path, (views, vids))| AnalyticsPageRow {
            path,
            views,
            visitors: if !vids.is_empty() { vids.len() as i64 } else { views },
        })
        .collect();
    pages.sort_by(|a, b| b.views.cmp(&a.views).then_with(|| a.path.cmp(&b.path)));
    pages.truncate(10);

    let ref_total: i64 = ref_map.values().sum();
    let mut referrers: Vec<AnalyticsReferrerRow> = ref_map
        .into_iter()
        .map(|(name, visitors)| AnalyticsReferrerRow {
            name,
            visitors,
            share: if ref_total > 0 {
                ((visitors as f64 / ref_total as f64) * 1000.0).round() / 10.0
            } else {
                0.0
            },
        })
        .collect();
    referrers.sort_by(|a, b| b.visitors.cmp(&a.visitors).then_with(|| a.name.cmp(&b.name)));
    referrers.truncate(10);

    (
        effective_visitors,
        effective_pageviews,
        bounce_rate,
        avg_duration_secs,
        series,
        pages,
        referrers,
    )
}

/// `GET /api/projects/:id/analytics?range=24h|7d|30d|90d`
pub async fn get_analytics(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<AnalyticsQuery>,
) -> Result<Json<ProjectAnalyticsOverview>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let Some(range) = AnalyticsRange::parse(query.range.as_deref()) else {
        return Err((
            StatusCode::BAD_REQUEST,
            "range must be 24h, 7d, 30d, or 90d".to_string(),
        ));
    };
    let is_admin = claims.has_permission("admin", "plans", "view");
    let (can_use_extended_ranges, plan_slug, plan_name) =
        user_plan_info(&state.pool, claims.sub, is_admin).await;

    if range.is_extended() && !can_use_extended_ranges {
        return Err((
            StatusCode::FORBIDDEN,
            "Upgrade your plan to view 30-day and 90-day analytics.".to_string(),
        ));
    }

    let secs = range.window_secs() as f64;
    let rows: Vec<(
        String,
        Option<String>,
        Option<String>,
        Option<i32>,
        Option<String>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        "SELECT kind, referrer_host, path, duration_ms, visitor_id, at \
         FROM site_hits \
         WHERE project_id = $1 AND kind IN ('visit', 'pageview', 'perf') \
           AND at > now() - make_interval(secs => $2) \
         ORDER BY at ASC LIMIT 50000",
    )
    .bind(project_id)
    .bind(secs)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load project analytics"))?;

    let samples: Vec<HitSample> = rows
        .into_iter()
        .map(|r| HitSample {
            kind: r.0,
            referrer_host: r.1,
            path: r.2,
            duration_ms: r.3,
            visitor_id: r.4,
            at: r.5,
        })
        .collect();

    let (visitors, pageviews, bounce_rate, avg_duration_secs, series, pages, referrers) =
        aggregate_hits(&samples, range, Utc::now());

    Ok(Json(ProjectAnalyticsOverview {
        range: range.key().to_string(),
        visitors,
        pageviews,
        bounce_rate,
        avg_duration_secs,
        series,
        pages,
        referrers,
        can_use_extended_ranges,
        plan_slug,
        plan_name,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ranges_and_identifies_extended_tiers() {
        assert_eq!(AnalyticsRange::parse(None), Some(AnalyticsRange::Days7));
        assert_eq!(AnalyticsRange::parse(Some("24h")), Some(AnalyticsRange::Hours24));
        assert!(!AnalyticsRange::Days7.is_extended());
        assert!(AnalyticsRange::Days30.is_extended());
        assert!(AnalyticsRange::Days90.is_extended());
        assert_eq!(AnalyticsRange::parse(Some("365d")), None);
    }

    #[test]
    fn aggregates_visitors_pageviews_bounce_rate_pages_and_referrers() {
        let now = Utc::now();
        let samples = vec![
            HitSample {
                kind: "visit".to_string(),
                referrer_host: Some("google.com".to_string()),
                path: Some("/".to_string()),
                duration_ms: None,
                visitor_id: Some("v1".to_string()),
                at: now - Duration::hours(4),
            },
            HitSample {
                kind: "pageview".to_string(),
                referrer_host: None,
                path: Some("/".to_string()),
                duration_ms: None,
                visitor_id: Some("v1".to_string()),
                at: now - Duration::hours(4),
            },
            HitSample {
                kind: "pageview".to_string(),
                referrer_host: None,
                path: Some("/menu".to_string()),
                duration_ms: None,
                visitor_id: Some("v1".to_string()),
                at: now - Duration::hours(4) + Duration::seconds(90),
            },
            HitSample {
                kind: "visit".to_string(),
                referrer_host: None,
                path: Some("/".to_string()),
                duration_ms: None,
                visitor_id: Some("v2".to_string()),
                at: now - Duration::hours(1),
            },
            HitSample {
                kind: "pageview".to_string(),
                referrer_host: None,
                path: Some("/".to_string()),
                duration_ms: None,
                visitor_id: Some("v2".to_string()),
                at: now - Duration::hours(1),
            },
        ];

        let (visitors, pageviews, bounce_rate, avg_duration, series, pages, referrers) =
            aggregate_hits(&samples, AnalyticsRange::Days7, now);

        assert_eq!(visitors, 2);
        assert_eq!(pageviews, 3);
        assert_eq!(bounce_rate, 50.0);
        assert_eq!(avg_duration, 90);
        assert_eq!(series.len(), 8);
        assert_eq!(pages[0].path, "/");
        assert_eq!(pages[0].views, 2);
        assert_eq!(referrers.len(), 2);
    }
}

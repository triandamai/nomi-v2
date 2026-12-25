use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    FirstWord,
    Opened,
    PreviewRunning,
    FirstPage,
    FirstSeen,
    FirstVersion,
}

impl Moment {
    fn column(self) -> &'static str {
        match self {
            Moment::FirstWord => "first_word_at",
            Moment::Opened => "opened_at",
            Moment::PreviewRunning => "preview_at",
            Moment::FirstPage => "first_page_at",
            Moment::FirstSeen => "first_seen_at",
            Moment::FirstVersion => "first_version_at",
        }
    }
}

pub async fn prompted(conn: &mut PgConnection, session_id: Uuid, turn_job_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO build_journeys (project_id) SELECT p.id FROM projects p \
         WHERE p.id = chat_project($1) AND p.session_id = $1 AND p.kind = 'web' \
           AND NOT EXISTS (SELECT 1 FROM turn_jobs j WHERE j.session_id = $1 AND j.id <> $2) \
         ON CONFLICT DO NOTHING",
    )
    .bind(session_id)
    .bind(turn_job_id)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn mark(conn: &mut PgConnection, project_id: Uuid, moment: Moment) {
    mark_at(conn, project_id, moment, Utc::now()).await;
}

pub async fn mark_at(conn: &mut PgConnection, project_id: Uuid, moment: Moment, at: DateTime<Utc>) {
    let column = moment.column();
    let marked = sqlx::query(&format!("UPDATE build_journeys SET {column} = GREATEST($2, prompted_at) WHERE project_id = $1 AND {column} IS NULL"))
        .bind(project_id)
        .bind(at)
        .execute(conn)
        .await;
    if let Err(e) = marked {
        tracing::warn!(%project_id, ?moment, error = %e, "couldn't keep a moment of the build");
    }
}

pub async fn stopped(conn: &mut PgConnection, project_id: Uuid) {
    let counted = sqlx::query("UPDATE build_journeys SET stops = stops + 1 WHERE project_id = $1 AND first_version_at IS NULL").bind(project_id).execute(conn).await;
    if let Err(e) = counted {
        tracing::warn!(%project_id, error = %e, "couldn't count a stop of the build");
    }
}

pub fn is_page(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.split('.').next().unwrap_or(name);
    let in_pages = path.split('/').any(|folder| folder == "pages" || folder == "routes");
    match name.rsplit('.').next() {
        Some("html") => !["src/", "static/", "public/"].iter().any(|folder| path.starts_with(folder)),
        Some("svelte") => name == "+page.svelte" || stem == "App",
        Some("tsx" | "jsx" | "vue" | "astro") => stem == "page" || stem == "App" || in_pages && !stem.starts_with('_'),
        _ => false,
    }
}

pub fn page_address(path: &str) -> Option<String> {
    if !is_page(path) {
        return None;
    }
    let Some(folders) = path.strip_prefix("src/routes/").and_then(|rest| rest.strip_suffix("+page.svelte")) else {
        return matches!(path.rsplit_once('/').map_or(path, |(_, name)| name).split('.').next(), Some("App" | "index")).then(|| "/".to_string());
    };
    let shown: Vec<&str> = folders.split('/').filter(|folder| !folder.is_empty() && !folder.starts_with('(')).collect();
    (!shown.iter().any(|folder| folder.contains('['))).then(|| format!("/{}", shown.join("/")))
}

#[cfg(test)]
mod tests {
    use super::{is_page, page_address};

    #[test]
    fn a_page_file_is_opened_at_its_own_address() {
        for (file, address) in [
            ("src/routes/+page.svelte", Some("/")),
            ("src/routes/(app)/kasir/+page.svelte", Some("/kasir")),
            ("src/routes/laporan/harian/+page.svelte", Some("/laporan/harian")),
            ("src/routes/pesanan/[id]/+page.svelte", None),
            ("src/App.tsx", Some("/")),
            ("index.html", Some("/")),
            ("src/lib/Struk.svelte", None),
        ] {
            assert_eq!(page_address(file).as_deref(), address, "{file}");
        }
    }

    #[test]
    fn a_page_is_what_a_person_can_open() {
        for page in ["index.html", "src/App.tsx", "src/routes/+page.svelte", "src/routes/menu/+page.svelte", "app/menu/page.tsx", "src/pages/Laporan.tsx"] {
            assert!(is_page(page), "{page}");
        }
        for part in ["src/app.html", "static/pay.html", "src/components/Cart.tsx", "src/routes/+layout.svelte", "src/pages/_app.tsx", "package.json", "src/lib/api.ts", "src/pages/menu.css"] {
            assert!(!is_page(part), "{part}");
        }
    }
}

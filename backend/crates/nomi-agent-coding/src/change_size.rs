use sqlx::PgConnection;
use uuid::Uuid;

use nomi_storage::ProjectStore;

use crate::files::{as_text, version_blob_key};

const SMALL_AT_MOST: usize = 3;
const DATABASE_PATHS: [&str; 4] = ["migration", ".sql", "schema.", "/db/"];
const MONEY_OR_SIGN_IN_PATHS: [&str; 12] = ["login", "signin", "sign-in", "sign_in", "signup", "sign-up", "auth", "session", "password", "payment", "checkout", "pembayaran"];
const MONEY_OR_SIGN_IN_CODE: [&str; 12] = ["password", "cookies.set", "signin(", "signup(", "createsession", "bcrypt", "argon2", "midtrans", "xendit", "stripe", "ipaymu", "tripay"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeSize {
    Small,
    Large,
}

#[derive(Debug, Clone)]
pub struct ChangedFile {
    pub path: String,
    pub text: Option<String>,
}

pub fn change_size(changed: &[ChangedFile]) -> ChangeSize {
    let has = |text: &str, words: &[&str]| {
        let text = text.to_lowercase();
        words.iter().any(|word| text.contains(word))
    };
    let risky = |file: &ChangedFile| has(&file.path, &DATABASE_PATHS) || has(&file.path, &MONEY_OR_SIGN_IN_PATHS) || file.text.as_deref().is_some_and(|text| has(text, &MONEY_OR_SIGN_IN_CODE));
    if changed.len() > SMALL_AT_MOST || changed.iter().any(risky) { ChangeSize::Large } else { ChangeSize::Small }
}

pub async fn latest_change(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid) -> Result<ChangeSize, sqlx::Error> {
    let changed: Vec<(String, Option<String>)> = sqlx::query_as(
        "WITH now AS (SELECT max(version) AS version FROM project_versions WHERE project_id = $1), \
              before AS (SELECT max(v.version) AS version FROM project_versions v, now WHERE v.project_id = $1 AND v.version < now.version), \
              new AS (SELECT f.path, f.blob_sha FROM project_version_files f, now WHERE f.project_id = $1 AND f.version = now.version), \
              old AS (SELECT f.path, f.blob_sha FROM project_version_files f, before WHERE f.project_id = $1 AND f.version = before.version) \
         SELECT COALESCE(new.path, old.path), COALESCE(new.blob_sha, old.blob_sha) FROM new FULL JOIN old ON new.path = old.path WHERE new.blob_sha IS DISTINCT FROM old.blob_sha",
    )
    .bind(project_id)
    .fetch_all(conn)
    .await?;
    let read_all = changed.len() <= SMALL_AT_MOST;
    let mut files = Vec::new();
    for (path, sha) in changed {
        let key = sha.filter(|_| read_all).map(|sha| version_blob_key(project_id, &sha));
        let text = match key {
            Some(key) => storage.get_bytes(&key).await.ok().flatten().and_then(as_text),
            None => None,
        };
        files.push(ChangedFile { path, text });
    }
    Ok(change_size(&files))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(files: &[(&str, &str)]) -> ChangeSize {
        change_size(&files.iter().map(|(path, text)| ChangedFile { path: path.to_string(), text: Some(text.to_string()) }).collect::<Vec<_>>())
    }

    #[test]
    fn a_few_pages_are_a_small_change() {
        assert_eq!(size(&[]), ChangeSize::Small);
        assert_eq!(size(&[("src/routes/+page.svelte", "<h1>Stok masuk</h1>"), ("src/app.css", "body {}"), ("src/lib/harga.ts", "export const harga = 18000")]), ChangeSize::Small);
        assert_eq!(size(&[("a.ts", ""), ("b.ts", ""), ("c.ts", ""), ("d.ts", "")]), ChangeSize::Large);
    }

    #[test]
    fn a_change_to_sign_in_is_never_small() {
        for one in [
            ("src/routes/login/+page.svelte", "<h1>Masuk</h1>"),
            ("src/routes/masuk/+page.svelte", "<input type=\"password\" />"),
            ("src/lib/server/auth.ts", ""),
            ("src/lib/bayar.ts", "import midtrans from 'midtrans-client'"),
            ("src/routes/checkout/+page.svelte", ""),
            ("migrations/0002_stok.sql", "ALTER TABLE menu ADD COLUMN stok int"),
            ("src/lib/server/schema.ts", ""),
        ] {
            assert_eq!(size(&[one]), ChangeSize::Large, "{one:?}");
        }
    }
}

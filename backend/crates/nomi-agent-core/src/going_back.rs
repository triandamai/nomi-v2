use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::prompts::{WENT_BACK, WENT_BACK_DATABASE};

const WENT_BACK_BLOCK: &str = "went_back";
const DATABASE_CHANGE_PATHS: [&str; 2] = ["migration", ".sql"];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WentBack {
    pub user_id: Option<Uuid>,
    pub name: String,
    pub version: i64,
    pub restored_from: i64,
    pub before: i64,
    pub made_for: Option<String>,
    pub database: Vec<String>,
}

impl WentBack {
    pub fn block(&self) -> Value {
        let mut block = json!(self);
        block["kind"] = json!(WENT_BACK_BLOCK);
        block
    }

    pub fn for_the_crew(&self) -> String {
        let made_for = self.made_for.as_deref().map(|ask| format!(", as it was after \"{ask}\"")).unwrap_or_default();
        let database = if self.database.is_empty() { String::new() } else { WENT_BACK_DATABASE.replace("{files}", &self.database.join(", ")) };
        WENT_BACK
            .replace("{version}", &self.restored_from.to_string())
            .replace("{database}", &database)
            .replace("{name}", &self.name)
            .replace("{made_for}", &made_for)
    }
}

pub fn changes_the_database(path: &str) -> bool {
    let path = path.to_lowercase();
    DATABASE_CHANGE_PATHS.iter().any(|part| path.contains(part))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crew_hears_what_stayed_in_the_database() {
        let mut went = WentBack { name: "Budi".into(), version: 13, restored_from: 11, before: 12, made_for: Some("catat {database} stok".into()), ..WentBack::default() };
        let said = went.for_the_crew();
        assert!(said.contains("Budi put the app back to version 11, as it was after \"catat {database} stok\"."), "{said}");
        assert!(!said.contains("The database"), "{said}");
        went.database = vec!["nomi/migrations/0002_stok.sql".into()];
        assert!(went.for_the_crew().contains("still in it: nomi/migrations/0002_stok.sql"));
    }

    #[test]
    fn a_migration_changes_the_database_and_a_page_does_not() {
        assert!(changes_the_database("nomi/migrations/0002_stok.sql") && changes_the_database("drizzle/0001_awal.sql"));
        assert!(!changes_the_database("src/routes/stok/+page.svelte"));
    }
}

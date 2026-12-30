//! Single source of truth for all Nomi system prompts ("System Souls") and layered
//! composition with user-customized Individual Souls.
//!
//! - Every system prompt (Core, Sub-agents, and Built-in Agents) lives in a conventional
//!   Markdown file with YAML frontmatter under `seed/{core,sub-agents,agents}/*.md`.
//! - On first boot, missing `.md` files are seeded to `SOUL_DIR` (default `./data/souls`)
//!   and synced to S3 under `souls/` when S3 storage is configured.
//! - When a user remixes an existing built-in agent into their own custom agent, `compose_layered_soul`
//!   inherits the live System Soul (Admin-only) and layers the user's Individual Soul on top.

pub mod catalog;
pub mod format;
mod shipped;
pub mod store;

use std::sync::OnceLock;
use std::time::Duration;

use nomi_storage::S3Config;

pub use catalog::{ids, SoulSpec, CATALOG};
pub use format::{ParseError, SoulDocument, SoulFrontmatter, SoulGroup};
pub use store::{default_soul_dir, LoadedSoul, SoulError, SoulSource, SoulStore, SyncReport};

static GLOBAL: OnceLock<SoulStore> = OnceLock::new();

/// Initializes the global `SoulStore` and runs first-boot seeding / S3 sync.
pub async fn init(s3: Option<S3Config>) -> SyncReport {
    let store = global();
    store.reload_s3(s3);
    store.boot_sync().await
}

/// Returns the global `SoulStore` singleton (lazily initialized with embedded seeds if `init`
/// hasn't been called yet, e.g. in unit tests).
pub fn global() -> &'static SoulStore {
    GLOBAL.get_or_init(|| SoulStore::new(default_soul_dir(), None))
}

/// Hot-reloads the S3 configuration on the global `SoulStore` (called when Admin saves Storage settings).
pub fn reload_s3(s3: Option<S3Config>) {
    global().reload_s3(s3);
}

/// Spawns a background loop that periodically syncs `.md` changes from S3 so multiple server
/// replicas and standalone `worker` processes pick up Admin edits without restart.
pub fn spawn_sync_loop(interval: Duration) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // First tick fires immediately; skip it because boot_sync just ran.
        ticker.tick().await;
        loop {
            ticker.tick().await;
            let report = global().sync_from_s3().await;
            if report.pulled_from_s3 > 0 {
                tracing::info!(
                    pulled = report.pulled_from_s3,
                    "synced updated system souls from S3"
                );
            }
        }
    });
}

/// Returns the prompt body (without YAML frontmatter) for a catalog soul ID.
pub fn body(id: &str) -> String {
    if let Some(body) = global().body(id) {
        return body;
    }
    catalog::find(id)
        .and_then(|spec| format::parse_markdown(spec.seed_md).ok())
        .map(|doc| doc.body)
        .unwrap_or_default()
}

/// Renders a template soul by substituting `{key}` placeholders.
pub fn render(id: &str, vars: &[(&str, &str)]) -> String {
    let template = body(id);
    format::render_template(&template, vars)
}

/// Returns the live primary System Soul body for a built-in `agent_type` (e.g. `"coding"`, `"money"`).
pub fn agent_body(agent_type: &str) -> Option<String> {
    let spec = catalog::find_primary_agent(agent_type)?;
    Some(body(spec.id))
}

/// Composes a remixed custom agent's runtime system prompt by layering the live System Soul
/// of `base_agent_type` (Admin-only) underneath the user's Individual Soul.
pub fn compose_layered_soul(
    base_agent_type: &str,
    agent_name: &str,
    individual_soul: &str,
) -> String {
    let Some(system_soul) = agent_body(base_agent_type) else {
        return individual_soul.trim().to_string();
    };
    let individual = individual_soul.trim();
    if individual.is_empty() {
        return system_soul;
    }
    render(
        ids::REMIXED_MEMBER_WRAPPER,
        &[
            ("name", agent_name.trim()),
            ("system_soul", &system_soul),
            ("individual_soul", individual),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn koda_makes_only_the_change_asked_for_in_an_app_that_exists() {
        let koda = catalog::find(ids::CODING).and_then(|spec| format::parse_markdown(spec.seed_md).ok()).map(|doc| doc.body).unwrap_or_default();
        assert!(koda.contains("A change to an app that exists is the whole task"), "{koda}");
        assert!(koda.contains("don't go back over the plan"), "{koda}");
    }

    #[test]
    fn every_embedded_seed_parses_and_validates_against_catalog() {
        assert_eq!(CATALOG.len(), 51);
        let mut seen = std::collections::HashSet::new();
        for spec in CATALOG {
            assert!(seen.insert(spec.id), "duplicate soul id {}", spec.id);
            let doc = format::validate_for_catalog(
                spec.seed_md,
                spec.id,
                spec.group,
                spec.required_vars,
            )
            .unwrap_or_else(|e| panic!("seed {} failed validation: {e}", spec.id));
            assert!(!doc.meta.name.is_empty(), "empty name on {}", spec.id);
            assert!(!doc.body.is_empty(), "empty body on {}", spec.id);
            assert_eq!(doc.meta.remixable, spec.remixable, "remixable mismatch on {}", spec.id);
            assert_eq!(
                doc.meta.agent_type.as_deref(),
                spec.agent_type,
                "agent_type mismatch on {}",
                spec.id
            );
        }
    }

    #[test]
    fn parser_rejects_invalid_frontmatter_and_missing_placeholders() {
        assert_eq!(
            format::parse_markdown("no frontmatter here"),
            Err(ParseError::MissingFrontmatter)
        );
        assert_eq!(
            format::parse_markdown("---\nid: core/test\nname: Test\ngroup: bogus\n---\n\nHi"),
            Err(ParseError::InvalidGroup("bogus".to_string()))
        );
        assert_eq!(
            format::parse_markdown("---\nid: core/test\nname: Test\ngroup: core\n---\n\n   "),
            Err(ParseError::EmptyBody)
        );
        let missing_var = "---\nid: core/issue-chat\nname: Issue\ngroup: core\n---\n\nMissing vars";
        assert_eq!(
            format::validate_for_catalog(
                missing_var,
                "core/issue-chat",
                SoulGroup::Core,
                &["number", "title", "assignee"]
            ),
            Err(ParseError::MissingVariable("number".to_string()))
        );
    }

    #[test]
    fn parser_handles_bom_crlf_and_yaml_list_variables() {
        let raw = "\u{feff}---\r\nid: core/demo\r\nname: Demo\r\ngroup: core\r\ndescription: \"Line\"\r\nremixable: false\r\nvariables:\r\n  - alpha\r\n  - beta\r\n---\r\n\r\nHello {alpha} and {beta}\r\n";
        let doc = format::parse_markdown(raw).expect("should parse");
        assert_eq!(doc.meta.variables, vec!["alpha", "beta"]);
        assert_eq!(
            format::render_template(&doc.body, &[("alpha", "A"), ("beta", "B")]),
            "Hello A and B"
        );
    }

    #[tokio::test]
    async fn first_boot_seeds_md_files_and_next_boot_reads_modified_md() {
        let dir = tempfile::tempdir().expect("tempdir");

        let store1 = SoulStore::new(dir.path(), None);
        let report1 = store1.boot_sync().await;
        assert_eq!(report1.seeded_defaults, CATALOG.len());
        assert_eq!(report1.loaded_from_disk, 0);
        assert_eq!(report1.errors, 0);
        let money_file = dir.path().join("agents/money.md");
        assert!(money_file.exists(), "money.md must be seeded on disk");

        // Admin edits agents/money.md via save().
        let custom_md = "---\nid: agents/money\nname: Dana\ngroup: agents\nagent_type: money\ndescription: \"Custom Dana\"\nremixable: true\nvariables: []\n---\n\nYou are Dana Custom Edition.\n";
        let saved = store1.save(ids::MONEY, custom_md).await.expect("save");
        assert!(saved.customized);
        assert_eq!(saved.doc.body, "You are Dana Custom Edition.");
        assert_eq!(store1.body(ids::MONEY).as_deref(), Some("You are Dana Custom Edition."));

        // Second boot: reads modified .md directly from disk without overwriting!
        let store2 = SoulStore::new(dir.path(), None);
        let report2 = store2.boot_sync().await;
        assert_eq!(report2.seeded_defaults, 0);
        assert_eq!(report2.loaded_from_disk, CATALOG.len());
        assert_eq!(
            store2.body(ids::MONEY).as_deref(),
            Some("You are Dana Custom Edition.")
        );
        assert!(store2.get(ids::MONEY).unwrap().customized);

        // Reset restores built-in seed.
        let reset = store2.reset_to_default(ids::MONEY).await.expect("reset");
        assert!(!reset.customized);
        assert!(reset.doc.body.contains("You are Dana, the money specialist"));
    }

    #[test]
    fn compose_layered_soul_combines_live_system_soul_and_individual_soul() {
        let composed = compose_layered_soul("money", "Rupiah Coach", "Always reply in Bahasa Indonesia and focus on 50/30/20 budgeting.");
        assert!(composed.contains("You are Dana, the money specialist"));
        assert!(composed.contains("Individual Soul — Rupiah Coach"));
        assert!(composed.contains("50/30/20 budgeting"));

        // Non-remixable internal sub-agents are rejected by is_remixable_agent.
        assert!(!catalog::is_remixable_agent("supervisor"));
        assert!(!catalog::is_remixable_agent("personality"));
        assert!(catalog::is_remixable_agent("money"));
        assert!(catalog::is_remixable_agent("coding"));
        assert_eq!(catalog::remixable_agents().len(), 10);
        assert!(catalog::find_by_group_slug("agents", "money").is_some());
        assert!(catalog::find_by_group_slug("bogus", "money").is_none());
    }

    #[tokio::test]
    async fn s3_sync_uploads_seeded_files_and_pulls_remote_updates() {
        use std::collections::HashMap;
        use std::sync::{Arc, Mutex};
        use wiremock::matchers::any;
        use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

        struct FakeS3 {
            objects: Arc<Mutex<HashMap<String, Vec<u8>>>>,
        }

        impl Respond for FakeS3 {
            fn respond(&self, request: &Request) -> ResponseTemplate {
                let key = request.url.path().trim_start_matches('/').to_string();
                match request.method.as_str() {
                    "PUT" => {
                        self.objects
                            .lock()
                            .unwrap()
                            .insert(key, request.body.clone());
                        ResponseTemplate::new(200)
                    }
                    "GET" => {
                        if let Some(body) = self.objects.lock().unwrap().get(&key).cloned() {
                            ResponseTemplate::new(200).set_body_bytes(body)
                        } else {
                            ResponseTemplate::new(404).set_body_string(
                                "<Error><Code>NoSuchKey</Code><Message>Not found</Message></Error>",
                            )
                        }
                    }
                    _ => ResponseTemplate::new(405),
                }
            }
        }

        let server = MockServer::start().await;
        let objects: Arc<Mutex<HashMap<String, Vec<u8>>>> = Arc::new(Mutex::new(HashMap::new()));
        Mock::given(any())
            .respond_with(FakeS3 {
                objects: objects.clone(),
            })
            .mount(&server)
            .await;

        let endpoint = server.uri();
        let s3 = nomi_storage::build_from(|field| match field {
            "bucket" => Some("nomi-test".to_string()),
            "region" => Some("us-east-1".to_string()),
            "access_key_id" => Some("test-key".to_string()),
            "secret_access_key" => Some("test-secret".to_string()),
            "endpoint_url" => Some(endpoint.clone()),
            _ => None,
        })
        .await
        .expect("s3 config");

        let dir1 = tempfile::tempdir().expect("dir1");
        let replica1 = SoulStore::new(dir1.path(), Some(s3.clone()));
        assert!(replica1.s3_enabled());
        let boot1 = replica1.boot_sync().await;
        assert_eq!(boot1.seeded_defaults, CATALOG.len());
        assert_eq!(boot1.uploaded_to_s3, CATALOG.len());
        assert_eq!(boot1.errors, 0);

        let dir2 = tempfile::tempdir().expect("dir2");
        let replica2 = SoulStore::new(dir2.path(), Some(s3.clone()));
        let boot2 = replica2.boot_sync().await;
        assert_eq!(boot2.pulled_from_s3, CATALOG.len());
        assert_eq!(boot2.seeded_defaults, 0);

        // Admin edits agents/coding on replica 1 -> uploads to S3.
        let edited = "---\nid: agents/coding\nname: Koda\ngroup: agents\nagent_type: coding\ndescription: \"Edited Koda\"\nremixable: true\nvariables: []\n---\n\nYou are Koda v2 from S3.\n";
        let saved = replica1.save(ids::CODING, edited).await.expect("save");
        assert_eq!(saved.source, SoulSource::S3);
        assert!(saved.customized);

        // Replica 2 runs sync_from_s3 -> immediately receives the updated prompt and mirrors to disk!
        let sync2 = replica2.sync_from_s3().await;
        assert_eq!(sync2.pulled_from_s3, 1);
        assert_eq!(
            replica2.body(ids::CODING).as_deref(),
            Some("You are Koda v2 from S3.")
        );
        let disk_copy = std::fs::read_to_string(dir2.path().join("agents/coding.md")).unwrap();
        assert!(disk_copy.contains("You are Koda v2 from S3."));
    }
}

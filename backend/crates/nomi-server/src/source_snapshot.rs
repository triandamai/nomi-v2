//! Immutable, secret-filtered project source snapshots for App Builder production builds.

use sha2::{Digest, Sha256};
use uuid::Uuid;

const SNAPSHOT_PREFIX: &str = "publishes";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSnapshot {
    pub project_id: Uuid,
    pub files_version: i64,
    pub storage_key: String,
    pub sha256: String,
    pub included_files: usize,
    pub excluded_files: usize,
    pub files: Vec<(String, Vec<u8>)>,
    pub archive: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSourceSnapshot {
    pub project_id: Uuid,
    pub files_version: i64,
    pub storage_key: String,
    pub sha256: String,
    pub included_files: usize,
    pub excluded_files: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SnapshotError {
    #[error("source snapshot has no safe files")]
    Empty,
    #[error("source archive failed: {0}")]
    Archive(String),
    #[error("source snapshot storage failed: {0}")]
    Storage(String),
}

/// Archive eligible files in the existing canonical project zip format. That format is already
/// used by publishes and excludes environment files, credentials, generated output and caches.
pub fn build(
    project_id: Uuid,
    files_version: i64,
    files: &[(String, Vec<u8>)],
) -> Result<SourceSnapshot, SnapshotError> {
    let included: Vec<_> = files
        .iter()
        .filter(|(path, _)| !nomi_shipyard::bundle::excluded(path))
        .cloned()
        .collect();
    if included.is_empty() {
        return Err(SnapshotError::Empty);
    }
    let excluded_files = files.len().saturating_sub(included.len());
    let archive = nomi_shipyard::bundle::zip(&included).map_err(SnapshotError::Archive)?;
    let sha256 = hex::encode(Sha256::digest(&archive));
    let storage_key =
        format!("{SNAPSHOT_PREFIX}/{project_id}/snapshots/{files_version}-{sha256}.zip");
    Ok(SourceSnapshot {
        project_id,
        files_version,
        storage_key,
        sha256,
        included_files: included.len(),
        excluded_files,
        files: included,
        archive,
    })
}

pub async fn store(
    storage: &nomi_storage::ProjectStore,
    snapshot: &SourceSnapshot,
) -> Result<StoredSourceSnapshot, SnapshotError> {
    storage
        .put_bytes(
            &snapshot.storage_key,
            snapshot.archive.clone(),
            "application/zip",
        )
        .await
        .map_err(|error| SnapshotError::Storage(error.to_string()))?;
    Ok(StoredSourceSnapshot {
        project_id: snapshot.project_id,
        files_version: snapshot.files_version,
        storage_key: snapshot.storage_key.clone(),
        sha256: snapshot.sha256.clone(),
        included_files: snapshot.included_files,
        excluded_files: snapshot.excluded_files,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_is_deterministic_and_excludes_secrets_and_generated_files() {
        let project_id = Uuid::nil();
        let files = vec![
            ("package.json".to_string(), br#"{"name":"app"}"#.to_vec()),
            (
                "src/+page.ts".to_string(),
                b"export const ssr = true;".to_vec(),
            ),
            (
                ".env.production".to_string(),
                b"DATABASE_URL=secret".to_vec(),
            ),
            ("private.key".to_string(), b"secret".to_vec()),
            (
                "node_modules/pkg/index.js".to_string(),
                b"generated".to_vec(),
            ),
        ];

        let one = build(project_id, 7, &files).unwrap();
        let two = build(project_id, 7, &files).unwrap();
        assert_eq!(one.sha256, two.sha256);
        assert_eq!(one.storage_key, two.storage_key);
        assert_eq!((one.included_files, one.excluded_files), (2, 3));
        let packed = nomi_shipyard::bundle::files_under(&one.archive, "").unwrap();
        let names: Vec<_> = packed.into_iter().map(|(path, _)| path).collect();
        assert_eq!(names, vec!["package.json", "src/+page.ts"]);
        assert!(!one
            .archive
            .windows(b"DATABASE_URL=secret".len())
            .any(|w| w == b"DATABASE_URL=secret"));
    }

    #[test]
    fn snapshot_changes_digest_when_source_changes() {
        let project_id = Uuid::nil();
        let a = build(project_id, 1, &[("src/main.ts".into(), b"a".to_vec())]).unwrap();
        let b = build(project_id, 1, &[("src/main.ts".into(), b"b".to_vec())]).unwrap();
        assert_ne!(a.sha256, b.sha256);
        assert_ne!(a.storage_key, b.storage_key);
    }

    #[test]
    fn snapshot_refuses_a_project_without_safe_source_files() {
        let only_secret = vec![(".env".to_string(), b"SECRET=x".to_vec())];
        assert_eq!(
            build(Uuid::nil(), 1, &only_secret),
            Err(SnapshotError::Empty)
        );
    }

    #[tokio::test]
    async fn stored_snapshot_uses_its_content_addressed_key() {
        let root = tempfile::tempdir().unwrap();
        let store = nomi_storage::ProjectStore::at(root.path());
        let source = build(Uuid::nil(), 3, &[("package.json".into(), b"{}".to_vec())]).unwrap();
        let stored = super::store(&store, &source).await.unwrap();
        assert_eq!(stored.storage_key, source.storage_key);
        assert_eq!(
            store.get_bytes(&stored.storage_key).await.unwrap(),
            Some(source.archive)
        );
    }
}

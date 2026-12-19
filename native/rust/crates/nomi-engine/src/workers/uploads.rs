use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use nomi_core::{
    format_bytes, limit_for_mime, AttachmentScope, CoreError, StagedAttachment,
    StagedAttachmentState, ValidationCode,
};

use crate::logging;
use crate::services::Services;
use crate::storage::repositories::attachments;
use crate::storage::AccountStore;

const MAX_PREVIEW_BYTES_CACHE: usize = 16 * 1024 * 1024;

struct PendingBytes {
    bytes: Vec<u8>,
    filename: String,
    mime_type: String,
    scope: String,
}

/// Manages attachment staging, validation, uploads, retries, compensating deletes,
/// and bounded preview byte cache (cleared on account close/switch/shutdown).
pub(crate) struct UploadWorker {
    pending: Mutex<HashMap<String, PendingBytes>>,
    removed_mid_upload: Mutex<HashSet<String>>,
    preview_cache: Mutex<HashMap<String, Vec<u8>>>,
    preview_bytes: Mutex<usize>,
}

impl UploadWorker {
    pub fn new() -> Self {
        Self {
            pending: Mutex::new(HashMap::new()),
            removed_mid_upload: Mutex::new(HashSet::new()),
            preview_cache: Mutex::new(HashMap::new()),
            preview_bytes: Mutex::new(0),
        }
    }

    pub fn clear_memory(&self) {
        self.pending.lock().expect("pending poisoned").clear();
        self.removed_mid_upload
            .lock()
            .expect("removed_mid_upload poisoned")
            .clear();
        self.preview_cache
            .lock()
            .expect("preview_cache poisoned")
            .clear();
        *self.preview_bytes.lock().expect("preview_bytes poisoned") = 0;
    }

    pub fn scope_key(scope: &AttachmentScope) -> String {
        match scope {
            AttachmentScope::Home => "home".to_owned(),
            AttachmentScope::Chat { session_id } => format!("chat:{}", session_id.to_lowercase()),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn stage(
        &self,
        store: Arc<AccountStore>,
        services: Services,
        local_id: String,
        scope: AttachmentScope,
        filename: String,
        mime_type: String,
        byte_len: u64,
        bytes_base64: Option<String>,
        local_path: Option<String>,
    ) -> Result<StagedAttachment, CoreError> {
        let max = limit_for_mime(&mime_type);
        if byte_len > max {
            return Err(CoreError::StorageLimitError {
                max_bytes: Some(max),
                quota_exceeded: false,
                user_message: format!(
                    "That file is too large ({}). Maximum size is {}.",
                    format_bytes(byte_len),
                    format_bytes(max)
                ),
            });
        }
        let bytes = if let Some(b64) = bytes_base64 {
            base64::engine::general_purpose::STANDARD
                .decode(b64.trim())
                .map_err(|_| {
                    CoreError::validation(
                        Some("file"),
                        ValidationCode::InvalidFormat,
                        "Couldn't read the selected file.",
                    )
                })?
        } else if let Some(path) = local_path {
            tokio::task::spawn_blocking(move || std::fs::read(&path))
                .await
                .map_err(|e| CoreError::InternalError {
                    user_message: "Couldn't read the selected file from disk.".to_owned(),
                    detail: Some(e.to_string()),
                })?
                .map_err(|e| CoreError::InternalError {
                    user_message: "Couldn't read the selected file from disk.".to_owned(),
                    detail: Some(e.to_string()),
                })?
        } else {
            return Err(CoreError::validation(
                Some("file"),
                ValidationCode::Required,
                "Select a file to attach.",
            ));
        };

        let actual_len = bytes.len() as u64;
        if actual_len > max {
            return Err(CoreError::StorageLimitError {
                max_bytes: Some(max),
                quota_exceeded: false,
                user_message: format!(
                    "That file is too large ({}). Maximum size is {}.",
                    format_bytes(actual_len),
                    format_bytes(max)
                ),
            });
        }

        let scope_key = Self::scope_key(&scope);
        let staged = StagedAttachment {
            local_id: local_id.clone(),
            scope: scope_key.clone(),
            filename: filename.clone(),
            mime_type: mime_type.clone(),
            byte_len: actual_len,
            size_label: format_bytes(actual_len),
            state: StagedAttachmentState::Uploading,
            server_id: None,
            error: None,
        };
        self.pending.lock().expect("pending poisoned").insert(
            local_id.clone(),
            PendingBytes {
                bytes: bytes.clone(),
                filename: filename.clone(),
                mime_type: mime_type.clone(),
                scope: scope_key.clone(),
            },
        );
        self.cache_preview(&local_id, bytes.clone());
        let now = logging::now_ms() as i64;
        let staged_db = staged.clone();
        store
            .write(move |tx| attachments::upsert(tx, &staged_db, now))
            .await
            .map_err(|e| e.to_core_error())?;

        match self
            .upload_bytes(
                store, services, &local_id, &scope_key, &filename, &mime_type, bytes,
            )
            .await
        {
            Ok(updated) => Ok(updated),
            Err(err) => {
                // Error already recorded on draft_attachments row.
                tracing::warn!(local_id, error = %err, "attachment upload failed");
                Ok(StagedAttachment {
                    state: StagedAttachmentState::Failed,
                    error: Some(err),
                    ..staged
                })
            }
        }
    }

    pub async fn retry(
        &self,
        store: Arc<AccountStore>,
        services: Services,
        local_id: String,
    ) -> Result<StagedAttachment, CoreError> {
        let pending = {
            let map = self.pending.lock().expect("pending poisoned");
            map.get(&local_id).map(|p| {
                (
                    p.bytes.clone(),
                    p.filename.clone(),
                    p.mime_type.clone(),
                    p.scope.clone(),
                )
            })
        }
        .ok_or_else(|| CoreError::NotFoundError {
            resource: "attachment".to_owned(),
            id: Some(local_id.clone()),
            user_message: "That attachment is no longer available to retry. Please pick it again."
                .to_owned(),
        })?;
        let now = logging::now_ms() as i64;
        let byte_len = pending.0.len() as u64;
        let uploading = StagedAttachment {
            local_id: local_id.clone(),
            scope: pending.3.clone(),
            filename: pending.1.clone(),
            mime_type: pending.2.clone(),
            byte_len,
            size_label: format_bytes(byte_len),
            state: StagedAttachmentState::Uploading,
            server_id: None,
            error: None,
        };
        let db_copy = uploading.clone();
        store
            .write(move |tx| attachments::upsert(tx, &db_copy, now))
            .await
            .map_err(|e| e.to_core_error())?;

        self.upload_bytes(
            store, services, &local_id, &pending.3, &pending.1, &pending.2, pending.0,
        )
        .await
    }

    pub async fn remove(
        &self,
        store: Arc<AccountStore>,
        services: Services,
        local_id: String,
    ) -> Result<(), CoreError> {
        self.removed_mid_upload
            .lock()
            .expect("removed_mid_upload poisoned")
            .insert(local_id.clone());
        self.pending
            .lock()
            .expect("pending poisoned")
            .remove(&local_id);
        self.preview_cache
            .lock()
            .expect("preview_cache poisoned")
            .remove(&local_id);
        let id_copy = local_id.clone();
        let removed = store
            .write(move |tx| attachments::remove(tx, &id_copy))
            .await
            .map_err(|e| e.to_core_error())?;
        if let Some(att) = removed {
            if let Some(server_id) = att.server_id {
                let _ = services.discard_attachment(&server_id).await;
            }
        }
        Ok(())
    }

    pub async fn clear_scope(
        &self,
        store: Arc<AccountStore>,
        scope: AttachmentScope,
    ) -> Result<(), CoreError> {
        let key = Self::scope_key(&scope);
        let key_copy = key.clone();
        let removed = store
            .write(move |tx| attachments::clear_scope(tx, &key_copy))
            .await
            .map_err(|e| e.to_core_error())?;
        let mut pending = self.pending.lock().expect("pending poisoned");
        let mut previews = self.preview_cache.lock().expect("preview_cache poisoned");
        for item in removed {
            pending.remove(&item.local_id);
            previews.remove(&item.local_id);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn upload_bytes(
        &self,
        store: Arc<AccountStore>,
        services: Services,
        local_id: &str,
        scope: &str,
        filename: &str,
        mime_type: &str,
        bytes: Vec<u8>,
    ) -> Result<StagedAttachment, CoreError> {
        let byte_len = bytes.len() as u64;
        let uploaded = services
            .upload_attachment(filename, mime_type, bytes, None)
            .await;
        let was_removed = self
            .removed_mid_upload
            .lock()
            .expect("removed_mid_upload poisoned")
            .remove(local_id);
        match uploaded {
            Ok(att_ref) => {
                if was_removed {
                    let _ = services.discard_attachment(&att_ref.id).await;
                    return Err(CoreError::NotFoundError {
                        resource: "attachment".to_owned(),
                        id: Some(local_id.to_owned()),
                        user_message: "Attachment was removed.".to_owned(),
                    });
                }
                self.pending
                    .lock()
                    .expect("pending poisoned")
                    .remove(local_id);
                let ready = StagedAttachment {
                    local_id: local_id.to_owned(),
                    scope: scope.to_owned(),
                    filename: filename.to_owned(),
                    mime_type: mime_type.to_owned(),
                    byte_len,
                    size_label: format_bytes(byte_len),
                    state: StagedAttachmentState::Ready,
                    server_id: Some(att_ref.id),
                    error: None,
                };
                let now = logging::now_ms() as i64;
                let ready_db = ready.clone();
                store
                    .write(move |tx| attachments::upsert(tx, &ready_db, now))
                    .await
                    .map_err(|e| e.to_core_error())?;
                Ok(ready)
            }
            Err(err) => {
                let core_err = err.to_core_error();
                if !was_removed {
                    let failed = StagedAttachment {
                        local_id: local_id.to_owned(),
                        scope: scope.to_owned(),
                        filename: filename.to_owned(),
                        mime_type: mime_type.to_owned(),
                        byte_len,
                        size_label: format_bytes(byte_len),
                        state: StagedAttachmentState::Failed,
                        server_id: None,
                        error: Some(core_err.clone()),
                    };
                    let now = logging::now_ms() as i64;
                    store
                        .write(move |tx| attachments::upsert(tx, &failed, now))
                        .await
                        .map_err(|e| e.to_core_error())?;
                }
                Err(core_err)
            }
        }
    }

    fn cache_preview(&self, key: &str, bytes: Vec<u8>) {
        if bytes.len() > MAX_PREVIEW_BYTES_CACHE / 2 {
            return;
        }
        let mut total = self.preview_bytes.lock().expect("preview_bytes poisoned");
        let mut cache = self.preview_cache.lock().expect("preview_cache poisoned");
        if *total + bytes.len() > MAX_PREVIEW_BYTES_CACHE {
            cache.clear();
            *total = 0;
        }
        *total += bytes.len();
        cache.insert(key.to_owned(), bytes);
    }
}

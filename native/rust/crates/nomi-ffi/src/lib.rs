uniffi::setup_scaffolding!();

use std::sync::Arc;

use nomi_core::{
    classify_message_error as core_classify_message_error,
    normalize_api_url as core_normalize_api_url, shift_year_month as core_shift_year_month,
    web_url_for_api as core_web_url_for_api, CommandEnvelope, CoreError, EngineLifecycleState,
    ErrorKind, SnapshotQuery,
};
use nomi_engine::{
    ChatCoreEngine, CredentialStore, Credentials, DomainEventSubscription, EventStreamItem,
    LiveFilter, LiveSubscription, LogLevel, SdkConfig, DEFAULT_EVENT_BUFFER_CAPACITY,
};

#[uniffi::export(callback_interface)]
pub trait PlatformSecretStore: Send + Sync {
    fn read_secret(&self, key: String) -> Option<String>;
    fn write_secret(&self, key: String, value: String);
    fn delete_secret(&self, key: String);
}

const KEY_ACCESS_TOKEN: &str = "nomi.access_token";
const KEY_REFRESH_TOKEN: &str = "nomi.refresh_token";

struct SecretStoreAdapter {
    inner: Box<dyn PlatformSecretStore>,
}

impl SecretStoreAdapter {
    fn run_blocking<R>(&self, f: impl FnOnce(&dyn PlatformSecretStore) -> R) -> R {
        if tokio::runtime::Handle::try_current().is_ok() {
            tokio::task::block_in_place(|| f(&*self.inner))
        } else {
            f(&*self.inner)
        }
    }
}

impl CredentialStore for SecretStoreAdapter {
    fn load(&self) -> Option<Credentials> {
        self.run_blocking(|store| {
            let access_token = store.read_secret(KEY_ACCESS_TOKEN.to_owned())?;
            let refresh_token = store.read_secret(KEY_REFRESH_TOKEN.to_owned())?;
            if access_token.is_empty() || refresh_token.is_empty() {
                None
            } else {
                Some(Credentials {
                    access_token,
                    refresh_token,
                })
            }
        })
    }

    fn save(&self, credentials: Credentials) {
        self.run_blocking(|store| {
            store.write_secret(KEY_ACCESS_TOKEN.to_owned(), credentials.access_token);
            store.write_secret(KEY_REFRESH_TOKEN.to_owned(), credentials.refresh_token);
        });
    }

    fn clear(&self) {
        self.run_blocking(|store| {
            store.delete_secret(KEY_ACCESS_TOKEN.to_owned());
            store.delete_secret(KEY_REFRESH_TOKEN.to_owned());
        });
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct EngineConfigFfi {
    pub base_url: String,
    pub data_dir: String,
    pub log_level: String,
    pub event_buffer_capacity: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct CommandEnvelopeFfi {
    pub command_id: String,
    pub issued_at_ms: u64,
    pub expected_account_id: Option<String>,
    pub command_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct CommandOutcomeFfi {
    pub command_id: String,
    pub committed_seq: u64,
    pub result_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SnapshotQueryFfi {
    pub query_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SnapshotResponseFfi {
    pub as_of_seq: u64,
    pub captured_at_ms: u64,
    pub data_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct EventStreamItemFfi {
    pub is_gap: bool,
    pub payload_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct EventBatchFfi {
    pub items: Vec<EventStreamItemFfi>,
    pub closed: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct LiveFilterFfi {
    pub session_id: Option<String>,
    pub include_logs: bool,
    pub include_transport: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct LiveNotificationFfi {
    pub payload_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct LiveBatchFfi {
    pub items: Vec<LiveNotificationFfi>,
    pub closed: bool,
}

#[derive(Debug, Clone, thiserror::Error, uniffi::Error)]
pub enum CoreErrorFfi {
    #[error("{user_message}")]
    Engine {
        error_type: String,
        user_message: String,
        retryable: bool,
        payload_json: String,
    },
}

impl From<CoreError> for CoreErrorFfi {
    fn from(err: CoreError) -> Self {
        let error_type = match &err {
            CoreError::AuthenticationError { .. } => "authentication_error",
            CoreError::NetworkError { .. } => "network_error",
            CoreError::ValidationError { .. } => "validation_error",
            CoreError::DatabaseError { .. } => "database_error",
            CoreError::SynchronizationError { .. } => "synchronization_error",
            CoreError::NotFoundError { .. } => "not_found_error",
            CoreError::ConflictError { .. } => "conflict_error",
            CoreError::StorageLimitError { .. } => "storage_limit_error",
            CoreError::PermissionError { .. } => "permission_error",
            CoreError::RateLimitError { .. } => "rate_limit_error",
            CoreError::EngineLifecycleError { .. } => "engine_lifecycle_error",
            CoreError::InternalError { .. } => "internal_error",
        }
        .to_owned();
        let payload_json = serde_json::to_string(&err).unwrap_or_else(|_| "{}".to_owned());
        CoreErrorFfi::Engine {
            error_type,
            user_message: err.user_message().to_owned(),
            retryable: err.is_retryable(),
            payload_json,
        }
    }
}

fn parse_log_level(raw: &str) -> LogLevel {
    match raw.trim().to_ascii_lowercase().as_str() {
        "error" => LogLevel::Error,
        "warn" | "warning" => LogLevel::Warn,
        "debug" => LogLevel::Debug,
        "trace" => LogLevel::Trace,
        _ => LogLevel::Info,
    }
}

struct AbortOnDrop<T>(tokio::task::JoinHandle<T>);

impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl<T> AbortOnDrop<T> {
    async fn join(self) -> Result<T, tokio::task::JoinError> {
        let mut this = self;
        (&mut this.0).await
    }
}

#[derive(uniffi::Object)]
pub struct CoreEngineHandle {
    engine: Arc<ChatCoreEngine>,
    runtime: Option<tokio::runtime::Handle>,
}

impl CoreEngineHandle {
    async fn run_on_runtime<T: Send + 'static>(
        &self,
        work: impl std::future::Future<Output = Result<T, CoreErrorFfi>> + Send + 'static,
    ) -> Result<T, CoreErrorFfi> {
        let handle = self
            .runtime
            .clone()
            .or_else(|| self.engine.runtime_handle())
            .ok_or_else(|| {
                CoreErrorFfi::from(CoreError::lifecycle(EngineLifecycleState::ShutDown))
            })?;
        match AbortOnDrop(handle.spawn(work)).join().await {
            Ok(result) => result,
            Err(_) => Err(CoreErrorFfi::from(CoreError::lifecycle(
                EngineLifecycleState::ShutDown,
            ))),
        }
    }
}

#[uniffi::export]
impl CoreEngineHandle {
    #[uniffi::constructor]
    pub fn new(
        config: EngineConfigFfi,
        secret_store: Box<dyn PlatformSecretStore>,
    ) -> Result<Arc<Self>, CoreErrorFfi> {
        let sdk_config = SdkConfig {
            base_url: config.base_url,
            data_dir: config.data_dir,
            log_level: parse_log_level(&config.log_level),
            event_buffer_capacity: if config.event_buffer_capacity == 0 {
                DEFAULT_EVENT_BUFFER_CAPACITY
            } else {
                config.event_buffer_capacity
            },
        };
        let engine = ChatCoreEngine::new(
            sdk_config,
            Box::new(SecretStoreAdapter {
                inner: secret_store,
            }),
        )
        .map_err(CoreErrorFfi::from)?;
        let runtime = engine.runtime_handle();
        Ok(Arc::new(Self { engine, runtime }))
    }

    pub async fn start(&self) -> Result<(), CoreErrorFfi> {
        let engine = self.engine.clone();
        self.run_on_runtime(async move { engine.start().await.map_err(CoreErrorFfi::from) })
            .await
    }

    pub async fn shutdown(&self) {
        self.engine.shutdown().await;
    }

    pub async fn execute(
        &self,
        envelope: CommandEnvelopeFfi,
    ) -> Result<CommandOutcomeFfi, CoreErrorFfi> {
        let engine = self.engine.clone();
        self.run_on_runtime(async move {
            let command = serde_json::from_str(&envelope.command_json).map_err(|e| {
                CoreErrorFfi::from(CoreError::validation(
                    Some("command_json"),
                    nomi_core::ValidationCode::InvalidFormat,
                    format!("Invalid command payload: {e}"),
                ))
            })?;
            let parsed = CommandEnvelope {
                command_id: envelope.command_id,
                issued_at_ms: envelope.issued_at_ms,
                expected_account_id: envelope.expected_account_id,
                command,
            };
            let outcome = engine.execute(parsed).await.map_err(CoreErrorFfi::from)?;
            let result_json =
                serde_json::to_string(&outcome.result).unwrap_or_else(|_| "{}".to_owned());
            Ok(CommandOutcomeFfi {
                command_id: outcome.command_id,
                committed_seq: outcome.committed_seq,
                result_json,
            })
        })
        .await
    }

    pub async fn get_snapshot(
        &self,
        query: SnapshotQueryFfi,
    ) -> Result<SnapshotResponseFfi, CoreErrorFfi> {
        let engine = self.engine.clone();
        self.run_on_runtime(async move {
            let parsed: SnapshotQuery = serde_json::from_str(&query.query_json).map_err(|e| {
                CoreErrorFfi::from(CoreError::validation(
                    Some("query_json"),
                    nomi_core::ValidationCode::InvalidFormat,
                    format!("Invalid snapshot query: {e}"),
                ))
            })?;
            let response = engine
                .get_snapshot(parsed)
                .await
                .map_err(CoreErrorFfi::from)?;
            let data_json =
                serde_json::to_string(&response.data).unwrap_or_else(|_| "{}".to_owned());
            Ok(SnapshotResponseFfi {
                as_of_seq: response.as_of_seq,
                captured_at_ms: response.captured_at_ms,
                data_json,
            })
        })
        .await
    }

    pub async fn subscribe_events(
        &self,
        after_seq: Option<u64>,
        buffer_capacity: u32,
    ) -> Arc<EventStreamHandle> {
        let engine = self.engine.clone();
        let runtime = self.runtime.clone().or_else(|| engine.runtime_handle());
        let sub = match &runtime {
            Some(handle) => {
                let engine_cloned = engine.clone();
                match AbortOnDrop(handle.spawn(async move {
                    engine_cloned
                        .subscribe_events(after_seq, buffer_capacity as usize)
                        .await
                }))
                .join()
                .await
                {
                    Ok(sub) => sub,
                    Err(_) => {
                        engine
                            .subscribe_events(after_seq, buffer_capacity as usize)
                            .await
                    }
                }
            }
            None => {
                engine
                    .subscribe_events(after_seq, buffer_capacity as usize)
                    .await
            }
        };
        Arc::new(EventStreamHandle { sub, runtime })
    }

    pub fn subscribe_live(
        &self,
        filter: LiveFilterFfi,
        buffer_capacity: u32,
    ) -> Arc<LiveStreamHandle> {
        let parsed = LiveFilter {
            session_id: filter.session_id,
            include_logs: filter.include_logs,
            include_transport: filter.include_transport,
        };
        let sub = self.engine.subscribe_live(parsed, buffer_capacity as usize);
        let runtime = self
            .runtime
            .clone()
            .or_else(|| self.engine.runtime_handle());
        Arc::new(LiveStreamHandle { sub, runtime })
    }

    pub fn device_id(&self) -> String {
        self.engine.device_id()
    }

    pub fn set_app_foreground(&self, foreground: bool) {
        self.engine.set_app_foreground(foreground);
    }

    pub fn engine_version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_owned()
    }
}

#[derive(uniffi::Object)]
pub struct EventStreamHandle {
    sub: Arc<DomainEventSubscription>,
    runtime: Option<tokio::runtime::Handle>,
}

#[uniffi::export]
impl EventStreamHandle {
    pub async fn next_batch(&self, max_items: u32, wait_timeout_ms: u64) -> EventBatchFfi {
        let Some(handle) = self.runtime.clone() else {
            return EventBatchFfi {
                items: Vec::new(),
                closed: true,
            };
        };
        let sub = self.sub.clone();
        let Ok(batch) = AbortOnDrop(
            handle.spawn(async move { sub.next_batch(max_items as usize, wait_timeout_ms).await }),
        )
        .join()
        .await
        else {
            return EventBatchFfi {
                items: Vec::new(),
                closed: true,
            };
        };
        let items = batch
            .items
            .into_iter()
            .map(|item| {
                let is_gap = matches!(item, EventStreamItem::GapDetected { .. });
                let payload_json = serde_json::to_string(&item).unwrap_or_else(|_| "{}".to_owned());
                EventStreamItemFfi {
                    is_gap,
                    payload_json,
                }
            })
            .collect();
        EventBatchFfi {
            items,
            closed: batch.closed,
        }
    }

    pub fn cancel(&self) {
        self.sub.cancel();
    }
}

#[derive(uniffi::Object)]
pub struct LiveStreamHandle {
    sub: Arc<LiveSubscription>,
    runtime: Option<tokio::runtime::Handle>,
}

#[uniffi::export]
impl LiveStreamHandle {
    pub async fn next_batch(&self, max_items: u32, wait_timeout_ms: u64) -> LiveBatchFfi {
        let Some(handle) = self.runtime.clone() else {
            return LiveBatchFfi {
                items: Vec::new(),
                closed: true,
            };
        };
        let sub = self.sub.clone();
        let Ok(batch) = AbortOnDrop(
            handle.spawn(async move { sub.next_batch(max_items as usize, wait_timeout_ms).await }),
        )
        .join()
        .await
        else {
            return LiveBatchFfi {
                items: Vec::new(),
                closed: true,
            };
        };
        let items = batch
            .items
            .into_iter()
            .map(|n| LiveNotificationFfi {
                payload_json: serde_json::to_string(&n).unwrap_or_else(|_| "{}".to_owned()),
            })
            .collect();
        LiveBatchFfi {
            items,
            closed: batch.closed,
        }
    }

    pub fn cancel(&self) {
        self.sub.cancel();
    }
}

#[uniffi::export]
pub fn default_engine_config(base_url: String, data_dir: String) -> EngineConfigFfi {
    EngineConfigFfi {
        base_url,
        data_dir,
        log_level: "info".to_owned(),
        event_buffer_capacity: DEFAULT_EVENT_BUFFER_CAPACITY,
    }
}

#[uniffi::export]
pub fn normalize_api_url(url: String, hosted_api_url: String) -> String {
    core_normalize_api_url(&url, &hosted_api_url)
}

#[uniffi::export]
pub fn web_url_for_api(api_url: String) -> String {
    core_web_url_for_api(&api_url)
}

#[uniffi::export]
pub fn shift_year_month(month: String, delta_months: i32) -> Option<String> {
    core_shift_year_month(&month, delta_months)
}

#[uniffi::export]
pub fn classify_message_error(message: String) -> String {
    let err = match core_classify_message_error(message.clone()) {
        ErrorKind::DeviceClockSkew
        | ErrorKind::TlsError
        | ErrorKind::NoInternet
        | ErrorKind::ConnectionFailed
        | ErrorKind::Timeout => CoreError::from_network(&message),
        ErrorKind::Storage => CoreError::DatabaseError {
            recoverable: false,
            user_message: "Nomi couldn't read or save data on this device.".to_owned(),
            detail: if message.is_empty() {
                None
            } else {
                Some(message)
            },
        },
        _ => CoreError::InternalError {
            user_message: "Something went wrong. Please try again.".to_owned(),
            detail: if message.is_empty() {
                None
            } else {
                Some(message)
            },
        },
    };
    serde_json::to_string(&err).unwrap_or_else(|_| "{}".to_owned())
}

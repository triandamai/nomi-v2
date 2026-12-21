use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use nomi_core::{
    build_connectors, build_model_menu_groups, compose_message_with_attachments, crew_by_activity,
    group_thinking, is_status_only, parse_amount_cents, parse_content_blocks, parse_reply_steps,
    phase_activity, project_state_of, resolve_plan_action, share_link_url, split_attachments,
    standalone_suggestions, AccountSnapshot, ApplicationSnapshot, AuthFlowSnapshot, AuthStep,
    ChatSnapshot, ChatsSnapshot, Command, CommandEnvelope, CommandOutcome, CommandResultData,
    CompanionCue, ConnectionSnapshot, ConnectionStatus, ConnectionsSnapshot, CoreError,
    DomainEvent, DomainEventEnvelope, DomainEventType, EngineLifecycleState, EngineState,
    HomeSnapshot, LiveNotification, MemoriesSnapshot, MemorySort, MessageDeliveryStatus,
    MessagePageSnapshot, ModelsSnapshot, MoneySnapshot, NotificationCounts, NotificationFilter,
    NotificationsSnapshot, PlanOptionView, PlanSnapshot, ProfileHeatmap, ProjectItemView,
    ProjectToolsSnapshot, ProjectWorkspaceSnapshot, ProjectedMessage, ProjectsSnapshot,
    RegenerateStyle, RemindersSnapshot, SessionQueryFilter, SignOutReason, SnapshotData,
    SnapshotQuery, SnapshotResponse, StagedAttachment, SyncScope, TrafficRange, ValidationCode,
};
use serde_json::{json, Value};
use tokio::sync::watch;

use crate::client::NomiSdk;
use crate::config::SdkConfig;
use crate::device::DeviceInfo;
use crate::event::SdkEvent;
use crate::event_broker::{
    DomainEventSubscription, EventBroker, LiveBroker, LiveFilter, LiveSubscription,
};
use crate::logging;
use crate::network::auth::{CredentialStore, SignInResult, SignOutReason as AuthSignOutReason};
use crate::network::events::RealtimeEvent;
use crate::network::google_loopback::DesktopGoogleAuthFlow;
use crate::network::realtime::ConnectionState;
use crate::services::account::Memory;
use crate::services::home::{PreferencesUpdate, ProfileUpdate};
use crate::services::money::NewTransaction;
use crate::services::project_tools::DataSource;
use crate::services::projects::NewProjectIssue;
use crate::services::reminders::{NewReminder, ReminderAction};
use crate::storage::models::{MessageCursor, SessionFilter, STATUS_FAILED, STATUS_SENDING};
use crate::storage::repositories::{
    activity, attachments, drafts, events as event_repo, messages, notifications, outbox, sessions,
    snapshots as snapshot_repo,
};
use crate::storage::AccountStore;
use crate::sync::ChatBinding;
use crate::workers::uploads::UploadWorker;

const EVENT_RING_CAPACITY: usize = 1_024;
const DEFAULT_CHAT_LIMIT: u32 = 100;
const DEFAULT_NOTIFICATION_LIMIT: u32 = 100;

struct EngineCache {
    engine_state: EngineState,
    auth_flow: AuthFlowSnapshot,
    connection_status: ConnectionStatus,
    reconnect_attempt: u32,
    connection_error: Option<String>,
    network_available: bool,
    watched_topics: HashSet<String>,
    topic_watches: HashMap<String, Arc<crate::network::realtime::TopicWatch>>,
    chat_bindings: HashMap<String, (usize, Arc<ChatBinding>)>,
    desktop_google_flow: Option<Arc<DesktopGoogleAuthFlow>>,
    companion_cue: CompanionCue,
    active_org_id: Option<String>,
    pending_verification_challenge_id: Option<String>,
    pending_google_nonce: Option<String>,
    snapshots: HashMap<String, (Value, u64)>,
    account_user_id: Option<String>,
    selected_model_id: Option<String>,
}

impl EngineCache {
    fn new(active_org_id: Option<String>, user_id: Option<String>) -> Self {
        let step = if user_id.is_some() {
            AuthStep::SignedIn
        } else {
            AuthStep::SignedOut
        };
        Self {
            engine_state: EngineState::Created,
            auth_flow: AuthFlowSnapshot {
                step,
                email_hint: None,
                masked_email: None,
                google_in_progress: false,
                last_error: None,
                resend_after_secs: None,
            },
            connection_status: ConnectionStatus::Disconnected,
            reconnect_attempt: 0,
            connection_error: None,
            network_available: true,
            watched_topics: HashSet::new(),
            topic_watches: HashMap::new(),
            chat_bindings: HashMap::new(),
            desktop_google_flow: None,
            companion_cue: CompanionCue::Idle,
            active_org_id,
            pending_verification_challenge_id: None,
            pending_google_nonce: None,
            snapshots: HashMap::new(),
            account_user_id: user_id,
            selected_model_id: None,
        }
    }

    fn clear_account_state(&mut self) {
        self.snapshots.clear();
        for (_, watch) in self.topic_watches.drain() {
            watch.release();
        }
        self.watched_topics.clear();
        for (_, (_, binding)) in self.chat_bindings.drain() {
            binding.release();
        }
        if let Some(flow) = self.desktop_google_flow.take() {
            flow.cancel();
        }
        self.companion_cue = CompanionCue::Idle;
        self.active_org_id = None;
        self.account_user_id = None;
        self.selected_model_id = None;
        self.pending_verification_challenge_id = None;
        self.pending_google_nonce = None;
        self.auth_flow = AuthFlowSnapshot {
            step: AuthStep::SignedOut,
            email_hint: None,
            masked_email: None,
            google_in_progress: false,
            last_error: None,
            resend_after_secs: None,
        };
    }

    fn clear_workspace_caches(&mut self) {
        self.snapshots
            .retain(|key, _| key == "profile" || key == "preferences" || key == "workspaces");
        self.companion_cue = CompanionCue::Idle;
    }
}

/// Rust-first Command -> State Transition -> Event -> Snapshot engine.
pub struct ChatCoreEngine {
    sdk: Arc<NomiSdk>,
    events: Arc<EventBroker>,
    live: Arc<LiveBroker>,
    uploads: Arc<UploadWorker>,
    state: Arc<Mutex<EngineCache>>,
    command_lock: tokio::sync::Mutex<()>,
    bridge_stop: Mutex<Option<watch::Sender<bool>>>,
    bridge_task: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl ChatCoreEngine {
    pub fn new(
        config: SdkConfig,
        credentials: Box<dyn CredentialStore>,
    ) -> Result<Arc<Self>, CoreError> {
        let sdk = NomiSdk::new(config, credentials).map_err(|e| e.to_core_error())?;
        let user_id = sdk.signed_in_user().map(|u| u.user_id);
        let org_id = sdk.network.auth.active_org_id();
        Ok(Arc::new(Self {
            sdk,
            events: Arc::new(EventBroker::new(EVENT_RING_CAPACITY)),
            live: Arc::new(LiveBroker::new()),
            uploads: Arc::new(UploadWorker::new()),
            state: Arc::new(Mutex::new(EngineCache::new(org_id, user_id))),
            command_lock: tokio::sync::Mutex::new(()),
            bridge_stop: Mutex::new(None),
            bridge_task: Mutex::new(None),
        }))
    }

    pub fn runtime_handle(&self) -> Option<tokio::runtime::Handle> {
        self.sdk.runtime().ok()
    }

    pub async fn start(self: &Arc<Self>) -> Result<(), CoreError> {
        {
            let mut st = self.state.lock().expect("engine state poisoned");
            match st.engine_state {
                EngineState::Running => return Ok(()),
                EngineState::Stopped => {
                    return Err(CoreError::lifecycle(EngineLifecycleState::ShutDown))
                }
                EngineState::Starting | EngineState::Stopping | EngineState::Created => {
                    st.engine_state = EngineState::Starting;
                }
            }
        }
        self.start_event_bridge();
        if let Err(err) = self.sdk.start().await {
            let mut st = self.state.lock().expect("engine state poisoned");
            st.engine_state = EngineState::Stopped;
            return Err(err.to_core_error());
        }
        if let Some(user) = self.sdk.signed_in_user() {
            if let Ok(store) = self.sdk.open_account(user.user_id.clone()).await {
                self.seed_broker_from_store(&store).await;
            }
        }
        {
            let mut st = self.state.lock().expect("engine state poisoned");
            st.engine_state = EngineState::Running;
        }
        self.emit_ephemeral_event(
            DomainEventType::EngineStateChanged,
            DomainEvent::EngineStateChanged {
                state: EngineState::Running,
            },
            None,
        );
        Ok(())
    }

    pub async fn shutdown(&self) {
        {
            let mut st = self.state.lock().expect("engine state poisoned");
            if matches!(
                st.engine_state,
                EngineState::Stopping | EngineState::Stopped
            ) {
                return;
            }
            st.engine_state = EngineState::Stopping;
            st.clear_account_state();
        }
        self.uploads.clear_memory();
        if let Some(stop) = self
            .bridge_stop
            .lock()
            .expect("bridge stop poisoned")
            .take()
        {
            stop.send_replace(true);
        }
        let task = self
            .bridge_task
            .lock()
            .expect("bridge task poisoned")
            .take();
        if let Some(handle) = task {
            if let Ok(rt) = self.sdk.runtime() {
                let _ = rt
                    .spawn(async move {
                        let _ =
                            tokio::time::timeout(std::time::Duration::from_secs(2), handle).await;
                    })
                    .await;
            } else {
                let _ = handle.await;
            }
        }
        self.sdk.shutdown().await;
        {
            let mut st = self.state.lock().expect("engine state poisoned");
            st.engine_state = EngineState::Stopped;
        }
        self.emit_ephemeral_event(
            DomainEventType::EngineStateChanged,
            DomainEvent::EngineStateChanged {
                state: EngineState::Stopped,
            },
            None,
        );
        self.events.close();
        self.live.close();
    }

    pub async fn subscribe_events(
        &self,
        after_seq: Option<u64>,
        buffer_capacity: usize,
    ) -> Arc<DomainEventSubscription> {
        let (replayed, earliest) = match (after_seq, self.sdk.current_account()) {
            (Some(cursor), Some(store)) => {
                let rows = store
                    .read(move |conn| event_repo::list_after(conn, cursor, 500))
                    .await
                    .unwrap_or_default();
                let min_seq = store.read(event_repo::earliest_seq).await.ok().flatten();
                (rows, min_seq)
            }
            _ => (Vec::new(), None),
        };
        self.events
            .subscribe(after_seq, buffer_capacity, replayed, earliest)
    }

    pub fn subscribe_live(
        &self,
        filter: LiveFilter,
        buffer_capacity: usize,
    ) -> Arc<LiveSubscription> {
        self.live.subscribe(filter, buffer_capacity)
    }

    pub fn device_id(&self) -> String {
        self.sdk.device_id()
    }

    pub fn set_app_foreground(&self, foreground: bool) {
        self.sdk.set_foreground(foreground);
    }

    pub async fn execute(&self, envelope: CommandEnvelope) -> Result<CommandOutcome, CoreError> {
        envelope.validate()?;
        let state = self
            .state
            .lock()
            .expect("engine state poisoned")
            .engine_state;
        if state == EngineState::Stopped || state == EngineState::Stopping {
            return Err(CoreError::lifecycle(EngineLifecycleState::ShutDown));
        }
        let command_id = envelope.command_id.clone();
        let command_name = envelope.command.name();
        if let Some(expected) = envelope.expected_account_id.as_deref() {
            let current = self.sdk.signed_in_user().map(|u| u.user_id);
            if current.as_deref() != Some(expected) {
                return Err(CoreError::lifecycle(EngineLifecycleState::AccountClosed));
            }
        }

        let outcome = if matches!(
            envelope.command,
            Command::CancelGoogleSignIn | Command::AwaitDesktopGoogleSignIn
        ) {
            self.dispatch_command(&command_id, envelope.command).await
        } else {
            let _serial = self.command_lock.lock().await;
            self.dispatch_command(&command_id, envelope.command).await
        };
        match outcome {
            Ok((committed_seq, result)) => Ok(CommandOutcome {
                command_id,
                committed_seq,
                result,
            }),
            Err(err) => {
                self.emit_ephemeral_event(
                    DomainEventType::CommandFailed,
                    DomainEvent::CommandFailed {
                        command_id: command_id.clone(),
                        command_name: command_name.to_owned(),
                        error: err.clone(),
                    },
                    Some(command_id),
                );
                Err(err)
            }
        }
    }

    async fn dispatch_command(
        &self,
        cmd_id: &str,
        command: Command,
    ) -> Result<(u64, CommandResultData), CoreError> {
        match command {
            Command::RegisterDevice { device } => {
                let info = DeviceInfo {
                    platform: device.platform,
                    name: device.name,
                    brand: device.brand,
                    model: device.model,
                    os_name: device.os_name,
                    os_version: device.os_version,
                    app_version: device.app_version,
                };
                self.sdk
                    .set_device(info)
                    .await
                    .map_err(|e| e.to_core_error())?;
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::RestoreSession => {
                if let Some(user) = self.sdk.signed_in_user() {
                    let store = self
                        .sdk
                        .open_account(user.user_id.clone())
                        .await
                        .map_err(|e| e.to_core_error())?;
                    self.seed_broker_from_store(&store).await;
                    let org_id = self.sdk.network.auth.active_org_id();
                    {
                        let mut st = self.state.lock().expect("engine state poisoned");
                        st.account_user_id = Some(user.user_id.clone());
                        st.active_org_id = org_id.clone();
                        st.auth_flow.step = AuthStep::SignedIn;
                        st.auth_flow.last_error = None;
                    }
                    let seq = self
                        .emit_committed_or_ephemeral(
                            DomainEventType::UserAuthenticated,
                            DomainEvent::UserAuthenticated {
                                user_id: user.user_id,
                                org_id,
                            },
                            Some(cmd_id.to_owned()),
                        )
                        .await;
                    return Ok((seq, CommandResultData::Accepted));
                }
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::BeginGoogleSignIn { .. } => {
                let challenge = crate::network::auth::prepare_google_sign_in()
                    .map_err(|e| e.to_core_error())?;
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.pending_google_nonce = Some(challenge.raw_nonce.clone());
                    st.auth_flow.google_in_progress = true;
                    st.auth_flow.last_error = None;
                }
                Ok((
                    self.events.latest_seq(),
                    CommandResultData::GoogleChallenge {
                        auth_url: String::new(),
                        state: challenge.hashed_nonce.clone(),
                        nonce: challenge.raw_nonce,
                        hashed_nonce: challenge.hashed_nonce,
                    },
                ))
            }
            Command::BeginDesktopGoogleSignIn {
                client_id,
                client_secret,
            } => {
                if let Some(prev) = self
                    .state
                    .lock()
                    .expect("engine state poisoned")
                    .desktop_google_flow
                    .take()
                {
                    prev.cancel();
                }
                let flow = self
                    .sdk
                    .start_desktop_google_sign_in(client_id, client_secret)
                    .await
                    .map_err(|e| {
                        let ce = e.to_core_error();
                        self.set_auth_error(ce.clone());
                        ce
                    })?;
                let auth_url = flow.auth_url();
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.desktop_google_flow = Some(flow);
                    st.auth_flow.google_in_progress = true;
                    st.auth_flow.last_error = None;
                }
                Ok((
                    self.events.latest_seq(),
                    CommandResultData::GoogleChallenge {
                        auth_url,
                        state: String::new(),
                        nonce: String::new(),
                        hashed_nonce: String::new(),
                    },
                ))
            }
            Command::AwaitDesktopGoogleSignIn => {
                let flow = self
                    .state
                    .lock()
                    .expect("engine state poisoned")
                    .desktop_google_flow
                    .clone()
                    .ok_or_else(|| {
                        CoreError::validation(
                            None,
                            ValidationCode::InvalidArgument,
                            "Start Google sign-in first.",
                        )
                    })?;
                let res = flow.await_completion().await;
                self.state
                    .lock()
                    .expect("engine state poisoned")
                    .desktop_google_flow = None;
                let user = res.map_err(|e| {
                    let ce = e.to_core_error();
                    self.set_auth_error(ce.clone());
                    ce
                })?;
                let seq = self.on_signed_in(&user.user_id, cmd_id).await?;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SignInWithGoogleIdToken {
                id_token,
                raw_nonce,
            } => {
                let nonce = raw_nonce.or_else(|| {
                    self.state
                        .lock()
                        .expect("engine state poisoned")
                        .pending_google_nonce
                        .take()
                });
                let user = self
                    .sdk
                    .sign_in_with_google_id_token(id_token, nonce)
                    .await
                    .map_err(|e| {
                        let ce = e.to_core_error();
                        self.set_auth_error(ce.clone());
                        ce
                    })?;
                let seq = self.on_signed_in(&user.user_id, cmd_id).await?;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SignInWithGoogleCode { code, state, .. } => {
                let user = self
                    .sdk
                    .finish_google_sign_in(code, state)
                    .await
                    .map_err(|e| {
                        let ce = e.to_core_error();
                        self.set_auth_error(ce.clone());
                        ce
                    })?;
                let seq = self.on_signed_in(&user.user_id, cmd_id).await?;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CancelGoogleSignIn => {
                let flow = {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.pending_google_nonce = None;
                    st.auth_flow.google_in_progress = false;
                    st.auth_flow.step = if self.sdk.signed_in_user().is_some() {
                        AuthStep::SignedIn
                    } else {
                        AuthStep::SignedOut
                    };
                    st.desktop_google_flow.take()
                };
                if let Some(flow) = flow {
                    flow.cancel();
                }
                let seq = self.emit_ephemeral_event(
                    DomainEventType::AuthFlowUpdated,
                    DomainEvent::AuthFlowUpdated {
                        step: "cancelled".to_owned(),
                        error: None,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::LoginWithPassword {
                identifier,
                password,
            } => {
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.auth_flow.step = AuthStep::SigningIn;
                    st.auth_flow.email_hint = Some(identifier.clone());
                    st.auth_flow.last_error = None;
                }
                match self.sdk.sign_in(identifier, password).await {
                    Ok(SignInResult::SignedIn { user }) => {
                        let seq = self.on_signed_in(&user.user_id, cmd_id).await?;
                        Ok((seq, CommandResultData::Accepted))
                    }
                    Ok(SignInResult::EmailCodeRequired { verification }) => {
                        let mut st = self.state.lock().expect("engine state poisoned");
                        st.pending_verification_challenge_id = Some(verification.challenge_id);
                        st.auth_flow.step = AuthStep::AwaitingEmailCode;
                        st.auth_flow.masked_email = Some(verification.email);
                        st.auth_flow.resend_after_secs = Some(verification.resend_in.max(0) as u32);
                        st.auth_flow.last_error = None;
                        drop(st);
                        let seq = self.emit_ephemeral_event(
                            DomainEventType::AuthFlowUpdated,
                            DomainEvent::AuthFlowUpdated {
                                step: "awaiting_email_code".to_owned(),
                                error: None,
                            },
                            Some(cmd_id.to_owned()),
                        );
                        Ok((seq, CommandResultData::Accepted))
                    }
                    Err(err) => {
                        let ce = err.to_core_error();
                        self.set_auth_error(ce.clone());
                        Err(ce)
                    }
                }
            }
            Command::RequestPasswordReset { email, language } => {
                self.sdk
                    .forgot_password(email, language)
                    .await
                    .map_err(|e| e.to_core_error())?;
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::VerifyEmailCode { code } => {
                let challenge_id = self
                    .state
                    .lock()
                    .expect("engine state poisoned")
                    .pending_verification_challenge_id
                    .clone()
                    .ok_or_else(|| {
                        CoreError::validation(
                            Some("code"),
                            ValidationCode::InvalidCode,
                            "Please start sign-in again to request a fresh code.",
                        )
                    })?;
                let user = self
                    .sdk
                    .verify_email_code(challenge_id, code)
                    .await
                    .map_err(|e| {
                        let ce = e.to_core_error();
                        self.set_auth_error(ce.clone());
                        ce
                    })?;
                let seq = self.on_signed_in(&user.user_id, cmd_id).await?;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::ResendEmailCode => {
                let challenge_id = self
                    .state
                    .lock()
                    .expect("engine state poisoned")
                    .pending_verification_challenge_id
                    .clone()
                    .ok_or_else(|| {
                        CoreError::validation(
                            Some("code"),
                            ValidationCode::Required,
                            "Please start sign-in again to request a fresh code.",
                        )
                    })?;
                let verification = self
                    .sdk
                    .resend_email_code(challenge_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.pending_verification_challenge_id = Some(verification.challenge_id);
                    st.auth_flow.resend_after_secs = Some(verification.resend_in.max(0) as u32);
                    st.auth_flow.last_error = None;
                }
                let seq = self.emit_ephemeral_event(
                    DomainEventType::AuthFlowUpdated,
                    DomainEvent::AuthFlowUpdated {
                        step: "awaiting_email_code".to_owned(),
                        error: None,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CancelEmailVerification => {
                let mut st = self.state.lock().expect("engine state poisoned");
                st.pending_verification_challenge_id = None;
                st.auth_flow.step = AuthStep::SignedOut;
                st.auth_flow.masked_email = None;
                st.auth_flow.resend_after_secs = None;
                st.auth_flow.last_error = None;
                drop(st);
                let seq = self.emit_ephemeral_event(
                    DomainEventType::AuthFlowUpdated,
                    DomainEvent::AuthFlowUpdated {
                        step: "signed_out".to_owned(),
                        error: None,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CompleteUsername { username } => {
                let update = ProfileUpdate {
                    display_name: None,
                    username: Some(username),
                };
                let profile = self
                    .sdk
                    .update_profile(update)
                    .await
                    .map_err(|e| e.to_core_error())?;
                self.cache_snapshot(
                    "profile",
                    serde_json::to_value(&profile).unwrap_or(Value::Null),
                )
                .await;
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.auth_flow.step = AuthStep::SignedIn;
                }
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::ProfileUpdated,
                        DomainEvent::ProfileUpdated,
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::Logout => {
                self.uploads.clear_memory();
                let _ = self.sdk.sign_out().await;
                self.state
                    .lock()
                    .expect("engine state poisoned")
                    .clear_account_state();
                self.live.publish(LiveNotification::CompanionCueChanged {
                    cue: CompanionCue::Idle,
                });
                let seq = self.emit_ephemeral_event(
                    DomainEventType::UserLoggedOut,
                    DomainEvent::UserLoggedOut {
                        reason: SignOutReason::UserRequested,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SwitchAccount { user_id } => {
                self.uploads.clear_memory();
                self.state
                    .lock()
                    .expect("engine state poisoned")
                    .clear_account_state();
                let store = self
                    .sdk
                    .open_account(user_id.clone())
                    .await
                    .map_err(|e| e.to_core_error())?;
                self.seed_broker_from_store(&store).await;
                let org_id = self.sdk.network.auth.active_org_id();
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.account_user_id = Some(user_id.clone());
                    st.active_org_id = org_id.clone();
                }
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::AccountChanged,
                        DomainEvent::AccountChanged {
                            account_id: Some(user_id),
                            org_id,
                        },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::RemoveAccount { user_id } => {
                self.uploads.clear_memory();
                self.sdk
                    .remove_account(user_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                self.state
                    .lock()
                    .expect("engine state poisoned")
                    .clear_account_state();
                let seq = self.emit_ephemeral_event(
                    DomainEventType::AccountChanged,
                    DomainEvent::AccountChanged {
                        account_id: None,
                        org_id: None,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SwitchWorkspace { org_id } => {
                let target = org_id.unwrap_or_default();
                self.sdk
                    .network
                    .auth
                    .switch_active_org(&target)
                    .await
                    .map_err(|e| e.to_core_error())?;
                if !target.is_empty() {
                    let _ = self.sdk.choose_project_workspace(target.clone()).await;
                }
                self.uploads.clear_memory();
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.clear_workspace_caches();
                    st.active_org_id = Some(target.clone()).filter(|s| !s.is_empty());
                }
                self.sdk.reconnect();
                let next_org = self.sdk.network.auth.active_org_id();
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::WorkspaceChanged,
                        DomainEvent::WorkspaceChanged { org_id: next_org },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CreateWorkspace { name } => {
                let _ = name;
                Err(CoreError::validation(
                    Some("name"),
                    ValidationCode::InvalidArgument,
                    "Creating a workspace isn't supported yet.",
                ))
            }
            Command::SetNetworkAvailable { available } => {
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.network_available = available;
                    if !available {
                        st.connection_status = ConnectionStatus::Offline;
                    }
                }
                if available {
                    self.sdk.reconnect();
                } else {
                    self.live.publish(LiveNotification::ConnectionChanged {
                        status: ConnectionStatus::Offline,
                        attempt: 0,
                        last_error: None,
                    });
                }
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::SetForegroundChat { session_id } => {
                self.sdk.set_foreground_chat(session_id);
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::WatchTopic { topic } => {
                let watch = self
                    .sdk
                    .watch_topic(topic.clone())
                    .map_err(|e| e.to_core_error())?;
                let mut st = self.state.lock().expect("engine state poisoned");
                st.watched_topics.insert(topic.clone());
                st.topic_watches.insert(topic, watch);
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::UnwatchTopic { topic } => {
                let mut st = self.state.lock().expect("engine state poisoned");
                st.watched_topics.remove(&topic);
                if let Some(w) = st.topic_watches.remove(&topic) {
                    w.release();
                }
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::Refresh { scope, session_id } => {
                self.refresh_scope(scope, session_id.as_deref()).await?;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::SynchronizationCompleted,
                        DomainEvent::SynchronizationCompleted {
                            scope: serde_json::to_string(&scope)
                                .unwrap_or_default()
                                .trim_matches('"')
                                .to_owned(),
                            session_id,
                        },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::LoadOlderMessages { session_id, .. } => {
                let _ = self
                    .sdk
                    .load_older_messages(session_id.clone())
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::SynchronizationCompleted,
                        DomainEvent::SynchronizationCompleted {
                            scope: "messages".to_owned(),
                            session_id: Some(session_id),
                        },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CreateChat { project_id, .. } => {
                let sid = if let Some(pid) = project_id {
                    self.sdk
                        .create_project(Some(pid))
                        .await
                        .map_err(|e| e.to_core_error())?
                        .session_id
                } else {
                    self.sdk
                        .create_session()
                        .await
                        .map_err(|e| e.to_core_error())?
                };
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::ChatCreated,
                        DomainEvent::ChatCreated {
                            session_id: sid.clone(),
                        },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((
                    seq,
                    CommandResultData::Created {
                        id: sid,
                        payload: None,
                    },
                ))
            }
            Command::BindChat { session_id } => {
                let key = session_id.to_lowercase();
                let already_bound = {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    if let Some((count, _)) = st.chat_bindings.get_mut(&key) {
                        *count += 1;
                        true
                    } else {
                        false
                    }
                };
                if !already_bound {
                    let binding = self
                        .sdk
                        .bind_chat(key.clone())
                        .map_err(|e| e.to_core_error())?;
                    self.state
                        .lock()
                        .expect("engine state poisoned")
                        .chat_bindings
                        .insert(key, (1, binding));
                }
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::UnbindChat { session_id } => {
                let key = session_id.to_lowercase();
                let removed = {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    match st.chat_bindings.get_mut(&key) {
                        Some((count, _)) if *count > 1 => {
                            *count -= 1;
                            None
                        }
                        Some(_) => st.chat_bindings.remove(&key).map(|(_, b)| b),
                        None => None,
                    }
                };
                if let Some(binding) = removed {
                    binding.release();
                }
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::RenameChat { session_id, title } => {
                self.sdk
                    .sync()
                    .map_err(|e| e.to_core_error())?
                    .rename_session(&session_id, &title)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::ChatUpdated,
                        DomainEvent::ChatUpdated { session_id },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SetChatPinned { session_id, pinned } => {
                self.sdk
                    .sync()
                    .map_err(|e| e.to_core_error())?
                    .set_session_pinned(&session_id, pinned)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::ChatUpdated,
                        DomainEvent::ChatUpdated { session_id },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SetChatProject {
                session_id,
                project_id,
            } => {
                self.sdk
                    .sync()
                    .map_err(|e| e.to_core_error())?
                    .set_session_project(&session_id, project_id.as_deref())
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::ChatUpdated,
                        DomainEvent::ChatUpdated { session_id },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::DeleteChat { session_id } => {
                self.sdk
                    .sync()
                    .map_err(|e| e.to_core_error())?
                    .delete_session(&session_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::ChatDeleted,
                        DomainEvent::ChatDeleted { session_id },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SendMessage {
                session_id,
                text,
                attachment_ids,
                model_id,
                client_idempotency_key,
                ..
            } => {
                if let Some(model) = model_id {
                    let _ = self.sdk.set_chat_model(session_id.clone(), model).await;
                }
                let final_text = if attachment_ids.is_empty() {
                    text
                } else {
                    let store = self.require_store()?;
                    let parts: Vec<nomi_core::AttachmentPart> = store
                        .read(move |conn| {
                            let mut out = Vec::new();
                            for local_id in attachment_ids {
                                if let Some(att) = attachments::get(conn, &local_id)? {
                                    if let Some(sid) = att.server_id {
                                        let kind = if att.mime_type.starts_with("image/") {
                                            "image"
                                        } else {
                                            "file"
                                        }
                                        .to_owned();
                                        out.push(nomi_core::AttachmentPart {
                                            id: sid,
                                            name: att.filename,
                                            kind,
                                            mime: att.mime_type,
                                            size: att.byte_len,
                                        });
                                    }
                                }
                            }
                            Ok(out)
                        })
                        .await
                        .unwrap_or_default();
                    compose_message_with_attachments(&text, &parts)
                };
                let key = client_idempotency_key.unwrap_or_else(|| cmd_id.to_owned());
                let org_id = self
                    .state
                    .lock()
                    .expect("engine state poisoned")
                    .active_org_id
                    .clone();
                let (local_id, outbox_key, committed) = self
                    .sdk
                    .send_message_with_key(
                        session_id,
                        Some(key),
                        final_text,
                        org_id,
                        Some(cmd_id.to_owned()),
                    )
                    .await
                    .map_err(|e| e.to_core_error())?;
                let mut seq = self.events.latest_seq();
                for env in committed {
                    seq = env.seq;
                    self.events.publish(env);
                }
                Ok((
                    seq,
                    CommandResultData::Queued {
                        local_id,
                        outbox_id: Some(outbox_key),
                    },
                ))
            }
            Command::EditMessage {
                session_id,
                message_id,
                text,
            } => {
                self.sdk
                    .sync()
                    .map_err(|e| e.to_core_error())?
                    .edit_message(&session_id, &message_id, &text)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::MessageUpdated,
                        DomainEvent::MessageUpdated {
                            session_id,
                            message_id,
                        },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::DeleteMessage {
                session_id,
                message_id,
            } => {
                self.sdk
                    .delete_message(session_id.clone(), message_id.clone())
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::MessageDeleted,
                        DomainEvent::MessageDeleted {
                            session_id,
                            message_id,
                        },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::RetryOutboxMessage { outbox_id } => {
                let _ = self
                    .sdk
                    .retry_outbox(outbox_id.clone())
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::MessageDeliveryChanged,
                    DomainEvent::MessageDeliveryChanged {
                        session_id: String::new(),
                        outbox_id,
                        local_id: None,
                        server_message_id: None,
                        status: MessageDeliveryStatus::Queued,
                        error: None,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::DiscardOutboxMessage { outbox_id } => {
                let _ = self
                    .sdk
                    .discard_outbox(outbox_id.clone())
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::MessageDeliveryChanged,
                    DomainEvent::MessageDeliveryChanged {
                        session_id: String::new(),
                        outbox_id,
                        local_id: None,
                        server_message_id: None,
                        status: MessageDeliveryStatus::Discarded,
                        error: None,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::RegenerateMessage {
                session_id,
                message_id,
                style,
            } => {
                let style_wire = match style {
                    RegenerateStyle::Default => "again",
                    RegenerateStyle::Shorter => "shorter",
                    RegenerateStyle::Longer => "longer",
                    RegenerateStyle::MoreDirect => "direct",
                    RegenerateStyle::Simpler => "list",
                };
                self.sdk
                    .regenerate_message(
                        session_id.clone(),
                        message_id.clone(),
                        style_wire.to_owned(),
                    )
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::MessageUpdated,
                    DomainEvent::MessageUpdated {
                        session_id,
                        message_id,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::StopChatTurn { session_id } => {
                let _ = self
                    .sdk
                    .send_message(session_id, "/stop".to_owned())
                    .await
                    .map_err(|e| e.to_core_error())?;
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::ApproveToolCall {
                session_id,
                approval_id,
                approved,
                ..
            } => {
                self.sdk
                    .resolve_approval(session_id.clone(), approval_id.clone(), approved, false)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let status = if approved { "approved" } else { "denied" }.to_owned();
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ApprovalUpdated,
                    DomainEvent::ApprovalUpdated {
                        session_id,
                        approval_id,
                        status,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SetMessageFeedback {
                session_id,
                message_id,
                rating,
                note,
            } => {
                self.sdk
                    .rate_message(
                        session_id.clone(),
                        message_id.clone(),
                        rating,
                        vec![],
                        note,
                        false,
                    )
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::MessageUpdated,
                    DomainEvent::MessageUpdated {
                        session_id,
                        message_id,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::MarkMessageAsRead { session_id, .. }
            | Command::MarkChatAsRead { session_id } => {
                let store = self.require_store()?;
                let sid = session_id.clone();
                store
                    .write(move |tx| sessions::mark_read(tx, &sid))
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::ChatUpdated,
                        DomainEvent::ChatUpdated { session_id },
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::StageAttachment {
                scope,
                filename,
                mime_type,
                byte_len,
                bytes_base64,
                local_path,
            } => {
                let store = self.require_store()?;
                let scope_key = UploadWorker::scope_key(&scope);
                let staged = self
                    .uploads
                    .stage(
                        store,
                        self.sdk.services.clone(),
                        cmd_id.to_owned(),
                        scope,
                        filename,
                        mime_type,
                        byte_len,
                        bytes_base64,
                        local_path,
                    )
                    .await?;
                let state_str = format!("{:?}", staged.state).to_ascii_lowercase();
                let seq = self.emit_ephemeral_event(
                    DomainEventType::AttachmentStateChanged,
                    DomainEvent::AttachmentStateChanged {
                        scope: scope_key,
                        local_id: staged.local_id.clone(),
                        state: state_str,
                        server_id: staged.server_id.clone(),
                        error: staged.error.clone(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Payload {
                        value: serde_json::to_value(staged).unwrap_or(Value::Null),
                    },
                ))
            }
            Command::RetryAttachmentUpload { scope, local_id } => {
                let store = self.require_store()?;
                let scope_key = UploadWorker::scope_key(&scope);
                let staged = self
                    .uploads
                    .retry(store, self.sdk.services.clone(), local_id.clone())
                    .await?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::AttachmentStateChanged,
                    DomainEvent::AttachmentStateChanged {
                        scope: scope_key,
                        local_id,
                        state: format!("{:?}", staged.state).to_ascii_lowercase(),
                        server_id: staged.server_id.clone(),
                        error: staged.error.clone(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Payload {
                        value: serde_json::to_value(staged).unwrap_or(Value::Null),
                    },
                ))
            }
            Command::RemoveAttachment { scope, local_id } => {
                let store = self.require_store()?;
                let scope_key = UploadWorker::scope_key(&scope);
                self.uploads
                    .remove(store, self.sdk.services.clone(), local_id.clone())
                    .await?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::AttachmentStateChanged,
                    DomainEvent::AttachmentStateChanged {
                        scope: scope_key,
                        local_id,
                        state: "removed".to_owned(),
                        server_id: None,
                        error: None,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::ClearAttachments { scope } => {
                let store = self.require_store()?;
                self.uploads.clear_scope(store, scope).await?;
                Ok((self.events.latest_seq(), CommandResultData::Accepted))
            }
            Command::MarkNotificationRead { notification_id } => {
                self.sdk
                    .mark_notification_read(notification_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let unread = self.unread_count().await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::NotificationsUpdated,
                    DomainEvent::NotificationsUpdated {
                        unread_count: unread,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::MarkAllNotificationsRead => {
                self.sdk
                    .mark_all_notifications_read()
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::NotificationsUpdated,
                    DomainEvent::NotificationsUpdated { unread_count: 0 },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::DismissNotification { notification_id } => {
                self.sdk
                    .mark_notification_read(notification_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let unread = self.unread_count().await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::NotificationsUpdated,
                    DomainEvent::NotificationsUpdated {
                        unread_count: unread,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::FetchAttachmentBytes {
                attachment_id,
                preview,
            } => {
                let bytes = if preview {
                    self.sdk.attachment_preview(attachment_id).await
                } else {
                    self.sdk.attachment_content(attachment_id).await
                }
                .map_err(|e| e.to_core_error())?;
                let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                Ok((
                    self.events.latest_seq(),
                    CommandResultData::Payload {
                        value: json!({ "bytes_base64": encoded }),
                    },
                ))
            }
            Command::LoadMoreNotifications => {
                let has_more = self
                    .sdk
                    .load_more_notifications()
                    .await
                    .map_err(|e| e.to_core_error())?;
                let unread = self.unread_count().await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::NotificationsUpdated,
                    DomainEvent::NotificationsUpdated {
                        unread_count: unread,
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Payload {
                        value: json!({ "has_more": has_more }),
                    },
                ))
            }
            Command::UpdatePreferences { patch } => {
                let drawer_pins = patch.get("drawer_pins").and_then(Value::as_array).map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                });
                let update = PreferencesUpdate {
                    theme: patch
                        .get("theme")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    accent_color: patch
                        .get("accent_color")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    timezone: patch
                        .get("timezone")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    language: patch
                        .get("language")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    home_layout: patch
                        .get("home_layout")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    drawer_pins,
                    drawer_recents: patch.get("drawer_recents").and_then(Value::as_bool),
                    drawer_recents_limit: patch
                        .get("drawer_recents_limit")
                        .and_then(Value::as_u64)
                        .map(|v| v as u32),
                };
                let prefs = self
                    .sdk
                    .update_preferences(update)
                    .await
                    .map_err(|e| e.to_core_error())?;
                self.cache_snapshot(
                    "preferences",
                    serde_json::to_value(&prefs).unwrap_or(Value::Null),
                )
                .await;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::PreferencesUpdated,
                        DomainEvent::PreferencesUpdated,
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::UpdateProfile { patch } => {
                let update = ProfileUpdate {
                    display_name: patch
                        .get("display_name")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    username: patch
                        .get("username")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                };
                let profile = self
                    .sdk
                    .update_profile(update)
                    .await
                    .map_err(|e| e.to_core_error())?;
                self.cache_snapshot(
                    "profile",
                    serde_json::to_value(&profile).unwrap_or(Value::Null),
                )
                .await;
                let seq = self
                    .emit_committed_or_ephemeral(
                        DomainEventType::ProfileUpdated,
                        DomainEvent::ProfileUpdated,
                        Some(cmd_id.to_owned()),
                    )
                    .await;
                Ok((seq, CommandResultData::Accepted))
            }
            Command::RevokeSession { .. }
            | Command::RevokeOtherSessions
            | Command::DeleteAccount { .. } => Err(CoreError::validation(
                None,
                ValidationCode::InvalidArgument,
                "This account action must be completed on the web.",
            )),
            Command::CreateShareLink {
                session_id,
                message_id,
            } => {
                let share = self
                    .sdk
                    .share_reply(session_id, message_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let url = share_link_url(self.sdk.config.base_url.as_str(), &share.token);
                Ok((
                    self.events.latest_seq(),
                    CommandResultData::ShareLink {
                        token: share.token,
                        url,
                    },
                ))
            }
            Command::RevokeShareLink { .. } => Err(CoreError::validation(
                None,
                ValidationCode::InvalidArgument,
                "Manage share links from the web app.",
            )),
            Command::CreateTransaction {
                kind,
                amount_text,
                category,
                merchant,
                note,
                occurred_at,
                ..
            } => {
                let cents = parse_amount_cents(&amount_text).unwrap_or(0);
                let tx = NewTransaction {
                    kind,
                    amount_cents: Some(cents),
                    category: category.unwrap_or_else(|| "general".to_owned()),
                    description: merchant.or(note).unwrap_or_default(),
                    occurred_at,
                    items: Vec::new(),
                };
                self.sdk
                    .add_transaction(tx)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Money, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "money".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::DeleteTransaction { .. } => Err(CoreError::validation(
                None,
                ValidationCode::InvalidArgument,
                "Deleting a transaction isn't supported yet.",
            )),
            Command::UpsertBudget {
                category,
                limit_text,
                month,
            } => {
                let cents = parse_amount_cents(&limit_text).unwrap_or(0);
                self.sdk
                    .set_budget(category, cents)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_money(Some(&month)).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "money".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CreateReminder {
                title,
                due_at,
                recurrence,
                note,
            } => {
                let created = self
                    .sdk
                    .create_reminder(NewReminder {
                        title,
                        due_at,
                        recurrence,
                        notes: note,
                    })
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Reminders, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "reminders".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Created {
                        id: created.id,
                        payload: None,
                    },
                ))
            }
            Command::CompleteReminder { reminder_id } => {
                self.sdk
                    .act_on_reminder(reminder_id, ReminderAction::Done)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Reminders, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "reminders".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CancelReminder { reminder_id } => {
                self.sdk
                    .act_on_reminder(reminder_id, ReminderAction::Cancel)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Reminders, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "reminders".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SnoozeReminder { reminder_id, until } => {
                let minutes = until.trim().parse::<u32>().unwrap_or(15);
                self.sdk
                    .act_on_reminder(reminder_id, ReminderAction::Snooze { minutes })
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Reminders, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "reminders".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CancelScheduledTask { task_id } => {
                self.sdk
                    .cancel_scheduled_task(task_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Reminders, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "reminders".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CreateMemory { .. } => Err(CoreError::validation(
                None,
                ValidationCode::InvalidArgument,
                "Add memories through chat so Nomi can confirm them.",
            )),
            Command::EditMemory {
                memory_id,
                content,
                kind,
            } => {
                self.sdk
                    .edit_memory(memory_id, content, kind)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Memories, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "memories".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::ConfirmMemory { memory_id } => {
                self.sdk
                    .confirm_memory(memory_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Memories, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "memories".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::DeleteMemory { memory_id } => {
                self.sdk
                    .delete_memory(memory_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Memories, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "memories".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::ClearMemories => {
                let items = self.sdk.memories().await.map_err(|e| e.to_core_error())?;
                for m in items {
                    let _ = self.sdk.delete_memory(m.id).await;
                }
                let _ = self.refresh_scope(SyncScope::Memories, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "memories".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SetModelVisibility { model_id, visible } => {
                self.sdk
                    .set_model_visibility(vec![crate::services::models::ModelVisibilityChange {
                        key: model_id,
                        enabled: visible,
                    }])
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Models, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "models".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SetDefaultModel { model_id } => {
                let choice = self
                    .sdk
                    .set_default_model(model_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Models, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "models".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Payload {
                        value: serde_json::to_value(choice).unwrap_or(Value::Null),
                    },
                ))
            }
            Command::SetChatModel {
                session_id,
                model_id,
            } => {
                let choice = self
                    .sdk
                    .set_chat_model(session_id.clone(), model_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ChatUpdated,
                    DomainEvent::ChatUpdated { session_id },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Payload {
                        value: serde_json::to_value(choice).unwrap_or(Value::Null),
                    },
                ))
            }
            Command::SetCodingSelection {
                kind,
                admin_model_id,
            } => {
                self.sdk
                    .set_coding_selection(kind, admin_model_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Models, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "models".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::ConnectLlmProvider {
                provider,
                api_key,
                label,
            } => {
                let conn = self
                    .sdk
                    .connect_llm_provider(provider, Some(api_key), label)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Models, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "models".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Created {
                        id: conn.id,
                        payload: None,
                    },
                ))
            }
            Command::DisconnectLlmProvider { connection_id } => {
                self.sdk
                    .disconnect_llm_provider(connection_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Models, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "models".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::StartPlanCheckout { plan_id } => {
                let url = self
                    .sdk
                    .checkout_plan(plan_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                Ok((
                    self.events.latest_seq(),
                    CommandResultData::CheckoutUrl { url },
                ))
            }
            Command::JoinPlanWaitlist { plan_id } => {
                let _ = self
                    .sdk
                    .join_plan_waitlist(plan_id)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Usage, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::DomainCollectionUpdated,
                    DomainEvent::DomainCollectionUpdated {
                        collection: "plan".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::DisconnectGoogle | Command::DisconnectHevy => Err(CoreError::validation(
                None,
                ValidationCode::InvalidArgument,
                "Manage connector links from the web app.",
            )),
            Command::CreateProject { .. } => {
                let created = self
                    .sdk
                    .create_project(None)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Projects, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectChanged,
                    DomainEvent::ProjectChanged {
                        project_id: created.project_id.clone(),
                        action: "created".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Created {
                        id: created.project_id,
                        payload: Some(json!({ "session_id": created.session_id })),
                    },
                ))
            }
            Command::LoadProjectFile { project_id, path } => {
                let bytes = self
                    .sdk
                    .project_file(project_id, path)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let text = String::from_utf8(bytes).ok();
                Ok((
                    self.events.latest_seq(),
                    CommandResultData::Payload {
                        value: json!({ "content": text }),
                    },
                ))
            }
            Command::UpdateProject { .. }
            | Command::WriteProjectFile { .. }
            | Command::DeleteProjectFile { .. } => Err(CoreError::validation(
                None,
                ValidationCode::InvalidArgument,
                "Edit project files directly through the project chat.",
            )),
            Command::DeleteProject { project_id } => {
                self.sdk
                    .delete_project(project_id.clone())
                    .await
                    .map_err(|e| e.to_core_error())?;
                let _ = self.refresh_scope(SyncScope::Projects, None).await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectChanged,
                    DomainEvent::ProjectChanged {
                        project_id,
                        action: "deleted".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CreateProjectIssue {
                project_id,
                title,
                body,
                ..
            } => {
                let issue = self
                    .sdk
                    .file_project_issue(
                        project_id.clone(),
                        NewProjectIssue {
                            title,
                            body: body.unwrap_or_default(),
                            kind: "bug".to_owned(),
                            severity: "normal".to_owned(),
                        },
                    )
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectWorkspaceUpdated,
                    DomainEvent::ProjectWorkspaceUpdated { project_id },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Created {
                        id: issue.number.to_string(),
                        payload: None,
                    },
                ))
            }
            Command::UpdateProjectIssue {
                project_id,
                issue_id,
                status,
                ..
            } => {
                let number = issue_id.trim().parse::<i32>().map_err(|_| {
                    CoreError::validation(
                        Some("issue_id"),
                        ValidationCode::InvalidFormat,
                        "Invalid issue number.",
                    )
                })?;
                let next_status = status.unwrap_or_else(|| "open".to_owned());
                self.sdk
                    .set_project_issue_status(project_id.clone(), number, next_status)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectWorkspaceUpdated,
                    DomainEvent::ProjectWorkspaceUpdated { project_id },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::PublishProject {
                project_id,
                enabled,
            } => {
                if enabled {
                    self.sdk
                        .publish_project(project_id.clone())
                        .await
                        .map_err(|e| e.to_core_error())?;
                } else {
                    self.sdk
                        .take_project_offline(project_id.clone())
                        .await
                        .map_err(|e| e.to_core_error())?;
                }
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectChanged,
                    DomainEvent::ProjectChanged {
                        project_id,
                        action: if enabled { "published" } else { "offline" }.to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::DeployProject { project_id } => {
                self.sdk
                    .publish_project(project_id.clone())
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectChanged,
                    DomainEvent::ProjectChanged {
                        project_id,
                        action: "deployed".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::CheckProjectDomain {
                project_id,
                subdomain,
            } => {
                let check = self
                    .sdk
                    .check_project_domain(project_id, subdomain)
                    .await
                    .map_err(|e| e.to_core_error())?;
                Ok((
                    self.events.latest_seq(),
                    CommandResultData::Payload {
                        value: serde_json::to_value(check).unwrap_or(Value::Null),
                    },
                ))
            }
            Command::AddProjectDomain { project_id, domain } => {
                let changed = self
                    .sdk
                    .change_project_domain(project_id.clone(), domain)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectWorkspaceUpdated,
                    DomainEvent::ProjectWorkspaceUpdated { project_id },
                    Some(cmd_id.to_owned()),
                );
                Ok((
                    seq,
                    CommandResultData::Payload {
                        value: serde_json::to_value(changed).unwrap_or(Value::Null),
                    },
                ))
            }
            Command::RemoveProjectDomain { project_id, .. } => {
                let _ = self
                    .sdk
                    .project_domain(project_id.clone())
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectWorkspaceUpdated,
                    DomainEvent::ProjectWorkspaceUpdated { project_id },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::RunProjectQuery {
                project_id,
                sql,
                source,
                relay,
            } => {
                let ds = parse_data_source(source.as_deref());
                let result = self
                    .sdk
                    .query_project_data(project_id, sql, ds, relay)
                    .await
                    .map_err(|e| e.to_core_error())?;
                Ok((
                    self.events.latest_seq(),
                    CommandResultData::QueryResult {
                        payload: serde_json::to_value(result).unwrap_or(Value::Null),
                    },
                ))
            }
            Command::SetupProjectBackend { project_id, source } => {
                let ds = parse_data_source(source.as_deref());
                self.sdk
                    .retry_project_relay(project_id.clone(), ds)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectWorkspaceUpdated,
                    DomainEvent::ProjectWorkspaceUpdated { project_id },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
            Command::SetProjectShowcase {
                project_id,
                showcase,
                blurb,
            } => {
                let updated = self
                    .sdk
                    .set_project_showcase(project_id.clone(), showcase, blurb)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let val = serde_json::to_value(&updated).unwrap_or(Value::Null);
                self.cache_snapshot(&format!("project:{project_id}:showcase"), val.clone())
                    .await;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectWorkspaceUpdated,
                    DomainEvent::ProjectWorkspaceUpdated { project_id },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Payload { value: val }))
            }
            Command::SearchTransferOrgs { project_id, query } => {
                let orgs = self
                    .sdk
                    .transfer_orgs(project_id, query)
                    .await
                    .map_err(|e| e.to_core_error())?;
                Ok((
                    self.events.latest_seq(),
                    CommandResultData::Payload {
                        value: serde_json::to_value(orgs).unwrap_or(Value::Null),
                    },
                ))
            }
            Command::TransferProject {
                project_id,
                org_id,
                confirm_name,
            } => {
                let name = match confirm_name {
                    Some(n) if !n.trim().is_empty() => n,
                    _ => self
                        .get_cached(&format!("project:{project_id}:detail"))
                        .await
                        .and_then(|(v, _)| v.get("name").and_then(Value::as_str).map(str::to_owned))
                        .unwrap_or_else(|| project_id.clone()),
                };
                self.sdk
                    .transfer_project(project_id.clone(), org_id, name)
                    .await
                    .map_err(|e| e.to_core_error())?;
                let seq = self.emit_ephemeral_event(
                    DomainEventType::ProjectChanged,
                    DomainEvent::ProjectChanged {
                        project_id,
                        action: "transferred".to_owned(),
                    },
                    Some(cmd_id.to_owned()),
                );
                Ok((seq, CommandResultData::Accepted))
            }
        }
    }

    pub async fn get_snapshot(&self, query: SnapshotQuery) -> Result<SnapshotResponse, CoreError> {
        let as_of_seq = self.events.latest_seq();
        let captured_at_ms = logging::now_ms();
        let data = match query {
            SnapshotQuery::Application => SnapshotData::Application {
                value: Box::new(self.build_application_snapshot(as_of_seq).await),
            },
            SnapshotQuery::Account => SnapshotData::Account {
                value: self.build_account_snapshot().await,
            },
            SnapshotQuery::AuthFlow => SnapshotData::AuthFlow {
                value: self
                    .state
                    .lock()
                    .expect("engine state poisoned")
                    .auth_flow
                    .clone(),
            },
            SnapshotQuery::Chats { filter, query } => SnapshotData::Chats {
                value: self.build_chats_snapshot(filter, query).await?,
            },
            SnapshotQuery::Chat { session_id, limit } => SnapshotData::Chat {
                value: self
                    .build_chat_snapshot(&session_id, limit.unwrap_or(DEFAULT_CHAT_LIMIT))
                    .await?,
            },
            SnapshotQuery::MessagesPage {
                session_id,
                before_cursor,
                limit,
            } => SnapshotData::MessagesPage {
                value: self
                    .build_messages_page_snapshot(&session_id, before_cursor, limit)
                    .await?,
            },
            SnapshotQuery::Connection => SnapshotData::Connection {
                value: self.build_connection_snapshot(),
            },
            SnapshotQuery::Notifications { filter, limit } => SnapshotData::Notifications {
                value: self
                    .build_notifications_snapshot(
                        filter,
                        limit.unwrap_or(DEFAULT_NOTIFICATION_LIMIT),
                    )
                    .await?,
            },
            SnapshotQuery::NotificationCounts => SnapshotData::NotificationCounts {
                value: self.build_notification_counts().await,
            },
            SnapshotQuery::Home => SnapshotData::Home {
                value: self.build_home_snapshot().await,
            },
            SnapshotQuery::Money { month } => SnapshotData::Money {
                value: self.build_money_snapshot(&month).await,
            },
            SnapshotQuery::Reminders => SnapshotData::Reminders {
                value: self.build_reminders_snapshot().await,
            },
            SnapshotQuery::Memories { query, sort } => SnapshotData::Memories {
                value: self.build_memories_snapshot(query, sort).await,
            },
            SnapshotQuery::Connections { query } => SnapshotData::Connections {
                value: self
                    .build_connections_snapshot(query.unwrap_or_default())
                    .await,
            },
            SnapshotQuery::Models => SnapshotData::Models {
                value: self.build_models_snapshot().await,
            },
            SnapshotQuery::Plan => SnapshotData::Plan {
                value: self.build_plan_snapshot().await,
            },
            SnapshotQuery::Projects { query } => SnapshotData::Projects {
                value: self
                    .build_projects_snapshot(query.unwrap_or_default())
                    .await,
            },
            SnapshotQuery::ProjectWorkspace { project_id } => SnapshotData::ProjectWorkspace {
                value: self.build_project_workspace_snapshot(&project_id).await,
            },
            SnapshotQuery::ProjectTools {
                project_id,
                traffic_range,
            } => SnapshotData::ProjectTools {
                value: self
                    .build_project_tools_snapshot(&project_id, traffic_range)
                    .await,
            },
            SnapshotQuery::Attachments { scope } => SnapshotData::Attachments {
                value: self.list_attachments(&scope).await,
            },
        };
        Ok(SnapshotResponse {
            as_of_seq,
            captured_at_ms,
            data,
        })
    }

    async fn build_application_snapshot(&self, latest_seq: u64) -> ApplicationSnapshot {
        let account = self.build_account_snapshot().await;
        let connection = self.build_connection_snapshot();
        let notification_counts = self.build_notification_counts().await;
        let st = self.state.lock().expect("engine state poisoned");
        ApplicationSnapshot {
            engine_state: st.engine_state,
            account,
            auth_flow: st.auth_flow.clone(),
            connection,
            notification_counts,
            companion_cue: st.companion_cue.clone(),
            foreground_session_id: self
                .sdk
                .foreground
                .lock()
                .expect("foreground poisoned")
                .clone(),
            latest_seq,
        }
    }

    async fn build_account_snapshot(&self) -> AccountSnapshot {
        let profile = self.get_cached("profile").await.map(|(v, _)| v);
        let prefs = self
            .get_cached("preferences")
            .await
            .map(|(v, _)| v)
            .unwrap_or_else(|| json!({}));
        let usage = self.get_cached("usage").await.map(|(v, _)| v);
        let workspaces = self
            .get_cached("workspaces")
            .await
            .and_then(|(v, _)| v.get("workspaces").and_then(Value::as_array).cloned())
            .unwrap_or_default();
        let username = profile
            .as_ref()
            .and_then(|p| p.get("username").and_then(Value::as_str))
            .map(str::to_owned);
        let heatmap: Vec<ProfileHeatmap> = profile
            .as_ref()
            .and_then(|p| p.get("activity").and_then(Value::as_array))
            .map(|days| {
                let max = days
                    .iter()
                    .filter_map(|d| d.get("tokens").and_then(Value::as_u64))
                    .max()
                    .unwrap_or(1)
                    .max(1);
                days.iter()
                    .filter_map(|d| {
                        let date = d
                            .get("day")
                            .or_else(|| d.get("date"))
                            .and_then(Value::as_str)?
                            .to_owned();
                        let count = d
                            .get("tokens")
                            .or_else(|| d.get("count"))
                            .and_then(Value::as_u64)
                            .unwrap_or(0) as u32;
                        let intensity = if count == 0 {
                            0
                        } else {
                            (((count as u64 * 4) / max).clamp(1, 4)) as u8
                        };
                        Some(ProfileHeatmap {
                            date,
                            count,
                            intensity,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let user_id = self.sdk.signed_in_user().map(|u| u.user_id);
        let active_org_id = self.sdk.network.auth.active_org_id().or_else(|| {
            self.state
                .lock()
                .expect("engine state poisoned")
                .active_org_id
                .clone()
        });
        let needs_username = user_id.is_some()
            && profile.is_some()
            && username.as_deref().is_none_or(|s| s.trim().is_empty());
        AccountSnapshot {
            user_id,
            email: profile
                .as_ref()
                .and_then(|p| p.get("email").and_then(Value::as_str))
                .map(str::to_owned),
            username,
            display_name: profile
                .as_ref()
                .and_then(|p| p.get("display_name").and_then(Value::as_str))
                .map(str::to_owned),
            avatar_url: profile
                .as_ref()
                .and_then(|p| p.get("avatar_url").and_then(Value::as_str))
                .map(str::to_owned),
            active_org_id,
            workspaces,
            known_accounts: Vec::new(),
            preferences: prefs,
            profile,
            heatmap,
            usage,
            needs_username,
        }
    }

    fn build_connection_snapshot(&self) -> ConnectionSnapshot {
        let st = self.state.lock().expect("engine state poisoned");
        let mut topics: Vec<String> = st.watched_topics.iter().cloned().collect();
        topics.sort();
        ConnectionSnapshot {
            status: st.connection_status,
            network_available: st.network_available,
            reconnect_attempt: st.reconnect_attempt,
            last_error: st.connection_error.clone(),
            watched_topics: topics,
        }
    }

    async fn build_chats_snapshot(
        &self,
        filter: SessionQueryFilter,
        query: Option<String>,
    ) -> Result<ChatsSnapshot, CoreError> {
        let store = self.require_store()?;
        let (rows, pinned_ids, acts) = store
            .read(move |conn| {
                let sfilter = SessionFilter {
                    search: query,
                    unread_only: false,
                    limit: 500,
                };
                let rows = sessions::list(conn, &sfilter)?;
                let pinned = sessions::list_pinned_ids(conn)?;
                let acts = activity::active(conn, None)?;
                Ok((rows, pinned, acts))
            })
            .await
            .map_err(|e| e.to_core_error())?;
        let pinned_set: HashSet<String> = pinned_ids.into_iter().collect();
        let filtered: Vec<Value> = rows
            .into_iter()
            .filter(|s| match filter {
                SessionQueryFilter::Pinned => pinned_set.contains(&s.id),
                SessionQueryFilter::Archived => false,
                SessionQueryFilter::Active | SessionQueryFilter::All => true,
            })
            .filter_map(|s| {
                let mut v = serde_json::to_value(&s).ok()?;
                if let Some(obj) = v.as_object_mut() {
                    obj.insert("pinned".to_owned(), Value::Bool(pinned_set.contains(&s.id)));
                }
                Some(v)
            })
            .collect();
        let active_agent_activities = acts
            .into_iter()
            .filter_map(|a| serde_json::to_value(a).ok())
            .collect();
        Ok(ChatsSnapshot {
            filter,
            sessions: filtered,
            active_agent_activities,
        })
    }

    async fn build_chat_snapshot(
        &self,
        session_id: &str,
        limit: u32,
    ) -> Result<ChatSnapshot, CoreError> {
        let store = self.require_store()?;
        let sid = session_id.to_lowercase();
        let sid_copy = sid.clone();
        let (session, page, draft, outbox_rows, staged, acts) = store
            .read(move |conn| {
                let session = sessions::get(conn, &sid_copy)?;
                let page = messages::page(conn, &sid_copy, None, limit)?;
                let draft = drafts::get(conn, &sid_copy)?;
                let outbox_rows = outbox::list(conn)?;
                let staged = attachments::list_for_scope(conn, &format!("chat:{sid_copy}"))?;
                let acts = activity::active(conn, Some(&sid_copy))?;
                Ok((session, page, draft, outbox_rows, staged, acts))
            })
            .await
            .map_err(|e| e.to_core_error())?;
        let projected = project_messages(&page.messages, &outbox_rows);
        let session_val = session.and_then(|s| serde_json::to_value(s).ok());
        let active_activities = acts
            .into_iter()
            .filter_map(|a| serde_json::to_value(a).ok())
            .collect();
        let outbox_vals = outbox_rows
            .into_iter()
            .filter_map(|o| serde_json::to_value(o).ok())
            .collect();
        let older_cursor = page
            .older
            .as_ref()
            .map(|c| format!("{}|{}", c.created_at, c.id));
        Ok(ChatSnapshot {
            session_id: sid,
            session: session_val,
            messages: projected,
            streaming_draft_text: draft.as_ref().map(|d| d.text.clone()),
            streaming_draft_phase: draft.as_ref().and_then(|d| d.phase.clone()),
            streaming_draft_agent: None,
            outbox: outbox_vals,
            staged_attachments: staged,
            active_activities,
            has_more_older: page.older.is_some(),
            older_cursor,
        })
    }

    async fn build_messages_page_snapshot(
        &self,
        session_id: &str,
        before_cursor: Option<String>,
        limit: u32,
    ) -> Result<MessagePageSnapshot, CoreError> {
        let store = self.require_store()?;
        let sid = session_id.to_lowercase();
        let cursor = before_cursor.and_then(|raw| {
            let (ts_str, id) = raw.split_once('|')?;
            Some(MessageCursor {
                created_at: ts_str.parse().ok()?,
                id: id.to_owned(),
            })
        });
        let sid_copy = sid.clone();
        let (page, outbox_rows) = store
            .read(move |conn| {
                Ok((
                    messages::page(conn, &sid_copy, cursor.as_ref(), limit)?,
                    outbox::list(conn)?,
                ))
            })
            .await
            .map_err(|e| e.to_core_error())?;
        let next_cursor = page
            .older
            .as_ref()
            .map(|c| format!("{}|{}", c.created_at, c.id));
        Ok(MessagePageSnapshot {
            session_id: sid,
            messages: project_messages(&page.messages, &outbox_rows),
            has_more_older: page.older.is_some(),
            next_cursor,
        })
    }

    async fn build_notifications_snapshot(
        &self,
        filter: NotificationFilter,
        limit: u32,
    ) -> Result<NotificationsSnapshot, CoreError> {
        let store = self.require_store()?;
        let (items, unread) = store
            .read(move |conn| {
                Ok((
                    notifications::list(conn, limit)?,
                    notifications::unread_count(conn)?,
                ))
            })
            .await
            .map_err(|e| e.to_core_error())?;
        let total = items.len() as u64;
        let filtered: Vec<Value> = items
            .into_iter()
            .filter(|n| match filter {
                NotificationFilter::All => true,
                NotificationFilter::Unread => n.read_at.is_none(),
            })
            .filter_map(|n| serde_json::to_value(n).ok())
            .collect();
        Ok(NotificationsSnapshot {
            filter,
            items: filtered,
            counts: NotificationCounts {
                unread: unread as u64,
                total,
            },
        })
    }

    async fn build_notification_counts(&self) -> NotificationCounts {
        let unread = self.unread_count().await;
        NotificationCounts {
            unread,
            total: unread,
        }
    }

    async fn unread_count(&self) -> u64 {
        let Some(store) = self.sdk.current_account() else {
            return 0;
        };
        store.read(notifications::unread_count).await.unwrap_or(0) as u64
    }

    async fn build_home_snapshot(&self) -> HomeSnapshot {
        let cached = self.get_cached("home").await;
        let summary = cached.as_ref().map(|(v, _)| v.clone());
        let ordered_crew = summary
            .as_ref()
            .and_then(|s| s.get("crew").and_then(Value::as_array))
            .map(|c| crew_by_activity(c))
            .unwrap_or_default();
        let staged_attachments = self.list_attachments("home").await;
        HomeSnapshot {
            summary,
            ordered_crew,
            staged_attachments,
            last_updated_ms: cached.map(|(_, ts)| ts),
            stale: false,
        }
    }

    async fn build_money_snapshot(&self, month: &str) -> MoneySnapshot {
        let cached = self.get_cached(&format!("money:{month}")).await;
        MoneySnapshot {
            month: month.to_owned(),
            summary: cached.as_ref().map(|(v, _)| v.clone()),
            last_updated_ms: cached.map(|(_, ts)| ts),
        }
    }

    async fn build_reminders_snapshot(&self) -> RemindersSnapshot {
        let cached = self.get_cached("reminders").await;
        RemindersSnapshot {
            overview: cached.as_ref().map(|(v, _)| v.clone()),
            last_updated_ms: cached.map(|(_, ts)| ts),
        }
    }

    async fn build_memories_snapshot(
        &self,
        query: Option<String>,
        sort: MemorySort,
    ) -> MemoriesSnapshot {
        let cached = self.get_cached("memories").await;
        let mut items: Vec<Value> = cached
            .as_ref()
            .and_then(|(v, _)| v.as_array().cloned())
            .unwrap_or_default();
        if let Some(q) = query.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let lower = q.to_ascii_lowercase();
            items.retain(|m| m.to_string().to_ascii_lowercase().contains(&lower));
        }
        if sort == MemorySort::Oldest {
            items.reverse();
        }
        MemoriesSnapshot {
            items,
            query,
            sort,
            last_updated_ms: cached.map(|(_, ts)| ts),
        }
    }

    async fn build_connections_snapshot(&self, query: String) -> ConnectionsSnapshot {
        let overview = self.get_cached("connections").await.map(|(v, _)| v);
        let (connectors, filtered_connectors) = build_connectors(overview.as_ref(), &query);
        ConnectionsSnapshot {
            overview,
            connectors,
            filtered_connectors,
            query,
        }
    }

    async fn build_models_snapshot(&self) -> ModelsSnapshot {
        let overview = self.get_cached("models").await.map(|(v, _)| v);
        let selected_model_id = self
            .state
            .lock()
            .expect("engine state poisoned")
            .selected_model_id
            .clone();
        let options_view = overview
            .as_ref()
            .and_then(|o| o.get("options"))
            .or(overview.as_ref());
        let groups = build_model_menu_groups(options_view, selected_model_id.as_deref());
        ModelsSnapshot {
            overview,
            groups,
            selected_model_id,
        }
    }

    async fn build_plan_snapshot(&self) -> PlanSnapshot {
        let brief = self.get_cached("usage").await.map(|(v, _)| v);
        let overview = self.get_cached("plans").await.map(|(v, _)| v);
        let current_plan_id = brief
            .as_ref()
            .and_then(|b| b.pointer("/plan/id"))
            .and_then(Value::as_str)
            .or_else(|| {
                overview
                    .as_ref()
                    .and_then(|o| o.get("current_plan_id"))
                    .and_then(Value::as_str)
            })
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let current_monthly_tokens = brief
            .as_ref()
            .and_then(|b| b.pointer("/plan/monthly_tokens"))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let checkout_available = overview
            .as_ref()
            .and_then(|o| o.get("checkout_available"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let waitlist: Vec<String> = overview
            .as_ref()
            .and_then(|o| o.get("waitlist"))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        let options = overview
            .as_ref()
            .and_then(|o| o.get("plans"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|p| {
                        let id = p.get("id").and_then(Value::as_str)?.to_owned();
                        let name = p
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or(&id)
                            .to_owned();
                        let price_idr = p.get("price_idr").and_then(Value::as_i64);
                        let monthly_tokens =
                            p.get("monthly_tokens").and_then(Value::as_i64).unwrap_or(0);
                        let is_default = p
                            .get("is_default")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        let action = resolve_plan_action(
                            &id,
                            price_idr,
                            monthly_tokens,
                            is_default,
                            current_plan_id.as_deref().unwrap_or(""),
                            current_monthly_tokens,
                            checkout_available,
                            &waitlist,
                        );
                        Some(PlanOptionView {
                            id,
                            name,
                            price_idr,
                            monthly_tokens,
                            is_default,
                            action,
                            raw: p.clone(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        PlanSnapshot {
            brief,
            overview,
            options,
            current_plan_id,
            checkout_available,
        }
    }

    async fn build_projects_snapshot(&self, query: String) -> ProjectsSnapshot {
        let raw_list = self
            .get_cached("projects")
            .await
            .and_then(|(v, _)| v.as_array().cloned())
            .unwrap_or_default();
        let q = query.trim().to_ascii_lowercase();
        let items = raw_list
            .into_iter()
            .filter_map(|p| {
                let id = p.get("id").and_then(Value::as_str)?.to_owned();
                let name = p
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(&id)
                    .to_owned();
                let description = p
                    .get("description")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                if !q.is_empty()
                    && !name.to_ascii_lowercase().contains(&q)
                    && !description
                        .as_deref()
                        .unwrap_or("")
                        .to_ascii_lowercase()
                        .contains(&q)
                {
                    return None;
                }
                let state = project_state_of(Some(&p), None);
                Some(ProjectItemView {
                    id,
                    name,
                    description,
                    state,
                    raw: p,
                })
            })
            .collect();
        ProjectsSnapshot { items, query }
    }

    async fn build_project_workspace_snapshot(&self, project_id: &str) -> ProjectWorkspaceSnapshot {
        let detail = self
            .get_cached(&format!("project:{project_id}:detail"))
            .await
            .map(|(v, _)| v);
        let deploy = self
            .get_cached(&format!("project:{project_id}:deploy"))
            .await
            .map(|(v, _)| v);
        let issues = self
            .get_cached(&format!("project:{project_id}:issues"))
            .await
            .map(|(v, _)| v);
        let members = self
            .get_cached(&format!("project:{project_id}:members"))
            .await
            .map(|(v, _)| v);
        let showcase = self
            .get_cached(&format!("project:{project_id}:showcase"))
            .await
            .map(|(v, _)| v);
        let state = project_state_of(detail.as_ref(), deploy.as_ref());
        let files = detail
            .as_ref()
            .and_then(|d| d.get("files").and_then(Value::as_array).cloned())
            .unwrap_or_default();
        ProjectWorkspaceSnapshot {
            project_id: project_id.to_owned(),
            detail,
            files,
            issues,
            members,
            deploy,
            showcase,
            state,
        }
    }

    async fn build_project_tools_snapshot(
        &self,
        project_id: &str,
        traffic_range: TrafficRange,
    ) -> ProjectToolsSnapshot {
        let domains = self
            .get_cached(&format!("project:{project_id}:domain"))
            .await
            .map(|(v, _)| vec![v])
            .unwrap_or_default();
        let tables = self
            .get_cached(&format!("project:{project_id}:tables"))
            .await
            .and_then(|(v, _)| v.as_array().cloned())
            .unwrap_or_default();
        let relay = self
            .get_cached(&format!("project:{project_id}:relay"))
            .await
            .map(|(v, _)| v);
        let traffic = self
            .get_cached(&format!("project:{project_id}:traffic"))
            .await
            .map(|(v, _)| v);
        let logs = self
            .get_cached(&format!("project:{project_id}:logs"))
            .await
            .map(|(v, _)| v);
        let container = self
            .get_cached(&format!("project:{project_id}:usage"))
            .await
            .map(|(v, _)| v);
        ProjectToolsSnapshot {
            project_id: project_id.to_owned(),
            traffic_range,
            domains,
            tables,
            relay,
            traffic,
            logs,
            container,
        }
    }

    async fn list_attachments(&self, scope: &str) -> Vec<StagedAttachment> {
        let Some(store) = self.sdk.current_account() else {
            return Vec::new();
        };
        let scope_owned = scope.to_owned();
        store
            .read(move |conn| attachments::list_for_scope(conn, &scope_owned))
            .await
            .unwrap_or_default()
    }

    async fn refresh_scope(
        &self,
        scope: SyncScope,
        session_id: Option<&str>,
    ) -> Result<(), CoreError> {
        match scope {
            SyncScope::Sessions => {
                self.sdk
                    .refresh_sessions()
                    .await
                    .map_err(|e| e.to_core_error())?;
            }
            SyncScope::Messages => {
                if let Some(sid) = session_id {
                    self.sdk
                        .refresh_messages(sid.to_owned())
                        .await
                        .map_err(|e| e.to_core_error())?;
                }
            }
            SyncScope::Notifications => {
                self.sdk
                    .refresh_notifications()
                    .await
                    .map_err(|e| e.to_core_error())?;
            }
            SyncScope::Home => {
                let home = self
                    .sdk
                    .home_summary()
                    .await
                    .map_err(|e| e.to_core_error())?;
                let mut val = serde_json::to_value(home).unwrap_or_else(|_| json!({}));
                if let Ok(crew) = self.sdk.crew().await {
                    if let Some(obj) = val.as_object_mut() {
                        obj.insert(
                            "crew".to_owned(),
                            serde_json::to_value(crew).unwrap_or(Value::Null),
                        );
                    }
                }
                self.cache_snapshot("home", val).await;
                if let Ok(profile) = self.sdk.fetch_profile().await {
                    self.cache_snapshot(
                        "profile",
                        serde_json::to_value(profile).unwrap_or(Value::Null),
                    )
                    .await;
                }
                if let Ok(prefs) = self.sdk.preferences().await {
                    self.cache_snapshot(
                        "preferences",
                        serde_json::to_value(prefs).unwrap_or(Value::Null),
                    )
                    .await;
                }
            }
            SyncScope::Profile => {
                let profile = self
                    .sdk
                    .fetch_profile()
                    .await
                    .map_err(|e| e.to_core_error())?;
                self.cache_snapshot(
                    "profile",
                    serde_json::to_value(profile).unwrap_or(Value::Null),
                )
                .await;
                if let Ok(prefs) = self.sdk.preferences().await {
                    self.cache_snapshot(
                        "preferences",
                        serde_json::to_value(prefs).unwrap_or(Value::Null),
                    )
                    .await;
                }
            }
            SyncScope::Usage => {
                let brief = self
                    .sdk
                    .usage_brief()
                    .await
                    .map_err(|e| e.to_core_error())?;
                self.cache_snapshot("usage", serde_json::to_value(brief).unwrap_or(Value::Null))
                    .await;
                if let Ok(plans) = self.sdk.plans().await {
                    self.cache_snapshot(
                        "plans",
                        serde_json::to_value(plans).unwrap_or(Value::Null),
                    )
                    .await;
                }
            }
            SyncScope::Money => {
                self.refresh_money(session_id).await?;
            }
            SyncScope::Reminders => {
                let rem = self.sdk.reminders().await.map_err(|e| e.to_core_error())?;
                self.cache_snapshot(
                    "reminders",
                    serde_json::to_value(rem).unwrap_or(Value::Null),
                )
                .await;
            }
            SyncScope::Memories => {
                let mem: Vec<Memory> = self.sdk.memories().await.map_err(|e| e.to_core_error())?;
                self.cache_snapshot("memories", serde_json::to_value(mem).unwrap_or(Value::Null))
                    .await;
            }
            SyncScope::Models => {
                let options = self
                    .sdk
                    .model_options()
                    .await
                    .map_err(|e| e.to_core_error())?;
                let user_models = self.sdk.user_models().await.ok();
                let providers = self.sdk.llm_providers().await.ok();
                let connections = self.sdk.llm_connections().await.ok();
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.selected_model_id = options.current.as_ref().map(|c| c.key.clone());
                }
                let combined = json!({
                    "options": options,
                    "user_models": user_models,
                    "providers": providers,
                    "connections": connections,
                });
                self.cache_snapshot("models", combined).await;
            }
            SyncScope::Projects => {
                let projects = self
                    .sdk
                    .projects(None)
                    .await
                    .map_err(|e| e.to_core_error())?;
                self.cache_snapshot(
                    "projects",
                    serde_json::to_value(projects).unwrap_or(Value::Null),
                )
                .await;
            }
            SyncScope::ProjectWorkspace => {
                if let Some(pid) = session_id {
                    if let Ok(detail) = self.sdk.project_for_chat(pid.to_owned()).await {
                        let detail_id = detail.id.clone();
                        let val = serde_json::to_value(detail).unwrap_or(Value::Null);
                        self.cache_snapshot(&format!("project:{pid}:detail"), val.clone())
                            .await;
                        if detail_id != pid {
                            self.cache_snapshot(&format!("project:{detail_id}:detail"), val)
                                .await;
                        }
                    }
                    if let Ok(deploy) = self.sdk.project_deploy(pid.to_owned()).await {
                        self.cache_snapshot(
                            &format!("project:{pid}:deploy"),
                            serde_json::to_value(deploy).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                    if let Ok(issues) = self.sdk.project_issues(pid.to_owned(), "all".into()).await
                    {
                        self.cache_snapshot(
                            &format!("project:{pid}:issues"),
                            serde_json::to_value(issues).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                    if let Ok(members) = self.sdk.project_members(pid.to_owned()).await {
                        self.cache_snapshot(
                            &format!("project:{pid}:members"),
                            serde_json::to_value(members).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                    if let Ok(showcase) = self.sdk.project_showcase(pid.to_owned()).await {
                        self.cache_snapshot(
                            &format!("project:{pid}:showcase"),
                            serde_json::to_value(showcase).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                }
            }
            SyncScope::ProjectTools => {
                if let Some(pid) = session_id {
                    if let Ok(domain) = self.sdk.project_domain(pid.to_owned()).await {
                        self.cache_snapshot(
                            &format!("project:{pid}:domain"),
                            serde_json::to_value(domain).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                    if let Ok(tables) = self
                        .sdk
                        .project_tables(pid.to_owned(), DataSource::Development)
                        .await
                    {
                        self.cache_snapshot(
                            &format!("project:{pid}:tables"),
                            serde_json::to_value(tables).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                    if let Ok(relay) = self
                        .sdk
                        .project_relay(pid.to_owned(), DataSource::Development)
                        .await
                    {
                        self.cache_snapshot(
                            &format!("project:{pid}:relay"),
                            serde_json::to_value(relay).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                    if let Ok(traffic) =
                        self.sdk.project_traffic(pid.to_owned(), "24h".into()).await
                    {
                        self.cache_snapshot(
                            &format!("project:{pid}:traffic"),
                            serde_json::to_value(traffic).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                    if let Ok(logs) = self.sdk.project_logs(pid.to_owned()).await {
                        self.cache_snapshot(
                            &format!("project:{pid}:logs"),
                            serde_json::to_value(logs).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                    if let Ok(usage) = self.sdk.project_usage(pid.to_owned()).await {
                        self.cache_snapshot(
                            &format!("project:{pid}:usage"),
                            serde_json::to_value(usage).unwrap_or(Value::Null),
                        )
                        .await;
                    }
                }
            }
            SyncScope::Connections => {
                let conns = self
                    .sdk
                    .connections()
                    .await
                    .map_err(|e| e.to_core_error())?;
                self.cache_snapshot(
                    "connections",
                    serde_json::to_value(conns).unwrap_or(Value::Null),
                )
                .await;
            }
            SyncScope::Workspaces => {
                let ws = self.sdk.workspaces().await.map_err(|e| e.to_core_error())?;
                self.cache_snapshot(
                    "workspaces",
                    serde_json::to_value(ws).unwrap_or(Value::Null),
                )
                .await;
            }
            SyncScope::All => {
                let _ = self.sdk.sync_now().await;
                if let Ok(home) = self.sdk.home_summary().await {
                    let mut val = serde_json::to_value(home).unwrap_or_else(|_| json!({}));
                    if let Ok(crew) = self.sdk.crew().await {
                        if let Some(obj) = val.as_object_mut() {
                            obj.insert(
                                "crew".to_owned(),
                                serde_json::to_value(crew).unwrap_or(Value::Null),
                            );
                        }
                    }
                    self.cache_snapshot("home", val).await;
                }
                if let Ok(profile) = self.sdk.fetch_profile().await {
                    self.cache_snapshot(
                        "profile",
                        serde_json::to_value(profile).unwrap_or(Value::Null),
                    )
                    .await;
                }
                if let Ok(prefs) = self.sdk.preferences().await {
                    self.cache_snapshot(
                        "preferences",
                        serde_json::to_value(prefs).unwrap_or(Value::Null),
                    )
                    .await;
                }
                if let Ok(brief) = self.sdk.usage_brief().await {
                    self.cache_snapshot(
                        "usage",
                        serde_json::to_value(brief).unwrap_or(Value::Null),
                    )
                    .await;
                }
                if let Ok(ws) = self.sdk.workspaces().await {
                    self.cache_snapshot(
                        "workspaces",
                        serde_json::to_value(ws).unwrap_or(Value::Null),
                    )
                    .await;
                }
            }
        }
        Ok(())
    }

    async fn refresh_money(&self, month: Option<&str>) -> Result<(), CoreError> {
        let summary = self
            .sdk
            .money_summary(month.map(str::to_owned))
            .await
            .map_err(|e| e.to_core_error())?;
        let key = format!("money:{}", month.unwrap_or("current"));
        self.cache_snapshot(&key, serde_json::to_value(summary).unwrap_or(Value::Null))
            .await;
        Ok(())
    }

    async fn on_signed_in(&self, user_id: &str, cmd_id: &str) -> Result<u64, CoreError> {
        let store = self
            .sdk
            .open_account(user_id.to_owned())
            .await
            .map_err(|e| e.to_core_error())?;
        self.seed_broker_from_store(&store).await;
        let org_id = self.sdk.network.auth.active_org_id();
        {
            let mut st = self.state.lock().expect("engine state poisoned");
            st.account_user_id = Some(user_id.to_owned());
            st.active_org_id = org_id.clone();
            st.pending_verification_challenge_id = None;
            st.pending_google_nonce = None;
            st.auth_flow.step = AuthStep::SignedIn;
            st.auth_flow.google_in_progress = false;
            st.auth_flow.last_error = None;
            st.auth_flow.resend_after_secs = None;
        }
        let seq = self
            .emit_committed_or_ephemeral(
                DomainEventType::UserAuthenticated,
                DomainEvent::UserAuthenticated {
                    user_id: user_id.to_owned(),
                    org_id,
                },
                Some(cmd_id.to_owned()),
            )
            .await;
        Ok(seq)
    }

    fn set_auth_error(&self, error: CoreError) {
        let mut st = self.state.lock().expect("engine state poisoned");
        st.auth_flow.google_in_progress = false;
        st.auth_flow.last_error = Some(error.clone());
        if st.auth_flow.step == AuthStep::SigningIn {
            st.auth_flow.step = AuthStep::SignedOut;
        }
        drop(st);
        self.emit_ephemeral_event(
            DomainEventType::AuthFlowUpdated,
            DomainEvent::AuthFlowUpdated {
                step: "error".to_owned(),
                error: Some(error),
            },
            None,
        );
    }

    async fn seed_broker_from_store(&self, store: &Arc<AccountStore>) {
        if let Ok((latest, earliest)) = store
            .read(|conn| {
                Ok((
                    event_repo::latest_seq(conn)?,
                    event_repo::earliest_seq(conn)?,
                ))
            })
            .await
        {
            self.events.set_initial_seq(latest, earliest);
        }
    }

    async fn cache_snapshot(&self, key: &str, value: Value) {
        let now = logging::now_ms();
        self.state
            .lock()
            .expect("engine state poisoned")
            .snapshots
            .insert(key.to_owned(), (value.clone(), now));
        if let Some(store) = self.sdk.current_account() {
            let k = key.to_owned();
            let _ = store
                .write(move |tx| snapshot_repo::put(tx, &k, &value, now))
                .await;
        }
    }

    async fn get_cached(&self, key: &str) -> Option<(Value, u64)> {
        if let Some(found) = self
            .state
            .lock()
            .expect("engine state poisoned")
            .snapshots
            .get(key)
            .cloned()
        {
            return Some(found);
        }
        let store = self.sdk.current_account()?;
        let k = key.to_owned();
        let loaded = store
            .read(move |conn| snapshot_repo::get(conn, &k))
            .await
            .ok()
            .flatten()?;
        self.state
            .lock()
            .expect("engine state poisoned")
            .snapshots
            .insert(key.to_owned(), loaded.clone());
        Some(loaded)
    }

    fn require_store(&self) -> Result<Arc<AccountStore>, CoreError> {
        self.sdk
            .current_account()
            .ok_or_else(|| CoreError::lifecycle(EngineLifecycleState::AccountClosed))
    }

    async fn emit_committed_or_ephemeral(
        &self,
        event_type: DomainEventType,
        payload: DomainEvent,
        correlation_command_id: Option<String>,
    ) -> u64 {
        let now = logging::now_ms();
        let event_id = format!("ev-{now}-{}", fastrand::u64(..));
        let org_id = self
            .state
            .lock()
            .expect("engine state poisoned")
            .active_org_id
            .clone();
        if let Some(store) = self.sdk.current_account() {
            let eid = event_id.clone();
            let p_clone = payload.clone();
            let corr = correlation_command_id.clone();
            if let Ok(((), committed)) = store
                .write_committed(org_id.clone(), corr, move |tx| {
                    tx.queue_event(eid, now, event_type, p_clone);
                    Ok(())
                })
                .await
            {
                let mut seq = self.events.latest_seq();
                for env in committed {
                    seq = env.seq;
                    self.events.publish(env);
                }
                return seq;
            }
        }
        self.emit_ephemeral_event(event_type, payload, correlation_command_id)
    }

    fn emit_ephemeral_event(
        &self,
        event_type: DomainEventType,
        payload: DomainEvent,
        correlation_command_id: Option<String>,
    ) -> u64 {
        let next_seq = self.events.latest_seq().saturating_add(1);
        let st = self.state.lock().expect("engine state poisoned");
        let env = DomainEventEnvelope {
            event_id: format!("ev-{next_seq}-{}", fastrand::u32(..)),
            seq: next_seq,
            timestamp_ms: logging::now_ms(),
            event_type,
            account_id: st.account_user_id.clone(),
            org_id: st.active_org_id.clone(),
            correlation_command_id,
            payload,
        };
        drop(st);
        self.events.publish(env);
        next_seq
    }

    fn start_event_bridge(self: &Arc<Self>) {
        let Ok(runtime) = self.sdk.runtime() else {
            return;
        };
        let sub = self.sdk.subscribe();
        let (stop_tx, mut stop_rx) = watch::channel(false);
        *self.bridge_stop.lock().expect("bridge stop poisoned") = Some(stop_tx);
        let engine = self.clone();
        let task = runtime.spawn(async move {
            loop {
                if *stop_rx.borrow() {
                    sub.cancel();
                    break;
                }
                tokio::select! {
                    biased;
                    changed = stop_rx.changed() => {
                        if changed.is_err() || *stop_rx.borrow() {
                            sub.cancel();
                            break;
                        }
                    }
                    ev = sub.next_event() => match ev {
                        Some(sdk_event) => engine.handle_internal_event(sdk_event),
                        None => break,
                    }
                }
            }
        });
        *self.bridge_task.lock().expect("bridge task poisoned") = Some(task);
    }

    fn handle_internal_event(&self, event: SdkEvent) {
        match event {
            SdkEvent::DomainEventsCommitted { envelopes_json } => {
                for raw in envelopes_json {
                    if let Ok(env) = serde_json::from_str::<DomainEventEnvelope>(&raw) {
                        self.events.publish(env);
                    }
                }
            }
            SdkEvent::ConnectionChanged { state } => {
                let (status, attempt, last_error) = match state {
                    ConnectionState::Idle => (ConnectionStatus::Disconnected, 0, None),
                    ConnectionState::Connecting => (ConnectionStatus::Connecting, 0, None),
                    ConnectionState::Connected { .. } => (ConnectionStatus::Connected, 0, None),
                    ConnectionState::Waiting { attempt, .. } => {
                        (ConnectionStatus::Reconnecting, attempt, None)
                    }
                };
                {
                    let mut st = self.state.lock().expect("engine state poisoned");
                    st.connection_status = status;
                    st.reconnect_attempt = attempt;
                    st.connection_error = last_error.clone();
                }
                self.live.publish(LiveNotification::ConnectionChanged {
                    status,
                    attempt,
                    last_error,
                });
            }
            SdkEvent::SignedOut { reason } => {
                self.uploads.clear_memory();
                self.state
                    .lock()
                    .expect("engine state poisoned")
                    .clear_account_state();
                let mapped = match reason {
                    AuthSignOutReason::Requested => SignOutReason::UserRequested,
                    AuthSignOutReason::SessionExpired => SignOutReason::SessionExpired,
                    AuthSignOutReason::AccessRevoked | AuthSignOutReason::SignedOutElsewhere => {
                        SignOutReason::SessionRevoked
                    }
                };
                self.live.publish(LiveNotification::CompanionCueChanged {
                    cue: CompanionCue::Idle,
                });
                self.emit_ephemeral_event(
                    DomainEventType::UserLoggedOut,
                    DomainEvent::UserLoggedOut { reason: mapped },
                    None,
                );
            }
            SdkEvent::TopicAccessLost { topic } => {
                self.emit_ephemeral_event(
                    DomainEventType::TopicAccessLost,
                    DomainEvent::TopicAccessLost { topic },
                    None,
                );
            }
            SdkEvent::ChatTurnFailed {
                session_id,
                turn_job_id,
                error,
            } => {
                let core_err = CoreError::InternalError {
                    user_message: "The reply was interrupted. Please try again.".to_owned(),
                    detail: Some(error),
                };
                self.update_cue(CompanionCue::Error {
                    session_id: session_id.clone(),
                    message: core_err.user_message().to_owned(),
                });
                self.emit_ephemeral_event(
                    DomainEventType::ChatTurnFailed,
                    DomainEvent::ChatTurnFailed {
                        session_id,
                        turn_job_id,
                        error: core_err,
                    },
                    None,
                );
            }
            SdkEvent::Realtime {
                topic,
                event: rt,
                payload_json,
            } => {
                let payload_val =
                    serde_json::from_str::<Value>(&payload_json).unwrap_or(Value::Null);
                let kind = rt_kind(&rt);
                self.live.publish(LiveNotification::TransportPayload {
                    topic: topic.clone(),
                    event_kind: kind.to_owned(),
                    payload: payload_val,
                });
                match rt {
                    RealtimeEvent::ChatDelta {
                        session_id,
                        turn_job_id,
                        text,
                        event_json,
                    } => {
                        if let Some(delta) = text {
                            self.live.publish(LiveNotification::ChatDelta {
                                session_id: session_id.clone(),
                                message_id: turn_job_id.clone(),
                                delta,
                            });
                        }
                        for notif in
                            delta_live_notifications(&session_id, &turn_job_id, &event_json)
                        {
                            self.live.publish(notif);
                        }
                    }
                    RealtimeEvent::AgentPhaseChanged {
                        session_id,
                        phase,
                        detail,
                        subject,
                        agent,
                        ..
                    } => {
                        let activity = phase_activity(&phase, detail.as_deref());
                        let settled = is_idle_phase(&phase);
                        self.live.publish(LiveNotification::ChatPhase {
                            session_id: session_id.clone(),
                            phase,
                            detail,
                            subject,
                            agent: agent.clone(),
                        });
                        if !settled {
                            self.update_cue(CompanionCue::Working {
                                session_id,
                                activity,
                                agent,
                            });
                        }
                    }
                    ref ev @ (RealtimeEvent::AgentSessionStarted { .. }
                    | RealtimeEvent::AgentSessionEnded { .. }) => {
                        if let Some(notification) = agent_live_phase(ev) {
                            if let LiveNotification::ChatPhase {
                                session_id,
                                phase,
                                agent,
                                ..
                            } = &notification
                            {
                                if !is_idle_phase(phase) {
                                    self.update_cue(CompanionCue::Working {
                                        session_id: session_id.clone(),
                                        activity: phase_activity(phase, None),
                                        agent: agent.clone(),
                                    });
                                }
                                let session_id = session_id.clone();
                                self.live.publish(notification);
                                self.emit_ephemeral_event(
                                    DomainEventType::ChatUpdated,
                                    DomainEvent::ChatUpdated { session_id },
                                    None,
                                );
                            }
                        }
                    }
                    RealtimeEvent::TurnCompleted { session_id, .. } => {
                        self.live.publish(LiveNotification::ChatDraftReset {
                            session_id: session_id.clone(),
                        });
                        self.update_cue(CompanionCue::Done {
                            session_id: session_id.clone(),
                            title: "Reply ready".to_owned(),
                        });
                        self.emit_ephemeral_event(
                            DomainEventType::ChatUpdated,
                            DomainEvent::ChatUpdated { session_id },
                            None,
                        );
                    }
                    RealtimeEvent::NotificationCreated {
                        notification_id, ..
                    } => {
                        self.emit_ephemeral_event(
                            DomainEventType::NotificationCreated,
                            DomainEvent::NotificationCreated { notification_id },
                            None,
                        );
                    }
                    RealtimeEvent::MessageCreated {
                        session_id,
                        message_id,
                        ..
                    } => {
                        self.emit_ephemeral_event(
                            DomainEventType::MessageCreated,
                            DomainEvent::MessageCreated {
                                session_id,
                                message_id,
                                local_id: None,
                            },
                            None,
                        );
                    }
                    RealtimeEvent::MessageUpdated {
                        session_id,
                        message_id,
                    } => {
                        self.emit_ephemeral_event(
                            DomainEventType::MessageUpdated,
                            DomainEvent::MessageUpdated {
                                session_id,
                                message_id,
                            },
                            None,
                        );
                    }
                    RealtimeEvent::MessagesDeleted {
                        session_id,
                        message_ids,
                    } => {
                        for mid in message_ids {
                            self.emit_ephemeral_event(
                                DomainEventType::MessageDeleted,
                                DomainEvent::MessageDeleted {
                                    session_id: session_id.clone(),
                                    message_id: mid,
                                },
                                None,
                            );
                        }
                    }
                    RealtimeEvent::ChatDeleted { session_id }
                    | RealtimeEvent::SessionDeleted { session_id } => {
                        self.emit_ephemeral_event(
                            DomainEventType::ChatDeleted,
                            DomainEvent::ChatDeleted { session_id },
                            None,
                        );
                    }
                    RealtimeEvent::ChatUpdated { session_id, .. }
                    | RealtimeEvent::SessionRenamed { session_id, .. } => {
                        self.emit_ephemeral_event(
                            DomainEventType::ChatUpdated,
                            DomainEvent::ChatUpdated { session_id },
                            None,
                        );
                    }
                    RealtimeEvent::DeployChanged { project_id, event } => {
                        self.emit_ephemeral_event(
                            DomainEventType::ProjectChanged,
                            DomainEvent::ProjectChanged {
                                project_id,
                                action: event,
                            },
                            None,
                        );
                    }
                    _ => {}
                }
            }
            SdkEvent::Log { record } => {
                self.live.publish(LiveNotification::Log {
                    record: nomi_core::LogRecord {
                        level: record.level,
                        target: record.target,
                        message: record.message,
                        timestamp_ms: record.timestamp_ms,
                    },
                });
            }
            _ => {}
        }
    }

    fn update_cue(&self, cue: CompanionCue) {
        let changed = {
            let mut st = self.state.lock().expect("engine state poisoned");
            if st.companion_cue == cue {
                false
            } else {
                st.companion_cue = cue.clone();
                true
            }
        };
        if changed {
            self.live
                .publish(LiveNotification::CompanionCueChanged { cue });
        }
    }
}

fn parse_data_source(raw: Option<&str>) -> DataSource {
    if raw
        .map(str::trim)
        .is_some_and(|s| s.eq_ignore_ascii_case("production"))
    {
        DataSource::Production
    } else {
        DataSource::Development
    }
}

fn project_messages(
    rows: &[crate::storage::models::Message],
    outbox_rows: &[crate::storage::models::OutboxEntry],
) -> Vec<ProjectedMessage> {
    let grouped = group_thinking(rows.iter().map(|m| {
        (
            m.id.as_str(),
            m.role.as_str(),
            m.content.as_str(),
            m.content_json.as_deref(),
            m.agent_display_name.as_deref(),
            m.created_at,
        )
    }));
    let by_id: HashMap<&str, &crate::storage::models::Message> =
        rows.iter().map(|m| (m.id.as_str(), m)).collect();
    let mut out = Vec::with_capacity(grouped.len());
    for entry in grouped {
        let Some(msg) = by_id.get(entry.message_id.as_str()).copied() else {
            continue;
        };
        let split = split_attachments(&msg.content);
        let blocks = parse_content_blocks(msg.content_json.as_deref());
        let steps = parse_reply_steps(msg.steps_json.as_deref());
        let suggestions = standalone_suggestions(&blocks);
        let status_only = is_status_only(&split, &blocks);
        let outbox_match = outbox_rows.iter().find(|o| match &o.operation {
            crate::storage::models::OutboxOperation::SendMessage {
                local_message_id, ..
            } => local_message_id == &msg.id,
            _ => false,
        });
        let delivery_status = match msg.status.as_str() {
            STATUS_SENDING => MessageDeliveryStatus::Sending,
            STATUS_FAILED => MessageDeliveryStatus::Failed,
            _ => MessageDeliveryStatus::Sent,
        };
        let error = outbox_match
            .and_then(|o| o.last_error.as_deref())
            .map(|reason| CoreError::InternalError {
                user_message: "This message couldn't be delivered. Tap to retry.".to_owned(),
                detail: Some(reason.to_owned()),
            });
        let is_user = msg.role == "user";
        out.push(ProjectedMessage {
            id: msg.id.clone(),
            session_id: msg.session_id.clone(),
            role: msg.role.clone(),
            text: split.text,
            attachments: split.files,
            blocks,
            thinking: entry.thinking,
            thinking_only: entry.thinking_only,
            steps,
            suggestions,
            status_only,
            agent_display_name: msg.agent_display_name.clone(),
            agent_type: msg.agent_type.clone(),
            delivery_status,
            outbox_id: outbox_match.map(|o| o.key.clone()),
            error,
            created_at_ms: msg.created_at,
            updated_at_ms: msg.created_at,
            can_edit: is_user && delivery_status == MessageDeliveryStatus::Sent,
            can_delete: true,
        });
    }
    out
}

fn is_idle_phase(phase: &str) -> bool {
    let phase = phase.trim();
    phase.is_empty() || phase.eq_ignore_ascii_case("idle") || phase.eq_ignore_ascii_case("waiting")
}

/// The live phase an agent lifecycle event shows in its chat: a started agent is working,
/// a phase change says what it is doing, an ended agent leaves the chat waiting.
fn agent_live_phase(rt: &RealtimeEvent) -> Option<LiveNotification> {
    match rt {
        RealtimeEvent::AgentSessionStarted {
            session_id,
            agent_type,
            agent_display_name,
            ..
        } => {
            let agent = if agent_display_name.trim().is_empty() {
                agent_type.clone()
            } else {
                agent_display_name.clone()
            };
            Some(LiveNotification::ChatPhase {
                session_id: session_id.clone(),
                phase: "working".to_owned(),
                detail: None,
                subject: None,
                agent: Some(agent).filter(|name| !name.trim().is_empty()),
            })
        }
        RealtimeEvent::AgentPhaseChanged {
            session_id,
            phase,
            detail,
            subject,
            agent,
            ..
        } => Some(LiveNotification::ChatPhase {
            session_id: session_id.clone(),
            phase: phase.clone(),
            detail: detail.clone(),
            subject: subject.clone(),
            agent: agent.clone(),
        }),
        RealtimeEvent::AgentSessionEnded { session_id, .. } => Some(LiveNotification::ChatPhase {
            session_id: session_id.clone(),
            phase: "waiting".to_owned(),
            detail: None,
            subject: None,
            agent: None,
        }),
        _ => None,
    }
}

fn delta_live_notifications(
    session_id: &str,
    turn_job_id: &str,
    event_json: &str,
) -> Vec<LiveNotification> {
    let Ok(val) = serde_json::from_str::<Value>(event_json) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(thought) = val
        .get("ThinkingDelta")
        .and_then(|d| d.get("text"))
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty())
    {
        out.push(LiveNotification::ChatThinkingDelta {
            session_id: session_id.to_owned(),
            message_id: turn_job_id.to_owned(),
            delta: thought.to_owned(),
            agent: None,
        });
        out.push(LiveNotification::ChatPhase {
            session_id: session_id.to_owned(),
            phase: "thinking".to_owned(),
            detail: None,
            subject: None,
            agent: None,
        });
    }
    let tool_name = val
        .get("ContentBlockStart")
        .and_then(|s| s.get("block"))
        .and_then(|b| b.get("ToolUse"))
        .and_then(|t| t.get("name"))
        .and_then(Value::as_str)
        .or_else(|| {
            val.get("ToolStarted")
                .and_then(|t| t.get("name"))
                .and_then(Value::as_str)
        });
    if let Some(name) = tool_name.filter(|n| !n.trim().is_empty()) {
        out.push(LiveNotification::ChatPhase {
            session_id: session_id.to_owned(),
            phase: "calling_tool".to_owned(),
            detail: Some(name.to_owned()),
            subject: None,
            agent: None,
        });
    }
    out
}

fn rt_kind(rt: &RealtimeEvent) -> &'static str {
    match rt {
        RealtimeEvent::ChatDelta { .. } => "chat_delta",
        RealtimeEvent::TurnCompleted { .. } => "turn_completed",
        RealtimeEvent::TurnFailed { .. } => "turn_failed",
        RealtimeEvent::MessageCreated { .. } => "message_created",
        RealtimeEvent::MessageUpdated { .. } => "message_updated",
        RealtimeEvent::MessagesDeleted { .. } => "messages_deleted",
        RealtimeEvent::SessionDeleted { .. } => "session_deleted",
        RealtimeEvent::SessionRenamed { .. } => "session_renamed",
        RealtimeEvent::PersonalityChanged { .. } => "personality_changed",
        RealtimeEvent::AgentDelegationUpdated { .. } => "agent_delegation_updated",
        RealtimeEvent::AgentSessionStarted { .. } => "agent_session_started",
        RealtimeEvent::AgentPhaseChanged { .. } => "agent_phase_changed",
        RealtimeEvent::AgentSessionEnded { .. } => "agent_session_ended",
        RealtimeEvent::DeployChanged { .. } => "deploy_changed",
        RealtimeEvent::NotificationCreated { .. } => "notification_created",
        RealtimeEvent::ChatReply { .. } => "chat_reply",
        RealtimeEvent::ChatActivity { .. } => "chat_activity",
        RealtimeEvent::ChatDeleted { .. } => "chat_deleted",
        RealtimeEvent::ChatUpdated { .. } => "chat_updated",
        RealtimeEvent::DevicePresence { .. } => "device_presence",
        RealtimeEvent::DeviceSignedOut { .. } => "device_signed_out",
        RealtimeEvent::Unknown { .. } => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::default_sdk_config;
    use crate::event_broker::EventStreamItem;
    use crate::test_support::MemoryCredentials;
    use std::time::Instant;

    #[tokio::test]
    async fn engine_starts_rejects_invalid_command_and_shuts_down_quickly() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = default_sdk_config(
            "https://api-nomi.trian.space".to_owned(),
            dir.path().display().to_string(),
        );
        let engine = ChatCoreEngine::new(cfg, MemoryCredentials::default().boxed()).unwrap();
        engine.start().await.unwrap();

        let bad = CommandEnvelope {
            command_id: "c1".into(),
            issued_at_ms: 1,
            expected_account_id: None,
            command: Command::SendMessage {
                session_id: "s1".into(),
                text: "   ".into(),
                attachment_ids: vec![],
                agent_type: None,
                model_id: None,
                client_idempotency_key: None,
            },
        };
        assert!(engine.execute(bad).await.is_err());

        let snap = engine
            .get_snapshot(SnapshotQuery::Application)
            .await
            .unwrap();
        assert!(
            matches!(snap.data, SnapshotData::Application { value } if value.engine_state == EngineState::Running)
        );

        let t0 = Instant::now();
        engine.shutdown().await;
        assert!(
            t0.elapsed() < std::time::Duration::from_millis(200),
            "shutdown took too long: {:?}",
            t0.elapsed()
        );
    }

    #[test]
    fn agent_lifecycle_events_become_live_phases_naming_the_agent() {
        let started = RealtimeEvent::AgentSessionStarted {
            session_id: "s1".into(),
            agent_session_id: "a1".into(),
            agent_type: "money".into(),
            agent_display_name: "Dana".into(),
            channel: "web".into(),
            sender_label: "x".into(),
        };
        assert_eq!(
            agent_live_phase(&started),
            Some(LiveNotification::ChatPhase {
                session_id: "s1".into(),
                phase: "working".into(),
                detail: None,
                subject: None,
                agent: Some("Dana".into()),
            })
        );

        let phase = RealtimeEvent::AgentPhaseChanged {
            session_id: "s1".into(),
            agent_session_id: "a1".into(),
            phase: "calling_tool".into(),
            detail: Some("web_search".into()),
            subject: Some("Jakarta weather".into()),
            agent: Some("Dana".into()),
        };
        assert_eq!(
            agent_live_phase(&phase),
            Some(LiveNotification::ChatPhase {
                session_id: "s1".into(),
                phase: "calling_tool".into(),
                detail: Some("web_search".into()),
                subject: Some("Jakarta weather".into()),
                agent: Some("Dana".into()),
            })
        );

        let ended = RealtimeEvent::AgentSessionEnded {
            session_id: "s1".into(),
            agent_session_id: "a1".into(),
            reason: "completed".into(),
        };
        assert_eq!(
            agent_live_phase(&ended),
            Some(LiveNotification::ChatPhase {
                session_id: "s1".into(),
                phase: "waiting".into(),
                detail: None,
                subject: None,
                agent: None,
            })
        );

        let other = RealtimeEvent::PersonalityChanged {
            session_id: "s1".into(),
        };
        assert_eq!(agent_live_phase(&other), None);
    }

    #[test]
    fn delta_events_emit_live_thinking_and_tool_activity() {
        let thinking = delta_live_notifications(
            "s1",
            "t1",
            r#"{"ThinkingDelta":{"index":0,"text":"Checking forecast"}}"#,
        );
        assert_eq!(
            thinking,
            vec![
                LiveNotification::ChatThinkingDelta {
                    session_id: "s1".into(),
                    message_id: "t1".into(),
                    delta: "Checking forecast".into(),
                    agent: None,
                },
                LiveNotification::ChatPhase {
                    session_id: "s1".into(),
                    phase: "thinking".into(),
                    detail: None,
                    subject: None,
                    agent: None,
                },
            ]
        );

        let tool = delta_live_notifications(
            "s1",
            "t1",
            r#"{"ContentBlockStart":{"index":1,"block":{"ToolUse":{"id":"tu1","name":"web_search"}}}}"#,
        );
        assert_eq!(
            tool,
            vec![LiveNotification::ChatPhase {
                session_id: "s1".into(),
                phase: "calling_tool".into(),
                detail: Some("web_search".into()),
                subject: None,
                agent: None,
            }]
        );
    }

    #[tokio::test]
    async fn logout_clears_cached_snapshots_and_emits_event() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = default_sdk_config(
            "https://api-nomi.trian.space".to_owned(),
            dir.path().display().to_string(),
        );
        let engine = ChatCoreEngine::new(cfg, MemoryCredentials::default().boxed()).unwrap();
        engine.start().await.unwrap();
        let sub = engine.subscribe_events(None, 32).await;
        engine
            .cache_snapshot("home", json!({"greeting": "hi"}))
            .await;

        engine
            .execute(CommandEnvelope {
                command_id: "logout-1".into(),
                issued_at_ms: 2,
                expected_account_id: None,
                command: Command::Logout,
            })
            .await
            .unwrap();

        assert!(engine.get_cached("home").await.is_none());
        let batch = sub.next_batch(10, 200).await;
        assert!(batch.items.iter().any(|item| matches!(
            item,
            EventStreamItem::Event { envelope }
                if envelope.event_type == DomainEventType::UserLoggedOut
        )));
        engine.shutdown().await;
    }

    #[tokio::test]
    async fn outbox_and_domain_events_survive_engine_restart() {
        let dir = tempfile::tempdir().unwrap();
        let data_dir = dir.path().display().to_string();
        let cfg = default_sdk_config("http://127.0.0.1:9".to_owned(), data_dir.clone());
        let engine =
            ChatCoreEngine::new(cfg.clone(), MemoryCredentials::default().boxed()).unwrap();
        engine.start().await.unwrap();

        let store = engine
            .sdk
            .open_account("u-restart".to_owned())
            .await
            .unwrap();
        engine.seed_broker_from_store(&store).await;
        let outcome = engine
            .execute(CommandEnvelope {
                command_id: "cmd-send-1".into(),
                issued_at_ms: 100,
                expected_account_id: None,
                command: Command::SendMessage {
                    session_id: "s-restart".into(),
                    text: "Survives restart".into(),
                    attachment_ids: vec![],
                    agent_type: None,
                    model_id: None,
                    client_idempotency_key: Some("idem-1".into()),
                },
            })
            .await
            .unwrap();
        assert!(outcome.committed_seq >= 1);
        engine.shutdown().await;

        let reopened = ChatCoreEngine::new(cfg, MemoryCredentials::default().boxed()).unwrap();
        reopened.start().await.unwrap();
        let store2 = reopened
            .sdk
            .open_account("u-restart".to_owned())
            .await
            .unwrap();
        reopened.seed_broker_from_store(&store2).await;

        let chat_snap = reopened
            .get_snapshot(SnapshotQuery::Chat {
                session_id: "s-restart".into(),
                limit: Some(50),
            })
            .await
            .unwrap();
        match chat_snap.data {
            SnapshotData::Chat { value } => {
                assert!(
                    value.messages.iter().any(|m| m.text == "Survives restart"),
                    "pending message missing after restart: {:?}",
                    value.messages
                );
                assert!(
                    !value.outbox.is_empty(),
                    "outbox entry missing after restart"
                );
            }
            other => panic!("unexpected snapshot variant: {other:?}"),
        }

        let replay = reopened.subscribe_events(Some(0), 32).await;
        let batch = replay.next_batch(10, 200).await;
        assert!(batch.items.iter().any(|item| matches!(
            item,
            EventStreamItem::Event { envelope }
                if envelope.event_type == DomainEventType::MessageCreated
        )));
        reopened.shutdown().await;
    }

    #[tokio::test]
    async fn outbox_fail_preserves_in_flight_flag_for_echo_check() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = default_sdk_config(
            "http://127.0.0.1:9".to_owned(),
            dir.path().display().to_string(),
        );
        let engine = ChatCoreEngine::new(cfg, MemoryCredentials::default().boxed()).unwrap();
        engine.start().await.unwrap();
        let store = engine.sdk.open_account("u-fail".to_owned()).await.unwrap();
        store
            .write(|tx| {
                let op = crate::storage::models::OutboxOperation::SendMessage {
                    session_id: "s1".into(),
                    text: "hello".into(),
                    local_message_id: "local-k1".into(),
                };
                outbox::insert(tx, "k1", "chat:s1", &op, 100)?;
                let item = outbox::next_due(tx.raw(), 100)?.expect("due item");
                outbox::begin_attempt(tx, item.seq, 101)?;
                outbox::fail(tx, item.seq, "dropped", 102)
            })
            .await
            .unwrap();
        let in_flight: bool = store
            .read(|conn| {
                conn.query_row("SELECT in_flight FROM outbox WHERE key = 'k1'", [], |row| {
                    row.get(0)
                })
                .map_err(Into::into)
            })
            .await
            .unwrap();
        assert!(in_flight);
        let retried = store
            .write(|tx| outbox::retry(tx, "k1", 103))
            .await
            .unwrap()
            .expect("retried item");
        assert!(retried.in_flight);
        engine.shutdown().await;
    }
}

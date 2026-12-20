package ai.nomi.driver

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement

@Serializable
enum class EngineState {
    @SerialName("created") Created,
    @SerialName("starting") Starting,
    @SerialName("running") Running,
    @SerialName("stopping") Stopping,
    @SerialName("stopped") Stopped,
}

@Serializable
enum class SignOutReason {
    @SerialName("user_requested") UserRequested,
    @SerialName("session_expired") SessionExpired,
    @SerialName("session_revoked") SessionRevoked,
    @SerialName("account_deleted") AccountDeleted,
}

@Serializable
enum class ConnectionStatus {
    @SerialName("disconnected") Disconnected,
    @SerialName("connecting") Connecting,
    @SerialName("connected") Connected,
    @SerialName("reconnecting") Reconnecting,
    @SerialName("offline") Offline,
}

@Serializable
enum class MessageDeliveryStatus {
    @SerialName("queued") Queued,
    @SerialName("sending") Sending,
    @SerialName("sent") Sent,
    @SerialName("failed") Failed,
    @SerialName("discarded") Discarded,
}

@Serializable
enum class DomainEventType {
    @SerialName("engine_state_changed") EngineStateChanged,
    @SerialName("user_authenticated") UserAuthenticated,
    @SerialName("user_logged_out") UserLoggedOut,
    @SerialName("account_changed") AccountChanged,
    @SerialName("workspace_changed") WorkspaceChanged,
    @SerialName("auth_flow_updated") AuthFlowUpdated,
    @SerialName("chat_created") ChatCreated,
    @SerialName("chat_updated") ChatUpdated,
    @SerialName("chat_deleted") ChatDeleted,
    @SerialName("message_created") MessageCreated,
    @SerialName("message_updated") MessageUpdated,
    @SerialName("message_deleted") MessageDeleted,
    @SerialName("message_delivery_changed") MessageDeliveryChanged,
    @SerialName("chat_turn_failed") ChatTurnFailed,
    @SerialName("approval_updated") ApprovalUpdated,
    @SerialName("attachment_state_changed") AttachmentStateChanged,
    @SerialName("notification_created") NotificationCreated,
    @SerialName("notifications_updated") NotificationsUpdated,
    @SerialName("preferences_updated") PreferencesUpdated,
    @SerialName("profile_updated") ProfileUpdated,
    @SerialName("project_changed") ProjectChanged,
    @SerialName("project_workspace_updated") ProjectWorkspaceUpdated,
    @SerialName("domain_collection_updated") DomainCollectionUpdated,
    @SerialName("synchronization_completed") SynchronizationCompleted,
    @SerialName("topic_access_lost") TopicAccessLost,
    @SerialName("command_failed") CommandFailed,
}

@Serializable
data class DomainEventEnvelope(
    @SerialName("event_id") val eventId: String,
    val seq: Long,
    @SerialName("timestamp_ms") val timestampMs: Long,
    @SerialName("event_type") val eventType: DomainEventType,
    @SerialName("account_id") val accountId: String? = null,
    @SerialName("org_id") val orgId: String? = null,
    @SerialName("correlation_command_id") val correlationCommandId: String? = null,
    val payload: DomainEvent,
)

@Serializable
sealed interface DomainEvent {
    @Serializable
    @SerialName("engine_state_changed")
    data class EngineStateChanged(val state: EngineState) : DomainEvent

    @Serializable
    @SerialName("user_authenticated")
    data class UserAuthenticated(
        @SerialName("user_id") val userId: String,
        @SerialName("org_id") val orgId: String? = null,
    ) : DomainEvent

    @Serializable
    @SerialName("user_logged_out")
    data class UserLoggedOut(val reason: SignOutReason) : DomainEvent

    @Serializable
    @SerialName("account_changed")
    data class AccountChanged(
        @SerialName("account_id") val accountId: String? = null,
        @SerialName("org_id") val orgId: String? = null,
    ) : DomainEvent

    @Serializable
    @SerialName("workspace_changed")
    data class WorkspaceChanged(
        @SerialName("org_id") val orgId: String? = null,
    ) : DomainEvent

    @Serializable
    @SerialName("auth_flow_updated")
    data class AuthFlowUpdated(
        val step: String,
        val error: CoreError? = null,
    ) : DomainEvent

    @Serializable
    @SerialName("chat_created")
    data class ChatCreated(
        @SerialName("session_id") val sessionId: String,
    ) : DomainEvent

    @Serializable
    @SerialName("chat_updated")
    data class ChatUpdated(
        @SerialName("session_id") val sessionId: String,
    ) : DomainEvent

    @Serializable
    @SerialName("chat_deleted")
    data class ChatDeleted(
        @SerialName("session_id") val sessionId: String,
    ) : DomainEvent

    @Serializable
    @SerialName("message_created")
    data class MessageCreated(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
        @SerialName("local_id") val localId: String? = null,
    ) : DomainEvent

    @Serializable
    @SerialName("message_updated")
    data class MessageUpdated(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
    ) : DomainEvent

    @Serializable
    @SerialName("message_deleted")
    data class MessageDeleted(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
    ) : DomainEvent

    @Serializable
    @SerialName("message_delivery_changed")
    data class MessageDeliveryChanged(
        @SerialName("session_id") val sessionId: String,
        @SerialName("outbox_id") val outboxId: String,
        @SerialName("local_id") val localId: String? = null,
        @SerialName("server_message_id") val serverMessageId: String? = null,
        val status: MessageDeliveryStatus,
        val error: CoreError? = null,
    ) : DomainEvent

    @Serializable
    @SerialName("chat_turn_failed")
    data class ChatTurnFailed(
        @SerialName("session_id") val sessionId: String,
        @SerialName("turn_job_id") val turnJobId: String,
        val error: CoreError,
    ) : DomainEvent

    @Serializable
    @SerialName("approval_updated")
    data class ApprovalUpdated(
        @SerialName("session_id") val sessionId: String,
        @SerialName("approval_id") val approvalId: String,
        val status: String,
    ) : DomainEvent

    @Serializable
    @SerialName("attachment_state_changed")
    data class AttachmentStateChanged(
        val scope: String,
        @SerialName("local_id") val localId: String,
        val state: String,
        @SerialName("server_id") val serverId: String? = null,
        val error: CoreError? = null,
    ) : DomainEvent

    @Serializable
    @SerialName("notification_created")
    data class NotificationCreated(
        @SerialName("notification_id") val notificationId: String,
    ) : DomainEvent

    @Serializable
    @SerialName("notifications_updated")
    data class NotificationsUpdated(
        @SerialName("unread_count") val unreadCount: Long,
    ) : DomainEvent

    @Serializable
    @SerialName("preferences_updated")
    data object PreferencesUpdated : DomainEvent

    @Serializable
    @SerialName("profile_updated")
    data object ProfileUpdated : DomainEvent

    @Serializable
    @SerialName("project_changed")
    data class ProjectChanged(
        @SerialName("project_id") val projectId: String,
        val action: String,
    ) : DomainEvent

    @Serializable
    @SerialName("project_workspace_updated")
    data class ProjectWorkspaceUpdated(
        @SerialName("project_id") val projectId: String,
    ) : DomainEvent

    @Serializable
    @SerialName("domain_collection_updated")
    data class DomainCollectionUpdated(
        val collection: String,
    ) : DomainEvent

    @Serializable
    @SerialName("synchronization_completed")
    data class SynchronizationCompleted(
        val scope: String,
        @SerialName("session_id") val sessionId: String? = null,
    ) : DomainEvent

    @Serializable
    @SerialName("topic_access_lost")
    data class TopicAccessLost(
        val topic: String,
    ) : DomainEvent

    @Serializable
    @SerialName("command_failed")
    data class CommandFailed(
        @SerialName("command_id") val commandId: String,
        @SerialName("command_name") val commandName: String,
        val error: CoreError,
    ) : DomainEvent
}

@Serializable
sealed interface EventStreamItem {
    @Serializable
    @SerialName("event")
    data class Event(val envelope: DomainEventEnvelope) : EventStreamItem

    @Serializable
    @SerialName("gap_detected")
    data class GapDetected(
        @SerialName("expected_after_seq") val expectedAfterSeq: Long,
        @SerialName("earliest_available_seq") val earliestAvailableSeq: Long,
        @SerialName("latest_seq") val latestSeq: Long,
    ) : EventStreamItem
}

@Serializable
sealed interface CompanionCue {
    @Serializable
    @SerialName("idle")
    data object Idle : CompanionCue

    @Serializable
    @SerialName("working")
    data class Working(
        @SerialName("session_id") val sessionId: String,
        val activity: String,
        val agent: String? = null,
    ) : CompanionCue

    @Serializable
    @SerialName("approval_needed")
    data class ApprovalNeeded(
        @SerialName("session_id") val sessionId: String,
        @SerialName("approval_id") val approvalId: String,
        val title: String,
    ) : CompanionCue

    @Serializable
    @SerialName("done")
    data class Done(
        @SerialName("session_id") val sessionId: String,
        val title: String,
    ) : CompanionCue

    @Serializable
    @SerialName("error")
    data class Error(
        @SerialName("session_id") val sessionId: String,
        val message: String,
    ) : CompanionCue
}

@Serializable
data class LogRecord(
    val level: String,
    val target: String,
    val message: String,
    @SerialName("timestamp_ms") val timestampMs: Long,
)

@Serializable
data class LiveFilter(
    @SerialName("session_id") val sessionId: String? = null,
    @SerialName("include_logs") val includeLogs: Boolean = false,
    @SerialName("include_transport") val includeTransport: Boolean = false,
)

@Serializable
sealed interface LiveNotification {
    @Serializable
    @SerialName("connection_changed")
    data class ConnectionChanged(
        val status: ConnectionStatus,
        val attempt: Int,
        @SerialName("last_error") val lastError: String? = null,
    ) : LiveNotification

    @Serializable
    @SerialName("chat_delta")
    data class ChatDelta(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
        val delta: String,
    ) : LiveNotification

    @Serializable
    @SerialName("chat_thinking_delta")
    data class ChatThinkingDelta(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
        val delta: String,
        val agent: String? = null,
    ) : LiveNotification

    @Serializable
    @SerialName("chat_phase")
    data class ChatPhase(
        @SerialName("session_id") val sessionId: String,
        val phase: String,
        val detail: String? = null,
        val subject: String? = null,
        val agent: String? = null,
    ) : LiveNotification

    @Serializable
    @SerialName("chat_draft_reset")
    data class ChatDraftReset(
        @SerialName("session_id") val sessionId: String,
    ) : LiveNotification

    @Serializable
    @SerialName("companion_cue_changed")
    data class CompanionCueChanged(
        val cue: CompanionCue,
    ) : LiveNotification

    @Serializable
    @SerialName("log")
    data class Log(
        val record: LogRecord,
    ) : LiveNotification

    @Serializable
    @SerialName("transport_payload")
    data class TransportPayload(
        val topic: String,
        @SerialName("event_kind") val eventKind: String,
        val payload: JsonElement,
    ) : LiveNotification
}

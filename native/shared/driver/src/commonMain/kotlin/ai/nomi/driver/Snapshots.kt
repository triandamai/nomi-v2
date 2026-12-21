package ai.nomi.driver

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

@Serializable
sealed interface SnapshotQuery {
    @Serializable
    @SerialName("application")
    data object Application : SnapshotQuery

    @Serializable
    @SerialName("account")
    data object Account : SnapshotQuery

    @Serializable
    @SerialName("auth_flow")
    data object AuthFlow : SnapshotQuery

    @Serializable
    @SerialName("chats")
    data class Chats(
        val filter: SessionQueryFilter = SessionQueryFilter.Active,
        val query: String? = null,
    ) : SnapshotQuery

    @Serializable
    @SerialName("chat")
    data class Chat(
        @SerialName("session_id") val sessionId: String,
        val limit: Int? = null,
    ) : SnapshotQuery

    @Serializable
    @SerialName("messages_page")
    data class MessagesPage(
        @SerialName("session_id") val sessionId: String,
        @SerialName("before_cursor") val beforeCursor: String? = null,
        val limit: Int = 50,
    ) : SnapshotQuery

    @Serializable
    @SerialName("connection")
    data object Connection : SnapshotQuery

    @Serializable
    @SerialName("notifications")
    data class Notifications(
        val filter: NotificationFilter = NotificationFilter.All,
        val limit: Int? = null,
    ) : SnapshotQuery

    @Serializable
    @SerialName("notification_counts")
    data object NotificationCounts : SnapshotQuery

    @Serializable
    @SerialName("home")
    data object Home : SnapshotQuery

    @Serializable
    @SerialName("money")
    data class Money(val month: String) : SnapshotQuery

    @Serializable
    @SerialName("reminders")
    data object Reminders : SnapshotQuery

    @Serializable
    @SerialName("memories")
    data class Memories(
        val query: String? = null,
        val sort: MemorySort = MemorySort.Newest,
    ) : SnapshotQuery

    @Serializable
    @SerialName("connections")
    data class Connections(val query: String? = null) : SnapshotQuery

    @Serializable
    @SerialName("models")
    data object Models : SnapshotQuery

    @Serializable
    @SerialName("plan")
    data object Plan : SnapshotQuery

    @Serializable
    @SerialName("projects")
    data class Projects(val query: String? = null) : SnapshotQuery

    @Serializable
    @SerialName("project_workspace")
    data class ProjectWorkspace(
        @SerialName("project_id") val projectId: String,
    ) : SnapshotQuery

    @Serializable
    @SerialName("project_tools")
    data class ProjectTools(
        @SerialName("project_id") val projectId: String,
        @SerialName("traffic_range") val trafficRange: TrafficRange = TrafficRange.Day,
    ) : SnapshotQuery

    @Serializable
    @SerialName("attachments")
    data class Attachments(val scope: String) : SnapshotQuery
}

@Serializable
data class SnapshotResponse(
    val asOfSeq: Long,
    val capturedAtMs: Long,
    val data: SnapshotData,
)

@Serializable
sealed interface SnapshotData {
    @Serializable
    @SerialName("application")
    data class Application(val value: ApplicationSnapshot) : SnapshotData

    @Serializable
    @SerialName("account")
    data class Account(val value: AccountSnapshot) : SnapshotData

    @Serializable
    @SerialName("auth_flow")
    data class AuthFlow(val value: AuthFlowSnapshot) : SnapshotData

    @Serializable
    @SerialName("chats")
    data class Chats(val value: ChatsSnapshot) : SnapshotData

    @Serializable
    @SerialName("chat")
    data class Chat(val value: ChatSnapshot) : SnapshotData

    @Serializable
    @SerialName("messages_page")
    data class MessagesPage(val value: MessagePageSnapshot) : SnapshotData

    @Serializable
    @SerialName("connection")
    data class Connection(val value: ConnectionSnapshot) : SnapshotData

    @Serializable
    @SerialName("notifications")
    data class Notifications(val value: NotificationsSnapshot) : SnapshotData

    @Serializable
    @SerialName("notification_counts")
    data class NotificationCounts(val value: NotificationCountsSnapshot) : SnapshotData

    @Serializable
    @SerialName("home")
    data class Home(val value: HomeSnapshot) : SnapshotData

    @Serializable
    @SerialName("money")
    data class Money(val value: MoneySnapshot) : SnapshotData

    @Serializable
    @SerialName("reminders")
    data class Reminders(val value: RemindersSnapshot) : SnapshotData

    @Serializable
    @SerialName("memories")
    data class Memories(val value: MemoriesSnapshot) : SnapshotData

    @Serializable
    @SerialName("connections")
    data class Connections(val value: ConnectionsSnapshot) : SnapshotData

    @Serializable
    @SerialName("models")
    data class Models(val value: ModelsSnapshot) : SnapshotData

    @Serializable
    @SerialName("plan")
    data class Plan(val value: PlanSnapshot) : SnapshotData

    @Serializable
    @SerialName("projects")
    data class Projects(val value: ProjectsSnapshot) : SnapshotData

    @Serializable
    @SerialName("project_workspace")
    data class ProjectWorkspace(val value: ProjectWorkspaceSnapshot) : SnapshotData

    @Serializable
    @SerialName("project_tools")
    data class ProjectTools(val value: ProjectToolsSnapshot) : SnapshotData

    @Serializable
    @SerialName("attachments")
    data class Attachments(val value: List<StagedAttachment>) : SnapshotData
}

@Serializable
data class ApplicationSnapshot(
    @SerialName("engine_state") val engineState: EngineState = EngineState.Created,
    val account: AccountSnapshot = AccountSnapshot(),
    @SerialName("auth_flow") val authFlow: AuthFlowSnapshot = AuthFlowSnapshot(),
    val connection: ConnectionSnapshot = ConnectionSnapshot(),
    @SerialName("notification_counts") val notificationCounts: NotificationCountsSnapshot = NotificationCountsSnapshot(),
    @SerialName("companion_cue") val companionCue: CompanionCue = CompanionCue.Idle,
    @SerialName("foreground_session_id") val foregroundSessionId: String? = null,
    @SerialName("latest_seq") val latestSeq: Long = 0,
)

@Serializable
data class AccountSnapshot(
    @SerialName("user_id") val userId: String? = null,
    val email: String? = null,
    val username: String? = null,
    @SerialName("display_name") val displayName: String? = null,
    @SerialName("avatar_url") val avatarUrl: String? = null,
    @SerialName("active_org_id") val activeOrgId: String? = null,
    val workspaces: List<JsonElement> = emptyList(),
    @SerialName("known_accounts") val knownAccounts: List<JsonElement> = emptyList(),
    val preferences: JsonObject = JsonObject(emptyMap()),
    val profile: JsonElement? = null,
    val heatmap: List<ProfileHeatmap> = emptyList(),
    val usage: JsonElement? = null,
    @SerialName("needs_username") val needsUsername: Boolean = false,
)

@Serializable
data class ProfileHeatmap(
    val date: String,
    val count: Int,
    val intensity: Int,
)

@Serializable
enum class AuthStep {
    @SerialName("signed_out") SignedOut,
    @SerialName("signing_in") SigningIn,
    @SerialName("awaiting_email_code") AwaitingEmailCode,
    @SerialName("awaiting_username") AwaitingUsername,
    @SerialName("signed_in") SignedIn,
}

@Serializable
data class AuthFlowSnapshot(
    val step: AuthStep = AuthStep.SignedOut,
    @SerialName("email_hint") val emailHint: String? = null,
    @SerialName("masked_email") val maskedEmail: String? = null,
    @SerialName("google_in_progress") val googleInProgress: Boolean = false,
    @SerialName("last_error") val lastError: CoreError? = null,
    @SerialName("resend_after_secs") val resendAfterSecs: Int? = null,
)

@Serializable
data class ChatsSnapshot(
    val filter: SessionQueryFilter = SessionQueryFilter.Active,
    val sessions: List<JsonElement> = emptyList(),
    @SerialName("active_agent_activities") val activeAgentActivities: List<JsonElement> = emptyList(),
)

@Serializable
data class ProjectedMessage(
    val id: String,
    @SerialName("session_id") val sessionId: String,
    val role: String,
    val text: String,
    val attachments: List<JsonElement> = emptyList(),
    val blocks: List<JsonElement> = emptyList(),
    val thinking: List<String> = emptyList(),
    @SerialName("thinking_only") val thinkingOnly: Boolean = false,
    val steps: List<JsonElement> = emptyList(),
    val suggestions: List<String> = emptyList(),
    @SerialName("status_only") val statusOnly: Boolean = false,
    @SerialName("agent_display_name") val agentDisplayName: String? = null,
    @SerialName("agent_type") val agentType: String? = null,
    @SerialName("delivery_status") val deliveryStatus: MessageDeliveryStatus = MessageDeliveryStatus.Sent,
    @SerialName("outbox_id") val outboxId: String? = null,
    val error: CoreError? = null,
    @SerialName("created_at_ms") val createdAtMs: Long = 0,
    @SerialName("updated_at_ms") val updatedAtMs: Long = 0,
    @SerialName("can_edit") val canEdit: Boolean = false,
    @SerialName("can_delete") val canDelete: Boolean = true,
)

@Serializable
data class ChatSnapshot(
    @SerialName("session_id") val sessionId: String,
    val session: JsonElement? = null,
    val messages: List<ProjectedMessage> = emptyList(),
    @SerialName("streaming_draft_text") val streamingDraftText: String? = null,
    @SerialName("streaming_draft_phase") val streamingDraftPhase: String? = null,
    @SerialName("streaming_draft_agent") val streamingDraftAgent: String? = null,
    val outbox: List<JsonElement> = emptyList(),
    @SerialName("staged_attachments") val stagedAttachments: List<StagedAttachment> = emptyList(),
    @SerialName("active_activities") val activeActivities: List<JsonElement> = emptyList(),
    @SerialName("has_more_older") val hasMoreOlder: Boolean = false,
    @SerialName("older_cursor") val olderCursor: String? = null,
)

@Serializable
data class MessagePageSnapshot(
    @SerialName("session_id") val sessionId: String,
    val messages: List<ProjectedMessage> = emptyList(),
    @SerialName("has_more_older") val hasMoreOlder: Boolean = false,
    @SerialName("next_cursor") val nextCursor: String? = null,
)

@Serializable
data class ConnectionSnapshot(
    val status: ConnectionStatus = ConnectionStatus.Disconnected,
    @SerialName("network_available") val networkAvailable: Boolean = true,
    @SerialName("reconnect_attempt") val reconnectAttempt: Int = 0,
    @SerialName("last_error") val lastError: String? = null,
    @SerialName("watched_topics") val watchedTopics: List<String> = emptyList(),
)

@Serializable
data class NotificationCountsSnapshot(
    val unread: Long = 0,
    val total: Long = 0,
)

@Serializable
data class NotificationsSnapshot(
    val filter: NotificationFilter = NotificationFilter.All,
    val items: List<JsonElement> = emptyList(),
    val counts: NotificationCountsSnapshot = NotificationCountsSnapshot(),
)

@Serializable
data class HomeSnapshot(
    val summary: JsonElement? = null,
    @SerialName("ordered_crew") val orderedCrew: List<JsonElement> = emptyList(),
    @SerialName("staged_attachments") val stagedAttachments: List<StagedAttachment> = emptyList(),
    @SerialName("last_updated_ms") val lastUpdatedMs: Long? = null,
    val stale: Boolean = false,
)

@Serializable
data class MoneySnapshot(
    val month: String,
    val summary: JsonElement? = null,
    @SerialName("last_updated_ms") val lastUpdatedMs: Long? = null,
)

@Serializable
data class RemindersSnapshot(
    val overview: JsonElement? = null,
    @SerialName("last_updated_ms") val lastUpdatedMs: Long? = null,
)

@Serializable
data class MemoriesSnapshot(
    val items: List<JsonElement> = emptyList(),
    val query: String? = null,
    val sort: MemorySort = MemorySort.Newest,
    @SerialName("last_updated_ms") val lastUpdatedMs: Long? = null,
)

@Serializable
data class ConnectorItem(
    val id: String,
    val name: String,
    val category: String,
    val agent: String,
    val description: String,
    val connected: Boolean,
    @SerialName("status_text") val statusText: String,
    val soon: Boolean = false,
)

@Serializable
data class ConnectionsSnapshot(
    val overview: JsonElement? = null,
    val connectors: List<ConnectorItem> = emptyList(),
    @SerialName("filtered_connectors") val filteredConnectors: List<ConnectorItem> = emptyList(),
    val query: String = "",
)

@Serializable
data class ModelMenuItem(
    val id: String,
    val label: String,
    val provider: String,
    val description: String? = null,
    val selected: Boolean = false,
    val available: Boolean = true,
)

@Serializable
data class ModelMenuGroup(
    val label: String,
    val items: List<ModelMenuItem> = emptyList(),
)

@Serializable
data class ModelsSnapshot(
    val overview: JsonElement? = null,
    val groups: List<ModelMenuGroup> = emptyList(),
    @SerialName("selected_model_id") val selectedModelId: String? = null,
)

@Serializable
enum class PlanActionKind {
    @SerialName("current") Current,
    @SerialName("upgrade") Upgrade,
    @SerialName("payments_closed") PaymentsClosed,
    @SerialName("join_waitlist") JoinWaitlist,
    @SerialName("on_waitlist") OnWaitlist,
    @SerialName("none") None,
}

@Serializable
data class PlanOptionView(
    val id: String,
    val name: String,
    @SerialName("price_idr") val priceIdr: Long? = null,
    @SerialName("monthly_tokens") val monthlyTokens: Long = 0,
    @SerialName("is_default") val isDefault: Boolean = false,
    val action: PlanActionKind = PlanActionKind.None,
    val raw: JsonElement,
)

@Serializable
data class PlanSnapshot(
    val brief: JsonElement? = null,
    val overview: JsonElement? = null,
    val options: List<PlanOptionView> = emptyList(),
    @SerialName("current_plan_id") val currentPlanId: String? = null,
    @SerialName("checkout_available") val checkoutAvailable: Boolean = false,
)

@Serializable
data class ProjectItemView(
    val id: String,
    val name: String,
    val description: String? = null,
    val state: String = "draft",
    val raw: JsonElement,
)

@Serializable
data class ProjectsSnapshot(
    val items: List<ProjectItemView> = emptyList(),
    val query: String = "",
)

@Serializable
data class ProjectWorkspaceSnapshot(
    @SerialName("project_id") val projectId: String,
    val detail: JsonElement? = null,
    val files: List<JsonElement> = emptyList(),
    val issues: JsonElement? = null,
    val members: JsonElement? = null,
    val deploy: JsonElement? = null,
    val showcase: JsonElement? = null,
    val state: String = "draft",
)

@Serializable
data class ProjectToolsSnapshot(
    @SerialName("project_id") val projectId: String,
    @SerialName("traffic_range") val trafficRange: TrafficRange = TrafficRange.Day,
    val domains: List<JsonElement> = emptyList(),
    val tables: List<JsonElement> = emptyList(),
    val relay: JsonElement? = null,
    val traffic: JsonElement? = null,
    val logs: JsonElement? = null,
    val container: JsonElement? = null,
)

@Serializable
enum class StagedAttachmentState {
    @SerialName("uploading") Uploading,
    @SerialName("ready") Ready,
    @SerialName("failed") Failed,
}

@Serializable
data class StagedAttachment(
    @SerialName("local_id") val localId: String,
    val scope: String,
    val filename: String,
    @SerialName("mime_type") val mimeType: String,
    @SerialName("byte_len") val byteLen: Long,
    @SerialName("size_label") val sizeLabel: String,
    val state: StagedAttachmentState,
    @SerialName("server_id") val serverId: String? = null,
    val error: CoreError? = null,
)

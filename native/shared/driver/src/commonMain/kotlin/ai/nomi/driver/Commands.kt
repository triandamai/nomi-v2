package ai.nomi.driver

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

@Serializable
enum class SessionQueryFilter {
    @SerialName("active") Active,
    @SerialName("pinned") Pinned,
    @SerialName("archived") Archived,
    @SerialName("all") All,
}

@Serializable
enum class NotificationFilter {
    @SerialName("all") All,
    @SerialName("unread") Unread,
}

@Serializable
enum class MemorySort {
    @SerialName("newest") Newest,
    @SerialName("oldest") Oldest,
    @SerialName("important") Important,
}

@Serializable
enum class RegenerateStyle {
    @SerialName("default") Default,
    @SerialName("shorter") Shorter,
    @SerialName("longer") Longer,
    @SerialName("more_direct") MoreDirect,
    @SerialName("simpler") Simpler,
}

@Serializable
enum class TrafficRange {
    @SerialName("day") Day,
    @SerialName("week") Week,
    @SerialName("month") Month,
}

@Serializable
sealed interface AttachmentScope {
    @Serializable
    @SerialName("home")
    data object Home : AttachmentScope

    @Serializable
    @SerialName("chat")
    data class Chat(
        @SerialName("session_id") val sessionId: String,
    ) : AttachmentScope
}

@Serializable
enum class SyncScope {
    @SerialName("all") All,
    @SerialName("sessions") Sessions,
    @SerialName("messages") Messages,
    @SerialName("notifications") Notifications,
    @SerialName("home") Home,
    @SerialName("profile") Profile,
    @SerialName("usage") Usage,
    @SerialName("money") Money,
    @SerialName("reminders") Reminders,
    @SerialName("memories") Memories,
    @SerialName("models") Models,
    @SerialName("projects") Projects,
    @SerialName("project_workspace") ProjectWorkspace,
    @SerialName("project_tools") ProjectTools,
    @SerialName("connections") Connections,
    @SerialName("workspaces") Workspaces,
}

@Serializable
sealed interface CoreCommand {
    @Serializable
    @SerialName("register_device")
    data class RegisterDevice(
        val device: DeviceWire,
    ) : CoreCommand

    @Serializable
    @SerialName("restore_session")
    data object RestoreSession : CoreCommand

    @Serializable
    @SerialName("begin_google_sign_in")
    data class BeginGoogleSignIn(
        @SerialName("redirect_uri") val redirectUri: String,
    ) : CoreCommand

    @Serializable
    @SerialName("begin_desktop_google_sign_in")
    data class BeginDesktopGoogleSignIn(
        @SerialName("client_id") val clientId: String,
        @SerialName("client_secret") val clientSecret: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("await_desktop_google_sign_in")
    data object AwaitDesktopGoogleSignIn : CoreCommand

    @Serializable
    @SerialName("sign_in_with_google_id_token")
    data class SignInWithGoogleIdToken(
        @SerialName("id_token") val idToken: String,
        @SerialName("raw_nonce") val rawNonce: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("sign_in_with_google_code")
    data class SignInWithGoogleCode(
        val code: String,
        val state: String,
        @SerialName("redirect_uri") val redirectUri: String,
    ) : CoreCommand

    @Serializable
    @SerialName("cancel_google_sign_in")
    data object CancelGoogleSignIn : CoreCommand

    @Serializable
    @SerialName("login_with_password")
    data class LoginWithPassword(
        val identifier: String,
        val password: String,
    ) : CoreCommand

    @Serializable
    @SerialName("request_password_reset")
    data class RequestPasswordReset(
        val email: String,
        val language: String,
    ) : CoreCommand

    @Serializable
    @SerialName("verify_email_code")
    data class VerifyEmailCode(
        val code: String,
    ) : CoreCommand

    @Serializable
    @SerialName("resend_email_code")
    data object ResendEmailCode : CoreCommand

    @Serializable
    @SerialName("cancel_email_verification")
    data object CancelEmailVerification : CoreCommand

    @Serializable
    @SerialName("complete_username")
    data class CompleteUsername(
        val username: String,
    ) : CoreCommand

    @Serializable
    @SerialName("logout")
    data object Logout : CoreCommand

    @Serializable
    @SerialName("switch_account")
    data class SwitchAccount(
        @SerialName("user_id") val userId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("remove_account")
    data class RemoveAccount(
        @SerialName("user_id") val userId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("switch_workspace")
    data class SwitchWorkspace(
        @SerialName("org_id") val orgId: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("create_workspace")
    data class CreateWorkspace(
        val name: String,
    ) : CoreCommand

    @Serializable
    @SerialName("set_network_available")
    data class SetNetworkAvailable(
        val available: Boolean,
    ) : CoreCommand

    @Serializable
    @SerialName("set_foreground_chat")
    data class SetForegroundChat(
        @SerialName("session_id") val sessionId: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("watch_topic")
    data class WatchTopic(
        val topic: String,
    ) : CoreCommand

    @Serializable
    @SerialName("unwatch_topic")
    data class UnwatchTopic(
        val topic: String,
    ) : CoreCommand

    @Serializable
    @SerialName("refresh")
    data class Refresh(
        val scope: SyncScope,
        @SerialName("session_id") val sessionId: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("load_older_messages")
    data class LoadOlderMessages(
        @SerialName("session_id") val sessionId: String,
        @SerialName("before_cursor") val beforeCursor: String? = null,
        val limit: Int? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("create_chat")
    data class CreateChat(
        val title: String? = null,
        @SerialName("project_id") val projectId: String? = null,
        @SerialName("agent_type") val agentType: String? = null,
        @SerialName("model_id") val modelId: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("bind_chat")
    data class BindChat(
        @SerialName("session_id") val sessionId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("unbind_chat")
    data class UnbindChat(
        @SerialName("session_id") val sessionId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("rename_chat")
    data class RenameChat(
        @SerialName("session_id") val sessionId: String,
        val title: String,
    ) : CoreCommand

    @Serializable
    @SerialName("set_chat_pinned")
    data class SetChatPinned(
        @SerialName("session_id") val sessionId: String,
        val pinned: Boolean,
    ) : CoreCommand

    @Serializable
    @SerialName("set_chat_project")
    data class SetChatProject(
        @SerialName("session_id") val sessionId: String,
        @SerialName("project_id") val projectId: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("delete_chat")
    data class DeleteChat(
        @SerialName("session_id") val sessionId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("send_message")
    data class SendMessage(
        @SerialName("session_id") val sessionId: String,
        val text: String,
        @SerialName("attachment_ids") val attachmentIds: List<String> = emptyList(),
        @SerialName("agent_type") val agentType: String? = null,
        @SerialName("model_id") val modelId: String? = null,
        @SerialName("client_idempotency_key") val clientIdempotencyKey: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("edit_message")
    data class EditMessage(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
        val text: String,
    ) : CoreCommand

    @Serializable
    @SerialName("delete_message")
    data class DeleteMessage(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("retry_outbox_message")
    data class RetryOutboxMessage(
        @SerialName("outbox_id") val outboxId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("discard_outbox_message")
    data class DiscardOutboxMessage(
        @SerialName("outbox_id") val outboxId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("regenerate_message")
    data class RegenerateMessage(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
        val style: RegenerateStyle = RegenerateStyle.Default,
    ) : CoreCommand

    @Serializable
    @SerialName("stop_chat_turn")
    data class StopChatTurn(
        @SerialName("session_id") val sessionId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("approve_tool_call")
    data class ApproveToolCall(
        @SerialName("session_id") val sessionId: String,
        @SerialName("approval_id") val approvalId: String,
        val approved: Boolean,
        val reason: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("set_message_feedback")
    data class SetMessageFeedback(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
        val rating: String? = null,
        val note: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("mark_message_as_read")
    data class MarkMessageAsRead(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("mark_chat_as_read")
    data class MarkChatAsRead(
        @SerialName("session_id") val sessionId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("stage_attachment")
    data class StageAttachment(
        val scope: AttachmentScope,
        val filename: String,
        @SerialName("mime_type") val mimeType: String,
        @SerialName("byte_len") val byteLen: Long,
        @SerialName("bytes_base64") val bytesBase64: String? = null,
        @SerialName("local_path") val localPath: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("retry_attachment_upload")
    data class RetryAttachmentUpload(
        val scope: AttachmentScope,
        @SerialName("local_id") val localId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("remove_attachment")
    data class RemoveAttachment(
        val scope: AttachmentScope,
        @SerialName("local_id") val localId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("clear_attachments")
    data class ClearAttachments(
        val scope: AttachmentScope,
    ) : CoreCommand

    @Serializable
    @SerialName("fetch_attachment_bytes")
    data class FetchAttachmentBytes(
        @SerialName("attachment_id") val attachmentId: String,
        val preview: Boolean = false,
    ) : CoreCommand

    @Serializable
    @SerialName("load_more_notifications")
    data object LoadMoreNotifications : CoreCommand

    @Serializable
    @SerialName("mark_notification_read")
    data class MarkNotificationRead(
        @SerialName("notification_id") val notificationId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("mark_all_notifications_read")
    data object MarkAllNotificationsRead : CoreCommand

    @Serializable
    @SerialName("dismiss_notification")
    data class DismissNotification(
        @SerialName("notification_id") val notificationId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("update_preferences")
    data class UpdatePreferences(
        val patch: JsonObject,
    ) : CoreCommand

    @Serializable
    @SerialName("update_profile")
    data class UpdateProfile(
        val patch: JsonObject,
    ) : CoreCommand

    @Serializable
    @SerialName("revoke_session")
    data class RevokeSession(
        @SerialName("session_id") val sessionId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("revoke_other_sessions")
    data object RevokeOtherSessions : CoreCommand

    @Serializable
    @SerialName("delete_account")
    data class DeleteAccount(
        val confirmation: String,
    ) : CoreCommand

    @Serializable
    @SerialName("create_share_link")
    data class CreateShareLink(
        @SerialName("session_id") val sessionId: String,
        @SerialName("message_id") val messageId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("revoke_share_link")
    data class RevokeShareLink(
        val token: String,
    ) : CoreCommand

    @Serializable
    @SerialName("create_transaction")
    data class CreateTransaction(
        val kind: String,
        @SerialName("amount_text") val amountText: String,
        val currency: String,
        val category: String? = null,
        val merchant: String? = null,
        val note: String? = null,
        @SerialName("occurred_at") val occurredAt: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("delete_transaction")
    data class DeleteTransaction(
        @SerialName("transaction_id") val transactionId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("upsert_budget")
    data class UpsertBudget(
        val category: String,
        @SerialName("limit_text") val limitText: String,
        val month: String,
    ) : CoreCommand

    @Serializable
    @SerialName("create_reminder")
    data class CreateReminder(
        val title: String,
        @SerialName("due_at") val dueAt: String,
        val recurrence: String? = null,
        val note: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("complete_reminder")
    data class CompleteReminder(
        @SerialName("reminder_id") val reminderId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("cancel_reminder")
    data class CancelReminder(
        @SerialName("reminder_id") val reminderId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("snooze_reminder")
    data class SnoozeReminder(
        @SerialName("reminder_id") val reminderId: String,
        val until: String,
    ) : CoreCommand

    @Serializable
    @SerialName("cancel_scheduled_task")
    data class CancelScheduledTask(
        @SerialName("task_id") val taskId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("create_memory")
    data class CreateMemory(
        val text: String,
        val category: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("edit_memory")
    data class EditMemory(
        @SerialName("memory_id") val memoryId: String,
        val content: String,
        val kind: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("confirm_memory")
    data class ConfirmMemory(
        @SerialName("memory_id") val memoryId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("delete_memory")
    data class DeleteMemory(
        @SerialName("memory_id") val memoryId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("clear_memories")
    data object ClearMemories : CoreCommand

    @Serializable
    @SerialName("set_model_visibility")
    data class SetModelVisibility(
        @SerialName("model_id") val modelId: String,
        val visible: Boolean,
    ) : CoreCommand

    @Serializable
    @SerialName("set_default_model")
    data class SetDefaultModel(
        @SerialName("model_id") val modelId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("set_chat_model")
    data class SetChatModel(
        @SerialName("session_id") val sessionId: String,
        @SerialName("model_id") val modelId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("set_coding_selection")
    data class SetCodingSelection(
        val kind: String,
        @SerialName("admin_model_id") val adminModelId: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("connect_llm_provider")
    data class ConnectLlmProvider(
        val provider: String,
        @SerialName("api_key") val apiKey: String,
        val label: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("disconnect_llm_provider")
    data class DisconnectLlmProvider(
        @SerialName("connection_id") val connectionId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("start_plan_checkout")
    data class StartPlanCheckout(
        @SerialName("plan_id") val planId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("join_plan_waitlist")
    data class JoinPlanWaitlist(
        @SerialName("plan_id") val planId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("disconnect_google")
    data object DisconnectGoogle : CoreCommand

    @Serializable
    @SerialName("disconnect_hevy")
    data object DisconnectHevy : CoreCommand

    @Serializable
    @SerialName("create_project")
    data class CreateProject(
        val name: String,
        val description: String? = null,
        val template: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("update_project")
    data class UpdateProject(
        @SerialName("project_id") val projectId: String,
        val name: String? = null,
        val description: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("delete_project")
    data class DeleteProject(
        @SerialName("project_id") val projectId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("load_project_file")
    data class LoadProjectFile(
        @SerialName("project_id") val projectId: String,
        val path: String,
    ) : CoreCommand

    @Serializable
    @SerialName("write_project_file")
    data class WriteProjectFile(
        @SerialName("project_id") val projectId: String,
        val path: String,
        val content: String,
    ) : CoreCommand

    @Serializable
    @SerialName("delete_project_file")
    data class DeleteProjectFile(
        @SerialName("project_id") val projectId: String,
        val path: String,
    ) : CoreCommand

    @Serializable
    @SerialName("create_project_issue")
    data class CreateProjectIssue(
        @SerialName("project_id") val projectId: String,
        val title: String,
        val body: String? = null,
        val labels: List<String> = emptyList(),
    ) : CoreCommand

    @Serializable
    @SerialName("update_project_issue")
    data class UpdateProjectIssue(
        @SerialName("project_id") val projectId: String,
        @SerialName("issue_id") val issueId: String,
        val status: String? = null,
        val title: String? = null,
        val body: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("publish_project")
    data class PublishProject(
        @SerialName("project_id") val projectId: String,
        val enabled: Boolean,
    ) : CoreCommand

    @Serializable
    @SerialName("deploy_project")
    data class DeployProject(
        @SerialName("project_id") val projectId: String,
    ) : CoreCommand

    @Serializable
    @SerialName("check_project_domain")
    data class CheckProjectDomain(
        @SerialName("project_id") val projectId: String,
        val subdomain: String,
    ) : CoreCommand

    @Serializable
    @SerialName("add_project_domain")
    data class AddProjectDomain(
        @SerialName("project_id") val projectId: String,
        val domain: String,
    ) : CoreCommand

    @Serializable
    @SerialName("remove_project_domain")
    data class RemoveProjectDomain(
        @SerialName("project_id") val projectId: String,
        val domain: String,
    ) : CoreCommand

    @Serializable
    @SerialName("run_project_query")
    data class RunProjectQuery(
        @SerialName("project_id") val projectId: String,
        val sql: String,
        val source: String? = null,
        val relay: Boolean = false,
    ) : CoreCommand

    @Serializable
    @SerialName("setup_project_backend")
    data class SetupProjectBackend(
        @SerialName("project_id") val projectId: String,
        val source: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("set_project_showcase")
    data class SetProjectShowcase(
        @SerialName("project_id") val projectId: String,
        val showcase: Boolean,
        val blurb: String? = null,
    ) : CoreCommand

    @Serializable
    @SerialName("search_transfer_orgs")
    data class SearchTransferOrgs(
        @SerialName("project_id") val projectId: String,
        val query: String,
    ) : CoreCommand

    @Serializable
    @SerialName("transfer_project")
    data class TransferProject(
        @SerialName("project_id") val projectId: String,
        @SerialName("org_id") val orgId: String,
        @SerialName("confirm_name") val confirmName: String? = null,
    ) : CoreCommand
}

@Serializable
data class DeviceWire(
    val platform: String,
    val name: String? = null,
    val brand: String? = null,
    val model: String? = null,
    @SerialName("os_name") val osName: String? = null,
    @SerialName("os_version") val osVersion: String? = null,
    @SerialName("app_version") val appVersion: String,
)

fun DeviceDescriptor.toWire(): DeviceWire = DeviceWire(
    platform = platform,
    name = name,
    brand = brand,
    model = model,
    osName = osName,
    osVersion = osVersion,
    appVersion = appVersion,
)

@Serializable
data class CommandOutcome(
    val commandId: String,
    val committedSeq: Long,
    val result: CommandResultData,
)

@Serializable
sealed interface CommandResultData {
    @Serializable
    @SerialName("accepted")
    data object Accepted : CommandResultData

    @Serializable
    @SerialName("queued")
    data class Queued(
        @SerialName("local_id") val localId: String,
        @SerialName("outbox_id") val outboxId: String? = null,
    ) : CommandResultData

    @Serializable
    @SerialName("created")
    data class Created(
        val id: String,
        val payload: JsonElement? = null,
    ) : CommandResultData

    @Serializable
    @SerialName("share_link")
    data class ShareLink(
        val token: String,
        val url: String,
    ) : CommandResultData

    @Serializable
    @SerialName("checkout_url")
    data class CheckoutUrl(
        val url: String,
    ) : CommandResultData

    @Serializable
    @SerialName("google_challenge")
    data class GoogleChallenge(
        @SerialName("auth_url") val authUrl: String,
        val state: String,
        val nonce: String,
        @SerialName("hashed_nonce") val hashedNonce: String,
    ) : CommandResultData

    @Serializable
    @SerialName("query_result")
    data class QueryResult(
        val payload: JsonElement,
    ) : CommandResultData

    @Serializable
    @SerialName("payload")
    data class Payload(
        val value: JsonElement,
    ) : CommandResultData
}

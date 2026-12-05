package ai.nomi.network

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

// --- Money ---

@Serializable
data class CategoryTotalDto(
    val category: String,
    val cents: Long,
    val count: Long,
)

@Serializable
data class DayTotalDto(
    val date: String,
    val cents: Long,
)

@Serializable
data class TransactionItemDto(
    val name: String,
    val quantity: Double = 1.0,
    @SerialName("unit_amount_cents") val unitAmountCents: Long? = null,
    @SerialName("amount_cents") val amountCents: Long,
    val category: String? = null,
)

@Serializable
data class TransactionDto(
    val id: String,
    @SerialName("occurred_at") val occurredAt: String,
    @SerialName("amount_cents") val amountCents: Long,
    val category: String,
    val description: String,
    val kind: String,
    val source: String = "manual",
    @SerialName("created_at") val createdAt: String,
    val items: List<TransactionItemDto> = emptyList(),
)

@Serializable
data class BudgetDto(
    val category: String,
    @SerialName("limit_cents") val limitCents: Long,
    @SerialName("spent_cents") val spentCents: Long = 0,
)

@Serializable
data class MoneySummaryDto(
    val month: String,
    @SerialName("start_day") val startDay: Int = 1,
    @SerialName("period_start") val periodStart: String,
    @SerialName("period_end") val periodEnd: String,
    val timezone: String = "UTC",
    @SerialName("total_cents") val totalCents: Long = 0,
    @SerialName("income_cents") val incomeCents: Long = 0,
    @SerialName("previous_total_cents") val previousTotalCents: Long = 0,
    @SerialName("transaction_count") val transactionCount: Long = 0,
    @SerialName("by_category") val byCategory: List<CategoryTotalDto> = emptyList(),
    @SerialName("by_day") val byDay: List<DayTotalDto> = emptyList(),
    val transactions: List<TransactionDto> = emptyList(),
    val months: List<String> = emptyList(),
    val budgets: List<BudgetDto> = emptyList(),
)

@Serializable
data class CreateTransactionRequestDto(
    @SerialName("occurred_at") val occurredAt: String,
    @SerialName("amount_cents") val amountCents: Long,
    val category: String,
    val description: String,
    val kind: String = "expense",
    val items: List<TransactionItemDto> = emptyList(),
)

@Serializable
data class CreateBudgetRequestDto(
    val category: String,
    @SerialName("limit_cents") val limitCents: Long,
)

interface MoneyApi {
    suspend fun summary(month: String? = null): MoneySummaryDto
    /** The backend answers with no body; reload the summary to see it. */
    suspend fun createTransaction(request: CreateTransactionRequestDto)
    suspend fun setBudget(request: CreateBudgetRequestDto)
}

// --- Reminders ---

@Serializable
data class ReminderDto(
    val id: String,
    val title: String,
    val notes: String? = null,
    @SerialName("due_at") val dueAt: String,
    val recurrence: String? = null,
    val status: String = "active",
    @SerialName("created_by") val createdBy: String = "user",
    @SerialName("created_at") val createdAt: String? = null,
)

@Serializable
data class ScheduledTaskDto(
    val id: String,
    val label: String,
    @SerialName("run_at") val runAt: String,
    val recurrence: String? = null,
    val agent: String = "nomi",
    @SerialName("session_id") val sessionId: String,
)

@Serializable
data class RemindersResponseDto(
    val timezone: String = "UTC",
    val upcoming: List<ReminderDto> = emptyList(),
    val past: List<ReminderDto> = emptyList(),
    @SerialName("scheduled_tasks") val scheduledTasks: List<ScheduledTaskDto> = emptyList(),
)

@Serializable
data class CreateReminderRequestDto(
    val title: String,
    @SerialName("due_at") val dueAt: String,
    val recurrence: String? = null,
    val notes: String? = null,
)

@Serializable
data class ReminderActionRequestDto(
    val action: String,
    val minutes: Long? = null,
)

interface RemindersApi {
    suspend fun list(): RemindersResponseDto
    suspend fun create(request: CreateReminderRequestDto): ReminderDto
    suspend fun action(id: String, request: ReminderActionRequestDto)
    suspend fun cancelScheduledTask(id: String)
}

// --- Memory ---

@Serializable
data class MemoryItemDto(
    val id: String,
    val content: String,
    val weight: Double = 1.0,
    val kind: String = "fact",
    @SerialName("created_at") val createdAt: String,
    @SerialName("updated_at") val updatedAt: String,
    val uses: Long = 0,
    @SerialName("last_used_at") val lastUsedAt: String? = null,
    @SerialName("needs_check") val needsCheck: Boolean = false,
    val embedding: List<Float> = emptyList(),
)

@Serializable
data class MemoryListResponseDto(
    val memories: List<MemoryItemDto> = emptyList(),
)

@Serializable
data class EditMemoryRequestDto(
    val content: String,
    val kind: String? = null,
)

interface MemoryApi {
    suspend fun list(): MemoryListResponseDto
    suspend fun delete(id: String)
    suspend fun edit(id: String, request: EditMemoryRequestDto)
    suspend fun confirm(id: String)
}

// --- Connections ---

@Serializable
data class GoogleOverviewDto(
    val configured: Boolean = false,
    val email: String? = null,
    val services: List<String> = emptyList(),
)

@Serializable
data class HealthConnectionDto(
    val connected: Boolean = false,
    @SerialName("account_name") val accountName: String? = null,
    @SerialName("connected_at") val connectedAt: String? = null,
)

@Serializable
data class ConnectionsOverviewDto(
    val google: GoogleOverviewDto = GoogleOverviewDto(),
    val hevy: HealthConnectionDto? = null,
)

interface ConnectionsApi {
    suspend fun overview(): ConnectionsOverviewDto
}

// --- Usage ---

@Serializable
data class UsagePlanDto(
    val name: String = "Free",
    @SerialName("monthly_tokens") val monthlyTokens: Long = 0,
)

@Serializable
data class UsageBriefDto(
    val plan: UsagePlanDto = UsagePlanDto(),
    val month: String = "",
    @SerialName("tokens_used") val tokensUsed: Long = 0,
    @SerialName("can_upgrade") val canUpgrade: Boolean = false,
)

@Serializable
data class PlanOptionDto(
    val id: String,
    val slug: String,
    val name: String,
    val description: String = "",
    @SerialName("monthly_tokens") val monthlyTokens: Long = 0,
    @SerialName("price_label") val priceLabel: String = "",
    val features: List<String> = emptyList(),
    @SerialName("promo_label") val promoLabel: String? = null,
    @SerialName("promo_price_label") val promoPriceLabel: String? = null,
    @SerialName("is_default") val isDefault: Boolean = false,
    @SerialName("is_active") val isActive: Boolean = true,
    @SerialName("sort_order") val sortOrder: Int = 0,
    @SerialName("price_idr") val priceIdr: Long? = null,
    @SerialName("promo_price_idr") val promoPriceIdr: Long? = null,
)

@Serializable
data class PlansOverviewDto(
    val plans: List<PlanOptionDto> = emptyList(),
    @SerialName("current_plan_id") val currentPlanId: String = "",
    @SerialName("monthly_tokens") val monthlyTokens: Long = 0,
    @SerialName("custom_quota") val customQuota: Boolean = false,
    val waitlist: List<String> = emptyList(),
    @SerialName("checkout_available") val checkoutAvailable: Boolean = false,
)

interface UsageApi {
    suspend fun brief(): UsageBriefDto
    suspend fun plans(): PlansOverviewDto = PlansOverviewDto()
    suspend fun checkoutPlan(planId: String): String = ""
    suspend fun joinPlanWaitlist(planId: String): Boolean = false
}

@Serializable
data class ModelOptionDto(
    val key: String,
    val label: String,
    @SerialName("model_id") val modelId: String,
    val free: Boolean = false,
    val enabled: Boolean = true,
    val locked: Boolean = false,
)

@Serializable
data class ModelGroupDto(
    val id: String,
    val source: String,
    @SerialName("provider_id") val providerId: String,
    @SerialName("has_logo") val hasLogo: Boolean = false,
    val label: String,
    @SerialName("connection_id") val connectionId: String? = null,
    val error: String? = null,
    val models: List<ModelOptionDto> = emptyList(),
)

@Serializable
data class ModelChoiceDto(
    val key: String,
    val label: String,
    @SerialName("model_id") val modelId: String,
    @SerialName("provider_id") val providerId: String,
    @SerialName("provider_label") val providerLabel: String,
    @SerialName("has_logo") val hasLogo: Boolean = false,
    @SerialName("chat_only") val chatOnly: Boolean = false,
)

@Serializable
data class ModelOptionsDto(
    val groups: List<ModelGroupDto> = emptyList(),
    val current: ModelChoiceDto? = null,
)

@Serializable
data class ModelVisibilityChangeDto(
    val key: String,
    val enabled: Boolean,
)

@Serializable
data class UserModelOptionDto(
    val id: String,
    val label: String,
    val provider: String,
    @SerialName("provider_label") val providerLabel: String,
    @SerialName("model_id") val modelId: String,
)

@Serializable
data class UserModelsOverviewDto(
    @SerialName("admin_models") val adminModels: List<UserModelOptionDto> = emptyList(),
    @SerialName("coding_kind") val codingKind: String = "default",
    @SerialName("coding_admin_model_id") val codingAdminModelId: String? = null,
    @SerialName("default_coding_model_id") val defaultCodingModelId: String? = null,
)

@Serializable
data class LlmProviderDto(
    val id: String,
    val name: String,
    val description: String = "",
    val recommended: Boolean = false,
    @SerialName("auth_type") val authType: String = "api_key",
    val kind: String = "",
    @SerialName("default_base_url") val defaultBaseUrl: String? = null,
    @SerialName("model_count") val modelCount: Int = 0,
)

@Serializable
data class LlmConnectionDto(
    val id: String,
    @SerialName("provider_id") val providerId: String,
    val label: String,
    @SerialName("auth_type") val authType: String = "api_key",
    val kind: String = "",
    @SerialName("base_url") val baseUrl: String? = null,
    @SerialName("api_key_masked") val apiKeyMasked: String? = null,
)

interface ModelsApi {
    suspend fun options(): ModelOptionsDto
    suspend fun setVisibility(changes: List<ModelVisibilityChangeDto>)
    suspend fun chatModel(sessionId: String): ModelChoiceDto?
    suspend fun setChatModel(sessionId: String, key: String): ModelChoiceDto?
    suspend fun setDefaultModel(key: String): ModelChoiceDto?
    suspend fun userModels(): UserModelsOverviewDto
    suspend fun setCodingSelection(kind: String, adminModelId: String?)
    suspend fun providers(): List<LlmProviderDto>
    suspend fun connections(): List<LlmConnectionDto>
    suspend fun connectProvider(providerId: String, apiKey: String?, baseUrl: String?): LlmConnectionDto
    suspend fun disconnectProvider(id: String)
}

// --- Projects ---

@Serializable
data class ProjectDto(
    val id: String,
    @SerialName("session_id") val sessionId: String = "",
    val name: String,
    val description: String? = null,
    val status: String = "planning",
    @SerialName("created_at") val createdAt: String = "",
    @SerialName("updated_at") val updatedAt: String = "",
    @SerialName("created_by") val createdBy: String = "",
    @SerialName("open_issues") val openIssues: Long = 0,
    val stack: String? = null,
    val backend: String? = null,
    @SerialName("chats_count") val chatsCount: Long? = null,
    @SerialName("deploys_count") val deploysCount: Long? = null,
    @SerialName("files_count") val filesCount: Long? = null,
    @SerialName("deploy_url") val deployUrl: String? = null,
)

@Serializable
data class ListProjectsResponse(
    @SerialName("org_id") val orgId: String? = null,
    val projects: List<ProjectDto> = emptyList(),
)

/** A project just started, and the chat its workspace opens on. */
data class CreatedProjectDto(val projectId: String, val sessionId: String)

/** A workspace the person is in (`GET /api/orgs`): their [role] (`owner`, `admin`, `member`), who's in it and how many projects. */
data class WorkspaceDto(val id: String, val name: String, val role: String, val members: Long, val projects: Long)

/** The person's workspaces and the one projects are listed from; null only while they're in none. */
data class WorkspaceListDto(val workspaces: List<WorkspaceDto>, val projectWorkspaceId: String?)

interface ProjectsApi {
    suspend fun list(orgId: String? = null): List<ProjectDto>

    /** Starts an empty project in [orgId] (or the picked organization). */
    suspend fun create(orgId: String? = null): CreatedProjectDto

    /** The workspaces, the first picked for projects while none is (as the web's shell does). */
    suspend fun workspaces(): WorkspaceListDto

    /** Lists and starts projects from [orgId], switching the active workspace to it. */
    suspend fun chooseWorkspace(orgId: String)
}


/**
 * A file the backend took from the composer (`POST /api/attachments`): [kind] is the backend's (`pdf`, `image`, …) and
 * [reference] the `<attachment …/>` tag a message carries to point at it.
 */
data class UploadedAttachmentDto(
    val id: String,
    val name: String,
    val kind: String,
    val mime: String,
    val size: Long,
    val reference: String,
)

/** Files people attached to their messages. */
interface AttachmentsApi {
    /** Uploads a picked file as it is; [kind] only for a voice note (`voice`). Refusals are [ApiException]s with the status. */
    suspend fun upload(name: String, mime: String, bytes: ByteArray, kind: String? = null): UploadedAttachmentDto

    /** Deletes a file taken out of the composer before its message went. */
    suspend fun discard(id: String)

    /** A small preview of an attached image, as the encoded image. */
    suspend fun preview(id: String): ByteArray

    /** An attached file's content as uploaded. */
    suspend fun content(id: String): ByteArray
}

package ai.nomi.data

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class ProfileDto(
    @SerialName("display_name") val displayName: String? = null,
    val username: String? = null,
    val email: String = "",
    @SerialName("avatar_url") val avatarUrl: String? = null,
    @SerialName("joined_at") val joinedAt: String? = null,
    val stats: ProfileStatsDto = ProfileStatsDto(),
    val activity: List<ProfileDayDto> = emptyList(),
)

@Serializable
data class ProfileStatsDto(
    @SerialName("lifetime_tokens") val lifetimeTokens: Long = 0,
    @SerialName("peak_day_tokens") val peakDayTokens: Long = 0,
    @SerialName("peak_day_date") val peakDayDate: String? = null,
    @SerialName("longest_task_secs") val longestTaskSecs: Long? = null,
    @SerialName("longest_task_name") val longestTaskName: String? = null,
    @SerialName("longest_streak_days") val longestStreakDays: Int = 0,
    @SerialName("longest_streak_range") val longestStreakRange: String? = null,
    @SerialName("current_streak_days") val currentStreakDays: Int = 0,
    @SerialName("best_streak_target") val bestStreakTarget: Int = 0,
)

@Serializable
data class ProfileDayDto(
    val date: String,
    val tokens: Long,
)

@Serializable
data class PreferencesDto(
    val theme: String = "system",
    @SerialName("accent_color") val accentColor: String = "canopy",
    val timezone: String = "UTC",
    val language: String = "en",
    @SerialName("home_layout") val homeLayout: String? = null,
    @SerialName("drawer_pins") val drawerPins: List<String>? = null,
    @SerialName("drawer_recents") val drawerRecents: Boolean = true,
    @SerialName("drawer_recents_limit") val drawerRecentsLimit: Int = 10,
)

@Serializable
data class CrewMemberDto(
    @SerialName("agent_type") val agentType: String,
    val name: String,
    val role: String = "",
    @SerialName("is_dynamic") val isDynamic: Boolean = false,
    val shape: String? = null,
    val tone: String? = null,
    val motion: String? = null,
    val state: String = "idle",
    val status: String = "",
)

@Serializable
data class OutItemDto(
    val kind: String,
    val agent: String,
    val title: String,
    val detail: String,
    @SerialName("session_id") val sessionId: String? = null,
    val at: String,
)

@Serializable
data class TodayItemDto(
    val id: String,
    @SerialName("run_at") val runAt: String,
    val label: String,
    val agent: String,
    val recurrence: String? = null,
)

@Serializable
data class PlanItemDto(
    val kind: String,
    val title: String,
    val agent: String,
    val done: Long,
    val total: Long,
    @SerialName("session_id") val sessionId: String,
    @SerialName("updated_at") val updatedAt: String,
)

@Serializable
data class HomeSummaryDto(
    val since: String = "",
    val timezone: String = "UTC",
    @SerialName("while_you_were_out") val whileYouWereOut: List<OutItemDto> = emptyList(),
    val today: List<TodayItemDto> = emptyList(),
    val plans: List<PlanItemDto> = emptyList(),
    @SerialName("while_you_were_out_total") val whileYouWereOutTotal: Int = 0,
    @SerialName("today_total") val todayTotal: Int = 0,
    @SerialName("plans_total") val plansTotal: Int = 0,
)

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
    @SerialName("period_start") val periodStart: String = "",
    @SerialName("period_end") val periodEnd: String = "",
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
    val slug: String = "",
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

@Serializable
data class ModelOptionDto(
    val key: String,
    val label: String,
    @SerialName("model_id") val modelId: String = "",
    val free: Boolean = false,
    val enabled: Boolean = true,
    val locked: Boolean = false,
)

@Serializable
data class ModelGroupDto(
    val id: String = "",
    val source: String = "admin",
    @SerialName("provider_id") val providerId: String = "",
    @SerialName("has_logo") val hasLogo: Boolean = false,
    val label: String = "",
    @SerialName("connection_id") val connectionId: String? = null,
    val error: String? = null,
    val models: List<ModelOptionDto> = emptyList(),
)

@Serializable
data class ModelChoiceDto(
    val key: String,
    val label: String,
    @SerialName("model_id") val modelId: String = "",
    @SerialName("provider_id") val providerId: String = "",
    @SerialName("provider_label") val providerLabel: String = "",
    @SerialName("has_logo") val hasLogo: Boolean = false,
    @SerialName("chat_only") val chatOnly: Boolean = false,
)

@Serializable
data class ModelOptionsDto(
    val groups: List<ModelGroupDto> = emptyList(),
    val current: ModelChoiceDto? = null,
)

@Serializable
data class UserModelDto(
    val id: String,
    val label: String,
    val provider: String = "",
    @SerialName("provider_label") val providerLabel: String = "",
    @SerialName("model_id") val modelId: String = "",
)

@Serializable
data class UserModelsOverviewDto(
    @SerialName("admin_models") val adminModels: List<UserModelDto> = emptyList(),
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

data class CreatedProjectDto(val projectId: String, val sessionId: String)

@Serializable
data class WorkspaceDto(
    val id: String,
    val name: String,
    val role: String = "member",
    val members: Long = 0,
    val projects: Long = 0,
)

data class WorkspaceListDto(
    val workspaces: List<WorkspaceDto>,
    val projectWorkspaceId: String?,
)

@Serializable
data class ProjectFileEntry(
    val path: String,
    @SerialName("content_type") val contentType: String = "text/plain",
    @SerialName("size_bytes") val sizeBytes: Long = 0,
)

data class ProjectInfo(
    val id: String,
    val name: String,
    val description: String?,
    val status: String,
    val stack: String,
    val files: List<ProjectFileEntry>,
    val sessionId: String,
    val orgName: String,
    val openIssues: Long,
    val backend: String = "drizzle",
) {
    val relay: Boolean get() = backend == "relay"
}

@Serializable
data class ProjectPublishInfo(
    val id: String,
    val status: String,
    val url: String? = null,
    val error: String? = null,
    @SerialName("created_by") val createdBy: String? = null,
    @SerialName("created_at") val createdAt: String = "",
)

data class ProjectDeployInfo(
    val canPublish: Boolean,
    val url: String?,
    val publishes: List<ProjectPublishInfo>,
    val backendSetupStep: String?,
    val backendSetupError: String?,
) {
    val publishing: Boolean get() = publishes.firstOrNull()?.status == "running"
}

data class ProjectIssueInfo(
    val number: Int,
    val title: String,
    val body: String,
    val kind: String,
    val severity: String,
    val open: Boolean,
    val createdBy: String?,
    val createdAt: String,
)

data class ProjectIssueList(
    val issues: List<ProjectIssueInfo>,
    val open: Long,
    val closed: Long,
)

data class ProjectMemberInfo(
    val name: String,
    val email: String?,
    val avatarUrl: String?,
    val role: String,
    val isOwner: Boolean,
)

data class ProjectTeam(
    val orgWide: Boolean,
    val people: List<ProjectMemberInfo>,
)

@Serializable
data class ProjectAddress(
    val hostname: String? = null,
    val subdomain: String? = null,
    val url: String? = null,
    @SerialName("can_edit") val canEdit: Boolean = false,
)

data class AddressCheck(
    val available: Boolean,
    val hostname: String?,
    val message: String?,
    val suggestions: List<String>,
)

sealed interface AddressChange {
    data class Changed(val hostname: String) : AddressChange
    data class Refused(val check: AddressCheck) : AddressChange
}

data class ContainerStat(
    val service: String,
    val cpuPercent: Double?,
    val memoryBytes: Long?,
    val memoryLimitBytes: Long?,
)

@Serializable
data class TrafficTotals(
    val visitors: Double? = null,
    val requests: Double? = null,
    @SerialName("errors_5xx") val errors5xx: Double? = null,
    @SerialName("errors_4xx") val errors4xx: Double? = null,
    @SerialName("p50_ms") val p50Ms: Double? = null,
    @SerialName("p95_ms") val p95Ms: Double? = null,
)

data class ProjectTrafficInfo(
    val range: String,
    val requestsPerBucket: List<Double>,
    val totals: TrafficTotals,
    val previous: TrafficTotals,
)

data class ProjectHealth(
    val containers: List<ContainerStat>,
    val traffic: ProjectTrafficInfo?,
    val logLines: List<String>,
    val logNote: String?,
)

data class DataTable(
    val name: String,
    val rows: Long?,
    val detail: String?,
)

data class ProjectData(
    val relay: Boolean,
    val tables: List<DataTable>,
    val setupState: String?,
    val setupError: String?,
)

data class DataQueryResult(
    val columns: List<String>,
    val rows: List<List<String?>>,
    val truncated: Boolean,
    val rowsAffected: Long?,
    val tookMs: Double,
)

@Serializable
data class ShowcaseInfo(
    val showcase: Boolean = false,
    val blurb: String? = null,
    @SerialName("can_edit") val canEdit: Boolean = false,
)

@Serializable
data class TransferTarget(
    val id: String,
    val name: String,
    @SerialName("is_personal") val personal: Boolean = false,
    @SerialName("owner_name") val ownerName: String? = null,
)

data class UploadedAttachmentDto(
    val id: String,
    val name: String,
    val kind: String,
    val mime: String,
    val size: Long,
    val reference: String,
)

enum class ApprovalOutcome { Sent, Expired }

sealed interface SaveProfileOutcome {
    data object Saved : SaveProfileOutcome
    data object UsernameTaken : SaveProfileOutcome
}

@Serializable
data class VerificationInfo(
    val email: String,
    val expiresIn: Long = 600,
    val resendIn: Long = 60,
    val sendsLeft: Int = 3,
)

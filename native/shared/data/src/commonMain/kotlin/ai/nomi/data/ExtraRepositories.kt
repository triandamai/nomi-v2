package ai.nomi.data

import ai.nomi.network.ConnectionsApi
import ai.nomi.network.ConnectionsOverviewDto
import ai.nomi.network.CreateBudgetRequestDto
import ai.nomi.network.CreateReminderRequestDto
import ai.nomi.network.CreateTransactionRequestDto
import ai.nomi.network.EditMemoryRequestDto
import ai.nomi.network.MemoryApi
import ai.nomi.network.MemoryItemDto
import ai.nomi.network.MoneyApi
import ai.nomi.network.MoneySummaryDto
import ai.nomi.network.ReminderActionRequestDto
import ai.nomi.network.ReminderDto
import ai.nomi.network.RemindersApi
import ai.nomi.network.RemindersResponseDto
import ai.nomi.network.TransactionDto
import ai.nomi.network.BudgetDto

class MoneyRepository(
    private val api: MoneyApi,
    private val session: SessionScope,
) {
    suspend fun getSummary(month: String? = null): Result<MoneySummaryDto> = runCatching {
        session.run { api.summary(month) }
    }

    suspend fun createTransaction(request: CreateTransactionRequestDto): Result<Unit> = runCatching {
        session.run { api.createTransaction(request) }
    }

    suspend fun setBudget(request: CreateBudgetRequestDto): Result<Unit> = runCatching {
        session.run { api.setBudget(request) }
    }
}

private const val CENTS_PER_UNIT = 100L
private const val MONTHS_IN_YEAR = 12
private const val MONTH_PAD_LENGTH = 2
private const val MONTH_INDEX_OFFSET = 1

/** Parses a decimal currency string (e.g. "19.99") into exact cents without floating-point rounding drift. */
fun parseAmountCents(amountText: String): Long? {
    val trimmed = amountText.trim()
    if (trimmed.isEmpty()) return null
    val negative = trimmed.startsWith('-')
    val unsigned = if (negative || trimmed.startsWith('+')) trimmed.substring(1) else trimmed
    val parts = unsigned.split('.')
    if (parts.size > 2) return null
    val whole = parts[0].ifEmpty { "0" }.toLongOrNull() ?: return null
    val fracRaw = parts.getOrElse(1) { "" }
    if (fracRaw.any { !it.isDigit() }) return null
    val fracCents = fracRaw.padEnd(2, '0').take(2).toLongOrNull() ?: return null
    val cents = whole * CENTS_PER_UNIT + fracCents
    return if (negative) -cents else cents
}

/** Shifts a `YYYY-MM` month string by [delta] months. */
fun shiftYearMonth(month: String, delta: Int): String? {
    val trimmed = month.trim()
    if (trimmed.isEmpty()) return null
    val parts = trimmed.split('-')
    val year = parts.getOrNull(0)?.toIntOrNull() ?: return null
    val monthNum = parts.getOrNull(1)?.toIntOrNull() ?: return null
    val totalMonths = year * MONTHS_IN_YEAR + (monthNum - MONTH_INDEX_OFFSET) + delta
    val nextYear = totalMonths / MONTHS_IN_YEAR
    val nextMonth = (totalMonths % MONTHS_IN_YEAR) + MONTH_INDEX_OFFSET
    return "$nextYear-${nextMonth.toString().padStart(MONTH_PAD_LENGTH, '0')}"
}

private const val REMINDER_ACTION_DONE = "done"
private const val REMINDER_ACTION_CANCEL = "cancel"
private const val REMINDER_ACTION_SNOOZE = "snooze"

class RemindersRepository(
    private val api: RemindersApi,
    private val session: SessionScope,
) {
    suspend fun getReminders(): Result<RemindersResponseDto> = runCatching {
        session.run { api.list() }
    }

    suspend fun createReminder(request: CreateReminderRequestDto): Result<ReminderDto> = runCatching {
        session.run { api.create(request) }
    }

    suspend fun action(id: String, action: String, minutes: Long? = null): Result<Unit> = runCatching {
        session.run { api.action(id, ReminderActionRequestDto(action = action, minutes = minutes)) }
    }

    suspend fun markDone(id: String): Result<Unit> = action(id, REMINDER_ACTION_DONE)

    suspend fun cancelReminder(id: String): Result<Unit> = action(id, REMINDER_ACTION_CANCEL)

    suspend fun snooze(id: String, minutes: Long): Result<Unit> = action(id, REMINDER_ACTION_SNOOZE, minutes)

    suspend fun cancelScheduledTask(id: String): Result<Unit> = runCatching {
        session.run { api.cancelScheduledTask(id) }
    }
}

class MemoryRepository(
    private val api: MemoryApi,
    private val session: SessionScope,
) {
    suspend fun getMemories(): Result<List<MemoryItemDto>> = runCatching {
        session.run { api.list().memories }
    }

    suspend fun deleteMemory(id: String): Result<Unit> = runCatching {
        session.run { api.delete(id) }
    }

    suspend fun editMemory(id: String, content: String, kind: String?): Result<Unit> = runCatching {
        session.run { api.edit(id, EditMemoryRequestDto(content = content, kind = kind)) }
    }

    suspend fun confirmMemory(id: String): Result<Unit> = runCatching {
        session.run { api.confirm(id) }
    }
}

class ConnectionsRepository(
    private val api: ConnectionsApi,
    private val session: SessionScope,
) {
    suspend fun getOverview(): Result<ConnectionsOverviewDto> = runCatching {
        session.run { api.overview() }
    }
}

class UsageRepository(
    private val api: ai.nomi.network.UsageApi,
    private val session: SessionScope,
) {
    private val mutableBrief = kotlinx.coroutines.flow.MutableStateFlow<ai.nomi.network.UsageBriefDto?>(null)
    val brief: kotlinx.coroutines.flow.StateFlow<ai.nomi.network.UsageBriefDto?> = mutableBrief

    suspend fun refresh(): Result<ai.nomi.network.UsageBriefDto> = runCatching {
        session.run {
            val res = api.brief()
            mutableBrief.value = res
            res
        }
    }

    suspend fun getBrief(): Result<ai.nomi.network.UsageBriefDto> = runCatching {
        session.run {
            val res = api.brief()
            mutableBrief.value = res
            res
        }
    }

    suspend fun plans(): Result<ai.nomi.network.PlansOverviewDto> = runCatching {
        session.run { api.plans() }
    }

    suspend fun checkoutPlan(planId: String): Result<String> = runCatching {
        session.run { api.checkoutPlan(planId) }
    }

    suspend fun joinPlanWaitlist(planId: String): Result<Boolean> = runCatching {
        session.run { api.joinPlanWaitlist(planId) }
    }
}

class ModelsRepository(
    private val api: ai.nomi.network.ModelsApi,
    private val session: SessionScope,
) {
    suspend fun options(): Result<ai.nomi.network.ModelOptionsDto> = runCatching {
        session.run { api.options() }
    }

    suspend fun setVisibility(changes: List<ai.nomi.network.ModelVisibilityChangeDto>): Result<Unit> = runCatching {
        session.run { api.setVisibility(changes) }
    }

    suspend fun chatModel(sessionId: String): Result<ai.nomi.network.ModelChoiceDto?> = runCatching {
        session.run { api.chatModel(sessionId) }
    }

    suspend fun setChatModel(sessionId: String, key: String): Result<ai.nomi.network.ModelChoiceDto?> = runCatching {
        session.run { api.setChatModel(sessionId, key) }
    }

    suspend fun setDefaultModel(key: String): Result<ai.nomi.network.ModelChoiceDto?> = runCatching {
        session.run { api.setDefaultModel(key) }
    }

    suspend fun userModels(): Result<ai.nomi.network.UserModelsOverviewDto> = runCatching {
        session.run { api.userModels() }
    }

    suspend fun setCodingSelection(kind: String, adminModelId: String?): Result<Unit> = runCatching {
        session.run { api.setCodingSelection(kind, adminModelId) }
    }

    suspend fun providers(): Result<List<ai.nomi.network.LlmProviderDto>> = runCatching {
        session.run { api.providers() }
    }

    suspend fun connections(): Result<List<ai.nomi.network.LlmConnectionDto>> = runCatching {
        session.run { api.connections() }
    }

    suspend fun connectProvider(providerId: String, apiKey: String?, baseUrl: String?): Result<ai.nomi.network.LlmConnectionDto> = runCatching {
        session.run { api.connectProvider(providerId, apiKey, baseUrl) }
    }

    suspend fun disconnectProvider(id: String): Result<Unit> = runCatching {
        session.run { api.disconnectProvider(id) }
    }
}

class ProjectsRepository(
    private val api: ai.nomi.network.ProjectsApi,
    private val session: SessionScope,
) {
    suspend fun list(orgId: String? = null): Result<List<ai.nomi.network.ProjectDto>> = runCatching {
        session.run { api.list(orgId) }
    }

    /** Starts an empty project; its workspace opens on the returned chat. */
    suspend fun create(orgId: String? = null): Result<ai.nomi.network.CreatedProjectDto> = runCatching {
        session.run { api.create(orgId) }
    }

    /** The workspaces and the one projects come from. */
    suspend fun workspaces(): Result<ai.nomi.network.WorkspaceListDto> = runCatching {
        session.run { api.workspaces() }
    }

    /** Lists and starts projects from [orgId]. */
    suspend fun chooseWorkspace(orgId: String): Result<Unit> = runCatching {
        session.run { api.chooseWorkspace(orgId) }
    }
}


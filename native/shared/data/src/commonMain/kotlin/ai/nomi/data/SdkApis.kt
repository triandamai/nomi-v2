package ai.nomi.data

import ai.nomi.network.AttachmentsApi
import ai.nomi.network.BudgetDto
import ai.nomi.network.CategoryTotalDto
import ai.nomi.network.ConnectionsApi
import ai.nomi.network.ConnectionsOverviewDto
import ai.nomi.network.CreateBudgetRequestDto
import ai.nomi.network.CreateReminderRequestDto
import ai.nomi.network.CreateTransactionRequestDto
import ai.nomi.network.CrewMemberDto
import ai.nomi.network.DayTotalDto
import ai.nomi.network.EditMemoryRequestDto
import ai.nomi.network.GoogleOverviewDto
import ai.nomi.network.HealthConnectionDto
import ai.nomi.network.HomeApi
import ai.nomi.network.HomeSummaryDto
import ai.nomi.network.MemoryApi
import ai.nomi.network.MemoryItemDto
import ai.nomi.network.MemoryListResponseDto
import ai.nomi.network.MoneyApi
import ai.nomi.network.MoneySummaryDto
import ai.nomi.network.OutItemDto
import ai.nomi.network.PlanItemDto
import ai.nomi.network.PreferencesDto
import ai.nomi.network.ProfileDayDto
import ai.nomi.network.ProfileDto
import ai.nomi.network.ProfileStatsDto
import ai.nomi.network.ProjectDto
import ai.nomi.network.ProjectsApi
import ai.nomi.network.ReminderActionRequestDto
import ai.nomi.network.ReminderDto
import ai.nomi.network.RemindersApi
import ai.nomi.network.RemindersResponseDto
import ai.nomi.network.ScheduledTaskDto
import ai.nomi.network.TodayItemDto
import ai.nomi.network.TransactionDto
import ai.nomi.network.TransactionItemDto
import ai.nomi.network.UpdatePreferencesDto
import ai.nomi.network.UploadedAttachmentDto
import ai.nomi.network.UsageApi
import ai.nomi.network.UsageBriefDto
import ai.nomi.network.UsagePlanDto
import ai.nomi.sdk.NewReminder
import ai.nomi.sdk.NewTransaction
import ai.nomi.sdk.NewTransactionItem
import ai.nomi.sdk.PreferencesUpdate
import ai.nomi.sdk.Profile
import ai.nomi.sdk.ProfileUpdate
import ai.nomi.sdk.ReminderAction

// The account pages' APIs on the Rust engine, behind the interfaces the repositories already use.

private const val ACTION_DONE = "done"
private const val ACTION_CANCEL = "cancel"
private const val ACTION_SNOOZE = "snooze"

/** The backend's snooze when none is given. */
private const val DEFAULT_SNOOZE_MINUTES = 10L

/** The engine's profile as the screens read it. */
internal fun Profile.toDto(): ProfileDto = ProfileDto(
    displayName, username, email, avatarUrl, joinedAt,
    stats = ProfileStatsDto(
        lifetimeTokens = stats.lifetimeTokens,
        peakDayTokens = stats.peakDayTokens,
        peakDayDate = stats.peakDayDate,
        longestTaskSecs = stats.longestTaskSecs,
        longestTaskName = stats.longestTaskName,
        longestStreakDays = stats.longestStreakDays,
        longestStreakRange = stats.longestStreakRange,
        currentStreakDays = stats.currentStreakDays,
        bestStreakTarget = stats.bestStreakTarget,
    ),
    activity = activity.map { ProfileDayDto(it.date, it.tokens) },
)

class SdkHomeApi(private val engine: NomiEngine) : HomeApi {
    override suspend fun profile(): ProfileDto = translated {
        engine.get().fetchProfile().toDto()
    }

    override suspend fun updateProfile(displayName: String?, username: String?): ProfileDto = translated {
        engine.get().updateProfile(ProfileUpdate(displayName = displayName, username = username)).toDto()
    }

    override suspend fun crew(): List<CrewMemberDto> = translated {
        engine.get().crew().map {
            CrewMemberDto(it.agentType, it.name, it.role, it.isDynamic, it.shape, it.tone, it.motion, it.state, it.status)
        }
    }

    override suspend fun preferences(): PreferencesDto = translated { engine.get().preferences().toDto() }

    override suspend fun updatePreferences(request: UpdatePreferencesDto): PreferencesDto = translated {
        val update = PreferencesUpdate(
            theme = request.theme,
            accentColor = request.accentColor,
            timezone = request.timezone,
            language = request.language,
            homeLayout = request.homeLayout,
            drawerPins = request.drawerPins,
            drawerRecents = request.drawerRecents,
            drawerRecentsLimit = request.drawerRecentsLimit?.toUInt(),
        )
        engine.get().updatePreferences(update).toDto()
    }

    override suspend fun summary(): HomeSummaryDto = translated {
        val home = engine.get().homeSummary()
        HomeSummaryDto(
            since = home.since,
            timezone = home.timezone,
            whileYouWereOut = home.whileYouWereOut.map { OutItemDto(it.kind, it.agent, it.title, it.detail, it.sessionId, it.at) },
            today = home.today.map { TodayItemDto(it.id, it.runAt, it.label, it.agent, it.recurrence) },
            plans = home.plans.map { PlanItemDto(it.kind, it.title, it.agent, it.done, it.total, it.sessionId, it.updatedAt) },
            whileYouWereOutTotal = home.whileYouWereOutTotal.toInt(),
            todayTotal = home.todayTotal.toInt(),
            plansTotal = home.plansTotal.toInt(),
        )
    }

    private fun ai.nomi.sdk.Preferences.toDto() = PreferencesDto(
        theme = theme,
        accentColor = accentColor,
        timezone = timezone,
        language = language,
        homeLayout = homeLayout,
        drawerPins = drawerPins,
        drawerRecents = drawerRecents,
        drawerRecentsLimit = drawerRecentsLimit.toInt(),
    )
}

class SdkMoneyApi(private val engine: NomiEngine) : MoneyApi {
    override suspend fun summary(month: String?): MoneySummaryDto = translated {
        val money = engine.get().moneySummary(month)
        MoneySummaryDto(
            month = money.month,
            startDay = money.startDay.toInt(),
            periodStart = money.periodStart,
            periodEnd = money.periodEnd,
            timezone = money.timezone,
            totalCents = money.totalCents,
            incomeCents = money.incomeCents,
            previousTotalCents = money.previousTotalCents,
            transactionCount = money.transactionCount,
            byCategory = money.byCategory.map { CategoryTotalDto(it.category, it.cents, it.count) },
            byDay = money.byDay.map { DayTotalDto(it.date, it.cents) },
            transactions = money.transactions.map { transaction ->
                TransactionDto(
                    id = transaction.id,
                    occurredAt = transaction.occurredAt,
                    amountCents = transaction.amountCents,
                    category = transaction.category,
                    description = transaction.description,
                    kind = transaction.kind,
                    source = transaction.source,
                    createdAt = transaction.createdAt,
                    items = transaction.items.map {
                        TransactionItemDto(it.name, it.quantity, it.unitAmountCents, it.amountCents, it.category)
                    },
                )
            },
            months = money.months,
            budgets = money.budgets.map { BudgetDto(it.category, it.limitCents, it.spentCents) },
        )
    }

    override suspend fun createTransaction(request: CreateTransactionRequestDto) = translated {
        engine.get().addTransaction(
            NewTransaction(
                kind = request.kind,
                amountCents = request.amountCents,
                category = request.category,
                description = request.description,
                occurredAt = request.occurredAt.ifBlank { null },
                items = request.items.map {
                    NewTransactionItem(it.name, it.quantity, it.unitAmountCents, it.amountCents, it.category)
                },
            ),
        )
    }

    override suspend fun setBudget(request: CreateBudgetRequestDto) = translated {
        engine.get().setBudget(request.category, request.limitCents)
    }
}

class SdkRemindersApi(private val engine: NomiEngine) : RemindersApi {
    override suspend fun list(): RemindersResponseDto = translated {
        val overview = engine.get().reminders()
        RemindersResponseDto(
            timezone = overview.timezone,
            upcoming = overview.upcoming.map { it.toDto() },
            past = overview.past.map { it.toDto() },
            scheduledTasks = overview.scheduledTasks.map {
                ScheduledTaskDto(it.id, it.label, it.runAt, it.recurrence, it.agent, it.sessionId)
            },
        )
    }

    override suspend fun create(request: CreateReminderRequestDto): ReminderDto = translated {
        engine.get().createReminder(NewReminder(request.title, request.dueAt, request.recurrence, request.notes)).toDto()
    }

    override suspend fun action(id: String, request: ReminderActionRequestDto) = translated {
        val action = when (request.action) {
            ACTION_DONE -> ReminderAction.Done
            ACTION_CANCEL -> ReminderAction.Cancel
            ACTION_SNOOZE -> ReminderAction.Snooze((request.minutes ?: DEFAULT_SNOOZE_MINUTES).toUInt())
            else -> throw IllegalArgumentException("unknown reminder action ${request.action}")
        }
        engine.get().actOnReminder(id, action)
    }

    override suspend fun cancelScheduledTask(id: String) = translated { engine.get().cancelScheduledTask(id) }

    private fun ai.nomi.sdk.Reminder.toDto() =
        ReminderDto(id, title, notes, dueAt, recurrence, status, createdBy, createdAt)
}

class SdkMemoryApi(private val engine: NomiEngine) : MemoryApi {
    override suspend fun list(): MemoryListResponseDto = translated {
        MemoryListResponseDto(
            engine.get().memories().map {
                MemoryItemDto(
                    it.id, it.content, it.weight, it.kind, it.createdAt, it.updatedAt, it.uses, it.lastUsedAt,
                    it.needsCheck, it.embedding,
                )
            },
        )
    }

    override suspend fun delete(id: String) = translated { engine.get().deleteMemory(id) }

    override suspend fun edit(id: String, request: EditMemoryRequestDto) =
        translated { engine.get().editMemory(id, request.content, request.kind) }

    override suspend fun confirm(id: String) = translated { engine.get().confirmMemory(id) }
}

class SdkConnectionsApi(private val engine: NomiEngine) : ConnectionsApi {
    override suspend fun overview(): ConnectionsOverviewDto = translated {
        val connections = engine.get().connections()
        ConnectionsOverviewDto(
            google = connections.google.let { GoogleOverviewDto(it.configured, it.email, it.services) },
            hevy = connections.hevy?.let { HealthConnectionDto(it.connected, it.accountName, it.connectedAt) },
        )
    }
}

class SdkUsageApi(private val engine: NomiEngine) : UsageApi {
    override suspend fun brief(): UsageBriefDto = translated {
        val usage = engine.get().usageBrief()
        UsageBriefDto(UsagePlanDto(usage.plan.name, usage.plan.monthlyTokens), usage.month, usage.tokensUsed, usage.canUpgrade)
    }

    override suspend fun plans(): ai.nomi.network.PlansOverviewDto = translated {
        val overview = engine.get().plans()
        ai.nomi.network.PlansOverviewDto(
            plans = overview.plans.map {
                ai.nomi.network.PlanOptionDto(
                    id = it.id,
                    slug = it.slug,
                    name = it.name,
                    description = it.description,
                    monthlyTokens = it.monthlyTokens,
                    priceLabel = it.priceLabel,
                    features = it.features,
                    promoLabel = it.promoLabel,
                    promoPriceLabel = it.promoPriceLabel,
                    isDefault = it.isDefault,
                    isActive = it.isActive,
                    sortOrder = it.sortOrder,
                    priceIdr = it.priceIdr,
                    promoPriceIdr = it.promoPriceIdr,
                )
            },
            currentPlanId = overview.currentPlanId,
            monthlyTokens = overview.monthlyTokens,
            customQuota = overview.customQuota,
            waitlist = overview.waitlist,
            checkoutAvailable = overview.checkoutAvailable,
        )
    }

    override suspend fun checkoutPlan(planId: String): String = translated {
        engine.get().checkoutPlan(planId)
    }

    override suspend fun joinPlanWaitlist(planId: String): Boolean = translated {
        engine.get().joinPlanWaitlist(planId)
    }
}

class SdkModelsApi(private val engine: NomiEngine) : ai.nomi.network.ModelsApi {
    override suspend fun options(): ai.nomi.network.ModelOptionsDto = translated {
        val options = engine.get().modelOptions()
        ai.nomi.network.ModelOptionsDto(
            groups = options.groups.map { group ->
                ai.nomi.network.ModelGroupDto(
                    id = group.id,
                    source = group.source,
                    providerId = group.providerId,
                    hasLogo = group.hasLogo,
                    label = group.label,
                    connectionId = group.connectionId,
                    error = group.error,
                    models = group.models.map { option ->
                        ai.nomi.network.ModelOptionDto(
                            key = option.key,
                            label = option.label,
                            modelId = option.modelId,
                            free = option.free,
                            enabled = option.enabled,
                            locked = option.locked,
                        )
                    },
                )
            },
            current = options.current?.toDto(),
        )
    }

    override suspend fun setVisibility(changes: List<ai.nomi.network.ModelVisibilityChangeDto>) = translated {
        engine.get().setModelVisibility(
            changes.map { ai.nomi.sdk.ModelVisibilityChange(it.key, it.enabled) },
        )
    }

    override suspend fun chatModel(sessionId: String): ai.nomi.network.ModelChoiceDto? = translated {
        engine.get().chatModel(sessionId)?.toDto()
    }

    override suspend fun setChatModel(sessionId: String, key: String): ai.nomi.network.ModelChoiceDto? = translated {
        engine.get().setChatModel(sessionId, key)?.toDto()
    }

    override suspend fun setDefaultModel(key: String): ai.nomi.network.ModelChoiceDto? = translated {
        engine.get().setDefaultModel(key)?.toDto()
    }

    override suspend fun userModels(): ai.nomi.network.UserModelsOverviewDto = translated {
        val overview = engine.get().userModels()
        ai.nomi.network.UserModelsOverviewDto(
            adminModels = overview.adminModels.map {
                ai.nomi.network.UserModelOptionDto(it.id, it.label, it.provider, it.providerLabel, it.modelId)
            },
            codingKind = overview.codingKind,
            codingAdminModelId = overview.codingAdminModelId,
            defaultCodingModelId = overview.defaultCodingModelId,
        )
    }

    override suspend fun setCodingSelection(kind: String, adminModelId: String?) = translated {
        engine.get().setCodingSelection(kind, adminModelId)
    }

    override suspend fun providers(): List<ai.nomi.network.LlmProviderDto> = translated {
        engine.get().llmProviders().map {
            ai.nomi.network.LlmProviderDto(
                id = it.id,
                name = it.name,
                description = it.description,
                recommended = it.recommended,
                authType = it.authType,
                kind = it.kind,
                defaultBaseUrl = it.defaultBaseUrl,
                modelCount = it.modelCount.toInt(),
            )
        }
    }

    override suspend fun connections(): List<ai.nomi.network.LlmConnectionDto> = translated {
        engine.get().llmConnections().map { it.toDto() }
    }

    override suspend fun connectProvider(providerId: String, apiKey: String?, baseUrl: String?): ai.nomi.network.LlmConnectionDto = translated {
        engine.get().connectLlmProvider(providerId, apiKey, baseUrl).toDto()
    }

    override suspend fun disconnectProvider(id: String) = translated {
        engine.get().disconnectLlmProvider(id)
    }

    private fun ai.nomi.sdk.ModelChoice.toDto() = ai.nomi.network.ModelChoiceDto(
        key = key,
        label = label,
        modelId = modelId,
        providerId = providerId,
        providerLabel = providerLabel,
        hasLogo = hasLogo,
        chatOnly = chatOnly,
    )

    private fun ai.nomi.sdk.LlmConnection.toDto() = ai.nomi.network.LlmConnectionDto(
        id = id,
        providerId = providerId,
        label = label,
        authType = authType,
        kind = kind,
        baseUrl = baseUrl,
        apiKeyMasked = apiKeyMasked,
    )
}

class SdkProjectsApi(private val engine: NomiEngine) : ProjectsApi {
    override suspend fun list(orgId: String?): List<ProjectDto> = translated {
        engine.get().projects(orgId).map {
            ProjectDto(
                it.id, it.sessionId, it.name, it.description, it.status, it.createdAt, it.updatedAt, it.createdBy, it.openIssues,
                stack = it.stack,
                backend = it.backend,
                chatsCount = it.chatsCount,
                deploysCount = it.deploysCount,
                filesCount = it.filesCount,
                deployUrl = it.deployUrl,
            )
        }
    }

    override suspend fun create(orgId: String?): ai.nomi.network.CreatedProjectDto = translated {
        engine.get().createProject(orgId).let { ai.nomi.network.CreatedProjectDto(it.projectId, it.sessionId) }
    }

    override suspend fun workspaces(): ai.nomi.network.WorkspaceListDto = translated {
        engine.get().workspaces().let { list ->
            ai.nomi.network.WorkspaceListDto(
                list.workspaces.map { ai.nomi.network.WorkspaceDto(it.id, it.name, it.role, it.members, it.projects) },
                list.projectWorkspaceId,
            )
        }
    }

    override suspend fun chooseWorkspace(orgId: String) = translated { engine.get().chooseProjectWorkspace(orgId) }
}

class SdkAttachmentsApi(private val engine: NomiEngine) : AttachmentsApi {
    override suspend fun upload(name: String, mime: String, bytes: ByteArray, kind: String?): UploadedAttachmentDto =
        translated { engine.get().uploadAttachment(name, mime, bytes, kind) }
            .let { UploadedAttachmentDto(it.id, it.name, it.kind, it.mime, it.size.toLong(), it.reference) }

    override suspend fun discard(id: String) = translated { engine.get().discardAttachment(id) }

    override suspend fun preview(id: String): ByteArray = translated { engine.get().attachmentPreview(id) }

    override suspend fun content(id: String): ByteArray = translated { engine.get().attachmentContent(id) }
}

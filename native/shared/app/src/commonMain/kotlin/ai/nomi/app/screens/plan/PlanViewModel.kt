package ai.nomi.app.screens.plan

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.PlanOptionDto
import ai.nomi.data.PlansOverviewDto
import ai.nomi.data.UsageBriefDto
import ai.nomi.data.toBriefDto
import ai.nomi.data.toOverviewDto
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.PlanSnapshot
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import ai.nomi.driver.PlanActionKind as DriverPlanActionKind
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

enum class PlanActionKind {
    Current,
    Upgrade,
    PaymentsClosed,
    JoinWaitlist,
    OnWaitlist,
    None,
}

private fun DriverPlanActionKind.toUi(): PlanActionKind = when (this) {
    DriverPlanActionKind.Current -> PlanActionKind.Current
    DriverPlanActionKind.Upgrade -> PlanActionKind.Upgrade
    DriverPlanActionKind.PaymentsClosed -> PlanActionKind.PaymentsClosed
    DriverPlanActionKind.JoinWaitlist -> PlanActionKind.JoinWaitlist
    DriverPlanActionKind.OnWaitlist -> PlanActionKind.OnWaitlist
    DriverPlanActionKind.None -> PlanActionKind.None
}

fun resolvePlanAction(
    plan: PlanOptionDto,
    currentPlanId: String,
    currentMonthlyTokens: Long,
    checkoutAvailable: Boolean,
    waitlist: List<String>,
): PlanActionKind {
    if (plan.id == currentPlanId) return PlanActionKind.Current
    if (plan.priceIdr != null) {
        if (plan.monthlyTokens <= currentMonthlyTokens && !plan.isDefault) return PlanActionKind.None
        return if (checkoutAvailable) PlanActionKind.Upgrade else PlanActionKind.PaymentsClosed
    }
    if (!plan.isDefault) {
        return if (plan.id in waitlist) PlanActionKind.OnWaitlist else PlanActionKind.JoinWaitlist
    }
    return PlanActionKind.None
}

data class PlanUiState(
    val loading: Boolean = true,
    val error: String? = null,
    val busyPlanId: String? = null,
    val brief: UsageBriefDto? = null,
    val overview: PlansOverviewDto? = null,
    val actions: Map<String, PlanActionKind> = emptyMap(),
)

class PlanViewModel(
    private val driver: ChatCoreDriver,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val mutableState = MutableStateFlow(PlanUiState())
    val state: StateFlow<PlanUiState> = mutableState.asStateFlow()

    init {
        observePlan()
        refresh()
    }

    private fun observePlan() {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Plan,
                    extract = { (it as? SnapshotData.Plan)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.UserLoggedOut,
                            is DomainEvent.AccountChanged,
                            is DomainEvent.WorkspaceChanged,
                            -> true
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == "usage" || payload.scope == "all"
                            is DomainEvent.DomainCollectionUpdated ->
                                payload.collection == "plan" || payload.collection == "usage"
                            else -> false
                        }
                    },
                ).collect { snap ->
                    applySnapshot(snap, finishedLoading = false)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun refresh() {
        mutableState.update { it.copy(loading = it.overview == null, error = null) }
        viewModelScope.launch {
            Executor.run(
                context = "plan: refresh",
                onError = { error, _ ->
                    mutableState.update { it.copy(loading = false, error = error.message) }
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(CoreCommand.Refresh(SyncScope.Usage))
                val snap = (driver.getSnapshot(SnapshotQuery.Plan).data as? SnapshotData.Plan)?.value
                if (snap != null) {
                    applySnapshot(snap, finishedLoading = true)
                    if (mutableState.value.overview == null) {
                        mutableState.update { it.copy(error = "Couldn't load plans. Try again.") }
                    }
                } else {
                    mutableState.update { it.copy(loading = false, error = "Couldn't load plans. Try again.") }
                }
            }
        }
    }

    fun upgrade(planId: String, onCheckoutUrl: (String) -> Unit) {
        mutableState.update { it.copy(busyPlanId = planId, error = null) }
        viewModelScope.launch {
            Executor.run(
                context = "plan: upgrade",
                onError = { error, _ ->
                    mutableState.update { it.copy(busyPlanId = null, error = error.message) }
                    errorCenter?.report(error)
                },
            ) {
                val outcome = driver.execute(CoreCommand.StartPlanCheckout(planId))
                val url = (outcome.result as? CommandResultData.CheckoutUrl)?.url.orEmpty()
                mutableState.update { it.copy(busyPlanId = null) }
                if (url.isNotBlank()) onCheckoutUrl(url)
            }
        }
    }

    fun joinWaitlist(planId: String) {
        mutableState.update { it.copy(busyPlanId = planId, error = null) }
        viewModelScope.launch {
            Executor.run(
                context = "plan: join waitlist",
                onError = { error, _ ->
                    mutableState.update { it.copy(busyPlanId = null, error = error.message) }
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(CoreCommand.JoinPlanWaitlist(planId))
                val snap = (driver.getSnapshot(SnapshotQuery.Plan).data as? SnapshotData.Plan)?.value
                if (snap != null) {
                    applySnapshot(snap, finishedLoading = true)
                }
                mutableState.update { current ->
                    val nextOverview = current.overview?.let { ov ->
                        if (planId in ov.waitlist) ov else ov.copy(waitlist = ov.waitlist + planId)
                    }
                    val nextActions = if (current.actions[planId] == PlanActionKind.JoinWaitlist) {
                        current.actions + (planId to PlanActionKind.OnWaitlist)
                    } else {
                        current.actions
                    }
                    current.copy(busyPlanId = null, overview = nextOverview, actions = nextActions)
                }
            }
        }
    }

    private fun applySnapshot(snap: PlanSnapshot, finishedLoading: Boolean) {
        val brief = snap.toBriefDto()
        val overview = snap.toOverviewDto()
        val actions = snap.options.associate { opt ->
            val mapped = opt.action.toUi()
            // Engine reads brief.plan.id which UsagePlan omits; preserve Current from overview.currentPlanId when absent.
            val effective = if (
                snap.currentPlanId == null &&
                overview != null &&
                opt.id == overview.currentPlanId
            ) {
                PlanActionKind.Current
            } else {
                mapped
            }
            opt.id to effective
        }
        mutableState.update { current ->
            val nextOverview = overview ?: current.overview
            val nextBrief = brief ?: current.brief
            val nextActions = if (snap.options.isNotEmpty()) actions else current.actions
            val resolvedLoading = if (overview != null || finishedLoading) false else current.loading
            current.copy(
                loading = resolvedLoading,
                brief = nextBrief,
                overview = nextOverview,
                actions = nextActions,
                error = if (overview != null) null else current.error,
            )
        }
    }
}

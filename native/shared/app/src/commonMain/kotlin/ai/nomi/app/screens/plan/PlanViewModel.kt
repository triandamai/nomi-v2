package ai.nomi.app.screens.plan

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppErrorHandler
import ai.nomi.data.UsageRepository
import ai.nomi.network.PlanOptionDto
import ai.nomi.network.PlansOverviewDto
import ai.nomi.network.UsageBriefDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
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
)

class PlanViewModel(
    private val usage: UsageRepository,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val mutableState = MutableStateFlow(PlanUiState())
    val state: StateFlow<PlanUiState> = mutableState.asStateFlow()

    init {
        refresh()
    }

    fun refresh() {
        mutableState.update { it.copy(loading = it.overview == null, error = null) }
        viewModelScope.launch {
            val brief = usage.refresh().getOrNull()
            val overviewResult = usage.plans()
            val overview = overviewResult.getOrNull()
            if (overview == null) {
                overviewResult.exceptionOrNull()?.let { throwable ->
                    AppErrorHandler.handle(throwable, context = "plan: refresh") { error, _ ->
                        mutableState.update { it.copy(loading = false, brief = brief ?: it.brief, error = error.message) }
                        errorCenter?.report(error)
                    }
                } ?: mutableState.update {
                    it.copy(loading = false, brief = brief ?: it.brief, error = "Couldn't load plans. Try again.")
                }
                return@launch
            }
            mutableState.update {
                it.copy(
                    loading = false,
                    error = null,
                    brief = brief ?: it.brief,
                    overview = overview,
                )
            }
        }
    }

    fun upgrade(planId: String, onCheckoutUrl: (String) -> Unit) {
        mutableState.update { it.copy(busyPlanId = planId, error = null) }
        viewModelScope.launch {
            usage.checkoutPlan(planId)
                .onSuccess { url ->
                    mutableState.update { it.copy(busyPlanId = null) }
                    if (url.isNotBlank()) onCheckoutUrl(url)
                }
                .onFailure { throwable ->
                    AppErrorHandler.handle(throwable, context = "plan: upgrade") { error, _ ->
                        mutableState.update { it.copy(busyPlanId = null, error = error.message) }
                        errorCenter?.report(error)
                    }
                }
        }
    }

    fun joinWaitlist(planId: String) {
        mutableState.update { it.copy(busyPlanId = planId, error = null) }
        viewModelScope.launch {
            usage.joinPlanWaitlist(planId)
                .onSuccess {
                    mutableState.update { current ->
                        val nextOverview = current.overview?.let { ov ->
                            if (planId in ov.waitlist) ov else ov.copy(waitlist = ov.waitlist + planId)
                        }
                        current.copy(busyPlanId = null, overview = nextOverview)
                    }
                }
                .onFailure { throwable ->
                    AppErrorHandler.handle(throwable, context = "plan: join waitlist") { error, _ ->
                        mutableState.update { it.copy(busyPlanId = null, error = error.message) }
                        errorCenter?.report(error)
                    }
                }
        }
    }
}

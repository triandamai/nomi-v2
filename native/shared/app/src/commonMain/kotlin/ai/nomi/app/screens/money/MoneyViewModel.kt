package ai.nomi.app.screens.money

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.MoneySummaryDto
import ai.nomi.data.toSummaryDto
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import ai.nomi.driver.shiftYearMonth
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

private const val MONTH_SHIFT_BACKWARD = -1
private const val MONTH_SHIFT_FORWARD = 1
private const val EMPTY_STRING = ""
private const val CURRENT_MONTH_KEY = "current"
private const val DEFAULT_CURRENCY = "USD"
private const val COLLECTION_MONEY = "money"
private const val SCOPE_ALL = "all"

data class MoneyUiState(
    val loading: Boolean = true,
    val currentMonth: String = EMPTY_STRING,
    val summary: MoneySummaryDto? = null,
    val error: String? = null,
    val addTransactionOpen: Boolean = false,
    val setBudgetOpen: Boolean = false,
    val saving: Boolean = false,
)

class MoneyViewModel(
    private val driver: ChatCoreDriver,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {

    private val _uiState = MutableStateFlow(MoneyUiState())
    val uiState: StateFlow<MoneyUiState> = _uiState.asStateFlow()

    private var queryMonth: String = CURRENT_MONTH_KEY
    private var observeJob: Job? = null

    init {
        loadMonth(null)
    }

    fun loadMonth(month: String?) {
        val cleanMonth = month?.takeIf { it.isNotBlank() }
        val targetKey = cleanMonth ?: CURRENT_MONTH_KEY
        queryMonth = targetKey
        _uiState.update { it.copy(loading = true, error = null) }
        observeMonth(targetKey)
        viewModelScope.launch {
            val outcome = Executor.run(
                context = "money: load",
                onError = { error, _ ->
                    if (queryMonth == targetKey) {
                        _uiState.update { it.copy(loading = false, error = error.message) }
                    }
                    errorCenter?.report(error) { loadMonth(cleanMonth) }
                },
            ) {
                driver.execute(CoreCommand.Refresh(SyncScope.Money, sessionId = cleanMonth))
            }
            if (outcome != null && queryMonth == targetKey) {
                _uiState.update { it.copy(loading = false) }
            }
        }
    }

    private fun observeMonth(targetKey: String) {
        observeJob?.cancel()
        observeJob = viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Money(targetKey),
                    extract = { (it as? SnapshotData.Money)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.DomainCollectionUpdated -> payload.collection == COLLECTION_MONEY
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == SCOPE_ALL || (
                                    payload.scope == COLLECTION_MONEY && (payload.sessionId == null || payload.sessionId == targetKey)
                                    )
                            is DomainEvent.AccountChanged,
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.WorkspaceChanged,
                            -> true
                            else -> false
                        }
                    },
                ).collect { snapshot ->
                    if (queryMonth != targetKey) return@collect
                    val summary = snapshot.toSummaryDto()
                    if (summary != null) {
                        _uiState.update {
                            it.copy(
                                loading = false,
                                currentMonth = summary.month,
                                summary = summary,
                                error = null,
                            )
                        }
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "money: observe") { error, _ ->
                    if (queryMonth == targetKey) {
                        _uiState.update { it.copy(loading = false, error = error.message) }
                    }
                }
            }
        }
    }

    fun shiftMonth(delta: Int) {
        val next = shiftYearMonth(_uiState.value.currentMonth, delta) ?: return
        loadMonth(next)
    }

    fun onPreviousMonth() = shiftMonth(MONTH_SHIFT_BACKWARD)
    fun onNextMonth() = shiftMonth(MONTH_SHIFT_FORWARD)

    fun openAddTransaction() {
        _uiState.update { it.copy(addTransactionOpen = true) }
    }

    fun closeAddTransaction() {
        _uiState.update { it.copy(addTransactionOpen = false) }
    }

    fun openSetBudget() {
        _uiState.update { it.copy(setBudgetOpen = true) }
    }

    fun closeSetBudget() {
        _uiState.update { it.copy(setBudgetOpen = false) }
    }

    fun createTransaction(
        description: String,
        amountText: String,
        category: String,
        kind: String,
        occurredAt: String,
    ) {
        val rawAmount = amountText.trim()
        if (rawAmount.isEmpty()) return
        val activeMonthKey = queryMonth
        viewModelScope.launch {
            _uiState.update { it.copy(saving = true) }
            val outcome = Executor.run(
                context = "money: create transaction",
                onError = { error, _ ->
                    _uiState.update { it.copy(saving = false, error = error.message) }
                    errorCenter?.report(error) { createTransaction(description, amountText, category, kind, occurredAt) }
                },
            ) {
                driver.execute(
                    CoreCommand.CreateTransaction(
                        kind = kind,
                        amountText = rawAmount,
                        currency = DEFAULT_CURRENCY,
                        category = category.trim().ifEmpty { null },
                        merchant = description.trim().ifEmpty { null },
                        note = null,
                        occurredAt = occurredAt.trim().ifEmpty { null },
                    ),
                )
            }
            if (outcome != null) {
                _uiState.update { it.copy(saving = false, addTransactionOpen = false) }
                if (activeMonthKey != CURRENT_MONTH_KEY) {
                    Executor.run(context = "money: refresh month", onError = { _, _ -> }) {
                        driver.execute(CoreCommand.Refresh(SyncScope.Money, sessionId = activeMonthKey))
                    }
                }
            }
        }
    }

    fun setBudget(category: String, limitText: String) {
        val rawLimit = limitText.trim()
        if (rawLimit.isEmpty()) return
        val activeMonthKey = queryMonth
        viewModelScope.launch {
            _uiState.update { it.copy(saving = true) }
            val outcome = Executor.run(
                context = "money: set budget",
                onError = { error, _ ->
                    _uiState.update { it.copy(saving = false, error = error.message) }
                    errorCenter?.report(error) { setBudget(category, limitText) }
                },
            ) {
                driver.execute(
                    CoreCommand.UpsertBudget(
                        category = category.trim(),
                        limitText = rawLimit,
                        month = activeMonthKey,
                    ),
                )
            }
            if (outcome != null) {
                _uiState.update { it.copy(saving = false, setBudgetOpen = false) }
            }
        }
    }
}

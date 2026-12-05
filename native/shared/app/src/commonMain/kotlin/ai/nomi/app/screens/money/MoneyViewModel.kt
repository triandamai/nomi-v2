package ai.nomi.app.screens.money

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppErrorHandler
import ai.nomi.data.MoneyRepository
import ai.nomi.data.parseAmountCents
import ai.nomi.data.shiftYearMonth
import ai.nomi.network.CreateBudgetRequestDto
import ai.nomi.network.CreateTransactionRequestDto
import ai.nomi.network.MoneySummaryDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

private const val MONTH_SHIFT_BACKWARD = -1
private const val MONTH_SHIFT_FORWARD = 1
private const val EMPTY_STRING = ""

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
    private val repository: MoneyRepository,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {

    private val _uiState = MutableStateFlow(MoneyUiState())
    val uiState: StateFlow<MoneyUiState> = _uiState.asStateFlow()

    init {
        loadMonth(null)
    }

    fun loadMonth(month: String?) {
        viewModelScope.launch {
            _uiState.value = _uiState.value.copy(loading = true, error = null)
            repository.getSummary(month).onSuccess { summary ->
                _uiState.value = _uiState.value.copy(
                    loading = false,
                    currentMonth = summary.month,
                    summary = summary,
                    error = null,
                )
            }.onFailure { throwable ->
                AppErrorHandler.handle(throwable, context = "money: load") { error, _ ->
                    _uiState.value = _uiState.value.copy(loading = false, error = error.message)
                    errorCenter?.report(error) { loadMonth(month) }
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
        _uiState.value = _uiState.value.copy(addTransactionOpen = true)
    }

    fun closeAddTransaction() {
        _uiState.value = _uiState.value.copy(addTransactionOpen = false)
    }

    fun openSetBudget() {
        _uiState.value = _uiState.value.copy(setBudgetOpen = true)
    }

    fun closeSetBudget() {
        _uiState.value = _uiState.value.copy(setBudgetOpen = false)
    }

    fun createTransaction(
        description: String,
        amountText: String,
        category: String,
        kind: String,
        occurredAt: String,
    ) {
        val amountCents = parseAmountCents(amountText) ?: return
        viewModelScope.launch {
            _uiState.value = _uiState.value.copy(saving = true)
            val req = CreateTransactionRequestDto(
                occurredAt = occurredAt,
                amountCents = amountCents,
                category = category.trim(),
                description = description.trim(),
                kind = kind,
            )
            repository.createTransaction(req).onSuccess {
                _uiState.value = _uiState.value.copy(saving = false, addTransactionOpen = false)
                loadMonth(_uiState.value.currentMonth)
            }.onFailure { throwable ->
                AppErrorHandler.handle(throwable, context = "money: create transaction") { error, _ ->
                    _uiState.value = _uiState.value.copy(saving = false, error = error.message)
                    errorCenter?.report(error) { createTransaction(description, amountText, category, kind, occurredAt) }
                }
            }
        }
    }

    fun setBudget(category: String, limitText: String) {
        val limitCents = parseAmountCents(limitText) ?: return
        viewModelScope.launch {
            _uiState.value = _uiState.value.copy(saving = true)
            val req = CreateBudgetRequestDto(
                category = category.trim(),
                limitCents = limitCents,
            )
            repository.setBudget(req).onSuccess {
                _uiState.value = _uiState.value.copy(saving = false, setBudgetOpen = false)
                loadMonth(_uiState.value.currentMonth)
            }.onFailure { throwable ->
                AppErrorHandler.handle(throwable, context = "money: set budget") { error, _ ->
                    _uiState.value = _uiState.value.copy(saving = false, error = error.message)
                    errorCenter?.report(error) { setBudget(category, limitText) }
                }
            }
        }
    }
}

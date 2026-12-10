package ai.nomi.app.screens.reminders

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppErrorHandler
import ai.nomi.data.RemindersRepository
import ai.nomi.network.CreateReminderRequestDto
import ai.nomi.network.RemindersResponseDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

private const val SNOOZE_10_MIN = 10L
private const val SNOOZE_60_MIN = 60L
private const val SNOOZE_DAY_MIN = 1440L

data class RemindersUiState(
    val loading: Boolean = true,
    val reminders: RemindersResponseDto? = null,
    val error: String? = null,
    val createSheetOpen: Boolean = false,
    val saving: Boolean = false,
)

class RemindersViewModel(
    private val repository: RemindersRepository,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {

    private val _uiState = MutableStateFlow(RemindersUiState())
    val uiState: StateFlow<RemindersUiState> = _uiState.asStateFlow()

    init {
        loadReminders()
    }

    fun loadReminders() {
        viewModelScope.launch {
            _uiState.value = _uiState.value.copy(loading = true, error = null)
            repository.getReminders().onSuccess { response ->
                _uiState.value = _uiState.value.copy(
                    loading = false,
                    reminders = response,
                    error = null,
                )
            }.onFailure { throwable ->
                AppErrorHandler.handle(throwable, context = "reminders: load") { error, _ ->
                    _uiState.value = _uiState.value.copy(loading = false, error = error.message)
                    errorCenter?.report(error, onRetry = ::loadReminders)
                }
            }
        }
    }

    fun openCreateSheet() {
        _uiState.value = _uiState.value.copy(createSheetOpen = true)
    }

    fun closeCreateSheet() {
        _uiState.value = _uiState.value.copy(createSheetOpen = false)
    }

    fun createReminder(
        title: String,
        dueAt: String,
        recurrence: String?,
        notes: String?,
    ) {
        viewModelScope.launch {
            _uiState.value = _uiState.value.copy(saving = true)
            val req = CreateReminderRequestDto(
                title = title.trim(),
                dueAt = dueAt,
                recurrence = recurrence?.takeIf { it.isNotBlank() },
                notes = notes?.takeIf { it.isNotBlank() },
            )
            repository.createReminder(req).onSuccess {
                _uiState.value = _uiState.value.copy(saving = false, createSheetOpen = false)
                loadReminders()
            }.onFailure { throwable ->
                AppErrorHandler.handle(throwable, context = "reminders: create") { error, _ ->
                    _uiState.value = _uiState.value.copy(saving = false, error = error.message)
                    errorCenter?.report(error) { createReminder(title, dueAt, recurrence, notes) }
                }
            }
        }
    }

    fun markDone(id: String) {
        viewModelScope.launch {
            repository.markDone(id).onSuccess {
                loadReminders()
            }.onFailure { throwable ->
                AppErrorHandler.handle(throwable, context = "reminders: mark done") { error, _ ->
                    _uiState.value = _uiState.value.copy(error = error.message)
                    errorCenter?.report(error) { markDone(id) }
                }
            }
        }
    }

    fun cancelReminder(id: String) {
        viewModelScope.launch {
            repository.cancelReminder(id).onSuccess {
                loadReminders()
            }.onFailure { throwable ->
                AppErrorHandler.handle(throwable, context = "reminders: cancel") { error, _ ->
                    _uiState.value = _uiState.value.copy(error = error.message)
                    errorCenter?.report(error) { cancelReminder(id) }
                }
            }
        }
    }

    fun snooze(id: String, minutes: Long) {
        viewModelScope.launch {
            repository.snooze(id, minutes).onSuccess {
                loadReminders()
            }.onFailure { throwable ->
                AppErrorHandler.handle(throwable, context = "reminders: snooze") { error, _ ->
                    _uiState.value = _uiState.value.copy(error = error.message)
                    errorCenter?.report(error) { snooze(id, minutes) }
                }
            }
        }
    }

    fun snooze10m(id: String) = snooze(id, SNOOZE_10_MIN)
    fun snooze1h(id: String) = snooze(id, SNOOZE_60_MIN)
    fun snoozeTomorrow(id: String) = snooze(id, SNOOZE_DAY_MIN)

    fun cancelScheduledTask(id: String) {
        viewModelScope.launch {
            repository.cancelScheduledTask(id).onSuccess {
                loadReminders()
            }.onFailure { throwable ->
                AppErrorHandler.handle(throwable, context = "reminders: cancel scheduled task") { error, _ ->
                    _uiState.value = _uiState.value.copy(error = error.message)
                    errorCenter?.report(error) { cancelScheduledTask(id) }
                }
            }
        }
    }
}

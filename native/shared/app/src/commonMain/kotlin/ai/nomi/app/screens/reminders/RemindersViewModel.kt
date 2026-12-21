package ai.nomi.app.screens.reminders

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.RemindersResponseDto
import ai.nomi.data.toOverviewDto
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

private const val SNOOZE_10_MIN = 10L
private const val SNOOZE_60_MIN = 60L
private const val SNOOZE_DAY_MIN = 1440L
private const val COLLECTION_REMINDERS = "reminders"
private const val SCOPE_ALL = "all"

data class RemindersUiState(
    val loading: Boolean = true,
    val reminders: RemindersResponseDto? = null,
    val error: String? = null,
    val createSheetOpen: Boolean = false,
    val saving: Boolean = false,
)

class RemindersViewModel(
    private val driver: ChatCoreDriver,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {

    private val _uiState = MutableStateFlow(RemindersUiState())
    val uiState: StateFlow<RemindersUiState> = _uiState.asStateFlow()

    private var hasSyncedOnce = false

    init {
        observeReminders()
        loadReminders()
    }

    private fun observeReminders() {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Reminders,
                    extract = { (it as? SnapshotData.Reminders)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.DomainCollectionUpdated -> payload.collection == COLLECTION_REMINDERS
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == SCOPE_ALL || payload.scope == COLLECTION_REMINDERS
                            is DomainEvent.AccountChanged,
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.WorkspaceChanged,
                            -> true
                            else -> false
                        }
                    },
                ).collect { snapshot ->
                    val overview = snapshot.toOverviewDto()
                    if (overview != null || snapshot.lastUpdatedMs != null || hasSyncedOnce) {
                        _uiState.update { current ->
                            current.copy(
                                loading = false,
                                reminders = overview ?: current.reminders,
                                error = if (overview != null) null else current.error,
                            )
                        }
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "reminders: observe") { error, _ ->
                    _uiState.update { it.copy(loading = false, error = error.message) }
                }
            }
        }
    }

    fun loadReminders() {
        viewModelScope.launch {
            _uiState.update { it.copy(loading = it.reminders == null, error = null) }
            val outcome = Executor.run(
                context = "reminders: load",
                onError = { error, _ ->
                    hasSyncedOnce = true
                    _uiState.update { it.copy(loading = false, error = error.message) }
                    errorCenter?.report(error, onRetry = ::loadReminders)
                },
            ) {
                driver.execute(CoreCommand.Refresh(SyncScope.Reminders))
            }
            if (outcome != null) {
                hasSyncedOnce = true
                _uiState.update { it.copy(loading = false) }
            }
        }
    }

    fun openCreateSheet() {
        _uiState.update { it.copy(createSheetOpen = true) }
    }

    fun closeCreateSheet() {
        _uiState.update { it.copy(createSheetOpen = false) }
    }

    fun createReminder(
        title: String,
        dueAt: String,
        recurrence: String?,
        notes: String?,
    ) {
        viewModelScope.launch {
            _uiState.update { it.copy(saving = true) }
            val outcome = Executor.run(
                context = "reminders: create",
                onError = { error, _ ->
                    _uiState.update { it.copy(saving = false, error = error.message) }
                    errorCenter?.report(error) { createReminder(title, dueAt, recurrence, notes) }
                },
            ) {
                driver.execute(
                    CoreCommand.CreateReminder(
                        title = title.trim(),
                        dueAt = dueAt,
                        recurrence = recurrence?.takeIf { it.isNotBlank() },
                        note = notes?.takeIf { it.isNotBlank() },
                    ),
                )
            }
            if (outcome != null) {
                _uiState.update { it.copy(saving = false, createSheetOpen = false) }
            }
        }
    }

    fun markDone(id: String) {
        viewModelScope.launch {
            Executor.run(
                context = "reminders: mark done",
                onError = { error, _ ->
                    _uiState.update { it.copy(error = error.message) }
                    errorCenter?.report(error) { markDone(id) }
                },
            ) {
                driver.execute(CoreCommand.CompleteReminder(reminderId = id))
            }
        }
    }

    fun cancelReminder(id: String) {
        viewModelScope.launch {
            Executor.run(
                context = "reminders: cancel",
                onError = { error, _ ->
                    _uiState.update { it.copy(error = error.message) }
                    errorCenter?.report(error) { cancelReminder(id) }
                },
            ) {
                driver.execute(CoreCommand.CancelReminder(reminderId = id))
            }
        }
    }

    fun snooze(id: String, minutes: Long) {
        viewModelScope.launch {
            Executor.run(
                context = "reminders: snooze",
                onError = { error, _ ->
                    _uiState.update { it.copy(error = error.message) }
                    errorCenter?.report(error) { snooze(id, minutes) }
                },
            ) {
                driver.execute(CoreCommand.SnoozeReminder(reminderId = id, until = minutes.toString()))
            }
        }
    }

    fun snooze10m(id: String) = snooze(id, SNOOZE_10_MIN)
    fun snooze1h(id: String) = snooze(id, SNOOZE_60_MIN)
    fun snoozeTomorrow(id: String) = snooze(id, SNOOZE_DAY_MIN)

    fun cancelScheduledTask(id: String) {
        viewModelScope.launch {
            Executor.run(
                context = "reminders: cancel scheduled task",
                onError = { error, _ ->
                    _uiState.update { it.copy(error = error.message) }
                    errorCenter?.report(error) { cancelScheduledTask(id) }
                },
            ) {
                driver.execute(CoreCommand.CancelScheduledTask(taskId = id))
            }
        }
    }
}

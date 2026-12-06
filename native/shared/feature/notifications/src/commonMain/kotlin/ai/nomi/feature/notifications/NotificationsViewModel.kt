package ai.nomi.feature.notifications

import ai.nomi.core.STATE_STOP_TIMEOUT_MS
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppErrorHandler
import ai.nomi.data.NotificationItem
import ai.nomi.data.NotificationRepository
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

/** The inbox from Room. Null until Room's first read. */
class NotificationsViewModel(
    private val notifications: NotificationRepository,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    val items: StateFlow<List<NotificationItem>?> =
        notifications.observeAll().stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), null)

    init {
        launchAttempt("refresh", reportToCenter = false) { notifications.refresh() }
    }

    fun markRead(id: String) {
        launchAttempt("mark read", onRetry = { markRead(id) }) { notifications.markRead(id) }
    }

    fun markAllRead() {
        launchAttempt("mark all read", onRetry = ::markAllRead) { notifications.markAllRead() }
    }

    private fun launchAttempt(
        what: String,
        reportToCenter: Boolean = true,
        onRetry: (() -> Unit)? = null,
        block: suspend () -> Unit,
    ) {
        viewModelScope.launch {
            AppErrorHandler.run(
                context = "notifications: $what",
                onError = { error, raw ->
                    log("notifications: $what failed: $raw")
                    if (reportToCenter) errorCenter?.report(error, onRetry)
                },
            ) {
                block()
            }
        }
    }
}

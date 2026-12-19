package ai.nomi.feature.notifications

import ai.nomi.core.STATE_STOP_TIMEOUT_MS
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.NotificationItem
import ai.nomi.data.toItems
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventEnvelope
import ai.nomi.driver.NotificationCountsSnapshot
import ai.nomi.driver.NotificationFilter as DriverNotificationFilter
import ai.nomi.driver.NotificationsSnapshot
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

/** The inbox, observed from [ChatCoreDriver]. Null until the first snapshot read. */
class NotificationsViewModel(
    private val driver: ChatCoreDriver,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val snapshot: StateFlow<NotificationsSnapshot?> =
        driver.observeSnapshot(
            query = SnapshotQuery.Notifications(filter = DriverNotificationFilter.All),
            extract = { (it as? SnapshotData.Notifications)?.value },
            shouldRefresh = ::shouldRefreshNotifications,
        )
            .catch { e ->
                if (e is CancellationException) throw e
                log("notifications: observe failed: ${e.message}")
            }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), null)

    val items: StateFlow<List<NotificationItem>?> =
        snapshot
            .map { it?.toItems() }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), null)

    val counts: StateFlow<NotificationCountsSnapshot> =
        snapshot
            .map { it?.counts ?: NotificationCountsSnapshot() }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), NotificationCountsSnapshot())

    init {
        refresh()
    }

    fun refresh() {
        launchAttempt("refresh", reportToCenter = false) {
            driver.execute(CoreCommand.Refresh(SyncScope.Notifications))
        }
    }

    fun markRead(id: String) {
        launchAttempt("mark read", onRetry = { markRead(id) }) {
            driver.execute(CoreCommand.MarkNotificationRead(id))
        }
    }

    fun markAllRead() {
        launchAttempt("mark all read", onRetry = ::markAllRead) {
            driver.execute(CoreCommand.MarkAllNotificationsRead)
        }
    }

    fun loadMore() {
        launchAttempt("load more", onRetry = ::loadMore) {
            driver.execute(CoreCommand.LoadMoreNotifications)
        }
    }

    private fun shouldRefreshNotifications(env: DomainEventEnvelope): Boolean =
        when (val payload = env.payload) {
            is DomainEvent.NotificationCreated,
            is DomainEvent.NotificationsUpdated,
            is DomainEvent.AccountChanged,
            is DomainEvent.WorkspaceChanged,
            is DomainEvent.UserAuthenticated,
            is DomainEvent.UserLoggedOut,
            -> true
            is DomainEvent.SynchronizationCompleted ->
                payload.scope == "all" || payload.scope == "notifications"
            else -> false
        }

    private fun launchAttempt(
        what: String,
        reportToCenter: Boolean = true,
        onRetry: (() -> Unit)? = null,
        block: suspend () -> Unit,
    ) {
        viewModelScope.launch {
            Executor.run(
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

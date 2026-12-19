package ai.nomi.feature.chats

import ai.nomi.core.STATE_STOP_TIMEOUT_MS
import ai.nomi.data.AgentActivity
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.Session
import ai.nomi.data.toActiveActivities
import ai.nomi.data.toSessions
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.ChatsSnapshot
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventEnvelope
import ai.nomi.driver.SessionQueryFilter
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

/** The chat list, observed from [ChatCoreDriver]; [refresh] syncs sessions from the server. Null until the first snapshot read. */
class ChatsViewModel(
    private val driver: ChatCoreDriver,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val snapshot: StateFlow<ChatsSnapshot?> =
        driver.observeSnapshot(
            query = SnapshotQuery.Chats(SessionQueryFilter.All),
            extract = { (it as? SnapshotData.Chats)?.value },
            shouldRefresh = ::shouldRefreshChats,
        )
            .catch { e ->
                if (e is CancellationException) throw e
                log("chats: observe failed: ${e.message}")
            }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), null)

    val chats: StateFlow<List<Session>?> =
        snapshot
            .map { it?.toSessions()?.filter { s -> s.projectId == null } }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), null)

    val activeActivities: StateFlow<List<AgentActivity>> =
        snapshot
            .map { it?.toActiveActivities().orEmpty() }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), emptyList())

    private val mutableRefreshing = MutableStateFlow(false)
    val refreshing: StateFlow<Boolean> = mutableRefreshing.asStateFlow()

    init {
        refresh()
    }

    fun refresh() {
        if (mutableRefreshing.value) return
        mutableRefreshing.value = true
        viewModelScope.launch {
            try {
                Executor.run(
                    context = "chats: refresh",
                    onError = { error, raw ->
                        log("chats: refresh failed: $raw")
                        errorCenter?.report(error, onRetry = ::refresh)
                    },
                ) {
                    driver.execute(CoreCommand.Refresh(SyncScope.Sessions))
                }
            } finally {
                mutableRefreshing.value = false
            }
        }
    }

    private fun shouldRefreshChats(env: DomainEventEnvelope): Boolean =
        when (val payload = env.payload) {
            is DomainEvent.ChatCreated,
            is DomainEvent.ChatUpdated,
            is DomainEvent.ChatDeleted,
            is DomainEvent.MessageCreated,
            is DomainEvent.MessageUpdated,
            is DomainEvent.AccountChanged,
            is DomainEvent.WorkspaceChanged,
            is DomainEvent.UserAuthenticated,
            is DomainEvent.UserLoggedOut,
            -> true
            is DomainEvent.SynchronizationCompleted ->
                payload.scope == "all" || payload.scope == "sessions"
            else -> false
        }
}

package ai.nomi.app.screens.connections

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.ConnectionsOverviewDto
import ai.nomi.data.Executor
import ai.nomi.data.toOverviewDto
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.ConnectionsSnapshot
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

data class ConnectorItem(
    val id: String,
    val name: String,
    val category: String,
    val agent: String,
    val description: String,
    val connected: Boolean,
    val statusText: String,
    val soon: Boolean = false,
)

data class ConnectionsUiState(
    val loading: Boolean = true,
    val overview: ConnectionsOverviewDto? = null,
    val connectors: List<ConnectorItem> = emptyList(),
    val filteredConnectors: List<ConnectorItem> = emptyList(),
    val query: String = "",
    val error: String? = null,
)

class ConnectionsViewModel(
    private val driver: ChatCoreDriver,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {

    private val _uiState = MutableStateFlow(ConnectionsUiState())
    val uiState: StateFlow<ConnectionsUiState> = _uiState.asStateFlow()

    init {
        observeConnections()
        loadOverview()
    }

    private fun observeConnections() {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Connections(),
                    extract = { (it as? SnapshotData.Connections)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.UserLoggedOut,
                            is DomainEvent.AccountChanged,
                            is DomainEvent.WorkspaceChanged,
                            -> true
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == "connections" || payload.scope == "all"
                            is DomainEvent.DomainCollectionUpdated ->
                                payload.collection == "connections"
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

    fun loadOverview() {
        viewModelScope.launch {
            _uiState.update { it.copy(loading = it.overview == null, error = null) }
            Executor.run(
                context = "connections: load",
                onError = { error, _ ->
                    _uiState.update { it.copy(loading = false, error = error.message) }
                    errorCenter?.report(error, onRetry = ::loadOverview)
                },
            ) {
                driver.execute(CoreCommand.Refresh(SyncScope.Connections))
                val snap = (driver.getSnapshot(SnapshotQuery.Connections()).data as? SnapshotData.Connections)?.value
                if (snap != null) {
                    applySnapshot(snap, finishedLoading = true)
                } else {
                    _uiState.update { it.copy(loading = false) }
                }
            }
        }
    }

    fun setQuery(q: String) {
        _uiState.update {
            it.copy(
                query = q,
                filteredConnectors = filterList(it.connectors, q),
            )
        }
    }

    private fun applySnapshot(snap: ConnectionsSnapshot, finishedLoading: Boolean) {
        val overview = if (snap.overview != null || finishedLoading) snap.toOverviewDto() else null
        val list = if (snap.connectors.isNotEmpty()) {
            snap.connectors.map {
                ConnectorItem(
                    id = it.id,
                    name = it.name,
                    category = it.category,
                    agent = it.agent,
                    description = it.description,
                    connected = it.connected,
                    statusText = it.statusText,
                    soon = it.soon,
                )
            }
        } else if (overview != null) {
            buildConnectors(overview)
        } else {
            emptyList()
        }
        _uiState.update { current ->
            val nextOverview = overview ?: current.overview
            val nextConnectors = if (list.isNotEmpty()) list else current.connectors
            current.copy(
                loading = if (overview != null || finishedLoading) false else current.loading,
                overview = nextOverview,
                connectors = nextConnectors,
                filteredConnectors = filterList(nextConnectors, current.query),
                error = if (overview != null) null else current.error,
            )
        }
    }

    private fun filterList(list: List<ConnectorItem>, query: String): List<ConnectorItem> {
        if (query.isBlank()) return list
        val q = query.trim().lowercase()
        return list.filter {
            it.name.lowercase().contains(q) ||
                it.description.lowercase().contains(q) ||
                it.agent.lowercase().contains(q)
        }
    }

    private fun buildConnectors(overview: ConnectionsOverviewDto): List<ConnectorItem> {
        val googleConnected = !overview.google.email.isNullOrBlank()
        val googleStatus = if (googleConnected) overview.google.email ?: "Connected" else "Not connected"

        val hevyConnected = overview.hevy?.connected == true
        val hevyStatus = if (hevyConnected) overview.hevy?.accountName ?: "Connected" else "Not connected"

        return listOf(
            ConnectorItem(
                id = "google",
                name = "Google Workspace",
                category = "Productivity",
                agent = "workspace",
                description = "Calendar, Gmail and Drive access for planning and scheduling",
                connected = googleConnected,
                statusText = googleStatus,
                soon = false,
            ),
            ConnectorItem(
                id = "hevy",
                name = "Hevy",
                category = "Health",
                agent = "health",
                description = "Workout logs, exercises and personal records tracking",
                connected = hevyConnected,
                statusText = hevyStatus,
                soon = false,
            ),
            ConnectorItem(
                id = "samsung_health",
                name = "Samsung Health",
                category = "Health",
                agent = "health",
                description = "Daily steps, sleep duration, heart rate and activity stats",
                connected = false,
                statusText = "Coming soon",
                soon = true,
            ),
            ConnectorItem(
                id = "apple_health",
                name = "Apple Health",
                category = "Health",
                agent = "health",
                description = "Activity rings, workouts, sleep stages and vitals",
                connected = false,
                statusText = "Coming soon",
                soon = true,
            ),
        )
    }
}

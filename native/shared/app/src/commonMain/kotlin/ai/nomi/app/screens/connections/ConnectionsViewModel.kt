package ai.nomi.app.screens.connections

import ai.nomi.data.ConnectionsRepository
import ai.nomi.network.ConnectionsOverviewDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import ai.nomi.app.resources.Res
import ai.nomi.app.resources.connections_apple
import ai.nomi.app.resources.connections_connected
import ai.nomi.app.resources.connections_google
import ai.nomi.app.resources.connections_hevy
import ai.nomi.app.resources.connections_load_failed
import ai.nomi.app.resources.connections_not_connected
import ai.nomi.app.resources.connections_samsung
import ai.nomi.app.resources.connections_soon
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.uiText
import org.jetbrains.compose.resources.StringResource

data class ConnectorItem(
    val id: String,
    val name: String,
    /** [CATEGORY_PRODUCTIVITY] or [CATEGORY_HEALTH]. */
    val category: String,
    val agent: String,
    val description: StringResource,
    val connected: Boolean,
    val statusText: UiText,
    val soon: Boolean = false,
)

data class ConnectionsUiState(
    val loading: Boolean = true,
    val overview: ConnectionsOverviewDto? = null,
    val connectors: List<ConnectorItem> = emptyList(),
    val query: String = "",
    val error: UiText? = null,
)

class ConnectionsViewModel(
    private val repository: ConnectionsRepository,
) : ViewModel() {

    private val _uiState = MutableStateFlow(ConnectionsUiState())
    val uiState: StateFlow<ConnectionsUiState> = _uiState.asStateFlow()

    init {
        loadOverview()
    }

    fun loadOverview() {
        viewModelScope.launch {
            _uiState.value = _uiState.value.copy(loading = true, error = null)
            val result = repository.getOverview()
            result.onSuccess { overview ->
                val list = buildConnectors(overview)
                _uiState.value = _uiState.value.copy(
                    loading = false,
                    overview = overview,
                    connectors = list,
                    error = null,
                )
            }.onFailure { error ->
                _uiState.value = _uiState.value.copy(
                    loading = false,
                    error = error.message?.let { UiText.Raw(it) } ?: uiText(Res.string.connections_load_failed),
                )
            }
        }
    }

    fun setQuery(q: String) {
        _uiState.value = _uiState.value.copy(query = q)
    }

    private fun buildConnectors(overview: ConnectionsOverviewDto): List<ConnectorItem> {
        val googleConnected = !overview.google.email.isNullOrBlank()
        val googleStatus = status(googleConnected, overview.google.email)

        val hevyConnected = overview.hevy?.connected == true
        val hevyStatus = status(hevyConnected, overview.hevy?.accountName)

        return listOf(
            ConnectorItem(
                id = "google",
                name = "Google Workspace",
                category = CATEGORY_PRODUCTIVITY,
                agent = "workspace",
                description = Res.string.connections_google,
                connected = googleConnected,
                statusText = googleStatus,
                soon = false,
            ),
            ConnectorItem(
                id = "hevy",
                name = "Hevy",
                category = CATEGORY_HEALTH,
                agent = "health",
                description = Res.string.connections_hevy,
                connected = hevyConnected,
                statusText = hevyStatus,
                soon = false,
            ),
            ConnectorItem(
                id = "samsung_health",
                name = "Samsung Health",
                category = CATEGORY_HEALTH,
                agent = "health",
                description = Res.string.connections_samsung,
                connected = false,
                statusText = uiText(Res.string.connections_soon),
                soon = true,
            ),
            ConnectorItem(
                id = "apple_health",
                name = "Apple Health",
                category = CATEGORY_HEALTH,
                agent = "health",
                description = Res.string.connections_apple,
                connected = false,
                statusText = uiText(Res.string.connections_soon),
                soon = true,
            ),
        )
    }

    private fun status(connected: Boolean, account: String?): UiText = when {
        !connected -> uiText(Res.string.connections_not_connected)
        account.isNullOrBlank() -> uiText(Res.string.connections_connected)
        else -> UiText.Raw(account)
    }
}

const val CATEGORY_PRODUCTIVITY = "productivity"
const val CATEGORY_HEALTH = "health"

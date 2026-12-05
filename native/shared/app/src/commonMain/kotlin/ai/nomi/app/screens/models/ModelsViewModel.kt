package ai.nomi.app.screens.models

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppErrorHandler
import ai.nomi.data.ModelsRepository
import ai.nomi.network.LlmConnectionDto
import ai.nomi.network.LlmProviderDto
import ai.nomi.network.ModelChoiceDto
import ai.nomi.network.ModelGroupDto
import ai.nomi.network.ModelVisibilityChangeDto
import ai.nomi.network.UserModelOptionDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class ModelsUiState(
    val loading: Boolean = true,
    val error: String? = null,
    val busy: Boolean = false,
    val currentModel: ModelChoiceDto? = null,
    val groups: List<ModelGroupDto> = emptyList(),
    val adminModels: List<UserModelOptionDto> = emptyList(),
    val codingKind: String = "default",
    val codingAdminModelId: String? = null,
    val defaultCodingModelId: String? = null,
    val providers: List<LlmProviderDto> = emptyList(),
    val connections: List<LlmConnectionDto> = emptyList(),
)

class ModelsViewModel(
    private val models: ModelsRepository,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val mutableState = MutableStateFlow(ModelsUiState())
    val state: StateFlow<ModelsUiState> = mutableState.asStateFlow()

    init {
        refresh()
    }

    fun refresh() {
        mutableState.update { it.copy(loading = it.groups.isEmpty(), error = null) }
        viewModelScope.launch {
            val optionsResult = models.options()
            val userModelsResult = models.userModels()
            val providersResult = models.providers()
            val connectionsResult = models.connections()
            val options = optionsResult.getOrNull()
            if (options == null) {
                optionsResult.exceptionOrNull()?.let { throwable ->
                    AppErrorHandler.handle(throwable, context = "models: refresh") { error, _ ->
                        mutableState.update { it.copy(loading = false, error = error.message) }
                        errorCenter?.report(error)
                    }
                } ?: mutableState.update { it.copy(loading = false, error = "Couldn't load models. Try again.") }
                return@launch
            }
            val userModels = userModelsResult.getOrNull()
            mutableState.update {
                it.copy(
                    loading = false,
                    error = null,
                    currentModel = options.current,
                    groups = options.groups,
                    adminModels = userModels?.adminModels ?: it.adminModels,
                    codingKind = userModels?.codingKind ?: it.codingKind,
                    codingAdminModelId = userModels?.codingAdminModelId,
                    defaultCodingModelId = userModels?.defaultCodingModelId,
                    providers = providersResult.getOrNull() ?: it.providers,
                    connections = connectionsResult.getOrNull() ?: it.connections,
                )
            }
        }
    }

    fun selectDefaultModel(key: String) {
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            models.setDefaultModel(key)
                .onSuccess { chosen ->
                    mutableState.update { it.copy(busy = false, currentModel = chosen ?: it.currentModel) }
                }
                .onFailure { throwable ->
                    AppErrorHandler.handle(throwable, context = "models: select default") { error, _ ->
                        mutableState.update { it.copy(busy = false, error = error.message) }
                        errorCenter?.report(error)
                    }
                }
        }
    }

    fun selectCodingModel(kind: String, adminModelId: String? = null) {
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            models.setCodingSelection(kind, adminModelId)
                .onSuccess {
                    mutableState.update {
                        it.copy(busy = false, codingKind = kind, codingAdminModelId = adminModelId)
                    }
                }
                .onFailure { throwable ->
                    AppErrorHandler.handle(throwable, context = "models: select coding") { error, _ ->
                        mutableState.update { it.copy(busy = false, error = error.message) }
                        errorCenter?.report(error)
                    }
                }
        }
    }

    fun toggleModelVisibility(key: String, enabled: Boolean) {
        mutableState.update { current ->
            current.copy(
                groups = current.groups.map { group ->
                    group.copy(
                        models = group.models.map { opt ->
                            if (opt.key == key) opt.copy(enabled = enabled) else opt
                        },
                    )
                },
                error = null,
            )
        }
        viewModelScope.launch {
            models.setVisibility(listOf(ModelVisibilityChangeDto(key, enabled)))
                .onFailure { throwable ->
                    AppErrorHandler.handle(throwable, context = "models: toggle visibility") { error, _ ->
                        mutableState.update { it.copy(error = error.message) }
                        errorCenter?.report(error)
                    }
                    refresh()
                }
        }
    }

    fun connectProvider(providerId: String, apiKey: String?, baseUrl: String?, onConnected: () -> Unit) {
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            models.connectProvider(
                providerId = providerId,
                apiKey = apiKey?.trim()?.ifBlank { null },
                baseUrl = baseUrl?.trim()?.ifBlank { null },
            )
                .onSuccess {
                    mutableState.update { it.copy(busy = false) }
                    onConnected()
                    refresh()
                }
                .onFailure { throwable ->
                    AppErrorHandler.handle(throwable, context = "models: connect provider") { error, _ ->
                        mutableState.update { it.copy(busy = false, error = error.message) }
                        errorCenter?.report(error)
                    }
                }
        }
    }

    fun disconnectProvider(connectionId: String, onDisconnected: () -> Unit) {
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            models.disconnectProvider(connectionId)
                .onSuccess {
                    mutableState.update { it.copy(busy = false) }
                    onDisconnected()
                    refresh()
                }
                .onFailure { throwable ->
                    AppErrorHandler.handle(throwable, context = "models: disconnect provider") { error, _ ->
                        mutableState.update { it.copy(busy = false, error = error.message) }
                        errorCenter?.report(error)
                    }
                }
        }
    }
}

package ai.nomi.app.screens.models

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.LlmConnectionDto
import ai.nomi.data.LlmProviderDto
import ai.nomi.data.ModelChoiceDto
import ai.nomi.data.ModelGroupDto
import ai.nomi.data.SnapshotJson
import ai.nomi.data.UserModelDto
import ai.nomi.data.toConnections
import ai.nomi.data.toOptionsDto
import ai.nomi.data.toProviders
import ai.nomi.data.toUserModelsDto
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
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

private const val COLLECTION_MODELS = "models"
private const val SCOPE_ALL = "all"

data class ModelsUiState(
    val loading: Boolean = true,
    val error: String? = null,
    val busy: Boolean = false,
    val currentModel: ModelChoiceDto? = null,
    val groups: List<ModelGroupDto> = emptyList(),
    val adminModels: List<UserModelDto> = emptyList(),
    val codingKind: String = "default",
    val codingAdminModelId: String? = null,
    val defaultCodingModelId: String? = null,
    val providers: List<LlmProviderDto> = emptyList(),
    val connections: List<LlmConnectionDto> = emptyList(),
)

class ModelsViewModel(
    private val driver: ChatCoreDriver,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val mutableState = MutableStateFlow(ModelsUiState())
    val state: StateFlow<ModelsUiState> = mutableState.asStateFlow()

    init {
        observeModels()
        refresh()
    }

    private fun observeModels() {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Models,
                    extract = { (it as? SnapshotData.Models)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.DomainCollectionUpdated -> payload.collection == COLLECTION_MODELS
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == SCOPE_ALL || payload.scope == COLLECTION_MODELS
                            is DomainEvent.AccountChanged,
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.WorkspaceChanged,
                            -> true
                            else -> false
                        }
                    },
                ).collect { snapshot ->
                    val options = snapshot.toOptionsDto()
                    val userModels = snapshot.toUserModelsDto()
                    if (options == null && snapshot.overview == null) return@collect
                    val providers = snapshot.toProviders()
                    val connections = snapshot.toConnections()
                    mutableState.update { current ->
                        current.copy(
                            loading = false,
                            error = null,
                            currentModel = if (options != null) options.current else current.currentModel,
                            groups = options?.groups ?: current.groups,
                            adminModels = userModels?.adminModels ?: current.adminModels,
                            codingKind = userModels?.codingKind ?: current.codingKind,
                            codingAdminModelId = if (userModels != null) userModels.codingAdminModelId else current.codingAdminModelId,
                            defaultCodingModelId = if (userModels != null) userModels.defaultCodingModelId else current.defaultCodingModelId,
                            providers = providers,
                            connections = connections,
                        )
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "models: observe") { error, _ ->
                    mutableState.update { it.copy(loading = false, error = error.message) }
                }
            }
        }
    }

    fun refresh() {
        mutableState.update { it.copy(loading = it.groups.isEmpty(), error = null) }
        viewModelScope.launch {
            val outcome = Executor.run(
                context = "models: refresh",
                onError = { error, _ ->
                    mutableState.update { it.copy(loading = false, error = error.message) }
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(CoreCommand.Refresh(SyncScope.Models))
            }
            if (outcome != null) {
                mutableState.update { it.copy(loading = false) }
            }
        }
    }

    fun selectDefaultModel(key: String) {
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            val outcome = Executor.run(
                context = "models: select default",
                onError = { error, _ ->
                    mutableState.update { it.copy(busy = false, error = error.message) }
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(CoreCommand.SetDefaultModel(modelId = key))
            }
            if (outcome != null) {
                val chosen = (outcome.result as? CommandResultData.Payload)?.value?.let { elem ->
                    runCatching { SnapshotJson.decodeFromJsonElement(ModelChoiceDto.serializer(), elem) }.getOrNull()
                }
                mutableState.update { it.copy(busy = false, currentModel = chosen ?: it.currentModel) }
            }
        }
    }

    fun selectCodingModel(kind: String, adminModelId: String? = null) {
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            val outcome = Executor.run(
                context = "models: select coding",
                onError = { error, _ ->
                    mutableState.update { it.copy(busy = false, error = error.message) }
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(CoreCommand.SetCodingSelection(kind = kind, adminModelId = adminModelId))
            }
            if (outcome != null) {
                mutableState.update {
                    it.copy(busy = false, codingKind = kind, codingAdminModelId = adminModelId)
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
            val outcome = Executor.run(
                context = "models: toggle visibility",
                onError = { error, _ ->
                    mutableState.update { it.copy(error = error.message) }
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(CoreCommand.SetModelVisibility(modelId = key, visible = enabled))
            }
            if (outcome == null) {
                refresh()
            }
        }
    }

    fun connectProvider(providerId: String, apiKey: String?, baseUrl: String?, onConnected: () -> Unit) {
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            val outcome = Executor.run(
                context = "models: connect provider",
                onError = { error, _ ->
                    mutableState.update { it.copy(busy = false, error = error.message) }
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(
                    CoreCommand.ConnectLlmProvider(
                        provider = providerId,
                        apiKey = apiKey?.trim().orEmpty(),
                        label = baseUrl?.trim()?.ifBlank { null },
                    ),
                )
            }
            if (outcome != null) {
                mutableState.update { it.copy(busy = false) }
                onConnected()
            }
        }
    }

    fun disconnectProvider(connectionId: String, onDisconnected: () -> Unit) {
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            val outcome = Executor.run(
                context = "models: disconnect provider",
                onError = { error, _ ->
                    mutableState.update { it.copy(busy = false, error = error.message) }
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(CoreCommand.DisconnectLlmProvider(connectionId = connectionId))
            }
            if (outcome != null) {
                mutableState.update { it.copy(busy = false) }
                onDisconnected()
            }
        }
    }
}

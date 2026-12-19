package ai.nomi.app.screens.memory

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.MemoryItemDto
import ai.nomi.data.toItems
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.MemorySort as DriverMemorySort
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

enum class MemorySort {
    Recent,
    Strongest,
    Used,
}

data class MemoryUiState(
    val loading: Boolean = true,
    val memories: List<MemoryItemDto> = emptyList(),
    val filteredMemories: List<MemoryItemDto> = emptyList(),
    val query: String = "",
    val kindFilter: String? = null,
    val sort: MemorySort = MemorySort.Recent,
    val selectedId: String? = null,
    val error: String? = null,
    val editingMemory: MemoryItemDto? = null,
    val editOpen: Boolean = false,
    val saving: Boolean = false,
)

class MemoryViewModel(
    private val driver: ChatCoreDriver,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {

    private val _uiState = MutableStateFlow(MemoryUiState())
    val uiState: StateFlow<MemoryUiState> = _uiState.asStateFlow()

    private var hasSyncedOnce = false

    init {
        observeMemories()
        loadMemories()
    }

    private fun observeMemories() {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Memories(query = null, sort = DriverMemorySort.Newest),
                    extract = { (it as? SnapshotData.Memories)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.DomainCollectionUpdated -> payload.collection == COLLECTION_MEMORIES
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == SCOPE_ALL || payload.scope == COLLECTION_MEMORIES
                            is DomainEvent.AccountChanged,
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.WorkspaceChanged,
                            -> true
                            else -> false
                        }
                    },
                ).collect { snapshot ->
                    val items = snapshot.toItems()
                    val ready = snapshot.lastUpdatedMs != null || items.isNotEmpty() || hasSyncedOnce
                    _uiState.update { current ->
                        val next = current.copy(
                            loading = if (ready) false else current.loading,
                            memories = items,
                            error = if (ready) null else current.error,
                        )
                        next.withFilteredMemories()
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "memory: observe") { error, _ ->
                    _uiState.update { it.copy(loading = false, error = error.message) }
                }
            }
        }
    }

    fun loadMemories() {
        viewModelScope.launch {
            _uiState.update { it.copy(loading = it.memories.isEmpty(), error = null) }
            val result = Executor.run(
                context = "memory: load",
                onError = { error, _ ->
                    hasSyncedOnce = true
                    _uiState.update { it.copy(loading = false, error = error.message) }
                    errorCenter?.report(error, onRetry = ::loadMemories)
                },
            ) {
                driver.execute(CoreCommand.Refresh(SyncScope.Memories))
            }
            if (result != null) {
                hasSyncedOnce = true
                _uiState.update { it.copy(loading = false, error = null) }
            }
        }
    }

    fun setQuery(q: String) {
        _uiState.update { it.copy(query = q).withFilteredMemories() }
    }

    fun setKindFilter(kind: String?) {
        _uiState.update { it.copy(kindFilter = kind).withFilteredMemories() }
    }

    fun setSort(sort: MemorySort) {
        _uiState.update { it.copy(sort = sort).withFilteredMemories() }
    }

    fun selectMemory(id: String?) {
        _uiState.update { it.copy(selectedId = id) }
    }

    private fun MemoryUiState.withFilteredMemories(): MemoryUiState {
        var items = memories
        if (!kindFilter.isNullOrBlank()) {
            items = items.filter { it.kind.equals(kindFilter, ignoreCase = true) }
        }
        if (query.isNotBlank()) {
            val q = query.trim().lowercase()
            items = items.filter { it.content.lowercase().contains(q) }
        }
        items = when (sort) {
            MemorySort.Recent -> items.sortedByDescending { it.updatedAt }
            MemorySort.Strongest -> items.sortedByDescending { it.weight }
            MemorySort.Used -> items.sortedByDescending { it.uses }
        }
        return copy(filteredMemories = items)
    }

    fun openEdit(memory: MemoryItemDto) {
        _uiState.update { it.copy(editingMemory = memory, editOpen = true) }
    }

    fun closeEdit() {
        _uiState.update { it.copy(editingMemory = null, editOpen = false) }
    }

    fun saveEdit(content: String, kind: String?) {
        val memory = _uiState.value.editingMemory ?: return
        viewModelScope.launch {
            _uiState.update { it.copy(saving = true) }
            val outcome = Executor.run(
                context = "memory: edit",
                onError = { error, _ ->
                    _uiState.update { it.copy(saving = false, error = error.message) }
                    errorCenter?.report(error) { saveEdit(content, kind) }
                },
            ) {
                driver.execute(
                    CoreCommand.EditMemory(
                        memoryId = memory.id,
                        content = content,
                        kind = kind,
                    ),
                )
            }
            if (outcome != null) {
                _uiState.update { it.copy(saving = false, editOpen = false, editingMemory = null) }
            }
        }
    }

    fun confirmMemory(id: String) {
        viewModelScope.launch {
            Executor.run(
                context = "memory: confirm",
                onError = { error, _ ->
                    _uiState.update { it.copy(error = error.message) }
                    errorCenter?.report(error) { confirmMemory(id) }
                },
            ) {
                driver.execute(CoreCommand.ConfirmMemory(memoryId = id))
            }
        }
    }

    fun deleteMemory(id: String) {
        viewModelScope.launch {
            Executor.run(
                context = "memory: delete",
                onError = { error, _ ->
                    _uiState.update { it.copy(error = error.message) }
                    errorCenter?.report(error) { deleteMemory(id) }
                },
            ) {
                driver.execute(CoreCommand.DeleteMemory(memoryId = id))
            }
        }
    }

    private companion object {
        const val COLLECTION_MEMORIES = "memories"
        const val SCOPE_ALL = "all"
    }
}

package ai.nomi.app.screens.projects

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.ProjectDto
import ai.nomi.data.WorkspaceDto
import ai.nomi.data.toProjects
import ai.nomi.data.toWorkspaces
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import ai.nomi.driver.snapshotProjects
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/** The web's filter tabs (`projects/+page.svelte`): all, live, building, needs attention. */
enum class ProjectFilter { All, Live, Building, Attention }

/** The sort button's two orders. */
enum class ProjectSort { Updated, Name }

/** How a project's card reads it (`projectStatusKind`): open issues need attention first. */
enum class ProjectState { Live, Working, Failed, Idle }

fun ProjectDto.state(): ProjectState = when {
    openIssues > 0 -> ProjectState.Failed
    status == "ready" -> ProjectState.Live
    status == "building" -> ProjectState.Working
    else -> ProjectState.Idle
}

/** The published address without its scheme, or null before the first publish. */
fun ProjectDto.host(): String? = deployUrl?.removePrefix("https://")?.removePrefix("http://")?.trimEnd('/')

sealed interface ProjectsUiState {
    data object Loading : ProjectsUiState
    data class Ready(
        val projects: List<ProjectDto>,
        val query: String = "",
        val filter: ProjectFilter = ProjectFilter.All,
        val sort: ProjectSort = ProjectSort.Updated,
    ) : ProjectsUiState {
        fun count(filter: ProjectFilter): Int = projects.count { it.matches(filter) }

        /** How many projects [filter] holds among those the search finds (the phone's chips count what the search finds). */
        fun searchCount(filter: ProjectFilter): Int = projects.count { it.matches(filter) && it.matches(query) }

        val filteredProjects: List<ProjectDto>
            get() {
                val shown = projects.filter { it.matches(filter) && it.matches(query) }
                return when (sort) {
                    ProjectSort.Updated -> shown.sortedByDescending { it.updatedAt }
                    ProjectSort.Name -> shown.sortedBy { it.name.lowercase() }
                }
            }
    }
    data class Error(val message: String) : ProjectsUiState
}

private fun ProjectDto.matches(filter: ProjectFilter): Boolean = when (filter) {
    ProjectFilter.All -> true
    ProjectFilter.Live -> state() == ProjectState.Live
    ProjectFilter.Building -> state() == ProjectState.Working
    ProjectFilter.Attention -> state() == ProjectState.Failed
}

private fun ProjectDto.matches(query: String): Boolean =
    query.isBlank() ||
        name.contains(query, ignoreCase = true) ||
        description?.contains(query, ignoreCase = true) == true ||
        createdBy.contains(query, ignoreCase = true)

/** The workspace switcher (the web's `workspaces` and `orgId`): the person's workspaces and the one projects come from. */
data class WorkspacesState(val workspaces: List<WorkspaceDto> = emptyList(), val chosenId: String? = null) {
    /** The workspace the header's chip names; null (no chip) while there are none or they couldn't be read. */
    val chosen: WorkspaceDto? get() = workspaces.firstOrNull { it.id == chosenId }

    /** There are workspaces but none is chosen for projects (picking the first failed): the person chooses one. */
    val needsChoice: Boolean get() = workspaces.isNotEmpty() && chosen == null
}

/** The "describe an app" card: what's typed, and whether the project is being started. */
data class NewProjectState(val prompt: String = "", val starting: Boolean = false, val error: String? = null)

private const val MESSAGE_START_FAILED = "Couldn't start a new project. Try again."
private const val DEFAULT_PROJECT_NAME = "New project"
private const val SCOPE_ALL = "all"
private const val SCOPE_PROJECTS = "projects"
private const val SCOPE_WORKSPACES = "workspaces"
private const val SCOPE_PROFILE = "profile"

class ProjectsViewModel(
    private val driver: ChatCoreDriver,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val mutableState = MutableStateFlow<ProjectsUiState>(ProjectsUiState.Loading)
    val uiState: StateFlow<ProjectsUiState> = mutableState.asStateFlow()

    private val mutableWorkspaces = MutableStateFlow(WorkspacesState())
    val workspaces: StateFlow<WorkspacesState> = mutableWorkspaces.asStateFlow()

    private val mutableNewProject = MutableStateFlow(NewProjectState())
    val newProject: StateFlow<NewProjectState> = mutableNewProject.asStateFlow()

    private val createdSessionIds = mutableSetOf<String>()
    private var hasSyncedProjects = false

    init {
        observeProjects()
        observeWorkspaces()
        refresh()
    }

    /** Whether [sessionId] belongs to one of the loaded or just-created projects. */
    fun isProjectChat(sessionId: String): Boolean {
        if (sessionId.isBlank()) return false
        val ready = mutableState.value as? ProjectsUiState.Ready
        return ready?.projects?.any { it.sessionId == sessionId } == true || sessionId in createdSessionIds
    }

    private fun observeProjects() {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Projects(),
                    extract = { (it as? SnapshotData.Projects)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.ProjectChanged,
                            is DomainEvent.WorkspaceChanged,
                            is DomainEvent.AccountChanged,
                            is DomainEvent.UserAuthenticated,
                            -> true
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == SCOPE_ALL || payload.scope == SCOPE_PROJECTS
                            else -> false
                        }
                    },
                ).collect { snapshot ->
                    val list = snapshot.toProjects()
                    if (list.isNotEmpty() || hasSyncedProjects) {
                        applyProjects(list)
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "projects: observe") { error, _ ->
                    if (mutableState.value !is ProjectsUiState.Ready) {
                        mutableState.value = ProjectsUiState.Error(error.message)
                    }
                }
            }
        }
    }

    private fun observeWorkspaces() {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Account,
                    extract = { (it as? SnapshotData.Account)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.WorkspaceChanged,
                            is DomainEvent.AccountChanged,
                            is DomainEvent.UserAuthenticated,
                            -> true
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope in setOf(SCOPE_ALL, SCOPE_WORKSPACES, SCOPE_PROFILE)
                            else -> false
                        }
                    },
                ).collect { account ->
                    val list = account.toWorkspaces()
                    mutableWorkspaces.value = WorkspacesState(
                        workspaces = list,
                        chosenId = account.activeOrgId,
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "projects: observe workspaces") { _, _ -> }
            }
        }
    }

    private fun applyProjects(projects: List<ProjectDto>) {
        mutableState.update { current ->
            when (current) {
                is ProjectsUiState.Ready -> current.copy(projects = projects)
                else -> ProjectsUiState.Ready(projects = projects)
            }
        }
    }

    fun refresh() {
        viewModelScope.launch {
            val previous = mutableState.value as? ProjectsUiState.Ready
            if (previous == null) mutableState.value = ProjectsUiState.Loading
            Executor.run(context = "projects: workspaces", onError = { _, _ -> }) {
                driver.execute(CoreCommand.Refresh(SyncScope.Workspaces))
            }
            val outcome = Executor.run(
                context = "projects: list",
                onError = { error, _ ->
                    hasSyncedProjects = true
                    if (previous == null && mutableState.value !is ProjectsUiState.Ready) {
                        mutableState.value = ProjectsUiState.Error(error.message)
                    } else {
                        errorCenter?.report(error, onRetry = ::refresh)
                    }
                },
            ) {
                driver.execute(CoreCommand.Refresh(SyncScope.Projects))
            }
            if (outcome != null) {
                hasSyncedProjects = true
                val latest = try {
                    driver.snapshotProjects().toProjects()
                } catch (e: CancellationException) {
                    throw e
                } catch (_: Exception) {
                    null
                }
                if (latest != null) {
                    applyProjects(latest)
                } else if (mutableState.value !is ProjectsUiState.Ready) {
                    applyProjects(emptyList())
                }
            }
        }
    }

    /**
     * The workspace sheet's pick (the web's `chooseWorkspace`): projects come from [id] from now on, then the workspaces and
     * projects are read again. [onChosen] gets its name for the toast; [onFailed] says it couldn't change. The one already
     * chosen does nothing.
     */
    fun chooseWorkspace(id: String, onChosen: (name: String) -> Unit, onFailed: () -> Unit) {
        val current = mutableWorkspaces.value
        if (id == current.chosenId) return
        val name = current.workspaces.firstOrNull { it.id == id }?.name.orEmpty()
        viewModelScope.launch {
            Executor.run(
                context = "projects: choose workspace",
                onError = { error, _ ->
                    onFailed()
                    errorCenter?.report(error) { chooseWorkspace(id, onChosen, onFailed) }
                },
            ) {
                driver.execute(CoreCommand.SwitchWorkspace(orgId = id))
            } ?: return@launch
            mutableWorkspaces.update { it.copy(chosenId = id) }
            onChosen(name)
            refresh()
            Executor.run(context = "projects: refresh chats", onError = { _, _ -> }) {
                driver.execute(CoreCommand.Refresh(SyncScope.Sessions))
            }
        }
    }

    private fun updateReady(change: (ProjectsUiState.Ready) -> ProjectsUiState.Ready) =
        mutableState.update { if (it is ProjectsUiState.Ready) change(it) else it }

    fun setSearchQuery(query: String) = updateReady { it.copy(query = query) }

    fun setFilter(filter: ProjectFilter) = updateReady { it.copy(filter = filter) }

    fun setSort(sort: ProjectSort) = updateReady { it.copy(sort = sort) }

    fun toggleSort() = updateReady { it.copy(sort = if (it.sort == ProjectSort.Updated) ProjectSort.Name else ProjectSort.Updated) }

    /**
     * The detail screen's ask bar: [text] goes to the project's chat for Koda. The engine's outbox keeps a message it couldn't send, to retry in
     * the chat; the list is read again so the card shows the work. A send that fails is told to [onFailed] so the screen can say so.
     */
    fun ask(sessionId: String, text: String, onFailed: () -> Unit = {}) {
        val trimmed = text.trim()
        if (sessionId.isBlank() || trimmed.isEmpty()) return
        viewModelScope.launch {
            val sent = Executor.run(
                context = "projects: ask",
                onError = { error, _ ->
                    onFailed()
                    errorCenter?.report(error) { ask(sessionId, text, onFailed) }
                },
            ) {
                driver.execute(CoreCommand.SendMessage(sessionId = sessionId, text = trimmed))
            } != null
            if (sent) refresh()
        }
    }

    fun setPrompt(prompt: String) = mutableNewProject.update { it.copy(prompt = prompt, error = null) }

    /**
     * "Start building" (the web's `createProject`): a new project, its first message sent from what was typed, then
     * [onStarted] with its chat. The engine's outbox keeps a first message it couldn't send, to retry in the chat.
     */
    fun startBuilding(onStarted: (sessionId: String) -> Unit) {
        val current = mutableNewProject.value
        if (current.starting) return
        val prompt = current.prompt.trim()
        mutableNewProject.update { it.copy(starting = true, error = null) }
        viewModelScope.launch {
            val outcome = Executor.run(
                context = "projects: create",
                onError = { error, _ ->
                    mutableNewProject.update { s -> s.copy(starting = false, error = MESSAGE_START_FAILED) }
                    errorCenter?.report(error) { startBuilding(onStarted) }
                },
            ) {
                driver.execute(
                    CoreCommand.CreateProject(
                        name = prompt.ifEmpty { DEFAULT_PROJECT_NAME },
                    ),
                )
            } ?: return@launch

            val created = outcome.result as? CommandResultData.Created
            val sessionId = ((created?.payload as? JsonObject)?.get("session_id") as? JsonPrimitive)?.contentOrNull
            if (sessionId.isNullOrBlank()) {
                mutableNewProject.update { s -> s.copy(starting = false, error = MESSAGE_START_FAILED) }
                return@launch
            }
            createdSessionIds += sessionId
            if (prompt.isNotEmpty()) {
                Executor.run(context = "projects: send first message", onError = { _, _ -> }) {
                    driver.execute(CoreCommand.SendMessage(sessionId = sessionId, text = prompt))
                }
            }
            mutableNewProject.value = NewProjectState()
            onStarted(sessionId)
            refresh()
        }
    }
}

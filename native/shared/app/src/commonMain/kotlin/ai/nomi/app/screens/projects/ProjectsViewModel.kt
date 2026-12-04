package ai.nomi.app.screens.projects

import ai.nomi.data.ProjectsRepository
import ai.nomi.network.ProjectDto
import ai.nomi.network.WorkspaceDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import ai.nomi.app.resources.Res
import ai.nomi.app.resources.projects_load_failed_reason
import ai.nomi.app.resources.projects_start_failed
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.uiText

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
    data class Error(val message: UiText) : ProjectsUiState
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
data class NewProjectState(val prompt: String = "", val starting: Boolean = false, val error: UiText? = null)

private val MESSAGE_START_FAILED = uiText(Res.string.projects_start_failed)

class ProjectsViewModel(
    private val repo: ProjectsRepository,
    /** Told the chats of the projects listed, so they open straight into the project workspace. */
    private val onProjectChats: (List<String>) -> Unit = {},
    /** Sends a new project's first message (what was typed) so Koda starts on it before the workspace opens. */
    private val sendFirstMessage: suspend (sessionId: String, text: String) -> Unit = { _, _ -> },
    /** Reads the chats again: the chat list belongs to the active workspace, which choosing one switches. */
    private val refreshChats: suspend () -> Unit = {},
) : ViewModel() {
    private val mutableState = MutableStateFlow<ProjectsUiState>(ProjectsUiState.Loading)
    val uiState: StateFlow<ProjectsUiState> = mutableState.asStateFlow()

    private val mutableWorkspaces = MutableStateFlow(WorkspacesState())
    val workspaces: StateFlow<WorkspacesState> = mutableWorkspaces.asStateFlow()

    private val mutableNewProject = MutableStateFlow(NewProjectState())
    val newProject: StateFlow<NewProjectState> = mutableNewProject.asStateFlow()

    init {
        refresh()
    }

    fun refresh() {
        viewModelScope.launch {
            val previous = mutableState.value as? ProjectsUiState.Ready
            if (previous == null) mutableState.value = ProjectsUiState.Loading
            // The workspaces first: while none is picked for projects the first one is, and only then are there projects to list.
            loadWorkspaces()
            repo.list()
                .onSuccess { projects ->
                    onProjectChats(projects.map { it.sessionId }.filter { it.isNotBlank() })
                    mutableState.value = previous?.copy(projects = projects) ?: ProjectsUiState.Ready(projects = projects)
                }
                .onFailure { e ->
                    if (previous == null) mutableState.value = ProjectsUiState.Error(e.message?.let { UiText.Raw(it) } ?: uiText(Res.string.projects_load_failed_reason))
                }
        }
    }

    /** A list that can't be read keeps what was there: none at first, so there's no chip to tap into nothing. */
    private suspend fun loadWorkspaces() {
        repo.workspaces().onSuccess { mutableWorkspaces.value = WorkspacesState(it.workspaces, it.projectWorkspaceId) }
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
            if (repo.chooseWorkspace(id).isFailure) {
                onFailed()
                return@launch
            }
            mutableWorkspaces.update { it.copy(chosenId = id) }
            onChosen(name)
            refresh()
            try {
                refreshChats()
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
                // The chats are read again on their own next refresh; the switch itself went through.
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
            try {
                sendFirstMessage(sessionId, trimmed)
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
                onFailed()
                return@launch
            }
            refresh()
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
        mutableNewProject.update { it.copy(starting = true, error = null) }
        viewModelScope.launch {
            val created = repo.create().getOrElse {
                mutableNewProject.update { s -> s.copy(starting = false, error = MESSAGE_START_FAILED) }
                return@launch
            }
            onProjectChats(listOf(created.sessionId))
            val prompt = current.prompt.trim()
            if (prompt.isNotEmpty()) {
                try {
                    sendFirstMessage(created.sessionId, prompt)
                } catch (e: CancellationException) {
                    throw e
                } catch (_: Exception) {
                    // The project exists either way; its chat shows the message as not sent, with Retry.
                }
            }
            mutableNewProject.value = NewProjectState()
            onStarted(created.sessionId)
            refresh()
        }
    }
}

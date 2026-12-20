package ai.nomi.app.screens.projects

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.ProjectDeployInfo
import ai.nomi.data.ProjectInfo
import ai.nomi.data.ProjectIssueList
import ai.nomi.data.ProjectTeam
import ai.nomi.data.ShowcaseInfo
import ai.nomi.data.toDeployInfo
import ai.nomi.data.toInfo
import ai.nomi.data.toIssueList
import ai.nomi.data.toShowcaseInfo
import ai.nomi.data.toTeam
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.LiveFilter
import ai.nomi.driver.LiveNotification
import ai.nomi.driver.ProjectWorkspaceSnapshot
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import ai.nomi.driver.snapshotProjectWorkspace
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

private const val LOAD_FAILED = "Couldn't load this. Check your connection and try again."
private const val PUBLISH_FAILED = "Couldn't start publishing. Try again."
private const val ISSUE_FAILED = "Couldn't save the issue. Try again."
private const val EVENT_ISSUES_CHANGED = "issues.changed"
private const val EVENT_PROJECT_RENAMED = "project.renamed"
private const val EVENT_VERSION_RESTORED = "version.restored"
private const val EVENT_APP_TRANSFERRED = "app.transferred"
private const val SCOPE_ALL = "all"
private const val SCOPE_PROJECT_WORKSPACE = "project_workspace"
private const val TOPIC_PREFIX = "project:"

/** Whether a chat is a project's: unknown until asked, then a project or not. */
sealed interface ProjectLookup {
    data object Unknown : ProjectLookup
    data object NotAProject : ProjectLookup
    data class Project(val project: ProjectInfo) : ProjectLookup
}

/** Something loaded online: on its way, there, or failed with a reason to show. */
sealed interface Loadable<out T> {
    data object Loading : Loadable<Nothing>
    data class Ready<T>(val value: T) : Loadable<T>
    data class Failed(val message: String) : Loadable<Nothing>
}

/** The file open in the Code tab. */
data class OpenFile(val path: String, val text: Loadable<String>)

/**
 * A project's workspace around its chat ([sessionId]): the project itself, where it's published, its issues and
 * people, and the file open in the Code tab. Everything is kept live over the `project:<id>` realtime topic.
 */
class ProjectWorkspaceViewModel(
    val sessionId: String,
    private val driver: ChatCoreDriver,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val mutableLookup = MutableStateFlow<ProjectLookup>(ProjectLookup.Unknown)
    val lookup: StateFlow<ProjectLookup> = mutableLookup.asStateFlow()

    private val mutableDeploy = MutableStateFlow<Loadable<ProjectDeployInfo>>(Loadable.Loading)
    val deploy: StateFlow<Loadable<ProjectDeployInfo>> = mutableDeploy.asStateFlow()

    private val mutableIssues = MutableStateFlow<Loadable<ProjectIssueList>>(Loadable.Loading)
    val issues: StateFlow<Loadable<ProjectIssueList>> = mutableIssues.asStateFlow()

    private val mutableShowClosed = MutableStateFlow(false)
    val showClosed: StateFlow<Boolean> = mutableShowClosed.asStateFlow()

    private val mutableTeam = MutableStateFlow<Loadable<ProjectTeam>>(Loadable.Loading)
    val team: StateFlow<Loadable<ProjectTeam>> = mutableTeam.asStateFlow()

    private val mutableShowcase = MutableStateFlow<Loadable<ShowcaseInfo>>(Loadable.Loading)
    val showcase: StateFlow<Loadable<ShowcaseInfo>> = mutableShowcase.asStateFlow()

    private val mutableFile = MutableStateFlow<OpenFile?>(null)
    val file: StateFlow<OpenFile?> = mutableFile.asStateFlow()

    private val mutableNotice = MutableStateFlow<String?>(null)

    /** A failed action, until it's shown. */
    val notice: StateFlow<String?> = mutableNotice.asStateFlow()

    private var cachedIssues: ProjectIssueList? = null
    private var watchedProjectId: String? = null
    private var detailsObserverJob: Job? = null
    private var realtimeJob: Job? = null

    init {
        observeWorkspace(sessionId, includeDetails = false)
        viewModelScope.launch {
            attempt("project") { driver.execute(CoreCommand.Refresh(SyncScope.ProjectWorkspace, sessionId = sessionId)) }
            val resolved = try {
                driver.snapshotProjectWorkspace(sessionId).toInfo()
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
                null
            }
            if (resolved != null) {
                mutableLookup.value = ProjectLookup.Project(resolved)
                bindProject(resolved.id)
            } else if (mutableLookup.value !is ProjectLookup.Project) {
                mutableLookup.value = ProjectLookup.NotAProject
            }
        }
    }

    private val projectId: String? get() = (mutableLookup.value as? ProjectLookup.Project)?.project?.id

    private fun observeWorkspace(targetId: String, includeDetails: Boolean) {
        val job = viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.ProjectWorkspace(targetId),
                    extract = { (it as? SnapshotData.ProjectWorkspace)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.ProjectWorkspaceUpdated ->
                                payload.projectId == targetId || payload.projectId == watchedProjectId
                            is DomainEvent.ProjectChanged ->
                                payload.projectId == targetId || payload.projectId == watchedProjectId
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == SCOPE_ALL || (
                                    payload.scope == SCOPE_PROJECT_WORKSPACE && (
                                        payload.sessionId == null ||
                                            payload.sessionId == targetId ||
                                            payload.sessionId == watchedProjectId
                                        )
                                    )
                            is DomainEvent.AccountChanged,
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.WorkspaceChanged,
                            -> true
                            else -> false
                        }
                    },
                ).collect { snapshot ->
                    val info = snapshot.toInfo()
                    if (info != null) {
                        mutableLookup.value = ProjectLookup.Project(info)
                        bindProject(info.id)
                    }
                    if (includeDetails || info?.id == targetId) {
                        applyDetails(snapshot)
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "project workspace: observe") { _, raw ->
                    log("project workspace: observe failed: $raw")
                }
            }
        }
        if (includeDetails) {
            detailsObserverJob = job
        }
    }

    private fun bindProject(id: String) {
        if (watchedProjectId != id) {
            watchProject(id)
        }
        if (id != sessionId && detailsObserverJob == null) {
            observeWorkspace(id, includeDetails = true)
            refreshWorkspaceFor(id)
        }
    }

    private fun applyDetails(snapshot: ProjectWorkspaceSnapshot) {
        snapshot.toDeployInfo()?.let { mutableDeploy.value = Loadable.Ready(it) }
        snapshot.toIssueList()?.let { all ->
            cachedIssues = all
            mutableIssues.value = Loadable.Ready(all.filteredFor(mutableShowClosed.value))
        }
        snapshot.toTeam()?.let { mutableTeam.value = Loadable.Ready(it) }
        snapshot.toShowcaseInfo()?.let { mutableShowcase.value = Loadable.Ready(it) }
    }

    private fun ProjectIssueList.filteredFor(closed: Boolean): ProjectIssueList =
        copy(issues = issues.filter { it.open == !closed })

    /** Subscribes to live `project:<id>` events so deploys, issues, and metadata update without polling. */
    private fun watchProject(id: String) {
        if (watchedProjectId == id && realtimeJob?.isActive == true) return
        val previousTopic = watchedProjectId?.let { "$TOPIC_PREFIX$it" }
        realtimeJob?.cancel()
        watchedProjectId = id
        val topic = "$TOPIC_PREFIX$id"
        realtimeJob = viewModelScope.launch {
            if (previousTopic != null && previousTopic != topic) {
                attempt("unwatch") { driver.execute(CoreCommand.UnwatchTopic(previousTopic)) }
            }
            attempt("watch") { driver.execute(CoreCommand.WatchTopic(topic)) }
            launch {
                try {
                    driver.observeLive(LiveFilter(includeTransport = true)).collect { notif ->
                        if (notif is LiveNotification.TransportPayload && notif.topic == topic) {
                            handleProjectChange(notif.eventKind)
                        }
                    }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    Executor.handle(e, context = "project workspace: live") { _, raw ->
                        log("project workspace: live failed: $raw")
                    }
                }
            }
            try {
                driver.observeEvents().collect { item ->
                    val event = (item as? ai.nomi.driver.EventStreamItem.Event)?.envelope?.payload ?: return@collect
                    if (event is DomainEvent.ProjectChanged && event.projectId == id) {
                        handleProjectChange(event.action)
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "project workspace: events") { _, raw ->
                    log("project workspace: events failed: $raw")
                }
            }
        }
    }

    private fun handleProjectChange(action: String) {
        when (action) {
            EVENT_ISSUES_CHANGED -> {
                if (mutableIssues.value is Loadable.Ready) refreshIssues()
                refreshProjectMeta()
            }
            EVENT_PROJECT_RENAMED, EVENT_VERSION_RESTORED, EVENT_APP_TRANSFERRED -> {
                refreshProjectMeta()
                refreshDeploy()
            }
            else -> refreshDeploy()
        }
    }

    private fun refreshProjectMeta() {
        viewModelScope.launch {
            attempt("project") { driver.execute(CoreCommand.Refresh(SyncScope.ProjectWorkspace, sessionId = sessionId)) }
        }
    }

    private fun refreshWorkspaceFor(id: String) {
        viewModelScope.launch {
            val outcome = attempt("workspace") {
                driver.execute(CoreCommand.Refresh(SyncScope.ProjectWorkspace, sessionId = id))
            }
            if (outcome == null) {
                if (mutableDeploy.value is Loadable.Loading) mutableDeploy.value = Loadable.Failed(LOAD_FAILED)
                if (mutableIssues.value is Loadable.Loading) mutableIssues.value = Loadable.Failed(LOAD_FAILED)
                if (mutableTeam.value is Loadable.Loading) mutableTeam.value = Loadable.Failed(LOAD_FAILED)
                if (mutableShowcase.value is Loadable.Loading) mutableShowcase.value = Loadable.Failed(LOAD_FAILED)
            }
        }
    }

    fun refreshDeploy() {
        val id = projectId ?: return
        viewModelScope.launch {
            val outcome = attempt("deploy") {
                driver.execute(CoreCommand.Refresh(SyncScope.ProjectWorkspace, sessionId = id))
            }
            if (outcome == null && mutableDeploy.value !is Loadable.Ready) {
                mutableDeploy.value = Loadable.Failed(LOAD_FAILED)
            }
        }
    }

    fun publish() {
        val id = projectId ?: return
        viewModelScope.launch {
            val started = attempt("publish", reportToCenter = true, onRetry = ::publish) {
                driver.execute(CoreCommand.PublishProject(projectId = id, enabled = true))
            } != null
            if (!started) {
                mutableNotice.value = PUBLISH_FAILED
                return@launch
            }
            refreshDeploy()
        }
    }

    fun refreshIssues() {
        val id = projectId ?: return
        viewModelScope.launch {
            if (cachedIssues == null) mutableIssues.value = Loadable.Loading
            val outcome = attempt("issues") {
                driver.execute(CoreCommand.Refresh(SyncScope.ProjectWorkspace, sessionId = id))
            }
            if (outcome == null && cachedIssues == null) {
                mutableIssues.value = Loadable.Failed(LOAD_FAILED)
            }
        }
    }

    fun showClosedIssues(closed: Boolean) {
        if (mutableShowClosed.value == closed) return
        mutableShowClosed.value = closed
        val all = cachedIssues
        if (all != null) {
            mutableIssues.value = Loadable.Ready(all.filteredFor(closed))
        } else {
            refreshIssues()
        }
    }

    fun fileIssue(title: String, body: String, kind: String, severity: String) {
        val id = projectId ?: return
        viewModelScope.launch {
            val filed = attempt("file issue", reportToCenter = true) {
                driver.execute(
                    CoreCommand.CreateProjectIssue(
                        projectId = id,
                        title = title.trim(),
                        body = body.trim().ifEmpty { null },
                        labels = listOf(kind, severity),
                    ),
                )
            }
            if (filed == null) mutableNotice.value = ISSUE_FAILED else refreshIssuesAndCount()
        }
    }

    fun setIssueOpen(number: Int, open: Boolean) {
        val id = projectId ?: return
        viewModelScope.launch {
            val changed = attempt("issue status", reportToCenter = true) {
                driver.execute(
                    CoreCommand.UpdateProjectIssue(
                        projectId = id,
                        issueId = number.toString(),
                        status = if (open) "open" else "closed",
                    ),
                )
            }
            if (changed == null) mutableNotice.value = ISSUE_FAILED else refreshIssuesAndCount()
        }
    }

    private suspend fun refreshIssuesAndCount() {
        val id = projectId ?: return
        attempt("issues") { driver.execute(CoreCommand.Refresh(SyncScope.ProjectWorkspace, sessionId = id)) }
        attempt("project") { driver.execute(CoreCommand.Refresh(SyncScope.ProjectWorkspace, sessionId = sessionId)) }
    }

    fun refreshTeam() {
        val id = projectId ?: return
        viewModelScope.launch {
            if (mutableTeam.value !is Loadable.Ready) mutableTeam.value = Loadable.Loading
            val outcome = attempt("team") {
                driver.execute(CoreCommand.Refresh(SyncScope.ProjectWorkspace, sessionId = id))
            }
            if (outcome == null && mutableTeam.value !is Loadable.Ready) {
                mutableTeam.value = Loadable.Failed(LOAD_FAILED)
            }
        }
    }

    fun openFile(path: String) {
        val id = projectId ?: return
        mutableFile.value = OpenFile(path, Loadable.Loading)
        viewModelScope.launch {
            val outcome = attempt("file") {
                driver.execute(CoreCommand.LoadProjectFile(projectId = id, path = path))
            }
            val text = ((outcome?.result as? CommandResultData.Payload)?.value as? JsonObject)
                ?.get("content")
                ?.let { (it as? JsonPrimitive)?.contentOrNull }
            mutableFile.update { open ->
                if (open?.path != path) {
                    open
                } else {
                    open.copy(text = text?.let { Loadable.Ready(it) } ?: Loadable.Failed(LOAD_FAILED))
                }
            }
        }
    }

    fun closeFile() {
        mutableFile.value = null
    }

    fun noticeShown() {
        mutableNotice.value = null
    }

    override fun onCleared() {
        val topic = watchedProjectId?.let { "$TOPIC_PREFIX$it" }
        realtimeJob?.cancel()
        detailsObserverJob?.cancel()
        if (topic != null) {
            CoroutineScope(SupervisorJob() + Dispatchers.Default).launch {
                try {
                    driver.execute(CoreCommand.UnwatchTopic(topic))
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    log("project workspace: unwatch failed: ${e.message}")
                }
            }
        }
        super.onCleared()
    }

    private suspend fun <T> attempt(
        what: String,
        reportToCenter: Boolean = false,
        onRetry: (() -> Unit)? = null,
        block: suspend () -> T,
    ): T? = Executor.run(
        context = "project workspace: $what",
        onError = { error, raw ->
            log("project workspace: $what failed: $raw")
            if (reportToCenter) errorCenter?.report(error, onRetry)
        },
        block = block,
    )
}

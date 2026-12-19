package ai.nomi.app.screens.projects

import ai.nomi.core.AppError
import ai.nomi.data.AddressChange
import ai.nomi.data.AddressCheck
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.DataQueryResult
import ai.nomi.data.Executor
import ai.nomi.data.ProjectAddress
import ai.nomi.data.ProjectData
import ai.nomi.data.ProjectHealth
import ai.nomi.data.ShowcaseInfo
import ai.nomi.data.SnapshotJson
import ai.nomi.data.TransferTarget
import ai.nomi.data.toAddress
import ai.nomi.data.toAddressCheck
import ai.nomi.data.toDataQueryResult
import ai.nomi.data.toHealth
import ai.nomi.data.toProjectData
import ai.nomi.data.toShowcaseInfo
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.TrafficRange
import ai.nomi.driver.observeSnapshot
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/** Traffic periods the monitor offers, as the web's. */
val TRAFFIC_RANGES = listOf("1h", "24h", "7d")
private const val DEFAULT_RANGE = "24h"
/** How long typing settles before a name is checked or organizations are searched. */
private const val TYPING_SETTLE_MS = 300L
private const val LOAD_FAILED = "Couldn't load this. Check your connection and try again."
private const val SAVE_FAILED = "Couldn't save that. Try again."
private const val SCOPE_ALL = "all"
private const val SCOPE_PROJECT_TOOLS = "project_tools"
private const val SCOPE_PROJECT_WORKSPACE = "project_workspace"
private const val SOURCE_DEV = "development"
private const val SOURCE_PROD = "production"

/** The Domain sheet: the address, the name being typed, and what the backend says about it. */
data class AddressState(
    val address: Loadable<ProjectAddress> = Loadable.Loading,
    val draft: String = "",
    val check: AddressCheck? = null,
    val checking: Boolean = false,
    val saving: Boolean = false,
    val error: String? = null,
)

/** The Monitor sheet over [range]. */
data class HealthState(val range: String = DEFAULT_RANGE, val health: Loadable<ProjectHealth> = Loadable.Loading)

/** The Database sheet: which copy, its tables, the query typed and its answer. */
data class DataState(
    val production: Boolean = false,
    val data: Loadable<ProjectData> = Loadable.Loading,
    val sql: String = "",
    val running: Boolean = false,
    val result: DataQueryResult? = null,
    val queryError: String? = null,
)

/** The Settings sheet: showcase, and moving or deleting the project. */
data class SettingsState(
    val showcase: Loadable<ShowcaseInfo> = Loadable.Loading,
    val blurb: String = "",
    val search: String = "",
    val targets: List<TransferTarget> = emptyList(),
    val busy: Boolean = false,
    val error: String? = null,
)

private fun toTrafficRange(range: String): TrafficRange = when (range) {
    "7d" -> TrafficRange.Week
    else -> TrafficRange.Day
}

private fun sourceName(production: Boolean): String = if (production) SOURCE_PROD else SOURCE_DEV

private fun JsonElement.toAddressChange(): AddressChange? {
    val obj = this as? JsonObject ?: return null
    (obj["Changed"] as? JsonObject)?.get("hostname")?.let { value ->
        val host = (value as? JsonPrimitive)?.contentOrNull ?: return null
        return AddressChange.Changed(host)
    }
    (obj["Refused"] as? JsonObject)?.get("check")?.toAddressCheck()?.let { check ->
        return AddressChange.Refused(check)
    }
    return null
}

/**
 * A project's tools beyond the workspace ([projectId], named [projectName]): its address, how production is doing,
 * its data ([relay] for a Relay backend) and its settings. [left] turns true once the project moved away or was
 * deleted, so the workspace can close.
 */
class ProjectToolsViewModel(
    private val projectId: String,
    private val projectName: String,
    private val relay: Boolean,
    private val driver: ChatCoreDriver,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val mutableAddress = MutableStateFlow(AddressState())
    val address: StateFlow<AddressState> = mutableAddress.asStateFlow()

    private val mutableHealth = MutableStateFlow(HealthState())
    val health: StateFlow<HealthState> = mutableHealth.asStateFlow()

    private val mutableData = MutableStateFlow(DataState())
    val data: StateFlow<DataState> = mutableData.asStateFlow()

    private val mutableSettings = MutableStateFlow(SettingsState())
    val settings: StateFlow<SettingsState> = mutableSettings.asStateFlow()

    private val mutableLeft = MutableStateFlow(false)
    val left: StateFlow<Boolean> = mutableLeft.asStateFlow()

    private var observedRange: TrafficRange = toTrafficRange(DEFAULT_RANGE)
    private var toolsSynced = false
    private var workspaceSynced = false
    private var toolsObserverJob: Job? = null
    private var checkJob: Job? = null
    private var searchJob: Job? = null

    init {
        observeTools(observedRange)
        observeWorkspaceShowcase()
    }

    private fun observeTools(trafficRange: TrafficRange) {
        observedRange = trafficRange
        toolsObserverJob?.cancel()
        toolsObserverJob = viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.ProjectTools(projectId = projectId, trafficRange = trafficRange),
                    extract = { (it as? SnapshotData.ProjectTools)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.ProjectWorkspaceUpdated -> payload.projectId == projectId
                            is DomainEvent.ProjectChanged -> payload.projectId == projectId
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == SCOPE_ALL || (
                                    payload.scope == SCOPE_PROJECT_TOOLS && (payload.sessionId == null || payload.sessionId == projectId)
                                    )
                            is DomainEvent.AccountChanged,
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.WorkspaceChanged,
                            -> true
                            else -> false
                        }
                    },
                ).collect { snapshot ->
                    val addr = snapshot.toAddress()
                    if (addr != null) {
                        mutableAddress.update { state ->
                            state.copy(
                                address = Loadable.Ready(addr),
                                draft = if (state.draft.isEmpty()) addr.subdomain.orEmpty() else state.draft,
                            )
                        }
                    } else if (toolsSynced) {
                        mutableAddress.update { state ->
                            if (state.address is Loadable.Loading) state.copy(address = Loadable.Failed(LOAD_FAILED)) else state
                        }
                    }

                    val healthInfo = snapshot.toHealth()
                    val hasHealth = healthInfo.containers.isNotEmpty() ||
                        healthInfo.traffic != null ||
                        healthInfo.logLines.isNotEmpty() ||
                        healthInfo.logNote != null
                    if (hasHealth || toolsSynced) {
                        mutableHealth.update { state ->
                            state.copy(health = Loadable.Ready(healthInfo))
                        }
                    }

                    val projectData = snapshot.toProjectData(relay)
                    val hasData = projectData.tables.isNotEmpty() || projectData.setupState != null
                    if (hasData || toolsSynced) {
                        mutableData.update { state ->
                            state.copy(data = Loadable.Ready(projectData))
                        }
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "project tools: observe") { _, raw ->
                    log("project tools: observe failed: $raw")
                }
            }
        }
    }

    private fun observeWorkspaceShowcase() {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.ProjectWorkspace(projectId = projectId),
                    extract = { (it as? SnapshotData.ProjectWorkspace)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.ProjectWorkspaceUpdated -> payload.projectId == projectId
                            is DomainEvent.ProjectChanged -> payload.projectId == projectId
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope == SCOPE_ALL || (
                                    payload.scope == SCOPE_PROJECT_WORKSPACE && (payload.sessionId == null || payload.sessionId == projectId)
                                    )
                            is DomainEvent.AccountChanged,
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.WorkspaceChanged,
                            -> true
                            else -> false
                        }
                    },
                ).collect { snapshot ->
                    val showcase = snapshot.toShowcaseInfo()
                    if (showcase != null) {
                        mutableSettings.update { state ->
                            state.copy(
                                showcase = Loadable.Ready(showcase),
                                blurb = if (state.blurb.isEmpty()) showcase.blurb.orEmpty() else state.blurb,
                            )
                        }
                    } else if (workspaceSynced) {
                        mutableSettings.update { state ->
                            if (state.showcase is Loadable.Loading) state.copy(showcase = Loadable.Failed(LOAD_FAILED)) else state
                        }
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Executor.handle(e, context = "project tools: observe showcase") { _, raw ->
                    log("project tools: observe showcase failed: $raw")
                }
            }
        }
    }

    private suspend fun refreshTools(what: String): Boolean {
        val outcome = attempt(what) {
            driver.execute(CoreCommand.Refresh(SyncScope.ProjectTools, sessionId = projectId))
        }
        toolsSynced = true
        return outcome != null
    }

    fun loadAddress() {
        viewModelScope.launch {
            val ok = refreshTools("address")
            if (!ok) {
                mutableAddress.update { state ->
                    if (state.address is Loadable.Loading) state.copy(address = Loadable.Failed(LOAD_FAILED)) else state
                }
            }
        }
    }

    /** The name typed: checked once typing settles. */
    fun editAddress(subdomain: String) {
        mutableAddress.update { it.copy(draft = subdomain, check = null, error = null) }
        checkJob?.cancel()
        val current = (mutableAddress.value.address as? Loadable.Ready)?.value?.subdomain
        if (subdomain.isBlank() || subdomain == current) return
        checkJob = viewModelScope.launch {
            delay(TYPING_SETTLE_MS)
            mutableAddress.update { it.copy(checking = true) }
            val outcome = attempt("check address") {
                driver.execute(CoreCommand.CheckProjectDomain(projectId = projectId, subdomain = subdomain.trim()))
            }
            val check = (outcome?.result as? CommandResultData.Payload)?.value?.toAddressCheck()
            mutableAddress.update { it.copy(checking = false, check = check) }
        }
    }

    fun saveAddress() {
        val name = mutableAddress.value.draft.trim()
        if (name.isEmpty()) return
        viewModelScope.launch {
            mutableAddress.update { it.copy(saving = true, error = null) }
            val outcome = attempt("change address", reportToCenter = true, onRetry = ::saveAddress) {
                driver.execute(CoreCommand.AddProjectDomain(projectId = projectId, domain = name))
            }
            val change = (outcome?.result as? CommandResultData.Payload)?.value?.toAddressChange()
            when (change) {
                is AddressChange.Changed -> {
                    mutableAddress.update { it.copy(saving = false, check = null) }
                    loadAddress()
                }
                is AddressChange.Refused -> mutableAddress.update { it.copy(saving = false, check = change.check) }
                null -> mutableAddress.update { it.copy(saving = false, error = SAVE_FAILED) }
            }
        }
    }

    fun loadHealth(range: String = mutableHealth.value.range) {
        val nextRange = toTrafficRange(range)
        mutableHealth.value = HealthState(range = range)
        if (nextRange != observedRange) {
            observeTools(nextRange)
        }
        viewModelScope.launch {
            val ok = refreshTools("health")
            if (!ok) {
                mutableHealth.update { state ->
                    if (state.range == range && state.health is Loadable.Loading) {
                        state.copy(health = Loadable.Failed(LOAD_FAILED))
                    } else {
                        state
                    }
                }
            }
        }
    }

    fun loadData(production: Boolean = mutableData.value.production) {
        mutableData.update { it.copy(production = production, data = Loadable.Loading, result = null, queryError = null) }
        viewModelScope.launch {
            val ok = refreshTools("data")
            if (!ok) {
                mutableData.update { state ->
                    if (state.production == production && state.data is Loadable.Loading) {
                        state.copy(data = Loadable.Failed(LOAD_FAILED))
                    } else {
                        state
                    }
                }
            }
        }
    }

    fun retryRelay() {
        viewModelScope.launch {
            attempt("retry relay", reportToCenter = true, onRetry = ::retryRelay) {
                driver.execute(
                    CoreCommand.SetupProjectBackend(
                        projectId = projectId,
                        source = sourceName(mutableData.value.production),
                    ),
                )
            }
            loadData()
        }
    }

    fun editQuery(sql: String) = mutableData.update { it.copy(sql = sql) }

    /** Runs the typed query; the backend's refusal (bad SQL, read-only production) shows as the error. */
    fun runQuery() {
        val state = mutableData.value
        if (state.sql.isBlank() || state.running) return
        viewModelScope.launch {
            mutableData.update { it.copy(running = true, queryError = null) }
            val outcome = Executor.run(
                context = "project tools: query",
                onError = { error, raw ->
                    log("project tools: query failed: $raw")
                    val message = if (error is AppError.ClientError) error.message else LOAD_FAILED
                    mutableData.update { it.copy(running = false, result = null, queryError = message) }
                    if (error !is AppError.ClientError) errorCenter?.report(error, onRetry = ::runQuery)
                },
            ) {
                driver.execute(
                    CoreCommand.RunProjectQuery(
                        projectId = projectId,
                        sql = state.sql.trim(),
                        source = sourceName(state.production),
                        relay = relay,
                    ),
                )
            } ?: return@launch
            val result = (outcome.result as? CommandResultData.QueryResult)?.payload?.toDataQueryResult()
            mutableData.update {
                if (result != null) {
                    it.copy(running = false, result = result)
                } else {
                    it.copy(running = false, result = null, queryError = LOAD_FAILED)
                }
            }
        }
    }

    fun loadSettings() {
        viewModelScope.launch {
            val outcome = attempt("showcase") {
                driver.execute(CoreCommand.Refresh(SyncScope.ProjectWorkspace, sessionId = projectId))
            }
            workspaceSynced = true
            if (outcome == null) {
                mutableSettings.update { state ->
                    if (state.showcase is Loadable.Loading) state.copy(showcase = Loadable.Failed(LOAD_FAILED)) else state
                }
            }
        }
        searchTargets("")
    }

    fun editBlurb(blurb: String) = mutableSettings.update { it.copy(blurb = blurb) }

    fun setShowcase(on: Boolean) {
        viewModelScope.launch {
            mutableSettings.update { it.copy(busy = true, error = null) }
            val blurb = mutableSettings.value.blurb.trim().ifEmpty { null }
            val outcome = attempt("showcase", reportToCenter = true) {
                driver.execute(
                    CoreCommand.SetProjectShowcase(
                        projectId = projectId,
                        showcase = on,
                        blurb = blurb,
                    ),
                )
            }
            val saved = (outcome?.result as? CommandResultData.Payload)?.value?.let { elem ->
                runCatching { SnapshotJson.decodeFromJsonElement(ShowcaseInfo.serializer(), elem) }.getOrNull()
            }
            mutableSettings.update {
                if (saved == null) {
                    it.copy(busy = false, error = SAVE_FAILED)
                } else {
                    it.copy(busy = false, showcase = Loadable.Ready(saved))
                }
            }
        }
    }

    fun takeOffline() = act("take offline") {
        driver.execute(CoreCommand.PublishProject(projectId = projectId, enabled = false))
    }

    /** Organizations matching [query], once typing settles. */
    fun searchTargets(query: String) {
        mutableSettings.update { it.copy(search = query) }
        searchJob?.cancel()
        searchJob = viewModelScope.launch {
            if (query.isNotEmpty()) delay(TYPING_SETTLE_MS)
            val outcome = attempt("transfer targets") {
                driver.execute(CoreCommand.SearchTransferOrgs(projectId = projectId, query = query))
            }
            val targets = ((outcome?.result as? CommandResultData.Payload)?.value as? JsonArray)
                ?.mapNotNull { elem ->
                    runCatching { SnapshotJson.decodeFromJsonElement(TransferTarget.serializer(), elem) }.getOrNull()
                }
                .orEmpty()
            mutableSettings.update { it.copy(targets = targets) }
        }
    }

    /** Moves the project to [orgId]; [typedName] must be the project's name, as the web asks. */
    fun transfer(orgId: String, typedName: String) {
        if (typedName.trim() != projectName.trim()) return
        act("transfer", leaves = true) {
            driver.execute(
                CoreCommand.TransferProject(
                    projectId = projectId,
                    orgId = orgId,
                    confirmName = typedName.trim(),
                ),
            )
        }
    }

    /** Deletes the project; [typedName] must be its name. */
    fun delete(typedName: String) {
        if (typedName.trim() != projectName.trim()) return
        act("delete", leaves = true) {
            driver.execute(CoreCommand.DeleteProject(projectId = projectId))
        }
    }

    private fun act(what: String, leaves: Boolean = false, block: suspend () -> Unit) {
        viewModelScope.launch {
            mutableSettings.update { it.copy(busy = true, error = null) }
            val done = attempt(what, reportToCenter = true) { block() } != null
            mutableSettings.update { it.copy(busy = false, error = if (done) null else SAVE_FAILED) }
            if (done && leaves) mutableLeft.value = true
        }
    }

    private suspend fun <T> attempt(
        what: String,
        reportToCenter: Boolean = false,
        onRetry: (() -> Unit)? = null,
        block: suspend () -> T,
    ): T? = Executor.run(
        context = "project tools: $what",
        onError = { error, raw ->
            log("project tools: $what failed: $raw")
            if (reportToCenter) errorCenter?.report(error, onRetry)
        },
        block = block,
    )
}

package ai.nomi.feature.home

import ai.nomi.core.AppError
import ai.nomi.core.STATE_STOP_TIMEOUT_MS
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppStateStore
import ai.nomi.data.CrewMemberDto
import ai.nomi.data.Executor
import ai.nomi.data.HomeSummaryDto
import ai.nomi.data.ModelOptionsDto
import ai.nomi.data.Session
import ai.nomi.data.toCrewList
import ai.nomi.data.toOptionsDto
import ai.nomi.data.toSessions
import ai.nomi.data.toSummaryDto
import ai.nomi.designsystem.v4.NvModelOption
import ai.nomi.driver.AttachmentScope
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.HomeSnapshot
import ai.nomi.driver.SessionQueryFilter
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import ai.nomi.feature.files.ComposerUpload
import ai.nomi.feature.files.ComposerUploads
import ai.nomi.feature.files.PickedFile
import ai.nomi.feature.files.blockedReason
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.emitAll
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlinx.datetime.TimeZone
import kotlinx.datetime.toLocalDateTime
import kotlin.time.Clock

/** Chats shown on Home (the stage layout's `recent` block); the full list is the Chats screen. */
const val HOME_RECENT_CHATS = 5

/** Crew members in Home's strip (the stage layout's `crew` block). */
const val HOME_CREW_LIMIT = 8

private const val MESSAGE_START_FAILED = "Could not start a new chat."

private const val STILL_UP_BEFORE = 5
private const val MORNING_BEFORE = 12
private const val AFTERNOON_BEFORE = 18
private const val ONE = 1

/** The person's local hour (0–23), injected so the greeting is testable. */
typealias HourOfDay = () -> Int

val SystemHourOfDay: HourOfDay = { Clock.System.now().toLocalDateTime(TimeZone.currentSystemDefault()).hour }

/** "Afternoon, Ana." — the web's greeting: time of day, then the first name when there is one. */
fun greeting(hour: Int, displayName: String?): String {
    val part = when {
        hour < STILL_UP_BEFORE -> "Still up"
        hour < MORNING_BEFORE -> "Morning"
        hour < AFTERNOON_BEFORE -> "Afternoon"
        else -> "Evening"
    }
    val first = displayName?.trim()?.split(' ')?.firstOrNull()?.takeIf { it.isNotEmpty() }
    return if (first != null) "$part, $first." else "$part."
}

/** The line under the greeting. */
fun subtitle(workingChats: Int): String = when {
    workingChats <= 0 -> "What should we get done?"
    workingChats == ONE -> "Your crew is working in 1 chat."
    else -> "Your crew is working in $workingChats chats."
}

private val StateOrder = mapOf("working" to 0, "waiting" to 1, "done" to 2, "idle" to 3)

/** `crewByActivity`: working, then waiting on you, then done, then ready; ties keep the roster's order (Nomi first). */
fun crewByActivity(crew: List<CrewMemberDto>): List<CrewMemberDto> =
    crew.withIndex().sortedWith(compareBy({ StateOrder[it.value.state] ?: StateOrder.size }, { it.index })).map { it.value }

data class HomeUiState(
    val greeting: String = "",
    val subtitle: String = subtitle(0),
    val crew: List<CrewMemberDto> = emptyList(),
    val recent: List<Session> = emptyList(),
    val summary: HomeSummaryDto = HomeSummaryDto(),
    val homeLayout: String = "stage",
    val draft: String = "",
    val sending: Boolean = false,
    val error: String? = null,
    val modelLabel: String? = null,
    val models: List<NvModelOption> = emptyList(),
) {
    val workingCount: Int get() = crew.count { it.state == "working" }
}

class HomeViewModel(
    private val driver: ChatCoreDriver,
    private val appState: AppStateStore? = null,
    private val hourOfDay: HourOfDay = SystemHourOfDay,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val form = MutableStateFlow(HomeUiState())
    private val uploads = ComposerUploads(viewModelScope, driver, AttachmentScope.Home, log)

    /** Whether the ask card offers Attach. */
    val canAttach: Boolean get() = true

    /** The files picked for the chat's first message. */
    val files: StateFlow<List<ComposerUpload>> = uploads.chips

    /** "bca-oct-2026.pdf removed · 1 file ready", after a file that didn't make it was taken out. */
    val removedLine: StateFlow<String?> = uploads.removedLine

    /** Files picked in the system's picker: each uploads now. */
    fun attach(picked: List<PickedFile>) {
        uploads.add(picked)
    }

    fun retryFile(key: String) {
        uploads.retry(key)
    }

    fun removeFile(key: String) {
        uploads.remove(key)
    }

    private val homeSnapshot: Flow<HomeSnapshot> = flow {
        emit(HomeSnapshot())
        emitAll(
            driver.observeSnapshot(
                query = SnapshotQuery.Home,
                extract = { (it as? SnapshotData.Home)?.value },
                shouldRefresh = { env ->
                    when (val payload = env.payload) {
                        is DomainEvent.SynchronizationCompleted ->
                            payload.scope in setOf("all", "home")
                        is DomainEvent.ChatCreated,
                        is DomainEvent.ChatUpdated,
                        is DomainEvent.ChatDeleted,
                        is DomainEvent.DomainCollectionUpdated,
                        -> true
                        else -> false
                    }
                },
            ),
        )
    }.catch { e ->
        if (e is CancellationException) throw e
        log("home: home observer failed: $e")
    }

    private val recentChats: Flow<List<Session>> = flow {
        emit(emptyList())
        emitAll(
            driver.observeSnapshot(
                query = SnapshotQuery.Chats(SessionQueryFilter.All),
                extract = { (it as? SnapshotData.Chats)?.value?.toSessions()?.take(6) },
                shouldRefresh = { env ->
                    when (val payload = env.payload) {
                        is DomainEvent.ChatCreated,
                        is DomainEvent.ChatUpdated,
                        is DomainEvent.ChatDeleted,
                        -> true
                        is DomainEvent.SynchronizationCompleted ->
                            payload.scope in setOf("all", "sessions")
                        else -> false
                    }
                },
            ),
        )
    }.catch { e ->
        if (e is CancellationException) throw e
        log("home: chats observer failed: $e")
    }

    private val profileFlow = appState?.profile ?: MutableStateFlow(null)
    private val layoutFlow = appState?.homeLayout ?: MutableStateFlow("stage")
    private var loadedModelOptions: ModelOptionsDto? = null
    private var selectedModelKey: String? = null

    val state: StateFlow<HomeUiState> =
        combine(form, homeSnapshot, recentChats, profileFlow, layoutFlow) { f, home, recent, profile, layout ->
            val crew = crewByActivity(home.toCrewList()).take(HOME_CREW_LIMIT)
            f.copy(
                greeting = greeting(hourOfDay(), profile?.displayName),
                subtitle = subtitle(crew.count { it.state == "working" }),
                crew = crew,
                recent = recent,
                summary = home.toSummaryDto(),
                homeLayout = layout,
            )
        }.stateIn(
            viewModelScope,
            SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS),
            HomeUiState(greeting = greeting(hourOfDay(), appState?.profile?.value?.displayName)),
        )

    init {
        viewModelScope.launch { attempt("refresh home") { driver.execute(CoreCommand.Refresh(SyncScope.Home)) } }
        viewModelScope.launch { attempt("refresh chats") { driver.execute(CoreCommand.Refresh(SyncScope.Sessions)) } }
        viewModelScope.launch { attempt("refresh models") { driver.execute(CoreCommand.Refresh(SyncScope.Models)) } }
        observeModels()
    }

    private fun observeModels() {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Models,
                    extract = { (it as? SnapshotData.Models)?.value?.toOptionsDto() },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.DomainCollectionUpdated -> payload.collection == "models"
                            is DomainEvent.SynchronizationCompleted -> payload.scope in setOf("all", "models")
                            else -> false
                        }
                    },
                ).collect { options ->
                    loadedModelOptions = options
                    val activeKey = selectedModelKey ?: options.current?.key
                    selectedModelKey = activeKey
                    val label = options.groups.asSequence()
                        .flatMap { it.models.asSequence() }
                        .firstOrNull { it.key == activeKey }?.label
                        ?: options.current?.label
                    form.value = form.value.copy(
                        modelLabel = label ?: form.value.modelLabel,
                        models = toHomeModelOptions(options, activeKey),
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("home: models observer failed: $e")
            }
        }
    }

    fun selectModel(key: String) {
        selectedModelKey = key
        val options = loadedModelOptions
        val label = options?.groups?.asSequence()?.flatMap { it.models.asSequence() }?.firstOrNull { it.key == key }?.label
        form.value = form.value.copy(
            modelLabel = label ?: form.value.modelLabel,
            models = options?.let { toHomeModelOptions(it, key) } ?: form.value.models,
        )
        viewModelScope.launch {
            attempt("set default model") { driver.execute(CoreCommand.SetDefaultModel(modelId = key)) }
        }
    }

    private fun toHomeModelOptions(options: ModelOptionsDto, selectedKey: String?): List<NvModelOption> =
        options.groups.flatMap { group ->
            group.models.map { model ->
                NvModelOption(
                    key = model.key,
                    label = model.label,
                    group = group.label,
                    selected = model.key == selectedKey,
                )
            }
        }

    fun onDraftChange(value: String) {
        form.value = form.value.copy(draft = value, error = null)
    }

    /** Puts a suggestion in the composer (the person still sends it), like the web's suggestion chips. */
    fun useSuggestion(text: String) = onDraftChange(text)

    /**
     * Creates a chat, sends [message] (else the draft) as its first message, then hands the new chat's id to [onStarted]. A message that
     * isn't the draft (a starter) leaves the draft as typed.
     */
    fun startChat(message: String? = null, onStarted: (sessionId: String) -> Unit) {
        val current = form.value
        if (current.sending || blockedReason(uploads.chips.value) != null) return
        val typed = message ?: current.draft
        val text = typed.trim()
        val attachmentIds = uploads.readyAttachmentIds()
        if (text.isEmpty() && attachmentIds.isEmpty()) return
        val keys = uploads.hold()
        form.value = current.copy(sending = true, error = null)
        viewModelScope.launch {
            try {
                Executor.run(
                    context = "home: starting a chat",
                    onError = { error, raw ->
                        log("home: starting a chat failed: $raw")
                        if (errorCenter != null) {
                            form.value = form.value.copy(sending = false)
                            errorCenter.report(error) { startChat(message, onStarted) }
                        } else {
                            form.value = form.value.copy(sending = false, error = MESSAGE_START_FAILED)
                        }
                    },
                ) {
                    val created = driver.execute(CoreCommand.CreateChat())
                    val id = (created.result as? CommandResultData.Created)?.id
                        ?: error("CreateChat did not return a session id")
                    driver.execute(
                        CoreCommand.SendMessage(
                            sessionId = id,
                            text = text,
                            attachmentIds = attachmentIds,
                        ),
                    )
                    uploads.sent(keys)
                    form.value = form.value.copy(draft = if (message == null) "" else form.value.draft, sending = false)
                    onStarted(id)
                    attempt("refresh chats") { driver.execute(CoreCommand.Refresh(SyncScope.Sessions)) }
                }
            } finally {
                uploads.release(keys)
            }
        }
    }

    private suspend fun attempt(what: String, block: suspend () -> Unit) {
        Executor.run(
            context = "home: $what",
            onError = { error, raw ->
                log("home: $what failed: $raw")
                if (error is AppError.DeviceClockSkew || error is AppError.TlsError) {
                    errorCenter?.report(error)
                }
            },
        ) {
            block()
        }
    }
}

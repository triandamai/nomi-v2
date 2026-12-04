package ai.nomi.feature.home

import ai.nomi.core.STATE_STOP_TIMEOUT_MS
import ai.nomi.data.AppearanceRepository
import ai.nomi.data.ChatRepository
import ai.nomi.data.Session
import ai.nomi.data.SessionRepository
import ai.nomi.feature.files.ComposerUpload
import ai.nomi.feature.files.ComposerUploads
import ai.nomi.feature.files.PickedFile
import ai.nomi.feature.files.blockedReason
import ai.nomi.network.AttachmentsApi
import ai.nomi.network.CrewMemberDto
import ai.nomi.network.HomeApi
import ai.nomi.network.HomeSummaryDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlinx.datetime.TimeZone
import kotlinx.datetime.toLocalDateTime
import kotlin.time.Clock
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.uiPlural
import ai.nomi.designsystem.i18n.uiText
import ai.nomi.feature.home.resources.Res
import ai.nomi.feature.home.resources.greeting_afternoon
import ai.nomi.feature.home.resources.greeting_afternoon_name
import ai.nomi.feature.home.resources.greeting_evening
import ai.nomi.feature.home.resources.greeting_evening_name
import ai.nomi.feature.home.resources.greeting_morning
import ai.nomi.feature.home.resources.greeting_morning_name
import ai.nomi.feature.home.resources.greeting_still_up
import ai.nomi.feature.home.resources.greeting_still_up_name
import ai.nomi.feature.home.resources.home_start_failed
import ai.nomi.feature.home.resources.home_subtitle_idle
import ai.nomi.feature.home.resources.home_subtitle_working

/** Chats shown on Home (the stage layout's `recent` block); the full list is the Chats screen. */
const val HOME_RECENT_CHATS = 5

/** Crew members in Home's strip (the stage layout's `crew` block). */
const val HOME_CREW_LIMIT = 8

private val MESSAGE_START_FAILED = uiText(Res.string.home_start_failed)

// `HomeGreeting.svelte`: the hour decides the greeting.
private const val STILL_UP_BEFORE = 5
private const val MORNING_BEFORE = 12
private const val AFTERNOON_BEFORE = 18

/** The person's local hour (0–23), injected so the greeting is testable. */
typealias HourOfDay = () -> Int

val SystemHourOfDay: HourOfDay = { Clock.System.now().toLocalDateTime(TimeZone.currentSystemDefault()).hour }

/** "Afternoon, Ana." — the web's greeting: time of day, then the first name when there is one. */
fun greeting(hour: Int, displayName: String?): UiText {
    val (alone, named) = when {
        hour < STILL_UP_BEFORE -> Res.string.greeting_still_up to Res.string.greeting_still_up_name
        hour < MORNING_BEFORE -> Res.string.greeting_morning to Res.string.greeting_morning_name
        hour < AFTERNOON_BEFORE -> Res.string.greeting_afternoon to Res.string.greeting_afternoon_name
        else -> Res.string.greeting_evening to Res.string.greeting_evening_name
    }
    val first = displayName?.trim()?.split(' ')?.firstOrNull()?.takeIf { it.isNotEmpty() }
    return if (first != null) uiText(named, first) else uiText(alone)
}

/** The line under the greeting. */
fun subtitle(workingChats: Int): UiText =
    if (workingChats <= 0) uiText(Res.string.home_subtitle_idle) else uiPlural(Res.plurals.home_subtitle_working, workingChats, workingChats)

private val StateOrder = mapOf("working" to 0, "waiting" to 1, "done" to 2, "idle" to 3)

/** `crewByActivity`: working, then waiting on you, then done, then ready; ties keep the roster's order (Nomi first). */
fun crewByActivity(crew: List<CrewMemberDto>): List<CrewMemberDto> =
    crew.withIndex().sortedWith(compareBy({ StateOrder[it.value.state] ?: StateOrder.size }, { it.index })).map { it.value }

data class HomeUiState(
    val greeting: UiText = UiText.Raw(""),
    val subtitle: UiText = subtitle(0),
    val crew: List<CrewMemberDto> = emptyList(),
    val recent: List<Session> = emptyList(),
    val summary: HomeSummaryDto = HomeSummaryDto(),
    val homeLayout: String = "stage",
    val draft: String = "",
    val sending: Boolean = false,
    val error: UiText? = null,
) {
    val workingCount: Int get() = crew.count { it.state == "working" }
}

private data class HomeExtras(
    val displayName: String? = null,
    val crew: List<CrewMemberDto> = emptyList(),
    val summary: HomeSummaryDto = HomeSummaryDto(),
)

class HomeViewModel(
    private val sessions: SessionRepository,
    private val chats: ChatRepository,
    private val home: HomeApi,
    private val appearance: AppearanceRepository? = null,
    private val hourOfDay: HourOfDay = SystemHourOfDay,
    /** Where files picked in the phone's ask card upload; null leaves the card without Attach. */
    attachments: AttachmentsApi? = null,
    private val log: (String) -> Unit = {},
) : ViewModel() {
    private val form = MutableStateFlow(HomeUiState())
    private val uploads: ComposerUploads? = attachments?.let { ComposerUploads(viewModelScope, it, log) }

    /** Whether the ask card offers Attach. */
    val canAttach: Boolean get() = uploads != null

    /** The files picked for the chat's first message. */
    val files: StateFlow<List<ComposerUpload>> = uploads?.chips ?: MutableStateFlow(emptyList())

    /** "bca-oct-2026.pdf removed · 1 file ready", after a file that didn't make it was taken out. */
    val removedLine: StateFlow<UiText?> = uploads?.removedLine ?: MutableStateFlow(null)

    /** Files picked in the system's picker: each uploads now. */
    fun attach(picked: List<PickedFile>) {
        uploads?.add(picked)
    }

    fun retryFile(key: String) {
        uploads?.retry(key)
    }

    fun removeFile(key: String) {
        uploads?.remove(key)
    }
    private val extras = MutableStateFlow(HomeExtras())
    private val layoutFlow = appearance?.homeLayout ?: MutableStateFlow("stage")

    val state: StateFlow<HomeUiState> =
        combine(form, extras, layoutFlow, sessions.observeAll().map { it.take(6) }) { f, x, layout, recent ->
            val crew = crewByActivity(x.crew).take(HOME_CREW_LIMIT)
            f.copy(
                greeting = greeting(hourOfDay(), x.displayName),
                subtitle = subtitle(crew.count { it.state == "working" }),
                crew = crew,
                recent = recent,
                summary = x.summary,
                homeLayout = layout,
            )
        }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), HomeUiState(greeting = greeting(hourOfDay(), null)))

    init {
        viewModelScope.launch { attempt("refresh chats") { sessions.refresh() } }
        viewModelScope.launch { attempt("load profile") { extras.value = extras.value.copy(displayName = home.profile().displayName) } }
        viewModelScope.launch { attempt("load crew") { extras.value = extras.value.copy(crew = home.crew()) } }
        viewModelScope.launch { attempt("load summary") { extras.value = extras.value.copy(summary = home.summary()) } }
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
        // The ready files go with whatever starts the chat; nothing starts while one is uploading, failed or refused.
        if (current.sending || blockedReason(uploads?.chips?.value.orEmpty()) != null) return
        val typed = message ?: current.draft
        val text = uploads?.message(typed) ?: typed.trim()
        if (text.isEmpty()) return
        // The files in this message stay put (no Remove) until it went or failed.
        val keys = uploads?.hold().orEmpty()
        form.value = current.copy(sending = true, error = null)
        viewModelScope.launch {
            try {
                val id = sessions.create()
                chats.send(id, text)
                uploads?.sent(keys)
                form.value = form.value.copy(draft = if (message == null) "" else form.value.draft, sending = false)
                onStarted(id)
                attempt("refresh chats") { sessions.refresh() }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("home: starting a chat failed: $e")
                form.value = form.value.copy(sending = false, error = MESSAGE_START_FAILED)
            } finally {
                uploads?.release(keys)
            }
        }
    }

    private suspend fun attempt(what: String, block: suspend () -> Unit) {
        try {
            block()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            log("home: $what failed: $e")
        }
    }
}

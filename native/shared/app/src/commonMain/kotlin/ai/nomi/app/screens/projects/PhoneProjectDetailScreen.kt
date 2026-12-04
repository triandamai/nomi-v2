package ai.nomi.app.screens.projects

import ai.nomi.designsystem.i18n.resolve
import ai.nomi.designsystem.i18n.shortMonth
import ai.nomi.designsystem.component.NomiLoadingIndicator
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsPhoneToastRegion
import ai.nomi.designsystem.ds.DsToasts
import ai.nomi.designsystem.ds.ToastKind
import ai.nomi.designsystem.ds.builds.ExportPanel
import ai.nomi.designsystem.ds.mobile.PhoneBackBar
import ai.nomi.designsystem.ds.projects.PhoneAskBar
import ai.nomi.designsystem.ds.projects.PhoneLoadError
import ai.nomi.designsystem.ds.projects.PhoneProjectAlert
import ai.nomi.designsystem.ds.projects.PhoneProjectAlertAction
import ai.nomi.designsystem.ds.projects.PhoneProjectChat
import ai.nomi.designsystem.ds.projects.PhoneProjectDetail
import ai.nomi.designsystem.ds.projects.PhoneProjectDot
import ai.nomi.designsystem.ds.projects.PhoneProjectMenu
import ai.nomi.designsystem.ds.projects.ProjectActions
import ai.nomi.designsystem.ds.projects.ProjectParts
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.network.ProjectDto
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.datetime.TimeZone
import kotlinx.datetime.toLocalDateTime
import kotlin.time.Clock
import kotlin.time.Instant
import ai.nomi.app.resources.Res
import ai.nomi.app.resources.proj_phonepro_action_fix
import ai.nomi.app.resources.proj_phonepro_ask
import ai.nomi.app.resources.proj_phonepro_ask_failed
import ai.nomi.app.resources.proj_phonepro_back
import ai.nomi.app.resources.proj_phonepro_changing
import ai.nomi.app.resources.proj_phonepro_chat_own
import ai.nomi.app.resources.proj_phonepro_deploy_number
import ai.nomi.app.resources.proj_phonepro_files_many
import ai.nomi.app.resources.proj_phonepro_files_one
import ai.nomi.app.resources.proj_phonepro_live_word
import ai.nomi.app.resources.proj_phonepro_part_none
import ai.nomi.app.resources.proj_phonepro_part_unknown
import ai.nomi.app.resources.proj_phonepro_part_url_none
import ai.nomi.app.resources.proj_phonepro_stack_static
import ai.nomi.app.resources.proj_phonepro_status_failed
import ai.nomi.app.resources.proj_phonepro_time_days
import ai.nomi.app.resources.proj_phonepro_time_hours
import ai.nomi.app.resources.proj_phonepro_time_minutes
import ai.nomi.app.resources.proj_phonepro_time_now
import ai.nomi.app.resources.proj_phonepro_time_weeks
import org.jetbrains.compose.resources.stringResource
import ai.nomi.app.resources.proj_detail_loading
import ai.nomi.app.resources.ws_schema_data

// A project on a phone: the `phone.current && selected` branch of frontend-new `(app)/projects/+page.svelte`, with its adapters (`lib/projects/about.ts`)
// ported for what native knows of a project. Native has no per-project overview (the live deploy's time, the failed deploy's number, the people who can
// open it, its other chats), so the words that need them fall back as the web's do without them and the Members row and moved chats aren't drawn.

private val ErrorSide = 16.dp
private const val MILLIS_PER_MINUTE = 60_000L
private const val MINUTES_PER_HOUR = 60L
private const val HOURS_PER_DAY = 24L
private const val DAYS_PER_WEEK = 7L
private const val DAYS_PER_MONTH = 30L

private val BACK: String

    @Composable get() = stringResource(Res.string.proj_phonepro_back)
private val ASK: String
    @Composable get() = stringResource(Res.string.proj_phonepro_ask)
private val STATUS_FAILED: String
    @Composable get() = stringResource(Res.string.proj_phonepro_status_failed)
private val LIVE_WORD: String
    @Composable get() = stringResource(Res.string.proj_phonepro_live_word)
private val ASK_FAILED: String
    @Composable get() = stringResource(Res.string.proj_phonepro_ask_failed)
private val ACTION_FIX: String
    @Composable get() = stringResource(Res.string.proj_phonepro_action_fix)
private val CHAT_OWN: String
    @Composable get() = stringResource(Res.string.proj_phonepro_chat_own)
private val PART_UNKNOWN: String
    @Composable get() = stringResource(Res.string.proj_phonepro_part_unknown)
private val PART_NONE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_part_none)
private val PART_URL_NONE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_part_url_none)
private val FILES_ONE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_files_one)
private val STACK_STATIC: String
    @Composable get() = stringResource(Res.string.proj_phonepro_stack_static)
private const val STACK_SEPARATOR = " · "
private val TIME_NOW: String
    @Composable get() = stringResource(Res.string.proj_phonepro_time_now)
private val STACKS = mapOf("sveltekit" to "SvelteKit", "react" to "React", "vue" to "Vue", "astro" to "Astro")
private const val STACK_STATIC_KEY = "static"

/** `ago`: how long ago [iso] was in the short form: now, 5m, 2h, 3d, 2w, then "2 Aug". */
@Composable
internal fun shortAgo(iso: String, nowMs: Long): String {
    val then = runCatching { Instant.parse(iso) }.getOrNull() ?: return iso
    val minutes = (nowMs - then.toEpochMilliseconds()) / MILLIS_PER_MINUTE
    val hours = minutes / MINUTES_PER_HOUR
    val days = hours / HOURS_PER_DAY
    return when {
        minutes < 1 -> TIME_NOW
        hours < 1 -> stringResource(Res.string.proj_phonepro_time_minutes, minutes)
        days < 1 -> stringResource(Res.string.proj_phonepro_time_hours, hours)
        days < DAYS_PER_WEEK -> stringResource(Res.string.proj_phonepro_time_days, days)
        days < DAYS_PER_MONTH -> stringResource(Res.string.proj_phonepro_time_weeks, days / DAYS_PER_WEEK)
        else -> then.toLocalDateTime(TimeZone.currentSystemDefault()).let { date -> "${date.day} ${shortMonth(date.month.ordinal + 1).orEmpty()}" }
    }
}

/** The deploy that's live: the card's count of deploys, never 0 (the web's `card.deploys || null`). */
private fun ProjectDto.liveNumber(): Long? = deploysCount?.takeIf { it > 0 && deployUrl != null }

/** "live · deploy #14" beside the live dot, for a project with an address (the web's `liveLine`; native doesn't read when it went live). */
@Composable
private fun ProjectDto.liveLine(): String? =
    if (deployUrl == null) null else listOfNotNull(LIVE_WORD, liveNumber()?.let { stringResource(Res.string.proj_phonepro_deploy_number, it) }).joinToString(STACK_SEPARATOR)

/** The state under the name (the web's `detailLine`): the failed deploy, Koda changing a live app, the live line, else the card's footer. */
@Composable
internal fun ProjectDto.detailLine(nowMs: Long): String = when (state()) {
    ProjectState.Failed -> phoneDetail() ?: STATUS_FAILED
    ProjectState.Working -> if (deployUrl != null) liveNumber()?.let { stringResource(Res.string.proj_phonepro_changing, it) } ?: meta(nowMs) else liveLine() ?: meta(nowMs)
    else -> liveLine() ?: meta(nowMs)
}

private fun ProjectDto.dot() = when (state()) {
    ProjectState.Live -> PhoneProjectDot.Live
    ProjectState.Failed -> PhoneProjectDot.Failed
    ProjectState.Working -> PhoneProjectDot.Working
    ProjectState.Idle -> PhoneProjectDot.Idle
}

/** "What's in this project" from what the list gives (the web's `panelParts`); the people who can open it aren't known, so no Members row. */
@Composable
internal fun ProjectDto.parts(): ProjectParts = ProjectParts(
    code = filesCount?.let { files ->
        listOfNotNull(if (files == 1L) FILES_ONE else stringResource(Res.string.proj_phonepro_files_many, files), stack?.let { if (it == STACK_STATIC_KEY) STACK_STATIC else STACKS[it] ?: it }).joinToString(STACK_SEPARATOR)
    } ?: PART_UNKNOWN,
    url = host() ?: PART_URL_NONE,
    data = when (backend) {
        "relay" -> "Relay"
        "drizzle" -> "Postgres"
        null -> PART_NONE
        else -> backend.orEmpty()
    },
    deploys = deploysCount?.let { if (it == 0L) PART_NONE else it.toString() } ?: PART_UNKNOWN,
)

// Ages use the web's short form ("4h", "2w", "2 Aug"), which `ai.nomi.core.timeAgo` ("4h ago", "yesterday") does not give, so `shortAgo` stays.

/** The project screen over what `ProjectsViewModel` reads: the project when it's there, else a back bar over the wait or the reason. */
@Composable
fun PhoneProjectDetailScreen(
    viewModel: ProjectsViewModel,
    projectId: String,
    onBack: () -> Unit,
    onOpenChat: (String) -> Unit,
    webUrl: String?,
    modifier: Modifier = Modifier,
) {
    val state by viewModel.uiState.collectAsStateWithLifecycle()
    PhoneProjectDetailContent(state, projectId, onBack, onOpenChat, viewModel::ask, viewModel::refresh, webUrl, modifier)
}

@Composable
fun PhoneProjectDetailContent(
    state: ProjectsUiState,
    projectId: String,
    onBack: () -> Unit,
    onOpenChat: (String) -> Unit,
    onAsk: (sessionId: String, text: String, onFailed: () -> Unit) -> Unit,
    onRetry: (() -> Unit)?,
    webUrl: String?,
    modifier: Modifier = Modifier,
    nowMs: Long = Clock.System.now().toEpochMilliseconds(),
) {
    val project = (state as? ProjectsUiState.Ready)?.projects?.firstOrNull { it.id == projectId }
    // Moved or deleted since the list was read: nothing left to show, so back to the list.
    LaunchedEffect(state is ProjectsUiState.Ready && project == null) { if (state is ProjectsUiState.Ready && project == null) onBack() }
    val toasts = remember { DsToasts() }
    Box(modifier.fillMaxSize().background(Ds.bg).statusBarsPadding().navigationBarsPadding().imePadding()) {
    Column(Modifier.fillMaxSize()) {
        when {
            project != null -> Detail(project, onBack, onOpenChat, onAsk, toasts, webUrl, nowMs)
            state is ProjectsUiState.Error -> {
                PhoneBackBar(BACK, onBack)
                Box(Modifier.padding(horizontal = ErrorSide)) { PhoneLoadError(state.message.resolve(), onRetry = onRetry) }
            }
            else -> {
                PhoneBackBar(BACK, onBack)
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { NomiLoadingIndicator(contentDescription = stringResource(Res.string.proj_detail_loading)) }
            }
        }
    }
    DsPhoneToastRegion(toasts, Modifier.align(Alignment.TopCenter))
    }
}

@Composable
private fun Detail(project: ProjectDto, onBack: () -> Unit, onOpenChat: (String) -> Unit, onAsk: (String, String, () -> Unit) -> Unit, toasts: DsToasts, webUrl: String?, nowMs: Long) {
    val uri = LocalUriHandler.current
    var menuOpen by rememberSaveable { mutableStateOf(false) }
    var exporting by rememberSaveable { mutableStateOf(false) }
    var question by rememberSaveable { mutableStateOf("") }
    val askFailed = ASK_FAILED
    val chat = project.sessionId.takeIf { it.isNotBlank() }?.let { id -> { onOpenChat(id) } }
    val visit = project.deployUrl?.let { url -> { _: String -> runCatching { uri.openUri(url) }; Unit } }
    val export = webUrl?.let { { exporting = true } }
    val failed = project.state() == ProjectState.Failed
    PhoneProjectDetail(
        name = project.name,
        tone = toneFor(project.name),
        status = project.detailLine(nowMs),
        dot = project.dot(),
        parts = project.parts(),
        chats = if (chat == null) emptyList() else listOf(PhoneProjectChat(CHAT_OWN, shortAgo(project.updatedAt, nowMs), chat)),
        backLabel = BACK,
        onBack = onBack,
        onOpenWorkspace = chat,
        alert = if (failed) {
            PhoneProjectAlert(STATUS_FAILED, project.phoneDetail(), chat?.let { PhoneProjectAlertAction(ACTION_FIX, it, Lucide.Wrench) })
        } else {
            null
        },
        url = project.host(),
        onVisit = visit,
        onExport = export,
        onMore = { menuOpen = true },
        ask = if (chat != null) ({ PhoneAskBar(placeholder = ASK, value = question, onValueChange = { question = it }, onSend = { text -> onAsk(project.sessionId, text) { if (question.isBlank()) question = text; toasts.show(ToastKind.Error, askFailed) } }) }) else null,
    )
    DsBottomSheet(menuOpen, { menuOpen = false }, project.name, subtitle = project.detailLine(nowMs)) {
        PhoneProjectMenu(
            ProjectActions(onOpen = chat, onVisit = project.deployUrl?.let { url -> { runCatching { uri.openUri(url) }; Unit } }, onExport = export),
            live = project.state() == ProjectState.Live,
            onPick = { menuOpen = false },
        )
    }
    if (webUrl != null) {
        DsBottomSheet(exporting, { exporting = false }, project.name, header = { close ->
            ExportPanel(
                project = project.name,
                repo = project.filesCount?.let { if (it == 1L) FILES_ONE else stringResource(Res.string.proj_phonepro_files_many, it) } ?: PART_UNKNOWN,
                onPush = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/session/${project.sessionId}") } },
                onDownload = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/${project.id}/api/export/zip") } },
                onClose = close,
                database = project.backend?.let { stringResource(Res.string.ws_schema_data, if (it == "relay") "Relay" else "PostgreSQL") },
            )
        }) {}
    }
}

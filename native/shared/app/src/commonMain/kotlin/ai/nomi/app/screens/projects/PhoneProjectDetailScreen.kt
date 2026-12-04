package ai.nomi.app.screens.projects

import androidx.compose.animation.togetherWith

import ai.nomi.core.fill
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

// A project on a phone: the `phone.current && selected` branch of frontend-new `(app)/projects/+page.svelte`, with its adapters (`lib/projects/about.ts`)
// ported for what native knows of a project. Native has no per-project overview (the live deploy's time, the failed deploy's number, the people who can
// open it, its other chats), so the words that need them fall back as the web's do without them and the Members row and moved chats aren't drawn.

private val ErrorSide = 16.dp
private const val MILLIS_PER_MINUTE = 60_000L
private const val MINUTES_PER_HOUR = 60L
private const val HOURS_PER_DAY = 24L
private const val DAYS_PER_WEEK = 7L
private const val DAYS_PER_MONTH = 30L

private const val BACK = "Projects" // nav_projects
private const val ASK = "Ask Koda to change something" // projects_phone_ask
private const val STATUS_FAILED = "Deploy failed" // projects_status_failed
private const val CHANGING = "Koda is changing it · #%d stays live" // projects_detail_changing
private const val LIVE_WORD = "live" // projects_live_word
private const val DEPLOY_NUMBER = "deploy #%d" // projects_deploy
private const val ASK_FAILED = "That didn’t go through. Try again." // action_failed
private const val ACTION_FIX = "Ask Koda to fix" // projects_action_fix
private const val CHAT_OWN = "Building it with Koda" // projects_chat_own
private const val PART_UNKNOWN = "couldn’t be read" // projects_part_unknown
private const val PART_NONE = "none yet" // projects_part_none
private const val PART_URL_NONE = "after the first deploy" // projects_part_url_none
private const val FILES_ONE = "1 file" // projects_files_one
private const val FILES_MANY = "%d files" // projects_files
private const val STACK_STATIC = "static site" // projects_stack_static
private const val STACK_SEPARATOR = " · "
private const val TIME_NOW = "now" // time_now
private const val TIME_MINUTES = "%dm" // time_minutes
private const val TIME_HOURS = "%dh" // time_hours
private const val TIME_DAYS = "%dd" // time_days
private const val TIME_WEEKS = "%dw" // time_weeks
private const val TIME_DATE = "%d %s" // the sidebar's "2 Aug"
private val MONTHS = listOf("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")
private val STACKS = mapOf("sveltekit" to "SvelteKit", "react" to "React", "vue" to "Vue", "astro" to "Astro", "static" to STACK_STATIC)

/** `ago`: how long ago [iso] was in the short form: now, 5m, 2h, 3d, 2w, then "2 Aug". */
internal fun shortAgo(iso: String, nowMs: Long): String {
    val then = runCatching { Instant.parse(iso) }.getOrNull() ?: return iso
    val minutes = (nowMs - then.toEpochMilliseconds()) / MILLIS_PER_MINUTE
    val hours = minutes / MINUTES_PER_HOUR
    val days = hours / HOURS_PER_DAY
    return when {
        minutes < 1 -> TIME_NOW
        hours < 1 -> TIME_MINUTES.fill(minutes)
        days < 1 -> TIME_HOURS.fill(hours)
        days < DAYS_PER_WEEK -> TIME_DAYS.fill(days)
        days < DAYS_PER_MONTH -> TIME_WEEKS.fill(days / DAYS_PER_WEEK)
        else -> then.toLocalDateTime(TimeZone.currentSystemDefault()).let { TIME_DATE.fill(it.day, MONTHS[it.month.ordinal]) }
    }
}

/** The deploy that's live: the card's count of deploys, never 0 (the web's `card.deploys || null`). */
private fun ProjectDto.liveNumber(): Long? = deploysCount?.takeIf { it > 0 && deployUrl != null }

/** "live · deploy #14" beside the live dot, for a project with an address (the web's `liveLine`; native doesn't read when it went live). */
private fun ProjectDto.liveLine(): String? =
    if (deployUrl == null) null else listOfNotNull(LIVE_WORD, liveNumber()?.let { DEPLOY_NUMBER.fill(it) }).joinToString(STACK_SEPARATOR)

/** The state under the name (the web's `detailLine`): the failed deploy, Koda changing a live app, the live line, else the card's footer. */
internal fun ProjectDto.detailLine(nowMs: Long): String = when (state()) {
    ProjectState.Failed -> phoneDetail() ?: STATUS_FAILED
    ProjectState.Working -> if (deployUrl != null) liveNumber()?.let { CHANGING.fill(it) } ?: meta(nowMs) else liveLine() ?: meta(nowMs)
    else -> liveLine() ?: meta(nowMs)
}

private fun ProjectDto.dot() = when (state()) {
    ProjectState.Live -> PhoneProjectDot.Live
    ProjectState.Failed -> PhoneProjectDot.Failed
    ProjectState.Working -> PhoneProjectDot.Working
    ProjectState.Idle -> PhoneProjectDot.Idle
}

/** "What's in this project" from what the list gives (the web's `panelParts`); the people who can open it aren't known, so no Members row. */
internal fun ProjectDto.parts(): ProjectParts = ProjectParts(
    code = filesCount?.let { files ->
        listOfNotNull(if (files == 1L) FILES_ONE else FILES_MANY.fill(files), stack?.let { STACKS[it] ?: it }).joinToString(STACK_SEPARATOR)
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
    val stage = when {
        project != null -> 2
        state is ProjectsUiState.Error -> 1
        else -> 0
    }
    val enter = androidx.compose.animation.fadeIn(ai.nomi.designsystem.ds.DsMotion.effects())
    val exit = androidx.compose.animation.fadeOut(ai.nomi.designsystem.ds.DsMotion.fast())
    androidx.compose.animation.AnimatedContent(
        targetState = stage,
        transitionSpec = { enter togetherWith exit },
        label = "project-detail-stage",
    ) { shown ->
        Column(Modifier.fillMaxSize()) {
            when (shown) {
                2 -> if (project != null) Detail(project, onBack, onOpenChat, onAsk, toasts, webUrl, nowMs)
                1 -> {
                    PhoneBackBar(BACK, onBack)
                    Box(Modifier.padding(horizontal = ErrorSide)) {
                        PhoneLoadError((state as? ProjectsUiState.Error)?.message.orEmpty(), onRetry = onRetry)
                    }
                }
                else -> {
                    PhoneBackBar(BACK, onBack)
                    ai.nomi.designsystem.ds.ProjectDetailShimmer()
                }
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
        ask = if (chat != null) ({ PhoneAskBar(placeholder = ASK, value = question, onValueChange = { question = it }, onSend = { text -> onAsk(project.sessionId, text) { if (question.isBlank()) question = text; toasts.show(ToastKind.Error, ASK_FAILED) } }) }) else null,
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
                repo = project.filesCount?.let { if (it == 1L) FILES_ONE else FILES_MANY.fill(it) } ?: PART_UNKNOWN,
                onPush = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/session/${project.sessionId}") } },
                onDownload = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/${project.id}/api/export/zip") } },
                onClose = close,
                database = project.backend?.let { if (it == "relay") "Relay · schema and data" else "PostgreSQL · schema and data" },
            )
        }) {}
    }
}

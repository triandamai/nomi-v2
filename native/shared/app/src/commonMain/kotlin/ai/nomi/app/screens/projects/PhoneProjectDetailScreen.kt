package ai.nomi.app.screens.projects

import ai.nomi.core.fill
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsPhoneToastRegion
import ai.nomi.designsystem.ds.DsToasts
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.ToastKind
import ai.nomi.designsystem.ds.projects.PHONE_LIST_ROW_CHEVRON_TAG
import ai.nomi.designsystem.ds.projects.PHONE_PROJECT_DETAIL_TAG
import ai.nomi.designsystem.ds.projects.PHONE_PROJECT_DOT_TAG
import ai.nomi.designsystem.ds.projects.PHONE_PROJECT_PART_TAG
import ai.nomi.designsystem.ds.projects.PHONE_PROJECT_TILE_TAG
import ai.nomi.designsystem.ds.projects.PhoneProjectDot
import ai.nomi.designsystem.ds.projects.PhoneProjectMenu
import ai.nomi.designsystem.ds.projects.ProjectActions
import ai.nomi.designsystem.ds.projects.ProjectParts
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvMotion
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvSkeleton
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvTouchFloor
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.tabular
import ai.nomi.network.ProjectDto
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.time.Clock
import kotlin.time.Instant
import kotlinx.datetime.TimeZone
import kotlinx.datetime.toLocalDateTime

private val ErrorSide = 16.dp
private val Hairline = 1.dp
private val HeroTileSize = 56.dp
private val PartRowHeight = 52.dp
private val StatusDotSize = 7.dp
private val KeyWidth = 76.dp
private const val MILLIS_PER_MINUTE = 60_000L
private const val MINUTES_PER_HOUR = 60L
private const val HOURS_PER_DAY = 24L
private const val DAYS_PER_WEEK = 7L
private const val DAYS_PER_MONTH = 30L

private const val BACK = "Projects"
private const val ASK = "Ask Koda to change something"
private const val SEND = "Send"
private const val STATUS_FAILED = "Deploy failed"
private const val CHANGING = "Koda is changing it · #%d stays live"
private const val LIVE_WORD = "live"
private const val DEPLOY_NUMBER = "deploy #%d"
private const val ASK_FAILED = "That didn’t go through. Try again."
private const val ACTION_FIX = "Ask Koda to fix"
private const val OPEN_WORKSPACE = "Open workspace"
private const val VISIT = "Visit"
private const val EXPORT = "Export"
private const val PARTS_TITLE = "WHAT’S IN THIS PROJECT"
private const val CHATS_TITLE = "CHATS IN THIS PROJECT"
private const val CHAT_OWN = "Building it with Koda"
private const val PART_UNKNOWN = "couldn’t be read"
private const val PART_NONE = "none yet"
private const val PART_URL_NONE = "after the first deploy"
private const val FILES_ONE = "1 file"
private const val FILES_MANY = "%d files"
private const val STACK_STATIC = "static site"
private const val STACK_SEPARATOR = " · "
private const val TIME_NOW = "now"
private const val TIME_MINUTES = "%dm"
private const val TIME_HOURS = "%dh"
private const val TIME_DAYS = "%dd"
private const val TIME_WEEKS = "%dw"
private const val TIME_DATE = "%d %s"
private const val LOAD_ERROR_TITLE = "Couldn’t load your projects"
private const val LOAD_ERROR_BODY = "Your apps are still live; only this list failed."
private const val RETRY = "Retry"
private val MONTHS = listOf("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")
private val STACKS = mapOf("sveltekit" to "SvelteKit", "react" to "React", "vue" to "Vue", "astro" to "Astro", "static" to STACK_STATIC)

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

private fun ProjectDto.liveNumber(): Long? = deploysCount?.takeIf { it > 0 && deployUrl != null }

private fun ProjectDto.liveLine(): String? =
    if (deployUrl == null) null else listOfNotNull(LIVE_WORD, liveNumber()?.let { DEPLOY_NUMBER.fill(it) }).joinToString(STACK_SEPARATOR)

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
    LaunchedEffect(state is ProjectsUiState.Ready && project == null) {
        if (state is ProjectsUiState.Ready && project == null) onBack()
    }
    val toasts = remember { DsToasts() }
    Box(modifier.fillMaxSize().background(Nv.bg).statusBarsPadding().navigationBarsPadding().imePadding()) {
        val stage = when {
            project != null -> 2
            state is ProjectsUiState.Error -> 1
            else -> 0
        }
        val enter = fadeIn(NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut))
        val exit = fadeOut(NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut))
        AnimatedContent(
            targetState = stage,
            transitionSpec = { enter togetherWith exit },
            label = "project-detail-stage",
        ) { shown ->
            Column(Modifier.fillMaxSize()) {
                when (shown) {
                    2 -> if (project != null) Detail(project, onBack, onOpenChat, onAsk, toasts, webUrl, nowMs)
                    1 -> {
                        NvDetailBackBar(BACK, onBack)
                        Column(
                            Modifier.padding(horizontal = ErrorSide, vertical = 12.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            NvStateBanner(
                                kind = NvStateKind.Error,
                                title = LOAD_ERROR_TITLE,
                                body = LOAD_ERROR_BODY,
                                actionLabel = onRetry?.let { RETRY },
                                onAction = onRetry,
                            )
                            Text(
                                text = (state as? ProjectsUiState.Error)?.message.orEmpty(),
                                style = NvType.monoSm,
                                color = Nv.text3,
                                modifier = Modifier.padding(horizontal = 4.dp),
                            )
                        }
                    }
                    else -> {
                        NvDetailBackBar(BACK, onBack)
                        NvDetailShimmer()
                    }
                }
            }
        }
        DsPhoneToastRegion(toasts, Modifier.align(Alignment.TopCenter))
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Detail(
    project: ProjectDto,
    onBack: () -> Unit,
    onOpenChat: (String) -> Unit,
    onAsk: (String, String, () -> Unit) -> Unit,
    toasts: DsToasts,
    webUrl: String?,
    nowMs: Long,
) {
    val uri = LocalUriHandler.current
    var menuOpen by rememberSaveable { mutableStateOf(false) }
    var exporting by rememberSaveable { mutableStateOf(false) }
    var question by rememberSaveable { mutableStateOf("") }
    val chat = project.sessionId.takeIf { it.isNotBlank() }?.let { id -> { onOpenChat(id) } }
    val visit = project.deployUrl?.let { url -> { _: String -> runCatching { uri.openUri(url) }; Unit } }
    val export = webUrl?.let { { exporting = true } }
    val failed = project.state() == ProjectState.Failed
    val dot = project.dot()
    val statusLine = project.detailLine(nowMs)
    val parts = project.parts()
    val host = project.host()

    Column(
        Modifier
            .fillMaxSize()
            .background(Nv.bg)
            .testTag(PHONE_PROJECT_DETAIL_TAG)
            .semantics { contentDescription = project.name },
    ) {
        NvDetailBackBar(
            label = BACK,
            onBack = onBack,
            trailing = {
                Box(
                    Modifier
                        .size(NvTouchFloor)
                        .clip(NvShapes.sm)
                        .clickable(role = Role.Button) { menuOpen = true }
                        .semantics { contentDescription = "${project.name} actions" },
                    contentAlignment = Alignment.Center,
                ) {
                    DsIcon(Lucide.Ellipsis, 20.dp, Nv.text)
                }
            },
        )
        Column(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(18.dp),
        ) {
            NvProjectHeroCard(name = project.name, status = statusLine, dot = dot)

            if (failed) {
                Column(
                    Modifier
                        .fillMaxWidth()
                        .nvCardSurface(
                            shape = NvShapes.lg,
                            fill = Nv.dangerSoft,
                            borderColor = Nv.danger.copy(alpha = 0.30f),
                            showSpecular = false,
                        )
                        .semantics { liveRegion = LiveRegionMode.Polite }
                        .padding(14.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Text(
                        text = STATUS_FAILED,
                        style = NvType.body.copy(fontWeight = FontWeight.SemiBold),
                        color = Nv.danger,
                    )
                    project.phoneDetail()?.let { detail ->
                        Text(
                            text = detail,
                            style = NvType.monoSm,
                            color = Nv.text2,
                        )
                    }
                    if (chat != null) {
                        NvButton(
                            label = ACTION_FIX,
                            onClick = chat,
                            variant = NvButtonVariant.Danger,
                            size = NvButtonSize.Md,
                            fullWidth = true,
                            leadingIcon = Lucide.Wrench,
                        )
                    }
                }
            }

            if (chat != null || (host != null && visit != null)) {
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    if (chat != null) {
                        NvButton(
                            label = OPEN_WORKSPACE,
                            onClick = chat,
                            modifier = Modifier.weight(1f),
                            variant = NvButtonVariant.Primary,
                            size = NvButtonSize.Lg,
                            fullWidth = true,
                            trailingIcon = Lucide.ArrowRight,
                        )
                    }
                    if (host != null && visit != null) {
                        NvButton(
                            label = VISIT,
                            onClick = { visit(host) },
                            variant = NvButtonVariant.Secondary,
                            size = NvButtonSize.Lg,
                            trailingIcon = Lucide.ArrowUpRight,
                        )
                    }
                }
            }

            NvProjectPartsCard(parts = parts, onExport = export)

            if (chat != null) {
                NvProjectChatsCard(
                    title = CHAT_OWN,
                    age = shortAgo(project.updatedAt, nowMs),
                    onOpen = chat,
                )
            }
        }
        if (chat != null) {
            NvPhoneAskBar(
                placeholder = ASK,
                value = question,
                onValueChange = { question = it },
                onSend = { text ->
                    onAsk(project.sessionId, text) {
                        if (question.isBlank()) question = text
                        toasts.show(ToastKind.Error, ASK_FAILED)
                    }
                },
            )
        }
    }

    if (menuOpen) {
        ModalBottomSheet(
            onDismissRequest = { menuOpen = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = Nv.elevated,
            shape = NvShapes.sheet,
            dragHandle = {
                Box(Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 6.dp), contentAlignment = Alignment.Center) {
                    Box(Modifier.width(36.dp).height(4.dp).background(Nv.borderStrong, NvShapes.pill))
                }
            },
        ) {
            Column(
                Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 16.dp).padding(bottom = 20.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(project.name, style = NvType.title, color = Nv.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(statusLine, style = NvType.meta.tabular(), color = Nv.text3, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
                PhoneProjectMenu(
                    ProjectActions(
                        onOpen = chat,
                        onVisit = project.deployUrl?.let { url -> { runCatching { uri.openUri(url) }; Unit } },
                        onExport = export,
                    ),
                    live = project.state() == ProjectState.Live,
                    onPick = { menuOpen = false },
                )
            }
        }
    }
    if (webUrl != null && exporting) {
        ModalBottomSheet(
            onDismissRequest = { exporting = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = Nv.elevated,
            shape = NvShapes.sheet,
            dragHandle = {
                Box(Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 6.dp), contentAlignment = Alignment.Center) {
                    Box(Modifier.width(36.dp).height(4.dp).background(Nv.borderStrong, NvShapes.pill))
                }
            },
        ) {
            Box(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 16.dp).padding(bottom = 20.dp)) {
                NvExportPanel(
                    project = project.name,
                    repo = project.filesCount?.let { if (it == 1L) FILES_ONE else FILES_MANY.fill(it) } ?: PART_UNKNOWN,
                    database = project.backend?.let { if (it == "relay") "Relay · schema and data" else "PostgreSQL · schema and data" },
                    onPush = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/session/${project.sessionId}") } },
                    onDownload = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/${project.id}/api/export/zip") } },
                    onClose = { exporting = false },
                )
            }
        }
    }
}

@Composable
private fun NvDetailBackBar(
    label: String,
    onBack: () -> Unit,
    trailing: (@Composable () -> Unit)? = null,
) {
    Column(Modifier.fillMaxWidth().background(Nv.bg)) {
        Row(
            Modifier
                .fillMaxWidth()
                .height(52.dp)
                .padding(horizontal = 8.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier
                    .heightIn(min = NvTouchFloor)
                    .clip(NvShapes.sm)
                    .clickable(role = Role.Button, onClick = onBack)
                    .padding(horizontal = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.ChevronLeft, 20.dp, Nv.text2)
                Text(label, style = NvType.control.copy(fontSize = 15.sp, fontWeight = FontWeight.Medium), color = Nv.text)
            }
            trailing?.invoke()
        }
        Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
    }
}

@Composable
private fun NvProjectHeroCard(name: String, status: String, dot: PhoneProjectDot) {
    val (tileBg, tileEdge, tileInk, dotColor) = when (dot) {
        PhoneProjectDot.Live -> listOf(Nv.accentSoft, Nv.accent.copy(alpha = 0.25f), Nv.accentText, Nv.accent)
        PhoneProjectDot.Failed -> listOf(Nv.dangerSoft, Nv.danger.copy(alpha = 0.30f), Nv.danger, Nv.danger)
        PhoneProjectDot.Working -> listOf(Nv.warnSoft, Nv.warn.copy(alpha = 0.30f), Nv.warn, Nv.warn)
        PhoneProjectDot.Idle -> listOf(Nv.surface2, Nv.border, Nv.text2, Nv.text3)
    }
    Row(
        Modifier
            .fillMaxWidth()
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
            .padding(16.dp),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .testTag(PHONE_PROJECT_TILE_TAG)
                .size(HeroTileSize)
                .clip(NvShapes.lg)
                .background(tileBg, NvShapes.lg)
                .border(Hairline, tileEdge, NvShapes.lg),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = name.take(1).uppercase(),
                style = NvType.title.copy(fontSize = 22.sp, lineHeight = 26.sp, fontWeight = FontWeight.SemiBold),
                color = tileInk,
            )
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                text = name,
                style = NvType.title.copy(fontSize = 20.sp, lineHeight = 24.sp, letterSpacing = (-0.3f).sp),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.semantics { heading() },
            )
            Row(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    Modifier
                        .size(StatusDotSize)
                        .clip(CircleShape)
                        .background(dotColor)
                        .testTag(PHONE_PROJECT_DOT_TAG),
                )
                Text(
                    text = status,
                    style = NvType.meta.tabular(),
                    color = Nv.text2,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }
}

private data class NvPartEntry(val icon: NomiGlyph, val key: String, val value: String, val isCode: Boolean = false)

@Composable
private fun NvProjectPartsCard(parts: ProjectParts, onExport: (() -> Unit)?) {
    val rows = listOfNotNull(
        NvPartEntry(Lucide.GitBranch, "Code", parts.code, isCode = true),
        NvPartEntry(Lucide.Globe, "URL", parts.url),
        NvPartEntry(Lucide.Database, "Data", parts.data),
        NvPartEntry(Lucide.Rocket, "Deploys", parts.deploys),
        parts.members?.let { NvPartEntry(Lucide.Users, "Members", it) },
    )
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(
            text = PARTS_TITLE,
            style = NvType.meta.copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.4.sp),
            color = Nv.text3,
            modifier = Modifier.padding(horizontal = 2.dp).semantics { heading() },
        )
        Column(
            Modifier
                .fillMaxWidth()
                .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true),
        ) {
            rows.forEachIndexed { index, row ->
                Row(
                    Modifier
                        .testTag(PHONE_PROJECT_PART_TAG)
                        .fillMaxWidth()
                        .height(PartRowHeight)
                        .padding(horizontal = 14.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsIcon(row.icon, 16.dp, Nv.text3)
                    Text(
                        text = row.key,
                        style = NvType.control,
                        color = Nv.text,
                        modifier = Modifier.width(KeyWidth),
                    )
                    Text(
                        text = row.value,
                        style = NvType.monoSm.tabular(),
                        color = Nv.text2,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (row.isCode && onExport != null) {
                        NvButton(
                            label = EXPORT,
                            onClick = onExport,
                            variant = NvButtonVariant.Secondary,
                            size = NvButtonSize.Sm,
                            leadingIcon = Lucide.Download,
                        )
                    }
                }
                if (index < rows.lastIndex) {
                    Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
                }
            }
        }
    }
}

@Composable
private fun NvProjectChatsCard(title: String, age: String, onOpen: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 2.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = CHATS_TITLE,
                style = NvType.meta.copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.4.sp),
                color = Nv.text3,
                modifier = Modifier.semantics { heading() },
            )
            Text(text = "1", style = NvType.meta.tabular(), color = Nv.text3)
        }
        Row(
            Modifier
                .fillMaxWidth()
                .height(PartRowHeight)
                .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
                .clickable(role = Role.Button, onClick = onOpen)
                .padding(horizontal = 14.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Mascot(Crew.Koda, 20.dp)
            Text(
                text = title,
                style = NvType.body.copy(fontWeight = FontWeight.Medium),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            Text(text = age, style = NvType.meta.tabular(), color = Nv.text3)
            DsIcon(Lucide.ChevronRight, 16.dp, Nv.text3, Modifier.testTag(PHONE_LIST_ROW_CHEVRON_TAG))
        }
    }
}

@Composable
private fun NvPhoneAskBar(
    placeholder: String,
    value: String,
    onValueChange: (String) -> Unit,
    onSend: (String) -> Unit,
) {
    val requester = remember { FocusRequester() }
    val focusManager = LocalFocusManager.current
    val keyboard = LocalSoftwareKeyboardController.current
    var focused by remember { mutableStateOf(false) }

    fun send() {
        val trimmed = value.trim()
        if (trimmed.isEmpty()) return
        onValueChange("")
        keyboard?.hide()
        focusManager.clearFocus()
        onSend(trimmed)
    }

    Column(Modifier.fillMaxWidth().background(Nv.bg)) {
        Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
        Box(Modifier.padding(horizontal = 16.dp, vertical = 9.dp)) {
            Row(
                Modifier
                    .fillMaxWidth()
                    .heightIn(min = 50.dp)
                    .nvCardSurface(
                        shape = NvShapes.pill,
                        fill = Nv.surface,
                        borderColor = if (focused) Nv.accent else Nv.borderStrong,
                        showSpecular = true,
                    )
                    .clickable(interactionSource = null, indication = null) { requester.requestFocus() }
                    .padding(start = 14.dp, end = 6.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Mascot(Crew.Koda, 20.dp)
                Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                    if (value.isEmpty()) {
                        Text(
                            text = placeholder,
                            style = NvType.body,
                            color = Nv.text3,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    BasicTextField(
                        value = value,
                        onValueChange = onValueChange,
                        modifier = Modifier
                            .fillMaxWidth()
                            .focusRequester(requester)
                            .onFocusChanged { focused = it.isFocused }
                            .semantics { contentDescription = placeholder }
                            .onPreviewKeyEvent {
                                val enter = it.key == Key.Enter && it.type == KeyEventType.KeyDown
                                if (enter) send()
                                enter
                            },
                        textStyle = NvType.body.copy(fontSize = 15.sp, color = Nv.text),
                        cursorBrush = SolidColor(Nv.accent),
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
                        keyboardActions = KeyboardActions(onSend = { send() }),
                    )
                }
                if (value.isNotBlank()) {
                    Box(
                        Modifier
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(Nv.accent)
                            .clickable(role = Role.Button, onClick = ::send)
                            .semantics { contentDescription = SEND },
                        contentAlignment = Alignment.Center,
                    ) {
                        DsIcon(Lucide.ArrowUp, 18.dp, Nv.accentInk)
                    }
                }
            }
        }
    }
}

@Composable
private fun NvDetailShimmer() {
    Column(
        Modifier
            .fillMaxWidth()
            .padding(16.dp)
            .semantics {
                contentDescription = "Loading a project"
                liveRegion = LiveRegionMode.Polite
            },
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Row(
            Modifier
                .fillMaxWidth()
                .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = false)
                .padding(16.dp),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NvSkeleton(Modifier.width(HeroTileSize), height = HeroTileSize, shape = NvShapes.lg)
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                NvSkeleton(Modifier.fillMaxWidth(0.6f), height = 18.dp)
                NvSkeleton(Modifier.fillMaxWidth(0.4f), height = 12.dp)
            }
        }
        NvSkeleton(Modifier.fillMaxWidth(), height = 44.dp, shape = NvShapes.sm)
        Column(
            Modifier
                .fillMaxWidth()
                .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = false)
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            repeat(4) {
                NvSkeleton(Modifier.fillMaxWidth(0.85f), height = 14.dp)
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun NvExportPanel(
    project: String,
    repo: String,
    onPush: () -> Unit,
    onDownload: () -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    database: String? = null,
    env: String? = null,
) {
    val items = listOfNotNull(
        Triple(Lucide.GitBranch, "Repo", repo),
        database?.let { Triple(Lucide.Database, "Database dump", it) },
        env?.let { Triple(Lucide.KeyRound, "Env var names", it) },
    )
    Column(
        modifier
            .fillMaxWidth()
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true),
    ) {
        Row(
            Modifier.fillMaxWidth().padding(start = 16.dp, end = 8.dp, top = 12.dp, bottom = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text("Export $project", style = NvType.title, color = Nv.text)
                Text("Everything Koda built is yours. Included on Free, no fee.", style = NvType.meta, color = Nv.text3)
            }
            Box(
                Modifier
                    .size(36.dp)
                    .clip(NvShapes.sm)
                    .clickable(role = Role.Button, onClick = onClose)
                    .semantics { contentDescription = "Close" },
                contentAlignment = Alignment.Center,
            ) {
                DsIcon(Lucide.X, 16.dp, Nv.text2)
            }
        }
        Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = "INCLUDED",
                style = NvType.meta.copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.4.sp),
                color = Nv.text3,
                modifier = Modifier.padding(bottom = 6.dp),
            )
            items.forEachIndexed { index, (icon, title, detail) ->
                Row(
                    Modifier.fillMaxWidth().padding(vertical = 10.dp),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(
                        Modifier
                            .size(30.dp)
                            .clip(NvShapes.sm)
                            .background(Nv.surface2, NvShapes.sm)
                            .border(Hairline, Nv.border, NvShapes.sm),
                        contentAlignment = Alignment.Center,
                    ) {
                        DsIcon(icon, 14.dp, Nv.text2)
                    }
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(title, style = NvType.control.copy(fontWeight = FontWeight.Medium), color = Nv.text)
                        Text(detail, style = NvType.meta.tabular(), color = Nv.text3)
                    }
                    DsIcon(Lucide.Check, 15.dp, Nv.accentText)
                }
                if (index < items.lastIndex) {
                    Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
                }
            }
            if (env != null) {
                Text(
                    text = "Env var values are not exported. Set them again wherever you deploy.",
                    style = NvType.meta,
                    color = Nv.text3,
                    modifier = Modifier.padding(top = 8.dp),
                )
            }
        }
        Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
        FlowRow(
            Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            NvButton(
                label = "Push to GitHub",
                onClick = onPush,
                variant = NvButtonVariant.Secondary,
                size = NvButtonSize.Md,
                trailingIcon = Lucide.GitBranch,
            )
            NvButton(
                label = "Download zip",
                onClick = onDownload,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Md,
                trailingIcon = Lucide.Download,
            )
        }
    }
}

package ai.nomi.app.screens.projects

import ai.nomi.core.timeAgo
import ai.nomi.data.AppStateStore
import ai.nomi.data.ProjectDto
import ai.nomi.data.THEME_SYSTEM
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.layout.LocalNomiPageTopPadding
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvBadge
import ai.nomi.designsystem.v4.NvBadgeTone
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvInput
import ai.nomi.designsystem.v4.NvModalSurface
import ai.nomi.designsystem.v4.NvMotion
import ai.nomi.designsystem.v4.NvProjectCard
import ai.nomi.designsystem.v4.NvSegment
import ai.nomi.designsystem.v4.NvSegmented
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvSkeleton
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.tabular
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.koin.compose.koinInject
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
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
import org.koin.compose.koinInject

const val PROJECTS_SCREEN_TAG = "projects_screen"

private val PageMaxWidth = 1040.dp
private val TwoColumnWidth = 840.dp
private val WideToolbarWidth = 800.dp
private val PagePaddingH = 24.dp
private val PagePaddingBottom = 28.dp
private val SectionGap = 18.dp
private val CardGap = 14.dp
private val HeroGap = 12.dp
private val HeroMascot = 24.dp
private val ChipGap = 6.dp
private val BorderWidth = 1.dp
private const val SKELETON_ROWS = 4
private const val HASH_SHIFT = 5

private val Tones = listOf(Crew.Nomi, Crew.Dana, Crew.Kala, Crew.Koda, Crew.Rena, Crew.Supervisor)

internal fun toneFor(name: String): Crew {
    var hash = 0
    for (c in name) hash = (hash shl HASH_SHIFT) - hash + c.code
    return Tones[kotlin.math.abs(hash % Tones.size)]
}

private fun ProjectFilter.label() = when (this) {
    ProjectFilter.All -> "All"
    ProjectFilter.Live -> "Live"
    ProjectFilter.Building -> "Building"
    ProjectFilter.Attention -> "Needs attention"
}

internal fun ProjectDto.meta(nowMs: Long): String {
    val chats = chatsCount ?: 1
    val deploys = deploysCount?.takeIf { it > 0 }?.let { "deploy #$it" } ?: "draft"
    val updated = runCatching { timeAgo(Instant.parse(updatedAt).toEpochMilliseconds(), nowMs) }.getOrDefault(updatedAt)
    return "$chats ${if (chats == 1L) "chat" else "chats"} · $deploys · $updated"
}

@Composable
fun ProjectsScreen(
    viewModel: ProjectsViewModel,
    onOpenChat: (String) -> Unit = {},
    modifier: Modifier = Modifier,
    onOpenProject: ((String) -> Unit)? = null,
) {
    val state by viewModel.uiState.collectAsStateWithLifecycle()
    val newProject by viewModel.newProject.collectAsStateWithLifecycle()
    val workspaces by viewModel.workspaces.collectAsStateWithLifecycle()
    val appState = koinInject<AppStateStore>()
    val driver = koinInject<ChatCoreDriver>()
    val themeMode by appState.theme.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    ProjectsContent(
        state = state,
        newProject = newProject,
        onPrompt = viewModel::setPrompt,
        onStartBuilding = { viewModel.startBuilding(onOpenChat) },
        onQuery = viewModel::setSearchQuery,
        onFilter = viewModel::setFilter,
        onToggleSort = viewModel::toggleSort,
        onOpenChat = onOpenChat,
        modifier = modifier,
        onSort = viewModel::setSort,
        onRetry = viewModel::refresh,
        themeMode = themeMode,
        onThemeMode = { mode ->
            scope.launch {
                try {
                    driver.execute(CoreCommand.UpdatePreferences(buildJsonObject { put("theme", mode) }))
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    println("nomi: projects: update theme failed: ${e.message}")
                }
            }
        },
        onOpenProjectScreen = onOpenProject,
        workspaces = workspaces,
        onChooseWorkspace = viewModel::chooseWorkspace,
    )
}

@Composable
fun ProjectsContent(
    state: ProjectsUiState,
    newProject: NewProjectState,
    onPrompt: (String) -> Unit,
    onStartBuilding: () -> Unit,
    onQuery: (String) -> Unit,
    onFilter: (ProjectFilter) -> Unit,
    onToggleSort: () -> Unit,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
    nowMs: Long = Clock.System.now().toEpochMilliseconds(),
    onSort: ((ProjectSort) -> Unit)? = null,
    onRetry: (() -> Unit)? = null,
    themeMode: String = THEME_SYSTEM,
    onThemeMode: ((String) -> Unit)? = null,
    onOpenProjectScreen: ((String) -> Unit)? = null,
    workspaces: WorkspacesState = WorkspacesState(),
    onChooseWorkspace: ((id: String, onChosen: (String) -> Unit, onFailed: () -> Unit) -> Unit)? = null,
) {
    var selectedId by rememberSaveable { mutableStateOf<String?>(null) }
    val phone = isPhoneLayout()
    val onOpenProject: (String) -> Unit = if (phone && onOpenProjectScreen != null) onOpenProjectScreen else { id -> selectedId = id }
    if (phone) {
        PhoneProjectsContent(
            state, newProject, onPrompt, onStartBuilding, onQuery, onFilter, onSort, onOpenChat, onOpenProject, onRetry, themeMode, onThemeMode, nowMs, modifier,
            workspaces = workspaces,
            onChooseWorkspace = onChooseWorkspace,
        )
    } else {
        BoxWithConstraints(
            modifier
                .fillMaxSize()
                .background(Nv.bg)
                .safeDrawingPadding()
                .testTag(PROJECTS_SCREEN_TAG),
            contentAlignment = Alignment.TopCenter,
        ) {
            val columns = if (maxWidth >= TwoColumnWidth) 2 else 1
            val wideToolbar = maxWidth >= WideToolbarWidth
            LazyColumn(
                Modifier.widthIn(max = PageMaxWidth).fillMaxSize(),
                contentPadding = PaddingValues(
                    start = PagePaddingH,
                    end = PagePaddingH,
                    top = LocalNomiPageTopPadding.current,
                    bottom = PagePaddingBottom,
                ),
                verticalArrangement = Arrangement.spacedBy(SectionGap),
            ) {
                item(key = "title") { Heading() }
                item(key = "hero") { HeroPrompt(newProject, onPrompt, onStartBuilding) }
                when (state) {
                    ProjectsUiState.Loading -> {
                        val rows = (0 until SKELETON_ROWS).chunked(columns)
                        items(rows.size) { rowIndex ->
                            val row = rows[rowIndex]
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(CardGap)) {
                                row.forEachIndexed { idx, _ ->
                                    WideProjectCardLoading(
                                        modifier = Modifier.weight(1f),
                                        label = if (rowIndex == 0 && idx == 0) "Loading projects" else "",
                                    )
                                }
                                repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
                            }
                        }
                    }
                    is ProjectsUiState.Error -> item(key = "error") {
                        NvStateBanner(
                            kind = NvStateKind.Error,
                            title = "Couldn’t load projects",
                            body = state.message,
                            actionLabel = onRetry?.let { "Retry" },
                            onAction = onRetry,
                        )
                    }
                    is ProjectsUiState.Ready -> {
                        item(key = "toolbar") {
                            Toolbar(state, wideToolbar, onQuery, onFilter, onToggleSort)
                        }
                        val shown = state.filteredProjects
                        if (shown.isEmpty()) {
                            item(key = "empty") {
                                if (state.query.isBlank()) {
                                    NvStateBanner(
                                        kind = NvStateKind.Empty,
                                        title = "No projects here yet",
                                        body = "Describe an app and Koda builds it, with its own code, URL and chats.",
                                        mascot = Crew.Koda,
                                    )
                                } else {
                                    NvStateBanner(
                                        kind = NvStateKind.Empty,
                                        title = "Nothing matches",
                                        body = "No project matches \"${state.query}\".",
                                        actionLabel = "Clear search",
                                        onAction = { onQuery("") },
                                        mascot = Crew.Koda,
                                    )
                                }
                            }
                        } else {
                            items(shown.chunked(columns), key = { row -> row.joinToString { it.id } }) { row ->
                                Row(
                                    Modifier
                                        .fillMaxWidth()
                                        .animateItem(
                                            fadeInSpec = NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut),
                                            placementSpec = NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut),
                                            fadeOutSpec = NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut),
                                        ),
                                    horizontalArrangement = Arrangement.spacedBy(CardGap),
                                    verticalAlignment = Alignment.Top,
                                ) {
                                    row.forEach { project ->
                                        val (badgeLabel, badgeTone) = project.wideBadge()
                                        Box(
                                            Modifier
                                                .weight(1f)
                                                .clip(NvShapes.lg)
                                                .clickable(role = Role.Button, onClickLabel = "Show details") { onOpenProject(project.id) },
                                        ) {
                                            NvProjectCard(
                                                name = project.name,
                                                statusLabel = badgeLabel,
                                                statusTone = badgeTone,
                                                meta = project.meta(nowMs),
                                                onOpen = { if (project.sessionId.isNotBlank()) onOpenChat(project.sessionId) },
                                                description = project.description?.ifBlank { null } ?: "No description yet.",
                                                host = project.host(),
                                                mascot = Crew.Koda,
                                                onMenu = { onOpenProject(project.id) },
                                                modifier = Modifier.fillMaxWidth(),
                                            )
                                        }
                                    }
                                    repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    val selected = (state as? ProjectsUiState.Ready)?.projects?.firstOrNull { it.id == selectedId }
    if (selected != null) {
        ProjectSheet(
            project = selected,
            nowMs = nowMs,
            onDismiss = { selectedId = null },
            onOpen = {
                selectedId = null
                if (selected.sessionId.isNotBlank()) onOpenChat(selected.sessionId)
            },
        )
    }
}

private fun ProjectDto.wideBadge(): Pair<String, NvBadgeTone> = when (state()) {
    ProjectState.Live -> (deploysCount?.takeIf { it > 0 }?.let { "Live · #$it" } ?: "Live") to NvBadgeTone.Accent
    ProjectState.Working -> "Building" to NvBadgeTone.Warn
    ProjectState.Failed -> "Failed" to NvBadgeTone.Danger
    ProjectState.Idle -> "Draft" to NvBadgeTone.Neutral
}

@Composable
private fun Heading() {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                text = "Projects",
                style = NvType.title.copy(
                    fontSize = 22.sp,
                    lineHeight = 28.sp,
                    letterSpacing = (-0.44f).sp,
                ),
                color = Nv.text,
                modifier = Modifier.semantics { heading() },
            )
            Text(
                text = "Apps Koda builds and ships for you. Each one has its own code, live URL and data, and you can export it any time.",
                style = NvType.body,
                color = Nv.text2,
            )
        }
        Box(Modifier.fillMaxWidth().height(BorderWidth).background(Nv.border))
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun HeroPrompt(state: NewProjectState, onPrompt: (String) -> Unit, onStart: () -> Unit) {
    NvCard(
        contentPadding = PaddingValues(16.dp),
        footer = {
            FlowRow(
                modifier = Modifier.weight(1f),
                horizontalArrangement = Arrangement.spacedBy(ChipGap),
                verticalArrangement = Arrangement.spacedBy(ChipGap),
                itemVerticalAlignment = Alignment.CenterVertically,
            ) {
                Text("Koda sets up", style = NvType.meta, color = Nv.text3)
                NvBadge(label = "git repo", tone = NvBadgeTone.Neutral)
                NvBadge(label = "database · optional", tone = NvBadgeTone.Neutral)
            }
            NvButton(
                label = "Start building",
                onClick = onStart,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Md,
                loading = state.starting,
                trailingIcon = Lucide.ArrowRight,
            )
        },
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(HeroGap)) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(HeroGap),
                verticalAlignment = Alignment.Top,
            ) {
                Box(Modifier.padding(top = 2.dp)) {
                    Mascot(Crew.Koda, HeroMascot)
                }
                Box(Modifier.weight(1f)) {
                    if (state.prompt.isEmpty()) {
                        Text(
                            text = "Describe an app to build, e.g. a booking page for my barbershop…",
                            style = NvType.body,
                            color = Nv.text3,
                        )
                    }
                    BasicTextField(
                        value = state.prompt,
                        onValueChange = onPrompt,
                        modifier = Modifier.fillMaxWidth(),
                        enabled = !state.starting,
                        textStyle = NvType.body.copy(color = Nv.text),
                        cursorBrush = SolidColor(Nv.accent),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Go),
                        keyboardActions = KeyboardActions(onGo = { onStart() }),
                    )
                }
            }
            AnimatedVisibility(
                visible = state.error != null,
                enter = expandVertically() + fadeIn(),
                exit = shrinkVertically() + fadeOut(),
            ) {
                Text(
                    text = state.error.orEmpty(),
                    style = NvType.meta,
                    color = Nv.danger,
                )
            }
        }
    }
}

@Composable
private fun Toolbar(
    state: ProjectsUiState.Ready,
    wide: Boolean,
    onQuery: (String) -> Unit,
    onFilter: (ProjectFilter) -> Unit,
    onToggleSort: () -> Unit,
) {
    val segments = ProjectFilter.entries.map {
        NvSegment(id = it.name, label = it.label(), badge = state.count(it))
    }
    if (wide) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NvSegmented(
                items = segments,
                selectedId = state.filter.name,
                onSelect = { onFilter(ProjectFilter.valueOf(it)) },
                modifier = Modifier.widthIn(max = 480.dp).weight(1f),
            )
            NvInput(
                value = state.query,
                onValueChange = onQuery,
                placeholder = "Search projects",
                leadingIcon = Lucide.Search,
                modifier = Modifier.width(230.dp),
            )
            NvButton(
                label = if (state.sort == ProjectSort.Updated) "Updated" else "Name",
                onClick = onToggleSort,
                variant = NvButtonVariant.Secondary,
                size = NvButtonSize.Md,
                trailingIcon = Lucide.ChevronDown,
            )
        }
    } else {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            NvSegmented(
                items = segments,
                selectedId = state.filter.name,
                onSelect = { onFilter(ProjectFilter.valueOf(it)) },
                modifier = Modifier.fillMaxWidth(),
            )
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                NvInput(
                    value = state.query,
                    onValueChange = onQuery,
                    placeholder = "Search projects",
                    leadingIcon = Lucide.Search,
                    modifier = Modifier.weight(1f),
                )
                NvButton(
                    label = if (state.sort == ProjectSort.Updated) "Updated" else "Name",
                    onClick = onToggleSort,
                    variant = NvButtonVariant.Secondary,
                    size = NvButtonSize.Md,
                    trailingIcon = Lucide.ChevronDown,
                )
            }
        }
    }
}

@Composable
private fun WideProjectCardLoading(modifier: Modifier = Modifier, label: String = "") {
    Column(
        modifier
            .fillMaxWidth()
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = false)
            .semantics {
                if (label.isNotEmpty()) contentDescription = label
                liveRegion = LiveRegionMode.Polite
            }
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NvSkeleton(Modifier.width(20.dp), height = 20.dp, shape = NvShapes.sm)
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                NvSkeleton(Modifier.fillMaxWidth(0.55f), height = 14.dp)
                NvSkeleton(Modifier.fillMaxWidth(0.35f), height = 10.dp)
            }
            NvSkeleton(Modifier.width(56.dp), height = 20.dp, shape = NvShapes.pill)
        }
        NvSkeleton(Modifier.fillMaxWidth(0.88f), height = 12.dp)
        NvSkeleton(Modifier.fillMaxWidth(0.45f), height = 10.dp)
        Box(Modifier.fillMaxWidth().height(BorderWidth).background(Nv.border))
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            NvSkeleton(Modifier.width(116.dp), height = 28.dp, shape = NvShapes.sm)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ProjectSheet(
    project: ProjectDto,
    nowMs: Long,
    onDismiss: () -> Unit,
    onOpen: () -> Unit,
) {
    val uri = LocalUriHandler.current
    val live = project.state() == ProjectState.Live
    val (badgeLabel, badgeTone) = project.wideBadge()

    NvModalSurface(
        onDismiss = onDismiss,
        title = project.name,
        subtitle = "${project.state().name.lowercase()} · ${project.meta(nowMs).substringAfter(" · ")}",
    ) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Mascot(Crew.Koda, 20.dp)
            Text(
                text = project.host() ?: "Not published yet",
                style = NvType.monoSm,
                color = Nv.text3,
                modifier = Modifier.weight(1f),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            NvBadge(label = badgeLabel, tone = badgeTone, dot = true)
        }
        Column(
            Modifier
                .fillMaxWidth()
                .clip(NvShapes.md)
                .background(Nv.bg, NvShapes.md)
                .border(BorderWidth, Nv.border, NvShapes.md)
                .padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = project.stack?.let { "${it.uppercase()} APP" } ?: "APPLICATION PREVIEW",
                style = NvType.meta.copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold),
                color = Nv.text3,
            )
            Box(Modifier.fillMaxWidth().height(BorderWidth).background(Nv.border))
            Text(
                text = project.description?.ifBlank { null } ?: "No description yet.",
                style = NvType.body,
                color = Nv.text2,
                maxLines = 3,
                overflow = TextOverflow.Ellipsis,
            )
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(ChipGap),
                verticalArrangement = Arrangement.spacedBy(ChipGap),
            ) {
                NvBadge(label = "${project.filesCount ?: 0} files", tone = NvBadgeTone.Neutral)
                NvBadge(label = backendLabel(project.backend), tone = NvBadgeTone.Neutral)
                project.deploysCount?.takeIf { it > 0 }?.let {
                    NvBadge(label = "$it deploys", tone = NvBadgeTone.Neutral)
                }
            }
        }
        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = "WHAT’S IN THIS PROJECT",
                style = NvType.meta.copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold),
                color = Nv.text3,
                modifier = Modifier.padding(bottom = 4.dp),
            )
            ProjectKvRow("Code", "${project.filesCount ?: 0} files", Lucide.FileCode)
            ProjectKvRow("URL", project.host() ?: "not published", Lucide.Globe)
            ProjectKvRow("Data", backendLabel(project.backend), Lucide.Database)
            ProjectKvRow("Deploys", project.deploysCount?.toString() ?: "0", Lucide.Rocket, last = true)
        }
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            NvButton(
                label = "Open workspace",
                onClick = onOpen,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Lg,
                fullWidth = true,
                trailingIcon = Lucide.ArrowRight,
            )
            if (live && project.deployUrl != null) {
                NvButton(
                    label = "Visit",
                    onClick = { runCatching { uri.openUri(project.deployUrl!!) } },
                    variant = NvButtonVariant.Secondary,
                    size = NvButtonSize.Lg,
                    fullWidth = true,
                    trailingIcon = Lucide.ExternalLink,
                )
            }
        }
    }
}

@Composable
private fun ProjectKvRow(
    label: String,
    value: String,
    icon: ai.nomi.designsystem.icon.NomiGlyph,
    last: Boolean = false,
) {
    Column(Modifier.fillMaxWidth()) {
        Row(
            Modifier.fillMaxWidth().padding(vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            DsIcon(icon, 15.dp, Nv.text3)
            Text(label, style = NvType.control, color = Nv.text2, modifier = Modifier.weight(1f))
            Text(value, style = NvType.monoSm.tabular(), color = Nv.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        if (!last) {
            Box(Modifier.fillMaxWidth().height(BorderWidth).background(Nv.border))
        }
    }
}

private fun backendLabel(backend: String?) = when (backend) {
    "relay" -> "Relay"
    "drizzle" -> "PostgreSQL"
    else -> "None"
}

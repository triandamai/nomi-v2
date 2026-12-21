package ai.nomi.app.screens.projects

import ai.nomi.data.ProjectDeployInfo
import ai.nomi.data.ProjectFileEntry
import ai.nomi.data.ProjectInfo
import ai.nomi.data.ProjectIssueInfo
import ai.nomi.data.ProjectIssueList
import ai.nomi.data.ProjectPublishInfo
import ai.nomi.data.ProjectTeam
import ai.nomi.designsystem.component.NomiAvatar
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.StepState
import ai.nomi.designsystem.ds.builds.BuildingStep
import ai.nomi.designsystem.ds.builds.CodeView
import ai.nomi.designsystem.ds.builds.DeviceBar
import ai.nomi.designsystem.ds.builds.PhoneFrame
import ai.nomi.designsystem.ds.builds.PreviewBuilding
import ai.nomi.designsystem.ds.builds.TermLine
import ai.nomi.designsystem.ds.builds.TermLineKind
import ai.nomi.designsystem.ds.builds.Terminal
import ai.nomi.designsystem.ds.chat.codeTokens
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.ds.projects.PhoneAskBar
import ai.nomi.designsystem.generated.NomiV4Colors
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvBadge
import ai.nomi.designsystem.v4.NvBadgeTone
import ai.nomi.designsystem.v4.NvBuildConsole
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvChoiceChips
import ai.nomi.designsystem.v4.NvInput
import ai.nomi.designsystem.v4.NvModalSurface
import ai.nomi.designsystem.v4.NvMotion
import ai.nomi.designsystem.v4.NvPreviewBar
import ai.nomi.designsystem.v4.NvSegment
import ai.nomi.designsystem.v4.NvSegmented
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvSkeleton
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvTextarea
import ai.nomi.designsystem.v4.NvToolTile
import ai.nomi.designsystem.v4.NvToolsGridContent
import ai.nomi.designsystem.v4.NvTopBar
import ai.nomi.designsystem.v4.NvTouchFloor
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.nvDotCanvas
import ai.nomi.designsystem.v4.tabular
import ai.nomi.feature.chat.ChatScreen
import ai.nomi.feature.chat.ChatViewModel
import ai.nomi.feature.chat.formatBytes
import ai.nomi.network.ApiConfig
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.koin.compose.koinInject
import org.koin.compose.viewmodel.koinViewModel
import org.koin.core.parameter.parametersOf

const val PROJECT_WORKSPACE_TAG = "project_workspace"

private const val TOOLS_KEY_PREFIX = "tools:"
private const val TAB_CHAT = "chat"
private const val TAB_PREVIEW = "preview"
private const val TAB_CODE = "code"
private const val TAB_DESIGN = "design"
private const val TAB_TERMINAL = "terminal"
private const val PROJECT_PLACEHOLDER = "Ask Koda to build or change something"
private const val URL_SCHEME = "://"
private const val FILL = 1f
private const val ISSUE_BODY_LINES = 2
private const val STATUS_READY = "ready"
private const val PUBLISH_FAILED = "failed"
private const val DATE_LENGTH = 10
private const val KIND_BUG = "bug"
private const val SEVERITY_MEDIUM = "medium"
private const val DEVICE_DESKTOP = "desktop"
private const val DEVICE_PHONE = "phone"

private val BuilderPaneWidth = 350.dp
private val FileTreeWidth = 220.dp
private val Hairline = 1.dp
private val PanePadding = 16.dp
private val SectionGap = 12.dp
private val RowGap = 10.dp
private val RowPaddingV = 10.dp
private val FileGlyph = 16.dp
private val CodePadding = 12.dp
private val SheetPaddingBottom = 20.dp
private val MemberAvatar = 36.dp
private val PhoneWidth = 300.dp
private val DesktopPreviewMaxWidth = 780.dp
private val PreviewMascot = 40.dp
private val EmptyGlyph = 28.dp
private val PreviewBottomClearance = 84.dp
private val PhoneInk = Color(NomiV4Colors.light.text)
private val PhoneInkSoft = Color(NomiV4Colors.light.text2)

private val ISSUE_KINDS = listOf("bug" to "Bug", "feature" to "Feature", "task" to "Task")
private val ISSUE_SEVERITIES = listOf("low" to "Low", "medium" to "Medium", "high" to "High", "critical" to "Critical")
private val ErrorWords = Regex("\\b(error|fatal|panic|exception|failed)\\b", RegexOption.IGNORE_CASE)
private val WarnWords = Regex("\\b(warn|warning)\\b", RegexOption.IGNORE_CASE)

enum class ProjectSheet { Tools, Issues, Deploy, Domain, Monitor, Database, Members, Settings, Export }

const val PROJECT_TAB_CHAT = TAB_CHAT
const val PROJECT_TAB_PREVIEW = TAB_PREVIEW
const val PROJECT_TAB_CODE = TAB_CODE
const val PROJECT_TAB_DESIGN = TAB_DESIGN
const val PROJECT_TAB_TERMINAL = TAB_TERMINAL

data class TerminalLog(val lines: Loadable<List<String>>, val note: String? = null)

@Composable
fun ChatDestination(
    workspace: ProjectWorkspaceViewModel,
    chat: ChatViewModel,
    knownProject: Boolean,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val lookup by workspace.lookup.collectAsStateWithLifecycle()
    val stage = when (lookup) {
        is ProjectLookup.Project -> 2
        ProjectLookup.Unknown -> if (knownProject) 0 else 1
        ProjectLookup.NotAProject -> 1
    }
    val enter = fadeIn(NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut))
    val exit = fadeOut(NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut))
    AnimatedContent(
        targetState = stage,
        transitionSpec = { enter togetherWith exit },
        label = "chat-destination",
    ) { shown ->
        when (shown) {
            2 -> (lookup as? ProjectLookup.Project)?.let { found ->
                ProjectWorkspace(found.project, workspace, chat, onBack, modifier)
            }
            0 -> ai.nomi.designsystem.ds.ProjectWorkspaceShimmer(modifier = modifier)
            else -> ChatScreen(chat, modifier, onBack = onBack)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ProjectWorkspace(
    project: ProjectInfo,
    viewModel: ProjectWorkspaceViewModel,
    chat: ChatViewModel,
    onBack: () -> Unit,
    modifier: Modifier,
) {
    val deploy by viewModel.deploy.collectAsStateWithLifecycle()
    val notice by viewModel.notice.collectAsStateWithLifecycle()
    val file by viewModel.file.collectAsStateWithLifecycle()
    var tab by rememberSaveable { mutableStateOf(TAB_CHAT) }
    var sheet by rememberSaveable { mutableStateOf<ProjectSheet?>(null) }
    var wideTool by rememberSaveable { mutableStateOf<ProjectSheet?>(null) }
    var consoleOpen by rememberSaveable { mutableStateOf(false) }
    val tools: ProjectToolsViewModel = koinViewModel(key = "$TOOLS_KEY_PREFIX${project.id}") {
        parametersOf(project.id, project.name, project.relay)
    }
    val left by tools.left.collectAsStateWithLifecycle()
    val health by tools.health.collectAsStateWithLifecycle()
    val webUrl = koinInject<ApiConfig>().webUrl
    val terminal = when (val loaded = health.health) {
        Loadable.Loading -> TerminalLog(Loadable.Loading)
        is Loadable.Failed -> TerminalLog(Loadable.Failed(loaded.message))
        is Loadable.Ready -> TerminalLog(Loadable.Ready(loaded.value.logLines), loaded.value.logNote)
    }
    val wide = !isPhoneLayout()
    val readyDeploy = (deploy as? Loadable.Ready)?.value

    LaunchedEffect(left) {
        if (left) onBack()
    }

    fun loadForTool(which: ProjectSheet) {
        when (which) {
            ProjectSheet.Tools -> Unit
            ProjectSheet.Issues -> viewModel.refreshIssues()
            ProjectSheet.Export -> Unit
            ProjectSheet.Deploy -> viewModel.refreshDeploy()
            ProjectSheet.Members -> viewModel.refreshTeam()
            ProjectSheet.Domain -> tools.loadAddress()
            ProjectSheet.Monitor -> tools.loadHealth()
            ProjectSheet.Database -> tools.loadData()
            ProjectSheet.Settings -> tools.loadSettings()
        }
    }

    if (wide) {
        WideProjectWorkspace(
            project = project,
            deploy = deploy,
            notice = notice,
            openFile = file,
            tab = tab,
            wideTool = wideTool,
            consoleOpen = consoleOpen,
            terminal = terminal,
            onTabChange = { next ->
                wideTool = null
                tab = next
            },
            onBack = onBack,
            onPublish = viewModel::publish,
            onRetryDeploy = viewModel::refreshDeploy,
            onOpenTool = { which ->
                loadForTool(which)
                if (which == ProjectSheet.Tools) {
                    sheet = ProjectSheet.Tools
                } else {
                    wideTool = which
                    sheet = null
                }
            },
            onCloseWideTool = { wideTool = null },
            onToggleConsole = {
                val next = !consoleOpen
                consoleOpen = next
                if (next) tools.loadHealth()
            },
            onDismissNotice = viewModel::noticeShown,
            onOpenFile = viewModel::openFile,
            onCloseFile = viewModel::closeFile,
            onAskKoda = { text -> chat.onDraftChange(text) },
            wideToolContent = { active ->
                ToolBody(
                    which = active,
                    project = project,
                    deploy = deploy,
                    readyDeploy = readyDeploy,
                    viewModel = viewModel,
                    tools = tools,
                    webUrl = webUrl,
                    onClose = { wideTool = null },
                )
            },
            modifier = modifier,
        ) {
            ChatScreen(chat, embedded = true, placeholder = PROJECT_PLACEHOLDER)
        }

        if (sheet == ProjectSheet.Tools) {
            NvModalSurface(
                onDismiss = { sheet = null },
                title = project.name,
                subtitle = workspaceSubtitle(project, readyDeploy),
            ) {
                ToolsGridBody(
                    project = project,
                    deploy = readyDeploy,
                    onOpenTool = { next ->
                        sheet = null
                        loadForTool(next)
                        wideTool = next
                    },
                    onOpenScreen = { next ->
                        sheet = null
                        wideTool = null
                        if (next == TAB_TERMINAL) {
                            consoleOpen = true
                            tools.loadHealth()
                        } else {
                            tab = next
                        }
                    },
                )
            }
        }
    } else {
        ProjectWorkspaceContent(
            project = project,
            deploy = deploy,
            notice = notice,
            openFile = file,
            tab = tab,
            onTabChange = { tab = it },
            onBack = onBack,
            onPublish = viewModel::publish,
            onRetryDeploy = viewModel::refreshDeploy,
            onOpenTool = { which ->
                sheet = which
                loadForTool(which)
            },
            onDismissNotice = viewModel::noticeShown,
            onOpenFile = viewModel::openFile,
            onCloseFile = viewModel::closeFile,
            modifier = modifier,
            terminal = terminal,
            onLoadTerminal = { tools.loadHealth() },
            onAskKoda = { text ->
                chat.onDraftChange(text)
                tab = TAB_CHAT
            },
            onExport = { sheet = ProjectSheet.Export },
        ) {
            ChatScreen(chat, embedded = true, placeholder = PROJECT_PLACEHOLDER)
        }

        sheet?.let { which ->
            ModalBottomSheet(
                onDismissRequest = { sheet = null },
                sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
                containerColor = Nv.elevated,
                shape = NvShapes.sheet,
                dragHandle = {
                    Box(Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 6.dp), contentAlignment = Alignment.Center) {
                        Box(Modifier.width(36.dp).height(4.dp).background(Nv.borderStrong, NvShapes.pill))
                    }
                },
            ) {
                if (which == ProjectSheet.Tools) {
                    ProjectToolsMenuSheet(
                        project = project,
                        deploy = readyDeploy,
                        onClose = { sheet = null },
                        onOpenTool = { next ->
                            sheet = next
                            loadForTool(next)
                        },
                        onOpenScreen = { next ->
                            sheet = null
                            if (next == TAB_TERMINAL) tools.loadHealth()
                            tab = next
                        },
                    )
                } else {
                    Column(
                        Modifier
                            .fillMaxWidth()
                            .padding(horizontal = PanePadding)
                            .padding(bottom = SheetPaddingBottom)
                            .navigationBarsPadding(),
                    ) {
                        ToolBody(
                            which = which,
                            project = project,
                            deploy = deploy,
                            readyDeploy = readyDeploy,
                            viewModel = viewModel,
                            tools = tools,
                            webUrl = webUrl,
                            onClose = { sheet = null },
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun ColumnScope.ToolBody(
    which: ProjectSheet,
    project: ProjectInfo,
    deploy: Loadable<ProjectDeployInfo>,
    readyDeploy: ProjectDeployInfo?,
    viewModel: ProjectWorkspaceViewModel,
    tools: ProjectToolsViewModel,
    webUrl: String,
    onClose: () -> Unit,
) {
    when (which) {
        ProjectSheet.Tools -> Unit
        ProjectSheet.Issues -> IssuesSheet(project, viewModel)
        ProjectSheet.Export -> ExportSheet(project, webUrl, onClose = onClose)
        ProjectSheet.Deploy -> DeploySheet(deploy, onPublish = viewModel::publish, onRetry = viewModel::refreshDeploy)
        ProjectSheet.Members -> MembersSheet(viewModel)
        ProjectSheet.Domain -> {
            val state by tools.address.collectAsStateWithLifecycle()
            DomainSheet(state, onEdit = tools::editAddress, onSave = tools::saveAddress, onRetry = tools::loadAddress)
        }
        ProjectSheet.Monitor -> {
            val state by tools.health.collectAsStateWithLifecycle()
            MonitorSheet(state, onRange = { tools.loadHealth(it) }, onRetry = { tools.loadHealth() })
        }
        ProjectSheet.Database -> {
            val state by tools.data.collectAsStateWithLifecycle()
            DatabaseSheet(
                state,
                relay = project.relay,
                onSource = { tools.loadData(it) },
                onSql = tools::editQuery,
                onRun = tools::runQuery,
                onRetry = { tools.loadData() },
                onRetrySetup = tools::retryRelay,
            )
        }
        ProjectSheet.Settings -> {
            val state by tools.settings.collectAsStateWithLifecycle()
            SettingsSheet(
                state,
                projectName = project.name,
                canPublish = readyDeploy?.canPublish == true,
                onBlurb = tools::editBlurb,
                onShowcase = tools::setShowcase,
                onTakeOffline = tools::takeOffline,
                onSearch = tools::searchTargets,
                onTransfer = tools::transfer,
                onDelete = tools::delete,
            )
        }
    }
}

@Composable
private fun WideProjectWorkspace(
    project: ProjectInfo,
    deploy: Loadable<ProjectDeployInfo>,
    notice: String?,
    openFile: OpenFile?,
    tab: String,
    wideTool: ProjectSheet?,
    consoleOpen: Boolean,
    terminal: TerminalLog,
    onTabChange: (String) -> Unit,
    onBack: () -> Unit,
    onPublish: () -> Unit,
    onRetryDeploy: () -> Unit,
    onOpenTool: (ProjectSheet) -> Unit,
    onCloseWideTool: () -> Unit,
    onToggleConsole: () -> Unit,
    onDismissNotice: () -> Unit,
    onOpenFile: (String) -> Unit,
    onCloseFile: () -> Unit,
    onAskKoda: (String) -> Unit,
    wideToolContent: @Composable ColumnScope.(ProjectSheet) -> Unit,
    modifier: Modifier = Modifier,
    chat: @Composable () -> Unit,
) {
    val ready = (deploy as? Loadable.Ready)?.value
    val stageTab = when {
        wideTool != null -> ""
        tab == TAB_CHAT || tab == TAB_TERMINAL -> TAB_PREVIEW
        else -> tab
    }
    val consoleLines = when (val loaded = terminal.lines) {
        Loadable.Loading -> if (consoleOpen) listOf("Loading logs…") else emptyList()
        is Loadable.Failed -> listOf("Error: ${loaded.message}")
        is Loadable.Ready -> loaded.value.ifEmpty { listOf(terminal.note ?: "No logs yet. They show once the app is published.") }
    }
    val consoleErrors = consoleLines.count { !it.contains("0 error", ignoreCase = true) && ErrorWords.containsMatchIn(it) }
    val publishAction = if (ready != null && (ready.canPublish || ready.publishes.firstOrNull()?.status == PUBLISH_FAILED)) onPublish else null
    val publishLabel = when {
        ready?.publishing == true -> "Publishing…"
        ready?.publishes?.firstOrNull()?.status == PUBLISH_FAILED -> "Retry"
        else -> "Publish"
    }
    val deployVersion = ready?.publishes?.size?.takeIf { it > 0 }?.let { "#$it" }

    Row(
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .safeDrawingPadding()
            .testTag(PROJECT_WORKSPACE_TAG),
    ) {
        Column(
            Modifier
                .width(BuilderPaneWidth)
                .fillMaxHeight()
                .background(Nv.bg),
        ) {
            Row(
                Modifier
                    .fillMaxWidth()
                    .height(52.dp)
                    .padding(horizontal = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    Modifier
                        .size(32.dp)
                        .clip(NvShapes.sm)
                        .clickable(role = Role.Button, onClick = onBack)
                        .semantics { contentDescription = "Back" },
                    contentAlignment = Alignment.Center,
                ) {
                    DsIcon(Lucide.ChevronLeft, 18.dp, Nv.text2)
                }
                Mascot(Crew.Koda, 20.dp, working = project.status == "building")
                Text(
                    text = project.name,
                    style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                    color = Nv.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(FILL),
                )
                if (deployVersion != null) {
                    Box(
                        Modifier
                            .clip(NvShapes.xs)
                            .background(Nv.surface2)
                            .padding(horizontal = 6.dp, vertical = 2.dp),
                    ) {
                        Text(
                            text = deployVersion,
                            style = NvType.monoSm.tabular().copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold),
                            color = Nv.text2,
                        )
                    }
                }
                Box(
                    Modifier
                        .size(30.dp)
                        .clip(NvShapes.sm)
                        .clickable(role = Role.Button) { onOpenTool(ProjectSheet.Deploy) }
                        .semantics { contentDescription = "Deployments" },
                    contentAlignment = Alignment.Center,
                ) {
                    DsIcon(Lucide.Clock, 15.dp, Nv.text2)
                }
            }
            Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
            Box(Modifier.weight(FILL).fillMaxWidth()) {
                chat()
            }
        }

        Box(Modifier.width(Hairline).fillMaxHeight().background(Nv.border))

        Column(
            Modifier
                .weight(FILL)
                .fillMaxHeight()
                .background(Nv.bg),
        ) {
            Box(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp)) {
                NvPreviewBar(
                    tabs = listOf(
                        NvSegment(TAB_PREVIEW, "Preview", icon = Lucide.Eye),
                        NvSegment(TAB_CODE, "Code", icon = Lucide.Code),
                        NvSegment(TAB_DESIGN, "Design", icon = Lucide.Sparkles),
                    ),
                    selectedTab = stageTab,
                    onSelectTab = onTabChange,
                    publishLabel = publishLabel,
                    onPublish = publishAction,
                    publishEnabled = ready?.publishing != true,
                    subtitle = workspaceStatusLine(project, ready),
                    onTools = { onOpenTool(ProjectSheet.Tools) },
                    onToggleConsole = onToggleConsole,
                    consoleOpen = consoleOpen,
                    consoleErrors = consoleErrors,
                )
            }
            AnimatedVisibility(
                visible = notice != null,
                enter = expandVertically(NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut)) + fadeIn(),
                exit = shrinkVertically(NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut)) + fadeOut(),
            ) {
                Box(Modifier.padding(horizontal = 12.dp, vertical = 4.dp)) {
                    NvStateBanner(
                        kind = NvStateKind.Error,
                        title = notice.orEmpty(),
                        actionLabel = "Dismiss",
                        onAction = onDismissNotice,
                    )
                }
            }
            Box(Modifier.weight(FILL).fillMaxWidth()) {
                if (wideTool != null) {
                    Column(
                        Modifier
                            .fillMaxSize()
                            .padding(horizontal = 12.dp, vertical = 4.dp)
                            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
                            .padding(16.dp),
                    ) {
                        Row(
                            Modifier.fillMaxWidth().padding(bottom = 12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            NvButton(
                                label = "Back to Preview",
                                onClick = onCloseWideTool,
                                variant = NvButtonVariant.Ghost,
                                size = NvButtonSize.Sm,
                                leadingIcon = Lucide.ChevronLeft,
                            )
                            NvBadge(label = project.name, tone = NvBadgeTone.Neutral)
                        }
                        Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
                        Column(
                            Modifier.weight(FILL).fillMaxWidth().padding(top = 14.dp),
                        ) {
                            wideToolContent(wideTool)
                        }
                    }
                } else {
                    val active = if (tab == TAB_CHAT || tab == TAB_TERMINAL) TAB_PREVIEW else tab
                    val enter = fadeIn(NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut))
                    val exit = fadeOut(NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut))
                    AnimatedContent(
                        targetState = active,
                        transitionSpec = { enter togetherWith exit },
                        label = "wide-stage-tab",
                    ) { shown ->
                        when (shown) {
                            TAB_CODE -> WideCodePane(project.files, openFile, onOpenFile, onCloseFile, onAskKoda)
                            TAB_DESIGN -> DesignPane(project)
                            else -> PreviewPane(
                                project = project,
                                deploy = deploy,
                                onPublish = onPublish,
                                onRetry = onRetryDeploy,
                                onAsk = {},
                                wide = true,
                            )
                        }
                    }
                }
            }
            Box(Modifier.fillMaxWidth().padding(start = 12.dp, end = 12.dp, top = 6.dp, bottom = 10.dp)) {
                NvBuildConsole(
                    lines = consoleLines,
                    expanded = consoleOpen,
                    onToggle = onToggleConsole,
                    errorCount = consoleErrors,
                )
            }
        }
    }
}

@Composable
fun ProjectWorkspaceContent(
    project: ProjectInfo,
    deploy: Loadable<ProjectDeployInfo>,
    notice: String?,
    openFile: OpenFile?,
    tab: String,
    onTabChange: (String) -> Unit,
    onBack: () -> Unit,
    onPublish: () -> Unit,
    onRetryDeploy: () -> Unit,
    onOpenTool: (ProjectSheet) -> Unit,
    onDismissNotice: () -> Unit,
    onOpenFile: (String) -> Unit,
    onCloseFile: () -> Unit,
    modifier: Modifier = Modifier,
    terminal: TerminalLog = TerminalLog(Loadable.Loading),
    onLoadTerminal: () -> Unit = {},
    onAskKoda: (String) -> Unit = {},
    onExport: () -> Unit = {},
    chat: @Composable () -> Unit,
) {
    val ready = (deploy as? Loadable.Ready)?.value
    val isPushed = tab == TAB_CODE || tab == TAB_DESIGN || tab == TAB_TERMINAL
    Column(modifier.fillMaxSize().background(Nv.bg).testTag(PROJECT_WORKSPACE_TAG)) {
        Column(Modifier.statusBarsPadding().background(Nv.bg)) {
            when {
                tab == TAB_CODE && openFile != null -> NvTopBar(
                    title = openFile.path.substringAfterLast('/'),
                    subtitle = "Read only",
                    onBack = onCloseFile,
                    leading = { Mascot(Crew.Koda, 18.dp) },
                )
                tab == TAB_CODE -> NvTopBar(
                    title = "Code",
                    subtitle = "Read only",
                    onBack = { onTabChange(TAB_CHAT) },
                    leading = { Mascot(Crew.Koda, 18.dp) },
                )
                tab == TAB_DESIGN -> NvTopBar(
                    title = "Design",
                    subtitle = "Read only",
                    onBack = { onTabChange(TAB_CHAT) },
                    leading = { Mascot(Crew.Sora, 18.dp) },
                )
                tab == TAB_TERMINAL -> NvTopBar(
                    title = "Terminal",
                    subtitle = "What Koda ran",
                    onBack = { onTabChange(TAB_CHAT) },
                    leading = { Mascot(Crew.Koda, 18.dp) },
                )
                else -> {
                    NvPhoneProjectNav(
                        project = project.name,
                        status = workspaceStatusLine(project, ready),
                        publishState = ready.toPublishKind(),
                        live = ready?.url != null,
                        onBack = onBack,
                        onMenu = { onOpenTool(ProjectSheet.Tools) },
                        onPublish = if (ready != null && (ready.canPublish || ready.publishes.firstOrNull()?.status == PUBLISH_FAILED)) onPublish else null,
                    )
                    Box(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 6.dp, bottom = 10.dp)) {
                        NvSegmented(
                            items = listOf(
                                NvSegment(TAB_CHAT, "Chat", icon = Lucide.Message),
                                NvSegment(TAB_PREVIEW, "Preview", icon = Lucide.Eye),
                            ),
                            selectedId = if (tab == TAB_PREVIEW) TAB_PREVIEW else TAB_CHAT,
                            onSelect = onTabChange,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                    Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
                }
            }
            AnimatedVisibility(
                visible = notice != null,
                enter = expandVertically(NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut)) + fadeIn(),
                exit = shrinkVertically(NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut)) + fadeOut(),
            ) {
                Box(Modifier.padding(horizontal = 12.dp, vertical = 6.dp)) {
                    NvStateBanner(
                        kind = NvStateKind.Error,
                        title = notice.orEmpty(),
                        actionLabel = "Dismiss",
                        onAction = onDismissNotice,
                    )
                }
            }
        }
        Box(Modifier.weight(FILL).consumeWindowInsets(WindowInsets.statusBars)) {
            val fadeInSpec = fadeIn(NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut))
            val fadeOutSpec = fadeOut(NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut))
            AnimatedContent(
                targetState = if (isPushed) tab else if (tab == TAB_PREVIEW) TAB_PREVIEW else TAB_CHAT,
                transitionSpec = { fadeInSpec togetherWith fadeOutSpec },
                label = "project-tab",
            ) { shown ->
                when (shown) {
                    TAB_CHAT -> chat()
                    TAB_PREVIEW -> PreviewPane(
                        project = project,
                        deploy = deploy,
                        onPublish = onPublish,
                        onRetry = onRetryDeploy,
                        onAsk = { onTabChange(TAB_CHAT) },
                        wide = false,
                    )
                    TAB_DESIGN -> DesignPane(project)
                    TAB_TERMINAL -> TerminalPane(project, terminal, onRetry = onLoadTerminal, onAskKoda = onAskKoda)
                    else -> CodePane(project.files, openFile, onOpenFile, onCloseFile, onAskKoda)
                }
            }
        }
    }
}

private enum class NvPublishKind { Idle, Ready, Publishing, Failed }

private fun ProjectDeployInfo?.toPublishKind(): NvPublishKind = when {
    this == null -> NvPublishKind.Idle
    publishing -> NvPublishKind.Publishing
    publishes.firstOrNull()?.status == PUBLISH_FAILED -> NvPublishKind.Failed
    canPublish -> NvPublishKind.Ready
    else -> NvPublishKind.Idle
}

@Composable
private fun NvPhoneProjectNav(
    project: String,
    status: String,
    publishState: NvPublishKind,
    live: Boolean,
    onBack: () -> Unit,
    onMenu: () -> Unit,
    onPublish: (() -> Unit)?,
) {
    Row(
        Modifier
            .fillMaxWidth()
            .height(52.dp)
            .background(Nv.bg)
            .padding(horizontal = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .size(NvTouchFloor)
                .clip(NvShapes.sm)
                .clickable(role = Role.Button, onClick = onBack)
                .semantics { contentDescription = "Back" },
            contentAlignment = Alignment.Center,
        ) {
            DsIcon(Lucide.ChevronLeft, 22.dp, Nv.text)
        }
        Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(1.dp)) {
            Text(
                text = project,
                style = NvType.control.copy(fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Row(
                horizontalArrangement = Arrangement.spacedBy(5.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(Modifier.size(6.dp).clip(CircleShape).background(if (live) Nv.accent else Nv.text3))
                Text(
                    text = status,
                    style = NvType.meta.tabular(),
                    color = Nv.text3,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        val clickable = (publishState == NvPublishKind.Ready || publishState == NvPublishKind.Failed) && onPublish != null
        val (pubLabel, pubVariant, pubIcon) = when (publishState) {
            NvPublishKind.Ready -> Triple("Publish", NvButtonVariant.Primary, Lucide.Rocket)
            NvPublishKind.Publishing -> Triple("Publishing…", NvButtonVariant.Secondary, Lucide.Loader)
            NvPublishKind.Failed -> Triple("Retry", NvButtonVariant.Danger, Lucide.CircleAlert)
            NvPublishKind.Idle -> Triple("Up to date", NvButtonVariant.Secondary, Lucide.Check)
        }
        NvButton(
            label = pubLabel,
            onClick = { onPublish?.invoke() },
            variant = pubVariant,
            size = NvButtonSize.Sm,
            enabled = clickable,
            loading = publishState == NvPublishKind.Publishing,
            leadingIcon = pubIcon,
        )
        Box(
            Modifier
                .size(NvTouchFloor)
                .clip(NvShapes.sm)
                .clickable(role = Role.Button, onClick = onMenu)
                .semantics { contentDescription = "Project options" },
            contentAlignment = Alignment.Center,
        ) {
            DsIcon(Lucide.Ellipsis, 20.dp, Nv.text2)
        }
    }
}

private fun workspaceStatusLine(project: ProjectInfo, deploy: ProjectDeployInfo?): String = when {
    deploy?.publishing == true -> "Publishing…"
    deploy?.url != null -> {
        val count = deploy.publishes.size
        if (count > 0) "Live · deploy #$count" else "Live"
    }
    else -> statusLabel(project.status)
}

private fun workspaceSubtitle(project: ProjectInfo, deploy: ProjectDeployInfo?): String = buildString {
    append(if (project.stack.isNotBlank()) project.stack else "Web app")
    append(" · ")
    append(workspaceStatusLine(project, deploy))
}

@Composable
internal fun ProjectToolsMenuSheet(
    project: ProjectInfo,
    deploy: ProjectDeployInfo?,
    onClose: () -> Unit,
    onOpenTool: (ProjectSheet) -> Unit,
    onOpenScreen: (String) -> Unit,
) {
    Column(
        Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .navigationBarsPadding()
            .padding(start = 16.dp, end = 16.dp, top = 14.dp, bottom = SheetPaddingBottom),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Mascot(Crew.Koda, 20.dp)
            Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    text = project.name,
                    style = NvType.title,
                    color = Nv.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = workspaceSubtitle(project, deploy),
                    style = NvType.meta.tabular(),
                    color = Nv.text3,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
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
        ToolsGridBody(
            project = project,
            deploy = deploy,
            onOpenTool = onOpenTool,
            onOpenScreen = onOpenScreen,
        )
    }
}

@Composable
private fun ToolsGridBody(
    project: ProjectInfo,
    deploy: ProjectDeployInfo?,
    onOpenTool: (ProjectSheet) -> Unit,
    onOpenScreen: (String) -> Unit,
) {
    val dbLabel = if (project.relay) "Relay database" else "Database"
    val tiles = listOf(
        NvToolTile("deploy", "Deployments", Lucide.Rocket, badge = deploy?.publishes?.size ?: 0) { onOpenTool(ProjectSheet.Deploy) },
        NvToolTile("domain", "Domain", Lucide.Link) { onOpenTool(ProjectSheet.Domain) },
        NvToolTile("monitor", "Monitor & cost", Lucide.Activity) { onOpenTool(ProjectSheet.Monitor) },
        NvToolTile("database", dbLabel, Lucide.Database) { onOpenTool(ProjectSheet.Database) },
        NvToolTile("issues", "Issues", Lucide.Alert, badge = project.openIssues.toInt()) { onOpenTool(ProjectSheet.Issues) },
        NvToolTile("settings", "Settings", Lucide.Settings) { onOpenTool(ProjectSheet.Settings) },
        NvToolTile("code", "Code", Lucide.Code) { onOpenScreen(TAB_CODE) },
        NvToolTile("design", "Design", Lucide.Sparkles) { onOpenScreen(TAB_DESIGN) },
        NvToolTile("terminal", "Terminal", Lucide.Terminal) { onOpenScreen(TAB_TERMINAL) },
    )
    NvToolsGridContent(
        tiles = tiles,
        onShare = { onOpenTool(ProjectSheet.Members) },
        onExport = { onOpenTool(ProjectSheet.Export) },
    )
}

private fun statusLabel(status: String) = when (status) {
    "planning" -> "Planning"
    "building" -> "Building"
    STATUS_READY -> "Ready"
    "failed" -> "Failed"
    else -> status.replaceFirstChar { it.uppercase() }
}

@Composable
private fun DesignPane(project: ProjectInfo) {
    Box(
        Modifier.fillMaxSize().background(Nv.bg).padding(PanePadding),
        contentAlignment = Alignment.Center,
    ) {
        NvStateBanner(
            kind = NvStateKind.Empty,
            title = "Design for ${project.name}",
            body = "Ask Sora in chat to prepare visual directions and artboards for this project.",
            mascot = Crew.Sora,
            modifier = Modifier.widthIn(max = 420.dp),
        )
    }
}

@Composable
private fun PreviewPane(
    project: ProjectInfo,
    deploy: Loadable<ProjectDeployInfo>,
    onPublish: () -> Unit,
    onRetry: () -> Unit,
    onAsk: () -> Unit,
    wide: Boolean,
) {
    val uri = LocalUriHandler.current
    var device by rememberSaveable { mutableStateOf(if (wide) DEVICE_DESKTOP else DEVICE_PHONE) }

    Box(Modifier.fillMaxSize().nvDotCanvas()) {
        Column(
            Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(
                    start = PanePadding,
                    end = PanePadding,
                    top = PanePadding,
                    bottom = if (wide) PanePadding else PreviewBottomClearance,
                ),
            verticalArrangement = Arrangement.spacedBy(SectionGap),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            when (deploy) {
                Loadable.Loading -> CenteredLoading("Loading preview")
                is Loadable.Failed -> RetryNote(deploy.message, onRetry)
                is Loadable.Ready -> {
                    val info = deploy.value
                    val url = info.url
                    Row(
                        Modifier.fillMaxWidth().widthIn(max = DesktopPreviewMaxWidth),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        AddressBar(
                            status = when {
                                info.publishing -> "Publishing"
                                url != null -> "Live"
                                else -> "Stopped"
                            },
                            running = url != null,
                            address = url?.substringAfter(URL_SCHEME)?.trimEnd('/') ?: "not published",
                            onOpen = url?.let { { runCatching { uri.openUri(it) } } },
                            modifier = Modifier.weight(FILL),
                        )
                        if (wide) {
                            NvSegmented(
                                items = listOf(
                                    NvSegment(DEVICE_DESKTOP, "Desktop", icon = Lucide.Monitor),
                                    NvSegment(DEVICE_PHONE, "Phone", icon = Lucide.Smartphone),
                                ),
                                selectedId = device,
                                onSelect = { device = it },
                                modifier = Modifier.width(196.dp),
                            )
                        }
                    }
                    if (!wide) {
                        DeviceBar("Phone", onDevice = {})
                    }
                    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.TopCenter) {
                        if (wide && device == DEVICE_DESKTOP) {
                            NvCard(
                                modifier = Modifier.fillMaxWidth().widthIn(max = DesktopPreviewMaxWidth),
                                elevation = ai.nomi.designsystem.v4.NvCardElevation.Panel,
                                contentPadding = PaddingValues(28.dp),
                            ) {
                                when {
                                    info.publishing -> PreviewBuilding(
                                        listOf(
                                            BuildingStep("Writing code", StepState.Done),
                                            BuildingStep("Building", StepState.Running),
                                            BuildingStep("Publishing", StepState.Waiting),
                                        ),
                                    )
                                    url != null -> DesktopLivePreview(project, url, info.publishes.firstOrNull()) {
                                        runCatching { uri.openUri(url) }
                                    }
                                    else -> DesktopNotPublished(info, onPublish)
                                }
                            }
                        } else {
                            PhoneFrame(width = PhoneWidth) {
                                when {
                                    info.publishing -> PreviewBuilding(
                                        listOf(
                                            BuildingStep("Writing code", StepState.Done),
                                            BuildingStep("Building", StepState.Running),
                                            BuildingStep("Publishing", StepState.Waiting),
                                        ),
                                    )
                                    url != null -> LivePreview(project, url, info.publishes.firstOrNull()) {
                                        runCatching { uri.openUri(url) }
                                    }
                                    else -> NotPublished(info, onPublish)
                                }
                            }
                        }
                    }
                    info.backendSetupStep?.let { step ->
                        Text("Setting up its backend: $step", style = NvType.meta, color = Nv.text2)
                    }
                    info.backendSetupError?.let { err ->
                        NvStateBanner(kind = NvStateKind.Error, title = "Backend setup issue", body = err)
                    }
                }
            }
        }
        if (!wide) {
            Box(Modifier.align(Alignment.BottomCenter).fillMaxWidth().padding(PanePadding).navigationBarsPadding()) {
                PhoneAskBar(onAsk = onAsk)
            }
        }
    }
}

@Composable
private fun AddressBar(
    status: String,
    running: Boolean,
    address: String,
    onOpen: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier
            .heightIn(min = 38.dp)
            .nvCardSurface(shape = NvShapes.pill, fill = Nv.surface, borderColor = Nv.border, showSpecular = false)
            .padding(start = 8.dp, end = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        NvBadge(
            label = status,
            tone = if (running) NvBadgeTone.Accent else NvBadgeTone.Neutral,
            dot = true,
        )
        Text(
            text = address,
            style = NvType.monoSm,
            color = Nv.text2,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(FILL),
        )
        if (onOpen != null) {
            Box(
                Modifier
                    .size(28.dp)
                    .clip(NvShapes.pill)
                    .clickable(role = Role.Button, onClick = onOpen)
                    .semantics { contentDescription = "Open in the browser" },
                contentAlignment = Alignment.Center,
            ) {
                DsIcon(Lucide.ExternalLink, 14.dp, Nv.text2)
            }
        }
    }
}

@Composable
private fun DesktopLivePreview(project: ProjectInfo, url: String, latest: ProjectPublishInfo?, onOpen: () -> Unit) {
    Column(
        Modifier.fillMaxWidth().padding(vertical = 24.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Mascot(Crew.Koda, PreviewMascot)
        Text(project.name, style = NvType.title.copy(fontSize = 20.sp, lineHeight = 24.sp), color = Nv.text)
        Text(url.substringAfter(URL_SCHEME).trimEnd('/'), style = NvType.mono, color = Nv.text2)
        latest?.let { NvBadge(label = publishLabel(it.status), tone = NvBadgeTone.Accent, dot = true) }
        NvButton(
            label = "Open the app",
            onClick = onOpen,
            variant = NvButtonVariant.Primary,
            size = NvButtonSize.Md,
            trailingIcon = Lucide.ExternalLink,
        )
    }
}

@Composable
private fun DesktopNotPublished(info: ProjectDeployInfo, onPublish: () -> Unit) {
    Column(
        Modifier.fillMaxWidth().padding(vertical = 24.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        DsIcon(Lucide.Rocket, EmptyGlyph, Nv.text3)
        Text("Not published yet", style = NvType.title, color = Nv.text)
        Text(
            if (info.canPublish) "Publish to put it online and see it here." else "A project admin can publish it.",
            style = NvType.meta,
            color = Nv.text2,
            textAlign = TextAlign.Center,
        )
        if (info.canPublish) {
            NvButton(
                label = "Publish",
                onClick = onPublish,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Md,
                leadingIcon = Lucide.Rocket,
            )
        }
    }
}

@Composable
private fun ColumnScope.LivePreview(project: ProjectInfo, url: String, latest: ProjectPublishInfo?, onOpen: () -> Unit) {
    Column(
        Modifier.weight(FILL).fillMaxWidth().padding(PanePadding),
        verticalArrangement = Arrangement.spacedBy(RowGap, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Mascot(Crew.Koda, PreviewMascot)
        Text(project.name, style = NvType.title, color = PhoneInk)
        Text(url.substringAfter(URL_SCHEME).trimEnd('/'), style = NvType.monoSm, color = PhoneInkSoft)
        latest?.let { Text(publishLabel(it.status), style = NvType.meta, color = PhoneInkSoft) }
        NvButton(label = "Open the app", onClick = onOpen, trailingIcon = Lucide.ExternalLink)
    }
}

@Composable
private fun ColumnScope.NotPublished(info: ProjectDeployInfo, onPublish: () -> Unit) {
    Column(
        Modifier.weight(FILL).fillMaxWidth().padding(PanePadding),
        verticalArrangement = Arrangement.spacedBy(RowGap, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        DsIcon(Lucide.Rocket, EmptyGlyph, PhoneInkSoft)
        Text("Not published yet", style = NvType.title, color = PhoneInk)
        Text(
            if (info.canPublish) "Publish to put it online and see it here." else "A project admin can publish it.",
            style = NvType.meta,
            color = PhoneInkSoft,
            textAlign = TextAlign.Center,
        )
        if (info.canPublish) {
            NvButton(label = "Publish", onClick = onPublish, leadingIcon = Lucide.Rocket)
        }
    }
}

@Composable
private fun TerminalPane(project: ProjectInfo, log: TerminalLog, onRetry: () -> Unit, onAskKoda: (String) -> Unit) {
    Box(Modifier.fillMaxSize().background(Nv.bg).padding(PanePadding)) {
        when (val lines = log.lines) {
            Loadable.Loading -> CenteredLoading("Loading logs")
            is Loadable.Failed -> RetryNote(lines.message, onRetry)
            is Loadable.Ready -> {
                val shown = lines.value.map(::termLine).ifEmpty {
                    listOf(TermLine(TermLineKind.Out, log.note ?: "No logs yet. They show once the app is published."))
                }
                val failed = shown.any { it.kind == TermLineKind.Error }
                Terminal(
                    run = "logs · ${project.name}",
                    note = "read-only",
                    lines = shown,
                    modifier = Modifier.fillMaxSize(),
                    failureTitle = if (failed) "The app logged errors" else null,
                    onFix = if (failed) {
                        { onAskKoda("The app is logging errors. Look at its latest logs and fix what's failing.") }
                    } else {
                        null
                    },
                )
            }
        }
    }
}

private fun termLine(text: String): TermLine = TermLine(
    when {
        text.isBlank() -> TermLineKind.Blank
        text.startsWith("$ ") -> TermLineKind.Command
        ErrorWords.containsMatchIn(text) -> TermLineKind.Error
        WarnWords.containsMatchIn(text) -> TermLineKind.Warn
        else -> TermLineKind.Out
    },
    text.removePrefix("$ "),
)

@Composable
private fun WideCodePane(
    files: List<ProjectFileEntry>,
    current: OpenFile?,
    onOpen: (String) -> Unit,
    onClose: () -> Unit,
    onAskKoda: (String) -> Unit,
) {
    if (files.isEmpty()) {
        Box(Modifier.fillMaxSize().background(Nv.bg).padding(PanePadding), contentAlignment = Alignment.Center) {
            NvStateBanner(
                kind = NvStateKind.Empty,
                title = "No files yet",
                body = "Koda writes the project's files as it builds.",
                mascot = Crew.Koda,
                modifier = Modifier.widthIn(max = 420.dp),
            )
        }
        return
    }
    Row(
        Modifier
            .fillMaxSize()
            .padding(horizontal = 12.dp, vertical = 4.dp)
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true),
    ) {
        LazyColumn(
            Modifier.width(FileTreeWidth).fillMaxHeight().background(Nv.rail),
            contentPadding = PaddingValues(vertical = 8.dp),
        ) {
            item {
                Text(
                    text = "FILES · ${files.size}",
                    style = NvType.meta.tabular().copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold),
                    color = Nv.text3,
                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                )
            }
            items(files, key = { it.path }) { file ->
                val selected = current?.path == file.path
                Row(
                    Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 6.dp, vertical = 1.dp)
                        .clip(NvShapes.sm)
                        .background(if (selected) Nv.surface2 else Color.Transparent)
                        .clickable(role = Role.Button) { onOpen(file.path) }
                        .padding(horizontal = 8.dp, vertical = 7.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    DsIcon(Lucide.FileCode, 14.dp, if (selected) Nv.accentText else Nv.text3)
                    Text(
                        text = file.path.substringAfterLast('/'),
                        style = NvType.monoSm,
                        color = if (selected) Nv.text else Nv.text2,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(FILL),
                    )
                }
            }
        }
        Box(Modifier.width(Hairline).fillMaxHeight().background(Nv.border))
        Box(Modifier.weight(FILL).fillMaxHeight().padding(CodePadding)) {
            if (current == null) {
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    NvStateBanner(
                        kind = NvStateKind.Empty,
                        title = "Select a file",
                        body = "Pick any file from the tree to inspect or quote it to Koda.",
                        mascot = Crew.Koda,
                        modifier = Modifier.widthIn(max = 360.dp),
                    )
                }
            } else {
                when (val text = current.text) {
                    Loadable.Loading -> CenteredLoading("Loading file")
                    is Loadable.Failed -> RetryNote(text.message) { onOpen(current.path) }
                    is Loadable.Ready -> {
                        val lines = remember(text.value) { codeTokens(text.value) }
                        CodeView(
                            tree = emptyList(),
                            path = current.path.substringAfterLast('/'),
                            lines = lines,
                            onAsk = { onAskKoda("About `${current.path}`: ") },
                            onAskLines = { from, to ->
                                onAskKoda("About `${current.path}` lines ${if (from == to) "$from" else "$from–$to"}: ")
                            },
                            modifier = Modifier.fillMaxSize(),
                            meta = "read-only",
                            showTree = false,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun CodePane(
    files: List<ProjectFileEntry>,
    current: OpenFile?,
    onOpen: (String) -> Unit,
    onClose: () -> Unit,
    onAskKoda: (String) -> Unit,
) {
    if (current != null) {
        Column(Modifier.fillMaxSize().background(Nv.bg).padding(top = 6.dp)) {
            when (val text = current.text) {
                Loadable.Loading -> CenteredLoading("Loading file")
                is Loadable.Failed -> RetryNote(text.message) { onOpen(current.path) }
                is Loadable.Ready -> {
                    val lines = remember(text.value) { codeTokens(text.value) }
                    CodeView(
                        tree = emptyList(),
                        path = current.path.substringAfterLast('/'),
                        lines = lines,
                        onAsk = { onAskKoda("About `${current.path}`: ") },
                        onAskLines = { from, to ->
                            onAskKoda("About `${current.path}` lines ${if (from == to) "$from" else "$from–$to"}: ")
                        },
                        modifier = Modifier.fillMaxSize().padding(horizontal = CodePadding).padding(bottom = CodePadding),
                        meta = "read-only",
                        showTree = false,
                    )
                }
            }
        }
        return
    }
    if (files.isEmpty()) {
        Box(Modifier.fillMaxSize().background(Nv.bg).padding(PanePadding), contentAlignment = Alignment.Center) {
            NvStateBanner(
                kind = NvStateKind.Empty,
                title = "No files yet",
                body = "Koda writes the project's files as it builds.",
                mascot = Crew.Koda,
            )
        }
        return
    }
    LazyColumn(
        Modifier.fillMaxSize().background(Nv.bg),
        contentPadding = PaddingValues(vertical = 8.dp, horizontal = 12.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        item {
            Text(
                text = "FILES · ${files.size}",
                style = NvType.meta.tabular().copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold),
                color = Nv.text3,
                modifier = Modifier.padding(horizontal = 4.dp, vertical = 4.dp),
            )
        }
        items(files, key = { it.path }) { file ->
            Row(
                Modifier
                    .fillMaxWidth()
                    .animateItem(
                        fadeInSpec = NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut),
                        placementSpec = NvMotion.tween(NvMotion.baseMs, NvMotion.easeOut),
                        fadeOutSpec = NvMotion.tween(NvMotion.fastMs, NvMotion.easeOut),
                    )
                    .nvCardSurface(shape = NvShapes.md, fill = Nv.surface, borderColor = Nv.border, showSpecular = false)
                    .clickable(role = Role.Button, onClickLabel = "Open ${file.path}") { onOpen(file.path) }
                    .padding(horizontal = 12.dp, vertical = RowPaddingV),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(RowGap),
            ) {
                DsIcon(Lucide.FileCode, FileGlyph, Nv.text3)
                Column(Modifier.weight(FILL)) {
                    Text(file.path.substringAfterLast('/'), style = NvType.monoSm, color = Nv.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    val folder = file.path.substringBeforeLast('/', missingDelimiterValue = "")
                    if (folder.isNotEmpty()) {
                        Text(folder, style = NvType.meta, color = Nv.text3, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                }
                Text(formatBytes(file.sizeBytes), style = NvType.meta.tabular(), color = Nv.text3)
            }
        }
    }
}

@Composable
internal fun ExportSheet(project: ProjectInfo, webUrl: String, onClose: () -> Unit) {
    val uri = LocalUriHandler.current
    val bytes = project.files.sumOf { it.sizeBytes }
    NvExportPanel(
        project = project.name,
        repo = "${project.files.size} files · ${formatBytes(bytes)}",
        database = if (project.relay) "Relay · schema and data" else "PostgreSQL · schema and data",
        onPush = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/session/${project.sessionId}") } },
        onDownload = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/${project.id}/api/export/zip") } },
        onClose = onClose,
    )
}

@Composable
private fun ColumnScope.IssuesSheet(project: ProjectInfo, viewModel: ProjectWorkspaceViewModel) {
    val issues by viewModel.issues.collectAsStateWithLifecycle()
    val closed by viewModel.showClosed.collectAsStateWithLifecycle()
    var filing by rememberSaveable { mutableStateOf(false) }

    SheetTitle("Issues", project.name) {
        if (!filing) {
            NvButton(
                label = "New issue",
                onClick = { filing = true },
                variant = NvButtonVariant.Secondary,
                size = NvButtonSize.Sm,
                leadingIcon = Lucide.Plus,
            )
        }
    }
    if (filing) {
        NewIssueForm(
            onFile = { title, body, kind, severity ->
                viewModel.fileIssue(title, body, kind, severity)
                filing = false
            },
            onCancel = { filing = false },
        )
        return
    }
    val counts = (issues as? Loadable.Ready<ProjectIssueList>)?.value
    NvSegmented(
        items = listOf(
            NvSegment("open", "Open", badge = counts?.open?.toInt() ?: 0),
            NvSegment("closed", "Closed", badge = counts?.closed?.toInt() ?: 0),
        ),
        selectedId = if (closed) "closed" else "open",
        onSelect = { viewModel.showClosedIssues(it == "closed") },
        modifier = Modifier.fillMaxWidth().padding(bottom = SectionGap),
    )
    when (val list = issues) {
        Loadable.Loading -> CenteredLoading("Loading issues")
        is Loadable.Failed -> RetryNote(list.message, viewModel::refreshIssues)
        is Loadable.Ready -> if (list.value.issues.isEmpty()) {
            NvStateBanner(
                kind = NvStateKind.Empty,
                title = if (closed) "No closed issues" else "No open issues",
                body = "Bugs and to-dos for this project show up here.",
            )
        } else {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                list.value.issues.forEach { issue ->
                    IssueRow(issue, onToggle = { viewModel.setIssueOpen(issue.number, !issue.open) })
                }
            }
        }
    }
}

@Composable
private fun IssueRow(issue: ProjectIssueInfo, onToggle: () -> Unit) {
    NvCard(contentPadding = PaddingValues(12.dp)) {
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.Top,
            horizontalArrangement = Arrangement.spacedBy(RowGap),
        ) {
            Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(issue.title, style = NvType.control.copy(fontWeight = FontWeight.SemiBold), color = Nv.text)
                if (issue.body.isNotBlank()) {
                    Text(
                        text = issue.body,
                        style = NvType.meta,
                        color = Nv.text2,
                        maxLines = ISSUE_BODY_LINES,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                val meta = listOfNotNull("#${issue.number}", issue.kind.replaceFirstChar { it.uppercase() }, issue.severity, issue.createdBy).joinToString(" · ")
                Text(meta, style = NvType.meta.tabular(), color = Nv.text3)
            }
            NvButton(
                label = if (issue.open) "Close" else "Reopen",
                onClick = onToggle,
                variant = NvButtonVariant.Ghost,
                size = NvButtonSize.Sm,
            )
        }
    }
}

@Composable
private fun NewIssueForm(
    onFile: (title: String, body: String, kind: String, severity: String) -> Unit,
    onCancel: () -> Unit,
) {
    var title by rememberSaveable { mutableStateOf("") }
    var body by rememberSaveable { mutableStateOf("") }
    var kind by rememberSaveable { mutableStateOf(KIND_BUG) }
    var severity by rememberSaveable { mutableStateOf(SEVERITY_MEDIUM) }

    Column(verticalArrangement = Arrangement.spacedBy(SectionGap)) {
        NvInput(value = title, onValueChange = { title = it }, label = "Title", placeholder = "Short summary")
        NvTextarea(value = body, onValueChange = { body = it }, label = "Details", placeholder = "Steps or context")
        NvChoiceChips(
            items = ISSUE_KINDS.map { NvSegment(it.first, it.second) },
            selectedId = kind,
            onSelect = { kind = it },
        )
        NvChoiceChips(
            items = ISSUE_SEVERITIES.map { NvSegment(it.first, it.second) },
            selectedId = severity,
            onSelect = { severity = it },
        )
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NvButton(label = "Cancel", onClick = onCancel, variant = NvButtonVariant.Ghost)
            NvButton(
                label = "File issue",
                onClick = { onFile(title, body, kind, severity) },
                variant = NvButtonVariant.Primary,
                enabled = title.isNotBlank(),
            )
        }
    }
}

@Composable
private fun ColumnScope.DeploySheet(
    deploy: Loadable<ProjectDeployInfo>,
    onPublish: () -> Unit,
    onRetry: () -> Unit,
) {
    val ready = (deploy as? Loadable.Ready)?.value
    SheetTitle("Deploy", ready?.url?.substringAfter(URL_SCHEME) ?: "Not published yet") {
        if (ready?.canPublish == true) {
            NvButton(
                label = if (ready.publishing) "Publishing…" else "Publish",
                onClick = onPublish,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Sm,
                enabled = !ready.publishing,
                loading = ready.publishing,
                leadingIcon = Lucide.Rocket,
            )
        }
    }
    when (deploy) {
        Loadable.Loading -> CenteredLoading("Loading publishes")
        is Loadable.Failed -> RetryNote(deploy.message, onRetry)
        is Loadable.Ready -> if (deploy.value.publishes.isEmpty()) {
            NvStateBanner(
                kind = NvStateKind.Empty,
                title = "No publishes yet",
                body = "Each publish shows here with how it went.",
            )
        } else {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                deploy.value.publishes.forEachIndexed { index, publish ->
                    val deployNumber = deploy.value.publishes.size - index
                    val tone = when (publish.status) {
                        "succeeded" -> NvBadgeTone.Accent
                        "failed" -> NvBadgeTone.Danger
                        "running" -> NvBadgeTone.Warn
                        else -> NvBadgeTone.Neutral
                    }
                    NvCard(contentPadding = PaddingValues(12.dp)) {
                        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Row(
                                Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text("Deploy #$deployNumber", style = NvType.control.tabular().copy(fontWeight = FontWeight.SemiBold), color = Nv.text)
                                NvBadge(label = publishLabel(publish.status), tone = tone, dot = true)
                            }
                            PublishLine(publish)
                            publish.error?.let { Text(it, style = NvType.meta, color = Nv.danger) }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun PublishLine(publish: ProjectPublishInfo) {
    val meta = listOfNotNull(publishLabel(publish.status), publish.createdBy, publish.createdAt.take(DATE_LENGTH)).joinToString(" · ")
    Text(meta, style = NvType.meta.tabular(), color = Nv.text3)
}

private fun publishLabel(status: String) = when (status) {
    "running" -> "Publishing"
    "succeeded" -> "Live"
    "failed" -> "Failed"
    else -> status.replaceFirstChar { it.uppercase() }
}

@Composable
private fun ColumnScope.MembersSheet(viewModel: ProjectWorkspaceViewModel) {
    val team by viewModel.team.collectAsStateWithLifecycle()
    val ready = (team as? Loadable.Ready<ProjectTeam>)?.value
    SheetTitle("Members", if (ready?.orgWide == true) "Everyone in the organization" else "Only the people added") {}
    when (val loaded = team) {
        Loadable.Loading -> CenteredLoading("Loading members")
        is Loadable.Failed -> RetryNote(loaded.message, viewModel::refreshTeam)
        is Loadable.Ready -> NvCard(contentPadding = PaddingValues(horizontal = 14.dp, vertical = 4.dp)) {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                loaded.value.people.forEachIndexed { index, person ->
                    Row(
                        Modifier.fillMaxWidth().padding(vertical = RowPaddingV),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(RowGap),
                    ) {
                        NomiAvatar(name = person.name, avatarUrl = person.avatarUrl, size = MemberAvatar)
                        Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                            Text(person.name, style = NvType.control.copy(fontWeight = FontWeight.Medium), color = Nv.text)
                            person.email?.let { Text(it, style = NvType.meta, color = Nv.text3) }
                        }
                        NvBadge(
                            label = if (person.isOwner) "Owner" else person.role.replaceFirstChar { it.uppercase() },
                            tone = if (person.isOwner) NvBadgeTone.Accent else NvBadgeTone.Neutral,
                        )
                    }
                    if (index < loaded.value.people.lastIndex) {
                        Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
                    }
                }
            }
        }
    }
}

@Composable
private fun SheetTitle(title: String, subtitle: String, actions: @Composable () -> Unit) {
    Row(
        Modifier.fillMaxWidth().padding(bottom = SectionGap),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = title,
                style = NvType.title.copy(fontSize = 18.sp, lineHeight = 22.sp),
                color = Nv.text,
                modifier = Modifier.semantics { heading() },
            )
            Text(
                text = subtitle,
                style = NvType.meta,
                color = Nv.text3,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        actions()
    }
}

@Composable
private fun RetryNote(message: String, onRetry: () -> Unit) {
    NvStateBanner(
        kind = NvStateKind.Error,
        title = "Something went wrong",
        body = message,
        actionLabel = "Try again",
        onAction = onRetry,
    )
}

@Composable
private fun CenteredLoading(label: String) {
    Column(
        Modifier
            .fillMaxWidth()
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = false)
            .semantics { contentDescription = label }
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        NvSkeleton(Modifier.fillMaxWidth(0.4f), height = 14.dp)
        NvSkeleton(Modifier.fillMaxWidth(0.9f), height = 12.dp)
        NvSkeleton(Modifier.fillMaxWidth(0.7f), height = 12.dp)
    }
}

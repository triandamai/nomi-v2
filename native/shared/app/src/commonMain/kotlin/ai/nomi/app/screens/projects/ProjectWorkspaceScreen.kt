package ai.nomi.app.screens.projects

import ai.nomi.data.ProjectDeployInfo
import ai.nomi.data.ProjectFileEntry
import ai.nomi.data.ProjectInfo
import ai.nomi.data.ProjectIssueInfo
import ai.nomi.data.ProjectIssueList
import ai.nomi.data.ProjectPublishInfo
import ai.nomi.data.ProjectTeam
import ai.nomi.designsystem.component.ButtonGroupOption
import ai.nomi.designsystem.component.NomiAvatar
import ai.nomi.designsystem.component.NomiButton
import ai.nomi.designsystem.component.NomiButtonGroup
import ai.nomi.designsystem.component.NomiButtonSize
import ai.nomi.designsystem.component.NomiButtonVariant
import ai.nomi.designsystem.component.NomiFilterChip
import ai.nomi.designsystem.component.NomiLoadingIndicator
import ai.nomi.designsystem.component.NomiTextField
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsIconButton
import ai.nomi.designsystem.ds.DsIconButtonVariant
import ai.nomi.designsystem.ds.DsMotion
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsStatus
import ai.nomi.designsystem.ds.EmptyState
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.StatusKind
import ai.nomi.designsystem.ds.StepState
import ai.nomi.designsystem.ds.builds.BuildingStep
import ai.nomi.designsystem.ds.builds.CodeView
import ai.nomi.designsystem.ds.builds.DeviceBar
import ai.nomi.designsystem.ds.builds.ExportPanel
import ai.nomi.designsystem.ds.builds.PhoneFrame
import ai.nomi.designsystem.ds.builds.PreviewBuilding
import ai.nomi.designsystem.ds.builds.TermLine
import ai.nomi.designsystem.ds.builds.TermLineKind
import ai.nomi.designsystem.ds.builds.Terminal
import ai.nomi.designsystem.ds.chat.codeTokens
import ai.nomi.designsystem.ds.mobile.NavBar
import ai.nomi.designsystem.ds.mobile.PhoneButton
import ai.nomi.designsystem.ds.mobile.PhoneButtonVariant
import ai.nomi.designsystem.ds.mobile.ProjectNav
import ai.nomi.designsystem.ds.mobile.PublishReady
import ai.nomi.designsystem.ds.mobile.SheetHeader
import ai.nomi.designsystem.ds.mobile.SheetRow
import ai.nomi.designsystem.ds.mobile.WorkspaceSwitch
import ai.nomi.designsystem.ds.mobile.WorkspaceView
import ai.nomi.designsystem.ds.projects.PhoneAskBar
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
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
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.koin.compose.koinInject
import org.koin.compose.viewmodel.koinViewModel
import org.koin.core.parameter.parametersOf
import ai.nomi.app.resources.Res
import ai.nomi.app.resources.action_cancel
import ai.nomi.app.resources.issue_bug
import ai.nomi.app.resources.issue_critical
import ai.nomi.app.resources.issue_feature
import ai.nomi.app.resources.issue_high
import ai.nomi.app.resources.issue_low
import ai.nomi.app.resources.issue_medium
import ai.nomi.app.resources.issue_task
import ai.nomi.app.resources.projects_files
import ai.nomi.app.resources.projects_live
import ai.nomi.app.resources.projects_not_published
import ai.nomi.app.resources.try_again
import ai.nomi.app.resources.ws_admin_publish
import ai.nomi.app.resources.ws_all_files
import ai.nomi.app.resources.ws_all_projects
import ai.nomi.app.resources.ws_ask_about
import ai.nomi.app.resources.ws_ask_lines
import ai.nomi.app.resources.ws_backend_setup
import ai.nomi.app.resources.ws_building
import ai.nomi.app.resources.ws_close
import ai.nomi.app.resources.ws_closed
import ai.nomi.app.resources.ws_closed_count
import ai.nomi.app.resources.ws_database
import ai.nomi.app.resources.ws_deploy
import ai.nomi.app.resources.ws_dismiss
import ai.nomi.app.resources.ws_domain
import ai.nomi.app.resources.ws_everyone
import ai.nomi.app.resources.ws_export
import ai.nomi.app.resources.ws_failed
import ai.nomi.app.resources.ws_file_issue
import ai.nomi.app.resources.ws_files_caps
import ai.nomi.app.resources.ws_files_count
import ai.nomi.app.resources.ws_fix_request
import ai.nomi.app.resources.ws_issue_details
import ai.nomi.app.resources.ws_issue_title
import ai.nomi.app.resources.ws_issues
import ai.nomi.app.resources.ws_issues_body
import ai.nomi.app.resources.ws_issues_count
import ai.nomi.app.resources.ws_loading_file
import ai.nomi.app.resources.ws_loading_issues
import ai.nomi.app.resources.ws_loading_logs
import ai.nomi.app.resources.ws_loading_members
import ai.nomi.app.resources.ws_loading_preview
import ai.nomi.app.resources.ws_loading_publishes
import ai.nomi.app.resources.ws_logged_errors
import ai.nomi.app.resources.ws_logs_run
import ai.nomi.app.resources.ws_members
import ai.nomi.app.resources.ws_monitor
import ai.nomi.app.resources.ws_more_tools
import ai.nomi.app.resources.ws_new_issue
import ai.nomi.app.resources.ws_no_closed
import ai.nomi.app.resources.ws_no_files
import ai.nomi.app.resources.ws_no_files_body
import ai.nomi.app.resources.ws_no_logs
import ai.nomi.app.resources.ws_no_open
import ai.nomi.app.resources.ws_no_publishes
import ai.nomi.app.resources.ws_no_publishes_body
import ai.nomi.app.resources.ws_not_published
import ai.nomi.app.resources.ws_only_added
import ai.nomi.app.resources.ws_open_app
import ai.nomi.app.resources.ws_open_browser
import ai.nomi.app.resources.ws_open_count
import ai.nomi.app.resources.ws_open_file
import ai.nomi.app.resources.ws_open_issues
import ai.nomi.app.resources.ws_open_live
import ai.nomi.app.resources.ws_opening
import ai.nomi.app.resources.ws_owner
import ai.nomi.app.resources.ws_phone
import ai.nomi.app.resources.ws_placeholder
import ai.nomi.app.resources.ws_planning
import ai.nomi.app.resources.ws_publish
import ai.nomi.app.resources.ws_publish_hint
import ai.nomi.app.resources.ws_publishing
import ai.nomi.app.resources.ws_publishing_dot
import ai.nomi.app.resources.ws_publishing_ellipsis
import ai.nomi.app.resources.ws_read_only
import ai.nomi.app.resources.ws_ready
import ai.nomi.app.resources.ws_reopen
import ai.nomi.app.resources.ws_schema_data
import ai.nomi.app.resources.ws_settings
import ai.nomi.app.resources.ws_share
import ai.nomi.app.resources.ws_step_code
import ai.nomi.app.resources.ws_stopped
import ai.nomi.app.resources.ws_tab_chat
import ai.nomi.app.resources.ws_tab_code
import ai.nomi.app.resources.ws_tab_preview
import ai.nomi.app.resources.ws_tab_terminal
import ai.nomi.app.resources.ws_tabs
import ai.nomi.app.resources.ws_went_wrong
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.resolve
import ai.nomi.designsystem.i18n.textTemplate
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import ai.nomi.app.resources.ws_deployments
import ai.nomi.app.resources.ws_design
import ai.nomi.app.resources.ws_design_body
import ai.nomi.app.resources.ws_design_for
import ai.nomi.app.resources.ws_files_n
import ai.nomi.app.resources.ws_free_address
import ai.nomi.app.resources.ws_live_deploy
import ai.nomi.app.resources.ws_monitor_cost
import ai.nomi.app.resources.ws_open_n
import ai.nomi.app.resources.ws_read_only_cap
import ai.nomi.app.resources.ws_relay_database
import ai.nomi.app.resources.ws_traffic_logs
import ai.nomi.app.resources.ws_under_hood
import ai.nomi.app.resources.ws_web_app
import ai.nomi.app.resources.ws_what_koda_ran

const val PROJECT_WORKSPACE_TAG = "project_workspace"

/** Keeps a project's tools view model apart from the workspace's on the same entry. */
private const val TOOLS_KEY_PREFIX = "tools:"

private const val TAB_CHAT = "chat"
private const val TAB_PREVIEW = "preview"
private const val TAB_CODE = "code"
private const val TAB_DESIGN = "design"
private const val TAB_TERMINAL = "terminal"
private const val URL_SCHEME = "://"
private const val FILL = 1f
private const val TITLE_WEIGHT = 700

private val BarPaddingH = 4.dp
private val BarPaddingV = 4.dp
private val ToolInnerGap = 6.dp
private val NoticePaddingV = 8.dp
private const val ISSUE_BODY_LINES = 2
private val ToolsGap = 8.dp
private val ToolPaddingH = 12.dp
private val PanePadding = 16.dp
private val SectionGap = 12.dp
private val RowGap = 10.dp
private val RowPaddingV = 10.dp
private val FileGlyph = 18.dp
private val CodePadding = 12.dp
private val CardPadding = 16.dp
private val SheetPaddingBottom = 24.dp
private val MemberAvatar = 36.dp
private val EmptyMaxWidth = 320.dp
private val Hairline = 1.dp
private val PhoneWidth = 300.dp
private val PreviewMascot = 48.dp
private val EmptyGlyph = 28.dp
private val PreviewBottomClearance = 84.dp
/** Inside the phone frame the page is white, whatever the theme. */
private val PhoneInk = androidx.compose.ui.graphics.Color(0xFF111111)
private val PhoneInkSoft = androidx.compose.ui.graphics.Color(0xFF5F6368)

/** Which tool sheet is open over the workspace. */
enum class ProjectSheet { Tools, Issues, Deploy, Domain, Monitor, Database, Members, Settings, Export }

const val PROJECT_TAB_CHAT = TAB_CHAT
const val PROJECT_TAB_PREVIEW = TAB_PREVIEW
const val PROJECT_TAB_CODE = TAB_CODE
const val PROJECT_TAB_DESIGN = TAB_DESIGN
const val PROJECT_TAB_TERMINAL = TAB_TERMINAL

/**
 * A chat as it opens: a project's chat in its workspace (like the web's project page, on a phone), anything else as
 * the chat itself. Projects already seen open straight into the workspace.
 */
@Composable
fun ChatDestination(
    workspace: ProjectWorkspaceViewModel,
    chat: ChatViewModel,
    knownProject: Boolean,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val lookup by workspace.lookup.collectAsStateWithLifecycle()
    when (val found = lookup) {
        is ProjectLookup.Project -> ProjectWorkspace(found.project, workspace, chat, onBack, modifier)
        ProjectLookup.Unknown -> if (knownProject) {
            Box(modifier.fillMaxSize().background(NomiTheme.extendedColors.ground), contentAlignment = Alignment.Center) {
                NomiLoadingIndicator(contentDescription = stringResource(Res.string.ws_opening))
            }
        } else {
            ChatScreen(chat, modifier, onBack = onBack)
        }
        ProjectLookup.NotAProject -> ChatScreen(chat, modifier, onBack = onBack)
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
    LaunchedEffect(left) {
        // Moved to another organization or deleted: nothing left to show here.
        if (left) onBack()
    }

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
        },
        onDismissNotice = viewModel::noticeShown,
        onOpenFile = viewModel::openFile,
        onCloseFile = viewModel::closeFile,
        modifier = modifier,
        terminal = terminal,
        onLoadTerminal = { tools.loadHealth() },
        onAskKoda = { text ->
            // Into the chat's composer to finish and send, like the web's code quote.
            chat.onDraftChange(text)
            tab = TAB_CHAT
        },
        onExport = { sheet = ProjectSheet.Export },
    ) {
        ChatScreen(chat, embedded = true, placeholder = stringResource(Res.string.ws_placeholder))
    }

    sheet?.let { which ->
        val readyDeploy = (deploy as? Loadable.Ready)?.value
        ModalBottomSheet(
            onDismissRequest = { sheet = null },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = if (which == ProjectSheet.Tools) Ds.surface else MaterialTheme.colorScheme.surfaceContainerLow,
            dragHandle = if (which == ProjectSheet.Tools) null else ({ androidx.compose.material3.BottomSheetDefaults.DragHandle() }),
        ) {
            if (which == ProjectSheet.Tools) {
                ProjectToolsMenuSheet(
                    project = project,
                    deploy = readyDeploy,
                    onClose = { sheet = null },
                    onOpenTool = { next ->
                        sheet = next
                        when (next) {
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
                    },
                    onOpenScreen = { next ->
                        sheet = null
                        if (next == TAB_TERMINAL) tools.loadHealth()
                        tab = next
                    },
                )
            } else {
                Column(Modifier.fillMaxWidth().padding(horizontal = PanePadding).padding(bottom = SheetPaddingBottom).navigationBarsPadding()) {
                    when (which) {
                        ProjectSheet.Tools -> Unit
                        ProjectSheet.Issues -> IssuesSheet(project, viewModel)
                        ProjectSheet.Export -> ExportSheet(project, webUrl, onClose = { sheet = null })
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
            }
        }
    }
}

/** The project's deploy logs for the Terminal tab: loading, the lines, or why they couldn't load. */
data class TerminalLog(val lines: Loadable<List<String>>, val note: String? = null)

/**
 * The project's workspace on a phone (matching frontend-new `PhoneWorkspace.svelte`):
 * - Main view (`Chat | Preview`): `ProjectNav` (back, name + live status, Publish pill, `···` tools menu)
 *   above a two-way `WorkspaceSwitch` (`Chat | Preview`).
 * - Pushed screens (`Code`, `Design`, `Terminal`): opened from the `···` Tools bottom sheet, with their
 *   own `NavBar` and Back button returning to the workspace.
 */
@Composable
fun ProjectWorkspaceContent(
    project: ProjectInfo,
    deploy: Loadable<ProjectDeployInfo>,
    notice: UiText?,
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
    Column(modifier.fillMaxSize().background(Ds.bg).testTag(PROJECT_WORKSPACE_TAG)) {
        Column(Modifier.statusBarsPadding()) {
            when {
                tab == TAB_CODE && openFile != null -> NavBar(
                    title = openFile.path.substringAfterLast('/'),
                    who = Crew.Koda to stringResource(Res.string.ws_read_only_cap),
                    onBack = onCloseFile,
                )
                tab == TAB_CODE -> NavBar(
                    title = stringResource(Res.string.ws_tab_code),
                    who = Crew.Koda to stringResource(Res.string.ws_read_only_cap),
                    onBack = { onTabChange(TAB_CHAT) },
                )
                tab == TAB_DESIGN -> NavBar(
                    title = stringResource(Res.string.ws_design),
                    who = Crew.Sora to stringResource(Res.string.ws_read_only_cap),
                    onBack = { onTabChange(TAB_CHAT) },
                )
                tab == TAB_TERMINAL -> NavBar(
                    title = stringResource(Res.string.ws_tab_terminal),
                    who = Crew.Koda to stringResource(Res.string.ws_what_koda_ran),
                    onBack = { onTabChange(TAB_CHAT) },
                )
                else -> {
                    ProjectNav(
                        project = project.name,
                        status = workspaceStatusLine(project, ready),
                        publish = ready.toPublishReady(),
                        live = ready?.url != null,
                        onBack = onBack,
                        onMenu = { onOpenTool(ProjectSheet.Tools) },
                        onPublish = if (ready != null && (ready.canPublish || ready.publishes.firstOrNull()?.status == PUBLISH_FAILED)) onPublish else null,
                    )
                    WorkspaceSwitch(
                        value = if (tab == TAB_PREVIEW) WorkspaceView.Preview else WorkspaceView.Chat,
                        onChange = { next ->
                            onTabChange(if (next == WorkspaceView.Preview) TAB_PREVIEW else TAB_CHAT)
                        },
                    )
                }
            }
            AnimatedVisibility(notice != null, enter = expandVertically(DsMotion.spatial()) + fadeIn(), exit = shrinkVertically(DsMotion.fast()) + fadeOut()) {
                Text(
                    notice?.resolve().orEmpty(),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onErrorContainer,
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(MaterialTheme.colorScheme.errorContainer)
                        .clickable(onClickLabel = stringResource(Res.string.ws_dismiss), onClick = onDismissNotice)
                        .padding(horizontal = PanePadding, vertical = NoticePaddingV),
                )
            }
        }
        // The bar above already sits below the status bar. Tabs cross-fade like the web's pane.
        Box(Modifier.weight(FILL).consumeWindowInsets(WindowInsets.statusBars)) {
            val fadeIn = fadeIn(DsMotion.effects())
            val fadeOut = fadeOut(DsMotion.fast())
            AnimatedContent(if (isPushed) tab else if (tab == TAB_PREVIEW) TAB_PREVIEW else TAB_CHAT, transitionSpec = { fadeIn togetherWith fadeOut }, label = "project-tab") { shown ->
                when (shown) {
                    TAB_CHAT -> chat()
                    TAB_PREVIEW -> PreviewPane(project, deploy, onPublish = onPublish, onRetry = onRetryDeploy, onAsk = { onTabChange(TAB_CHAT) })
                    TAB_DESIGN -> DesignPane(project)
                    TAB_TERMINAL -> TerminalPane(project, terminal, onRetry = onLoadTerminal, onAskKoda = onAskKoda)
                    else -> CodePane(project.files, openFile, onOpenFile, onCloseFile, onAskKoda)
                }
            }
        }
    }
}

private fun ProjectDeployInfo?.toPublishReady(): PublishReady = when {
    this == null -> PublishReady.Idle
    publishing -> PublishReady.Publishing
    publishes.firstOrNull()?.status == PUBLISH_FAILED -> PublishReady.Failed
    canPublish -> PublishReady.Ready
    else -> PublishReady.Idle
}

@Composable
private fun workspaceStatusLine(project: ProjectInfo, deploy: ProjectDeployInfo?): String = when {
    deploy?.publishing == true -> stringResource(Res.string.ws_publishing_ellipsis)
    deploy?.url != null -> {
        val count = deploy.publishes.size
        if (count > 0) stringResource(Res.string.ws_live_deploy, count) else stringResource(Res.string.projects_live)
    }
    else -> statusLabel(project.status)
}

/**
 * The `···` Workspace Tools bottom sheet (matching frontend-new `PhoneWorkspace.svelte`):
 * Deployments, Domain, Monitor & cost, Database/Relay, Issues, Settings; then Under the hood
 * (Code, Design, Terminal); then Share and Export buttons.
 */
@Composable
internal fun ProjectToolsMenuSheet(
    project: ProjectInfo,
    deploy: ProjectDeployInfo?,
    onClose: () -> Unit,
    onOpenTool: (ProjectSheet) -> Unit,
    onOpenScreen: (String) -> Unit,
) {
    val liveHost = deploy?.url?.substringAfter(URL_SCHEME)?.trimEnd('/')
    val subtitle = buildString {
        append(if (project.stack.isNotBlank()) project.stack else stringResource(Res.string.ws_web_app))
        append(" · ")
        append(workspaceStatusLine(project, deploy))
    }
    Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).navigationBarsPadding().padding(bottom = SheetPaddingBottom)) {
        SheetHeader(title = project.name, subtitle = subtitle, onClose = onClose)
        Column(Modifier.fillMaxWidth()) {
            SheetRow(
                icon = Lucide.Rocket,
                label = stringResource(Res.string.ws_deployments),
                meta = deploy?.publishes?.size?.takeIf { it > 0 }?.toString(),
                more = true,
                onClick = { onOpenTool(ProjectSheet.Deploy) },
            )
            SheetRow(
                icon = Lucide.Link,
                label = stringResource(Res.string.ws_domain),
                meta = liveHost ?: stringResource(Res.string.ws_free_address),
                more = true,
                onClick = { onOpenTool(ProjectSheet.Domain) },
            )
            SheetRow(
                icon = Lucide.Activity,
                label = stringResource(Res.string.ws_monitor_cost),
                meta = stringResource(Res.string.ws_traffic_logs),
                more = true,
                onClick = { onOpenTool(ProjectSheet.Monitor) },
            )
            SheetRow(
                icon = Lucide.Database,
                label = if (project.relay) stringResource(Res.string.ws_relay_database) else stringResource(Res.string.ws_database),
                more = true,
                onClick = { onOpenTool(ProjectSheet.Database) },
            )
            SheetRow(
                icon = Lucide.Alert,
                label = stringResource(Res.string.ws_issues),
                meta = if (project.openIssues > 0) stringResource(Res.string.ws_open_n, project.openIssues) else null,
                more = true,
                onClick = { onOpenTool(ProjectSheet.Issues) },
            )
            SheetRow(
                icon = Lucide.Settings,
                label = stringResource(Res.string.ws_settings),
                more = true,
                onClick = { onOpenTool(ProjectSheet.Settings) },
            )
            Text(
                stringResource(Res.string.ws_under_hood),
                style = Ds.labelCaps,
                color = Ds.text3,
                modifier = Modifier.padding(start = PanePadding, end = PanePadding, top = SectionGap, bottom = BarPaddingV),
            )
            SheetRow(
                icon = Lucide.Code,
                label = stringResource(Res.string.ws_tab_code),
                meta = if (project.files.isNotEmpty()) pluralStringResource(Res.plurals.ws_files_n, project.files.size, project.files.size) else stringResource(Res.string.ws_read_only_cap),
                more = true,
                onClick = { onOpenScreen(TAB_CODE) },
            )
            SheetRow(
                icon = Lucide.Sparkles,
                label = stringResource(Res.string.ws_design),
                meta = stringResource(Res.string.ws_read_only_cap),
                more = true,
                onClick = { onOpenScreen(TAB_DESIGN) },
            )
            SheetRow(
                icon = Lucide.Terminal,
                label = stringResource(Res.string.ws_tab_terminal),
                meta = stringResource(Res.string.ws_what_koda_ran),
                more = true,
                onClick = { onOpenScreen(TAB_TERMINAL) },
            )
            Row(
                Modifier.fillMaxWidth().padding(horizontal = PanePadding).padding(top = SectionGap),
                horizontalArrangement = Arrangement.spacedBy(ToolsGap),
            ) {
                PhoneButton(
                    label = stringResource(Res.string.ws_share),
                    icon = Lucide.Share,
                    variant = PhoneButtonVariant.Secondary,
                    onClick = { onOpenTool(ProjectSheet.Members) },
                    modifier = Modifier.weight(FILL),
                )
                PhoneButton(
                    label = stringResource(Res.string.ws_export),
                    icon = Lucide.Download,
                    variant = PhoneButtonVariant.Secondary,
                    onClick = { onOpenTool(ProjectSheet.Export) },
                    modifier = Modifier.weight(FILL),
                )
            }
        }
    }
}

private const val STATUS_READY = "ready"
private const val PUBLISH_FAILED = "failed"

@Composable
private fun statusLabel(status: String) = when (status) {
    "planning" -> stringResource(Res.string.ws_planning)
    "building" -> stringResource(Res.string.ws_building)
    STATUS_READY -> stringResource(Res.string.ws_ready)
    "failed" -> stringResource(Res.string.ws_failed)
    else -> status.replaceFirstChar { it.uppercase() }
}

/** The Design pushed screen: Sora's design canvas state for the project. */
@Composable
private fun DesignPane(project: ProjectInfo) {
    Box(Modifier.fillMaxSize().padding(PanePadding), contentAlignment = Alignment.Center) {
        EmptyState(
            Lucide.Sparkles,
            stringResource(Res.string.ws_design_for, project.name),
            stringResource(Res.string.ws_design_body),
        )
    }
}

/**
 * The Preview tab: the web's address bar (where it runs, open in the browser) and device bar, then the app in a
 * phone frame: live, being published (its steps), or not yet published, with the floating Ask bar.
 */
@Composable
private fun PreviewPane(
    project: ProjectInfo,
    deploy: Loadable<ProjectDeployInfo>,
    onPublish: () -> Unit,
    onRetry: () -> Unit,
    onAsk: () -> Unit,
) {
    val uri = LocalUriHandler.current
    Box(Modifier.fillMaxSize()) {
        Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(start = PanePadding, end = PanePadding, top = PanePadding, bottom = PreviewBottomClearance),
            verticalArrangement = Arrangement.spacedBy(SectionGap),
        ) {
            when (deploy) {
                Loadable.Loading -> CenteredLoading(stringResource(Res.string.ws_loading_preview))
                is Loadable.Failed -> RetryNote(deploy.message, onRetry)
                is Loadable.Ready -> {
                    val info = deploy.value
                    val url = info.url
                    AddressBar(
                        status = when {
                            info.publishing -> stringResource(Res.string.ws_publishing)
                            url != null -> stringResource(Res.string.projects_live)
                            else -> stringResource(Res.string.ws_stopped)
                        },
                        running = url != null,
                        address = url?.substringAfter(URL_SCHEME)?.trimEnd('/') ?: stringResource(Res.string.projects_not_published),
                        onOpen = url?.let { { runCatching { uri.openUri(it) } } },
                    )
                    DeviceBar(stringResource(Res.string.ws_phone), onDevice = {})
                    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.TopCenter) {
                        PhoneFrame(width = PhoneWidth) {
                            when {
                                info.publishing -> PreviewBuilding(
                                    listOf(
                                        BuildingStep(stringResource(Res.string.ws_step_code), StepState.Done),
                                        BuildingStep(stringResource(Res.string.ws_building), StepState.Running),
                                        BuildingStep(stringResource(Res.string.ws_publishing), StepState.Waiting),
                                    ),
                                )
                                url != null -> LivePreview(project, url, info.publishes.firstOrNull(), onOpen = { runCatching { uri.openUri(url) } })
                                else -> NotPublished(info, onPublish)
                            }
                        }
                    }
                    info.backendSetupStep?.let { step -> Text(stringResource(Res.string.ws_backend_setup, step), style = Ds.caption, color = Ds.text2) }
                    info.backendSetupError?.let { Text(it, style = Ds.caption, color = Ds.danger) }
                }
            }
        }
        Box(Modifier.align(Alignment.BottomCenter).fillMaxWidth().padding(PanePadding).navigationBarsPadding()) {
            PhoneAskBar(onAsk = onAsk)
        }
    }
}

/** `PreviewAddressBar`: where the preview runs (a dot for running), the address, and open in the browser. */
@Composable
private fun AddressBar(status: String, running: Boolean, address: String, onOpen: (() -> Unit)?) {
    Row(
        Modifier.fillMaxWidth().clip(DsShapes.full).background(Ds.surface).border(Hairline, Ds.border, DsShapes.full).padding(start = ToolPaddingH, end = BarPaddingH),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(ToolInnerGap),
    ) {
        DsStatus(if (running) StatusKind.Live else StatusKind.Idle, status, small = true)
        Text(address, style = Ds.mono, color = Ds.text2, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(FILL))
        if (onOpen != null) DsIconButton(Lucide.ExternalLink, stringResource(Res.string.ws_open_browser), onOpen, variant = DsIconButtonVariant.Ghost, small = true)
    }
}

/** The live app in the frame: its name, address, latest publish, and open it. */
@Composable
private fun ColumnScope.LivePreview(project: ProjectInfo, url: String, latest: ProjectPublishInfo?, onOpen: () -> Unit) {
    Column(
        Modifier.weight(FILL).fillMaxWidth().padding(PanePadding),
        verticalArrangement = Arrangement.spacedBy(RowGap, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Mascot(Crew.Koda, PreviewMascot)
        Text(project.name, style = MaterialTheme.typography.titleMedium, color = PhoneInk)
        Text(url.substringAfter(URL_SCHEME).trimEnd('/'), style = Ds.mono, color = PhoneInkSoft)
        latest?.let { Text(publishLabel(it.status), style = Ds.caption, color = PhoneInkSoft) }
        DsButton(stringResource(Res.string.ws_open_app), onOpen, iconEnd = Lucide.ExternalLink)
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
        Text(stringResource(Res.string.ws_not_published), style = MaterialTheme.typography.titleSmall, color = PhoneInk)
        Text(
            stringResource(if (info.canPublish) Res.string.ws_publish_hint else Res.string.ws_admin_publish),
            style = Ds.caption,
            color = PhoneInkSoft,
            textAlign = TextAlign.Center,
        )
        if (info.canPublish) DsButton(stringResource(Res.string.ws_publish), onPublish, iconStart = Lucide.Rocket)
    }
}

/** The Terminal tab: the app's latest logs, read-only, with asking Koda to fix what failed. */
@Composable
private fun TerminalPane(project: ProjectInfo, log: TerminalLog, onRetry: () -> Unit, onAskKoda: (String) -> Unit) {
    Box(Modifier.fillMaxSize().padding(PanePadding)) {
        when (val lines = log.lines) {
            Loadable.Loading -> CenteredLoading(stringResource(Res.string.ws_loading_logs))
            is Loadable.Failed -> RetryNote(lines.message, onRetry)
            is Loadable.Ready -> {
                val shown = lines.value.map(::termLine).ifEmpty { listOf(TermLine(TermLineKind.Out, log.note ?: stringResource(Res.string.ws_no_logs))) }
                val failed = shown.any { it.kind == TermLineKind.Error }
                val fixRequest = stringResource(Res.string.ws_fix_request)
                Terminal(
                    run = stringResource(Res.string.ws_logs_run, project.name),
                    note = stringResource(Res.string.ws_read_only),
                    lines = shown,
                    modifier = Modifier.fillMaxSize(),
                    failureTitle = if (failed) stringResource(Res.string.ws_logged_errors) else null,
                    onFix = if (failed) ({ onAskKoda(fixRequest) }) else null,
                )
            }
        }
    }
}

private val ErrorWords = Regex("\\b(error|fatal|panic|exception|failed)\\b", RegexOption.IGNORE_CASE)
private val WarnWords = Regex("\\b(warn|warning)\\b", RegexOption.IGNORE_CASE)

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

/**
 * The Code tab: the project's files; one opens in the design system's code view, read-only, where a file or the
 * lines picked can be taken to Koda in the chat.
 */
@Composable
private fun CodePane(files: List<ProjectFileEntry>, current: OpenFile?, onOpen: (String) -> Unit, onClose: () -> Unit, onAskKoda: (String) -> Unit) {
    if (current != null) {
        Column(Modifier.fillMaxSize().padding(top = BarPaddingV)) {
            when (val text = current.text) {
                Loadable.Loading -> CenteredLoading(stringResource(Res.string.ws_loading_file))
                is Loadable.Failed -> RetryNote(text.message) { onOpen(current.path) }
                is Loadable.Ready -> {
                    val lines = remember(text.value) { codeTokens(text.value) }
                    val askAbout = textTemplate(Res.string.ws_ask_about)
                    val askLines = textTemplate(Res.string.ws_ask_lines, 2)
                    CodeView(
                        tree = emptyList(),
                        path = current.path.substringAfterLast('/'),
                        lines = lines,
                        onAsk = { onAskKoda(askAbout(current.path)) },
                        onAskLines = { from, to ->
                            onAskKoda(askLines(current.path, if (from == to) "$from" else "$from–$to"))
                        },
                        modifier = Modifier.fillMaxSize().padding(horizontal = CodePadding).padding(bottom = CodePadding),
                        meta = stringResource(Res.string.ws_read_only),
                        showTree = false,
                    )
                }
            }
        }
        return
    }
    if (files.isEmpty()) {
        Box(Modifier.fillMaxSize().padding(PanePadding), contentAlignment = Alignment.Center) {
            EmptyState(Lucide.FileCode, stringResource(Res.string.ws_no_files), stringResource(Res.string.ws_no_files_body))
        }
        return
    }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(vertical = BarPaddingV)) {
        item { Text(stringResource(Res.string.ws_files_count, files.size), style = Ds.labelCaps, color = Ds.text3, modifier = Modifier.padding(horizontal = PanePadding, vertical = BarPaddingV)) }
        items(files, key = { it.path }) { file ->
            Row(
                Modifier
                    .fillMaxWidth()
                    .animateItem(fadeInSpec = DsMotion.effects(), placementSpec = DsMotion.spatial(), fadeOutSpec = DsMotion.fast())
                    .clickable(role = Role.Button, onClickLabel = stringResource(Res.string.ws_open_file, file.path)) { onOpen(file.path) }
                    .padding(horizontal = PanePadding, vertical = RowPaddingV),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(RowGap),
            ) {
                DsIcon(Lucide.FileCode, FileGlyph, Ds.text3)
                Column(Modifier.weight(FILL)) {
                    Text(file.path.substringAfterLast('/'), style = Ds.mono, color = Ds.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    val folder = file.path.substringBeforeLast('/', missingDelimiterValue = "")
                    if (folder.isNotEmpty()) Text(folder, style = Ds.caption, color = Ds.text3, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
                Text(formatBytes(file.sizeBytes), style = Ds.label, color = Ds.text3)
            }
        }
    }
}

/** Exporting the project (`ExportDialog`): its repo, database and env names; download the zip or push to GitHub. */
@Composable
internal fun ExportSheet(project: ProjectInfo, webUrl: String, onClose: () -> Unit) {
    val uri = LocalUriHandler.current
    val bytes = project.files.sumOf { it.sizeBytes }
    ExportPanel(
        project = project.name,
        repo = pluralStringResource(Res.plurals.projects_files, project.files.size, project.files.size) + " · " + formatBytes(bytes),
        database = stringResource(Res.string.ws_schema_data, if (project.relay) "Relay" else "PostgreSQL"),
        onPush = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/session/${project.sessionId}") } },
        onDownload = { runCatching { uri.openUri("${webUrl.trimEnd('/')}/projects/${project.id}/api/export/zip") } },
        onClose = onClose,
    )
}

private const val KIND_BUG = "bug"
private const val SEVERITY_MEDIUM = "medium"
private val ISSUE_KINDS = listOf("bug" to Res.string.issue_bug, "feature" to Res.string.issue_feature, "task" to Res.string.issue_task)
private val ISSUE_SEVERITIES = listOf(
    "low" to Res.string.issue_low,
    "medium" to Res.string.issue_medium,
    "high" to Res.string.issue_high,
    "critical" to Res.string.issue_critical,
)

/** A kind or severity as the person reads it; one the app doesn't know shows as the server sent it. */
@Composable
private fun List<Pair<String, StringResource>>.labelFor(value: String): String =
    firstOrNull { it.first == value }?.let { stringResource(it.second) } ?: value.replaceFirstChar { it.uppercase() }

/** `IssuesPanel.svelte`: open or closed issues, each closed or reopened in place, and a form to file one. */
@Composable
private fun ColumnScope.IssuesSheet(project: ProjectInfo, viewModel: ProjectWorkspaceViewModel) {
    val issues by viewModel.issues.collectAsStateWithLifecycle()
    val closed by viewModel.showClosed.collectAsStateWithLifecycle()
    var filing by rememberSaveable { mutableStateOf(false) }
    SheetTitle(stringResource(Res.string.ws_issues), project.name) {
        if (!filing) NomiButton(onClick = { filing = true }, variant = NomiButtonVariant.Tonal) { Text(stringResource(Res.string.ws_new_issue)) }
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
    NomiButtonGroup(
        options = listOf(
            ButtonGroupOption("open", counts?.let { stringResource(Res.string.ws_open_count, it.open) } ?: stringResource(Res.string.ws_open_issues)),
            ButtonGroupOption("closed", counts?.let { stringResource(Res.string.ws_closed_count, it.closed) } ?: stringResource(Res.string.ws_closed)),
        ),
        selected = if (closed) "closed" else "open",
        onSelect = { viewModel.showClosedIssues(it == "closed") },
        modifier = Modifier.fillMaxWidth().padding(vertical = NoticePaddingV),
    )
    when (val list = issues) {
        Loadable.Loading -> CenteredLoading(stringResource(Res.string.ws_loading_issues))
        is Loadable.Failed -> RetryNote(list.message, viewModel::refreshIssues)
        is Loadable.Ready -> if (list.value.issues.isEmpty()) {
            EmptyNote(stringResource(if (closed) Res.string.ws_no_closed else Res.string.ws_no_open), stringResource(Res.string.ws_issues_body)) {}
        } else {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                list.value.issues.forEach { issue ->
                    IssueRow(issue, onToggle = { viewModel.setIssueOpen(issue.number, !issue.open) })
                    HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                }
            }
        }
    }
}

@Composable
private fun IssueRow(issue: ProjectIssueInfo, onToggle: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(Modifier.fillMaxWidth().padding(vertical = RowPaddingV), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(RowGap)) {
        Column(Modifier.weight(FILL)) {
            Text(issue.title, style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight.SemiBold), color = colors.onSurface)
            if (issue.body.isNotBlank()) {
                Text(issue.body, style = MaterialTheme.typography.bodySmall, color = colors.onSurfaceVariant, maxLines = ISSUE_BODY_LINES, overflow = TextOverflow.Ellipsis)
            }
            val meta = listOfNotNull("#${issue.number}", ISSUE_KINDS.labelFor(issue.kind), ISSUE_SEVERITIES.labelFor(issue.severity), issue.createdBy).joinToString(" · ")
            Text(meta, style = NomiTheme.metaStyle, color = colors.onSurfaceVariant)
        }
        NomiButton(onClick = onToggle, variant = NomiButtonVariant.Text, size = NomiButtonSize.Small) {
            Text(stringResource(if (issue.open) Res.string.ws_close else Res.string.ws_reopen))
        }
    }
}

@Composable
private fun NewIssueForm(onFile: (title: String, body: String, kind: String, severity: String) -> Unit, onCancel: () -> Unit) {
    var title by rememberSaveable { mutableStateOf("") }
    var body by rememberSaveable { mutableStateOf("") }
    var kind by rememberSaveable { mutableStateOf(KIND_BUG) }
    var severity by rememberSaveable { mutableStateOf(SEVERITY_MEDIUM) }
    Column(verticalArrangement = Arrangement.spacedBy(SectionGap)) {
        NomiTextField(value = title, onValueChange = { title = it }, label = stringResource(Res.string.ws_issue_title), modifier = Modifier.fillMaxWidth())
        NomiTextField(value = body, onValueChange = { body = it }, label = stringResource(Res.string.ws_issue_details), singleLine = false, modifier = Modifier.fillMaxWidth())
        ChoiceRow(ISSUE_KINDS, kind) { kind = it }
        ChoiceRow(ISSUE_SEVERITIES, severity) { severity = it }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(ToolsGap, Alignment.End)) {
            NomiButton(onClick = onCancel, variant = NomiButtonVariant.Text) { Text(stringResource(Res.string.action_cancel)) }
            NomiButton(onClick = { onFile(title, body, kind, severity) }, enabled = title.isNotBlank()) { Text(stringResource(Res.string.ws_file_issue)) }
        }
    }
}

@Composable
private fun ChoiceRow(choices: List<Pair<String, StringResource>>, selected: String, onSelect: (String) -> Unit) {
    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(ToolsGap)) {
        choices.forEach { (value, label) -> NomiFilterChip(label = stringResource(label), selected = value == selected, onClick = { onSelect(value) }) }
    }
}

/** `DeployPanel.svelte`: the live address, Publish, and the publishes so far. */
@Composable
private fun ColumnScope.DeploySheet(deploy: Loadable<ProjectDeployInfo>, onPublish: () -> Unit, onRetry: () -> Unit) {
    val ready = (deploy as? Loadable.Ready)?.value
    SheetTitle(stringResource(Res.string.ws_deploy), ready?.url?.substringAfter(URL_SCHEME) ?: stringResource(Res.string.ws_not_published)) {
        if (ready?.canPublish == true) {
            NomiButton(onClick = onPublish, enabled = !ready.publishing) { Text(stringResource(if (ready.publishing) Res.string.ws_publishing_ellipsis else Res.string.ws_publish)) }
        }
    }
    when (deploy) {
        Loadable.Loading -> CenteredLoading(stringResource(Res.string.ws_loading_publishes))
        is Loadable.Failed -> RetryNote(deploy.message, onRetry)
        is Loadable.Ready -> if (deploy.value.publishes.isEmpty()) {
            EmptyNote(stringResource(Res.string.ws_no_publishes), stringResource(Res.string.ws_no_publishes_body)) {}
        } else {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                deploy.value.publishes.forEach { publish ->
                    Column(Modifier.fillMaxWidth().padding(vertical = RowPaddingV)) {
                        Text(publishLabel(publish.status), style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight.SemiBold), color = MaterialTheme.colorScheme.onSurface)
                        PublishLine(publish)
                        publish.error?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error) }
                    }
                    HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                }
            }
        }
    }
}

@Composable
private fun PublishLine(publish: ProjectPublishInfo) {
    val meta = listOfNotNull(publishLabel(publish.status), publish.createdBy, publish.createdAt.take(DATE_LENGTH)).joinToString(" · ")
    Text(meta, style = NomiTheme.metaStyle, color = MaterialTheme.colorScheme.onSurfaceVariant)
}

/** `YYYY-MM-DD` at the start of an RFC 3339 timestamp. */
private const val DATE_LENGTH = 10

@Composable
private fun publishLabel(status: String) = when (status) {
    "running" -> stringResource(Res.string.ws_publishing)
    "succeeded" -> stringResource(Res.string.projects_live)
    "failed" -> stringResource(Res.string.ws_failed)
    else -> status.replaceFirstChar { it.uppercase() }
}

/** `MembersPanel.svelte`: who works on the project. */
@Composable
private fun ColumnScope.MembersSheet(viewModel: ProjectWorkspaceViewModel) {
    val team by viewModel.team.collectAsStateWithLifecycle()
    val ready = (team as? Loadable.Ready<ProjectTeam>)?.value
    SheetTitle(stringResource(Res.string.ws_members), stringResource(if (ready?.orgWide == true) Res.string.ws_everyone else Res.string.ws_only_added)) {}
    when (val loaded = team) {
        Loadable.Loading -> CenteredLoading(stringResource(Res.string.ws_loading_members))
        is Loadable.Failed -> RetryNote(loaded.message, viewModel::refreshTeam)
        is Loadable.Ready -> Column(Modifier.verticalScroll(rememberScrollState())) {
            loaded.value.people.forEach { person ->
                Row(Modifier.fillMaxWidth().padding(vertical = RowPaddingV), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(RowGap)) {
                    NomiAvatar(name = person.name, avatarUrl = person.avatarUrl, size = MemberAvatar)
                    Column(Modifier.weight(FILL)) {
                        Text(person.name, style = MaterialTheme.typography.bodyLarge, color = MaterialTheme.colorScheme.onSurface)
                        person.email?.let { Text(it, style = NomiTheme.metaStyle, color = MaterialTheme.colorScheme.onSurfaceVariant) }
                    }
                    Text(
                        if (person.isOwner) stringResource(Res.string.ws_owner) else person.role.replaceFirstChar { it.uppercase() },
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }
    }
}

@Composable
private fun SheetTitle(title: String, subtitle: String, actions: @Composable () -> Unit) {
    Row(Modifier.fillMaxWidth().padding(bottom = SectionGap), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(FILL)) {
            Text(title, style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight(TITLE_WEIGHT)), color = MaterialTheme.colorScheme.onSurface, modifier = Modifier.semantics { heading() })
            Text(subtitle, style = NomiTheme.metaStyle, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        actions()
    }
}

@Composable
private fun Card(content: @Composable ColumnScope.() -> Unit) {
    Column(
        Modifier
            .fillMaxWidth()
            .clip(MaterialTheme.shapes.large)
            .background(MaterialTheme.colorScheme.surfaceContainerLowest)
            .padding(CardPadding),
        verticalArrangement = Arrangement.spacedBy(RowGap),
        content = content,
    )
}

@Composable
private fun EmptyNote(title: String, body: String, action: @Composable () -> Unit) {
    Column(
        Modifier.fillMaxWidth().padding(vertical = PanePadding),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(RowGap),
    ) {
        Text(title, style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight(TITLE_WEIGHT)), color = MaterialTheme.colorScheme.onSurface)
        Text(body, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center, modifier = Modifier.widthIn(max = EmptyMaxWidth))
        action()
    }
}

@Composable
private fun RetryNote(message: UiText, onRetry: () -> Unit) {
    EmptyNote(stringResource(Res.string.ws_went_wrong), message.resolve()) {
        NomiButton(onClick = onRetry, variant = NomiButtonVariant.Tonal) { Text(stringResource(Res.string.try_again)) }
    }
}

@Composable
private fun CenteredLoading(label: String) {
    Box(Modifier.fillMaxWidth().padding(PanePadding), contentAlignment = Alignment.Center) {
        NomiLoadingIndicator(contentDescription = label)
    }
}

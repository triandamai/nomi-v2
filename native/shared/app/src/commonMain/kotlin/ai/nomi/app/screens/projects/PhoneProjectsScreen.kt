package ai.nomi.app.screens.projects

import ai.nomi.core.fill
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsPhoneToastRegion
import ai.nomi.designsystem.ds.DsToasts
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.ToastKind
import ai.nomi.designsystem.ds.mobile.ThemePickerButton
import ai.nomi.designsystem.ds.projects.PhoneProjectMenu
import ai.nomi.designsystem.ds.projects.PhoneProjectStatus
import ai.nomi.designsystem.ds.projects.ProjectActions
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvBadge
import ai.nomi.designsystem.v4.NvBadgeTone
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvSkeleton
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvTextarea
import ai.nomi.designsystem.v4.NvTouchFloor
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.tabular
import ai.nomi.network.ProjectDto
import ai.nomi.network.WorkspaceDto
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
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
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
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
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalFocusManager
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

private val ListSide = 16.dp
private val ListGap = 12.dp
private val ListBottom = 24.dp
private val FirstTop = 8.dp
private val Hairline = 1.dp
private const val SKELETON_CARDS = 3

private const val TITLE = "Projects"
private const val SEARCH = "Search projects"
private const val SORT = "Sort"
private const val FILTER = "Show projects"
private const val NEW = "New"
private const val NEW_TITLE = "New project"
private const val NEW_BODY = "Koda builds it and gives it a URL"
private const val SORT_TITLE = "Sort projects"
private const val SORT_UPDATED = "Updated"
private const val SORT_NAME = "Name · A–Z"
private const val FILTER_ALL = "All"
private const val FILTER_LIVE = "Live"
private const val FILTER_BUILDING = "Building"
private const val FILTER_ATTENTION = "Needs you"
private const val FIRST_TITLE = "No projects yet"
private const val FIRST_BODY = "Describe an app and Koda builds it, with its own code, URL and chats."
private const val NO_MATCH_TITLE = "No projects match “%s”"
private const val NO_MATCH_BODY = "Search looks at names and descriptions."
private const val CLEAR_SEARCH = "Clear search"
private const val CANCEL = "Cancel"
private const val TAB_EMPTY_TITLE = "Nothing here right now"
private const val TAB_EMPTY_BODY = "No project is in this state."
private const val LIVE_EMPTY_TITLE = "Nothing is live yet"
private const val LIVE_EMPTY_BODY = "Publish a project and it shows up here, with its address."
private const val BUILDING_EMPTY_TITLE = "Nothing is building"
private const val BUILDING_EMPTY_BODY = "When Koda builds a project, it shows up here with the step it’s on."
private const val ATTENTION_EMPTY_TITLE = "Nothing needs attention"
private const val ATTENTION_EMPTY_BODY = "When a deploy fails or Koda is waiting on you, the project shows up here."
private const val LOAD_ERROR_TITLE = "Couldn’t load your projects"
private const val LOAD_ERROR_BODY = "Your apps are still live; only this list failed."
private const val RETRY = "Retry"
private const val LOADING_CARD_DESC = "Loading a project"
private const val DRAFT_EMPTY = "not deployed yet"
private const val DRAFT_FILES = "not deployed yet · %s"
private const val FILES_ONE = "1 file"
private const val FILES_MANY = "%d files"
private const val LIVE_STAYS = "deploy #%d stays live"
private const val FAILED_LIVE = "The last deploy failed · #%d is still live"
private const val FAILED_FIRST = "The first deploy failed"
private const val STARTED_BY = "Started by %s"
private const val DEPLOY_NUMBER = "deploy #%d"
private const val WORKSPACE = "Workspace: %s"
private const val WORKSPACES_TITLE = "Workspaces"
private const val WORKSPACES_BODY = "Projects and their chats live in a workspace"
private const val CHOOSE_WORKSPACE = "Choose a workspace"
private const val NO_WORKSPACE_TITLE = "Choose where your projects live"
private const val NO_WORKSPACE_BODY = "Projects belong to a workspace, so the people in it can build them with you."
private const val WORKSPACE_CHOSEN = "Projects now come from %s"
private const val WORKSPACE_CHOOSE_FAILED = "Couldn’t change where projects come from"
private const val ROLE_OWNER = "Owner"
private const val ROLE_ADMIN = "Admin"
private const val ROLE_MEMBER = "Member"
private const val ONLY_YOU = "only you"
private const val MEMBERS = "%d members"
private const val PROJECTS_ONE = "1 project"
private const val PROJECTS_MANY = "%d projects"
private const val META_SEPARATOR = " · "

private enum class PhoneSheet { None, New, Sort, Card, Workspace }

private data class PhoneFilterChipData(val value: String, val label: String, val count: Int? = null)

internal fun workspaceMeta(workspace: WorkspaceDto): String = listOf(
    when (workspace.role) {
        "owner" -> ROLE_OWNER
        "admin" -> ROLE_ADMIN
        "member" -> ROLE_MEMBER
        else -> workspace.role
    },
    if (workspace.members == 1L) ONLY_YOU else MEMBERS.fill(workspace.members),
    if (workspace.projects == 1L) PROJECTS_ONE else PROJECTS_MANY.fill(workspace.projects),
).joinToString(META_SEPARATOR)

private fun ProjectFilter.phoneLabel() = when (this) {
    ProjectFilter.All -> FILTER_ALL
    ProjectFilter.Live -> FILTER_LIVE
    ProjectFilter.Building -> FILTER_BUILDING
    ProjectFilter.Attention -> FILTER_ATTENTION
}

private fun ProjectFilter.emptyTitle() = when (this) {
    ProjectFilter.All -> TAB_EMPTY_TITLE
    ProjectFilter.Live -> LIVE_EMPTY_TITLE
    ProjectFilter.Building -> BUILDING_EMPTY_TITLE
    ProjectFilter.Attention -> ATTENTION_EMPTY_TITLE
}

private fun ProjectFilter.emptyBody() = when (this) {
    ProjectFilter.All -> TAB_EMPTY_BODY
    ProjectFilter.Live -> LIVE_EMPTY_BODY
    ProjectFilter.Building -> BUILDING_EMPTY_BODY
    ProjectFilter.Attention -> ATTENTION_EMPTY_BODY
}

private fun filterOptions(state: ProjectsUiState.Ready): List<PhoneFilterChipData> {
    fun option(filter: ProjectFilter) = PhoneFilterChipData(filter.name, filter.phoneLabel(), state.searchCount(filter))
    val attention = option(ProjectFilter.Attention)
    val rest = listOf(ProjectFilter.All, ProjectFilter.Live, ProjectFilter.Building).map(::option)
    return if ((attention.count ?: 0) > 0) listOf(attention) + rest else rest + attention
}

internal fun ProjectDto.phoneStatus() = when (state()) {
    ProjectState.Live -> PhoneProjectStatus.Live
    ProjectState.Working -> PhoneProjectStatus.Building
    ProjectState.Failed -> PhoneProjectStatus.Failed
    ProjectState.Idle -> PhoneProjectStatus.Draft
}

internal fun ProjectDto.phoneDetail(): String? {
    val deploys = deploysCount ?: 0
    return when (state()) {
        ProjectState.Working -> deployUrl?.let { LIVE_STAYS.fill(deploys) }
        ProjectState.Failed -> if (deployUrl != null) FAILED_LIVE.fill(deploys) else FAILED_FIRST
        ProjectState.Live -> null
        ProjectState.Idle -> filesCount?.takeIf { it > 0 }?.let { DRAFT_FILES.fill(if (it == 1L) FILES_ONE else FILES_MANY.fill(it)) } ?: DRAFT_EMPTY
    }
}

private fun ProjectDto.phoneDescription(): String? =
    description?.trim()?.ifEmpty { null } ?: createdBy.takeIf { it.isNotBlank() }?.let { STARTED_BY.fill(it) }

@Composable
internal fun PhoneProjectsContent(
    state: ProjectsUiState,
    newProject: NewProjectState,
    onPrompt: (String) -> Unit,
    onStartBuilding: () -> Unit,
    onQuery: (String) -> Unit,
    onFilter: (ProjectFilter) -> Unit,
    onSort: ((ProjectSort) -> Unit)?,
    onOpenChat: (String) -> Unit,
    onOpenProject: (String) -> Unit,
    onRetry: (() -> Unit)?,
    themeMode: String,
    onThemeMode: ((String) -> Unit)?,
    nowMs: Long,
    modifier: Modifier = Modifier,
    workspaces: WorkspacesState = WorkspacesState(),
    onChooseWorkspace: ((id: String, onChosen: (String) -> Unit, onFailed: () -> Unit) -> Unit)? = null,
) {
    val uri = LocalUriHandler.current
    val toasts = remember { DsToasts() }
    val workspaceName = if (onChooseWorkspace == null || workspaces.workspaces.isEmpty()) null else workspaces.chosen?.name ?: CHOOSE_WORKSPACE
    val needsChoice = onChooseWorkspace != null && workspaces.needsChoice
    var sheet by rememberSaveable { mutableStateOf(PhoneSheet.None) }
    var menuId by rememberSaveable { mutableStateOf<String?>(null) }
    var waitingQuery by rememberSaveable { mutableStateOf("") }
    var waitingFilter by rememberSaveable { mutableStateOf(ProjectFilter.All.name) }
    val ready = state as? ProjectsUiState.Ready
    val listReady = ready != null
    LaunchedEffect(listReady) {
        if (!listReady) return@LaunchedEffect
        if (waitingQuery.isNotEmpty()) onQuery(waitingQuery)
        if (waitingFilter != ProjectFilter.All.name) onFilter(ProjectFilter.valueOf(waitingFilter))
        waitingQuery = ""
        waitingFilter = ProjectFilter.All.name
    }
    fun openChat(project: ProjectDto) = if (project.sessionId.isNotBlank()) { { onOpenChat(project.sessionId) } } else null

    Box(modifier.fillMaxSize().background(Nv.bg).statusBarsPadding()) {
        Column(Modifier.fillMaxSize().testTag(PROJECTS_SCREEN_TAG)) {
            Column(Modifier.background(Nv.bg)) {
                NvPhoneProjectsHeader(
                    workspace = workspaceName,
                    workspaceLabel = workspaceName?.let { WORKSPACE.fill(it) }.orEmpty(),
                    onWorkspace = workspaceName?.let { { sheet = PhoneSheet.Workspace } },
                    onNew = { sheet = PhoneSheet.New },
                    themeMode = themeMode,
                    onThemeMode = onThemeMode,
                )
                when {
                    needsChoice -> Unit
                    ready == null -> {
                        NvPhoneProjectSearch(waitingQuery, { waitingQuery = it }, onSort = null)
                        NvPhoneFilters(
                            options = ProjectFilter.entries
                                .sortedBy { if (it == ProjectFilter.Attention) 1 else 0 }
                                .map { PhoneFilterChipData(it.name, it.phoneLabel()) },
                            selected = waitingFilter,
                            onChange = { waitingFilter = it },
                        )
                    }
                    ready.projects.isNotEmpty() -> {
                        NvPhoneProjectSearch(ready.query, onQuery, onSort = onSort?.let { { sheet = PhoneSheet.Sort } })
                        NvPhoneFilters(
                            options = filterOptions(ready),
                            selected = ready.filter.name,
                            onChange = { onFilter(ProjectFilter.valueOf(it)) },
                        )
                    }
                }
            }
            LazyColumn(
                Modifier.weight(1f).imePadding(),
                contentPadding = PaddingValues(start = ListSide, end = ListSide, top = 4.dp, bottom = ListBottom),
                verticalArrangement = Arrangement.spacedBy(ListGap),
            ) {
                if (needsChoice) {
                    item(key = "no-workspace") {
                        Box(Modifier.padding(top = FirstTop)) {
                            NvStateBanner(
                                kind = NvStateKind.Empty,
                                title = NO_WORKSPACE_TITLE,
                                body = NO_WORKSPACE_BODY,
                                actionLabel = CHOOSE_WORKSPACE,
                                onAction = { sheet = PhoneSheet.Workspace },
                                mascot = Crew.Koda,
                            )
                        }
                    }
                } else {
                    when (state) {
                        ProjectsUiState.Loading -> items(SKELETON_CARDS) { NvPhoneProjectCardLoading() }
                        is ProjectsUiState.Error -> item(key = "error") {
                            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                NvStateBanner(
                                    kind = NvStateKind.Error,
                                    title = LOAD_ERROR_TITLE,
                                    body = LOAD_ERROR_BODY,
                                    actionLabel = onRetry?.let { RETRY },
                                    onAction = onRetry,
                                )
                                Text(
                                    text = state.message,
                                    style = NvType.monoSm,
                                    color = Nv.text3,
                                    modifier = Modifier.fillMaxWidth().padding(horizontal = 4.dp),
                                )
                            }
                        }
                        is ProjectsUiState.Ready -> {
                            val shown = state.filteredProjects
                            when {
                                state.projects.isEmpty() -> item(key = "first") {
                                    Box(Modifier.padding(top = FirstTop)) {
                                        NvStateBanner(
                                            kind = NvStateKind.Empty,
                                            title = FIRST_TITLE,
                                            body = FIRST_BODY,
                                            actionLabel = NEW_TITLE,
                                            onAction = { sheet = PhoneSheet.New },
                                            mascot = Crew.Koda,
                                        )
                                    }
                                }
                                shown.isEmpty() -> item(key = "empty") {
                                    if (state.query.isNotBlank()) {
                                        NvStateBanner(
                                            kind = NvStateKind.Empty,
                                            title = NO_MATCH_TITLE.fill(state.query.trim()),
                                            body = NO_MATCH_BODY,
                                            actionLabel = CLEAR_SEARCH,
                                            onAction = { onQuery("") },
                                            mascot = Crew.Koda,
                                        )
                                    } else {
                                        NvStateBanner(
                                            kind = NvStateKind.Empty,
                                            title = state.filter.emptyTitle(),
                                            body = state.filter.emptyBody(),
                                            mascot = Crew.Koda,
                                        )
                                    }
                                }
                                else -> items(shown, key = { it.id }) { project ->
                                    val open = openChat(project)
                                    NvPhoneProjectCard(
                                        project = project,
                                        meta = project.meta(nowMs),
                                        description = project.phoneDescription(),
                                        detail = project.phoneDetail(),
                                        host = project.host().takeIf { project.state() == ProjectState.Live },
                                        deployTag = project.deploysCount?.takeIf { it > 0 && project.state() == ProjectState.Live }?.let { DEPLOY_NUMBER.fill(it) },
                                        onOpen = open,
                                        onFix = open.takeIf { project.state() == ProjectState.Failed },
                                        onSelect = { onOpenProject(project.id) },
                                        onMore = {
                                            menuId = project.id
                                            sheet = PhoneSheet.Card
                                        },
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
        DsPhoneToastRegion(toasts, Modifier.align(Alignment.TopCenter))
    }

    val close = { sheet = PhoneSheet.None }
    NvPhoneBottomSheet(open = sheet == PhoneSheet.New, onDismiss = close, title = NEW_TITLE, subtitle = NEW_BODY) {
        NvPhoneNewProjectComposer(
            prompt = newProject.prompt,
            onPrompt = onPrompt,
            onStart = onStartBuilding,
            starting = newProject.starting,
            error = newProject.error,
        )
    }
    NvPhoneBottomSheet(open = sheet == PhoneSheet.Sort, onDismiss = close, title = SORT_TITLE) {
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            NvSheetPickRow(
                label = SORT_UPDATED,
                icon = Lucide.Clock,
                chosen = ready?.sort == ProjectSort.Updated,
                onClick = {
                    onSort?.invoke(ProjectSort.Updated)
                    close()
                },
            )
            NvSheetPickRow(
                label = SORT_NAME,
                icon = Lucide.ArrowDownAZ,
                chosen = ready?.sort == ProjectSort.Name,
                onClick = {
                    onSort?.invoke(ProjectSort.Name)
                    close()
                },
            )
        }
    }
    NvPhoneBottomSheet(open = sheet == PhoneSheet.Workspace, onDismiss = close, title = WORKSPACES_TITLE, subtitle = WORKSPACES_BODY) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            workspaces.workspaces.forEach { ws ->
                val chosen = ws.id == workspaces.chosenId
                Row(
                    Modifier
                        .fillMaxWidth()
                        .heightIn(min = 64.dp)
                        .nvCardSurface(
                            shape = NvShapes.md,
                            fill = if (chosen) Nv.accentSoft else Nv.surface,
                            borderColor = if (chosen) Nv.accent else Nv.border,
                            showSpecular = !chosen,
                        )
                        .selectable(selected = chosen, role = Role.RadioButton) {
                            close()
                            onChooseWorkspace?.invoke(
                                ws.id,
                                { name -> toasts.show(ToastKind.Success, WORKSPACE_CHOSEN.fill(name)) },
                                { toasts.show(ToastKind.Error, WORKSPACE_CHOOSE_FAILED) },
                            )
                        }
                        .padding(horizontal = 14.dp, vertical = 10.dp),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(
                        Modifier
                            .size(34.dp)
                            .clip(NvShapes.sm)
                            .background(if (chosen) Nv.surface else Nv.surface2)
                            .border(Hairline, if (chosen) Nv.accent.copy(alpha = 0.4f) else Nv.border, NvShapes.sm),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = ws.name.take(1).uppercase(),
                            style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                            color = if (chosen) Nv.accentText else Nv.text,
                        )
                    }
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            text = ws.name,
                            style = NvType.body.copy(fontWeight = FontWeight.Medium),
                            color = Nv.text,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = workspaceMeta(ws),
                            style = NvType.meta.tabular(),
                            color = Nv.text3,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    if (chosen) {
                        DsIcon(Lucide.Check, 16.dp, Nv.accentText)
                    }
                }
            }
        }
    }
    val menu = ready?.projects?.firstOrNull { it.id == menuId }
    if (menu != null) {
        NvPhoneBottomSheet(open = sheet == PhoneSheet.Card, onDismiss = close, title = menu.name, subtitle = menu.meta(nowMs)) {
            PhoneProjectMenu(
                ProjectActions(
                    onOpen = openChat(menu),
                    onVisit = menu.deployUrl?.let { url -> { runCatching { uri.openUri(url) }; Unit } },
                ),
                live = menu.state() == ProjectState.Live,
                onPick = { close() },
            )
        }
    }
}

@Composable
private fun NvPhoneProjectsHeader(
    workspace: String?,
    workspaceLabel: String,
    onWorkspace: (() -> Unit)?,
    onNew: () -> Unit,
    themeMode: String,
    onThemeMode: ((String) -> Unit)?,
) {
    Column(
        Modifier
            .fillMaxWidth()
            .padding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.weight(1f)) {
                if (workspace != null && onWorkspace != null) {
                    Row(
                        Modifier
                            .heightIn(min = 36.dp)
                            .clip(NvShapes.pill)
                            .background(Nv.surface)
                            .border(Hairline, Nv.border, NvShapes.pill)
                            .clickable(role = Role.Button, onClick = onWorkspace)
                            .semantics { contentDescription = workspaceLabel }
                            .padding(start = 5.dp, end = 10.dp),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(
                            Modifier
                                .size(26.dp)
                                .clip(CircleShape)
                                .background(Nv.surface2)
                                .border(Hairline, Nv.borderStrong, CircleShape),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = workspace.take(1).uppercase(),
                                style = NvType.meta.copy(fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold),
                                color = Nv.text,
                            )
                        }
                        Text(
                            text = workspace,
                            style = NvType.control,
                            color = Nv.text,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f, fill = false),
                        )
                        DsIcon(Lucide.ChevronDown, 14.dp, Nv.text3)
                    }
                }
            }
            if (onThemeMode != null) {
                ThemePickerButton(themeMode, onThemeMode)
            }
        }
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = TITLE,
                style = NvType.title.copy(
                    fontSize = 26.sp,
                    lineHeight = 32.sp,
                    letterSpacing = (-0.52f).sp,
                ),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f).semantics { heading() },
            )
            NvButton(
                label = NEW,
                onClick = onNew,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Sm,
                leadingIcon = Lucide.Plus,
            )
        }
    }
}

@Composable
private fun NvPhoneProjectSearch(
    value: String,
    onValueChange: (String) -> Unit,
    onSort: (() -> Unit)?,
) {
    var focused by remember { mutableStateOf(false) }
    val requester = remember { FocusRequester() }
    val focus = LocalFocusManager.current
    val searching = focused || value.isNotEmpty()
    val borderColor = if (focused) Nv.accent else Nv.inputBorder

    Row(
        Modifier
            .fillMaxWidth()
            .padding(start = 16.dp, end = 16.dp, bottom = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(
            Modifier
                .weight(1f)
                .heightIn(min = 42.dp)
                .clip(NvShapes.md)
                .background(Nv.surface, NvShapes.md)
                .border(Hairline, borderColor, NvShapes.md)
                .padding(horizontal = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            DsIcon(Lucide.Search, 15.dp, Nv.text3)
            Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                if (value.isEmpty()) {
                    Text(
                        text = SEARCH,
                        style = NvType.body.copy(fontSize = 15.sp),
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
                        .semantics { contentDescription = SEARCH },
                    singleLine = true,
                    textStyle = NvType.body.copy(fontSize = 15.sp, color = Nv.text),
                    cursorBrush = SolidColor(Nv.accent),
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                )
            }
            if (value.isNotEmpty()) {
                Box(
                    Modifier
                        .size(22.dp)
                        .clip(CircleShape)
                        .background(Nv.surface2)
                        .focusProperties { canFocus = false }
                        .clickable(role = Role.Button) {
                            onValueChange("")
                            requester.requestFocus()
                        }
                        .semantics { contentDescription = CLEAR_SEARCH },
                    contentAlignment = Alignment.Center,
                ) {
                    DsIcon(Lucide.X, 12.dp, Nv.text2)
                }
            }
        }
        if (searching) {
            Box(
                Modifier
                    .heightIn(min = NvTouchFloor)
                    .focusProperties { canFocus = false }
                    .clickable(role = Role.Button) {
                        onValueChange("")
                        focus.clearFocus()
                        focused = false
                    }
                    .padding(horizontal = 4.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(CANCEL, style = NvType.control, color = Nv.text)
            }
        } else if (onSort != null) {
            Box(
                Modifier
                    .size(42.dp)
                    .clip(NvShapes.md)
                    .background(Nv.surface, NvShapes.md)
                    .border(Hairline, Nv.border, NvShapes.md)
                    .clickable(role = Role.Button, onClick = onSort)
                    .semantics { contentDescription = SORT },
                contentAlignment = Alignment.Center,
            ) {
                DsIcon(Lucide.ArrowDownUp, 16.dp, Nv.text2)
            }
        }
    }
}

@Composable
private fun NvPhoneFilters(
    options: List<PhoneFilterChipData>,
    selected: String,
    onChange: (String) -> Unit,
) {
    Row(
        Modifier
            .fillMaxWidth()
            .semantics { contentDescription = FILTER }
            .selectableGroup()
            .onPreviewKeyEvent { event ->
                val step = when (event.key) {
                    Key.DirectionRight, Key.DirectionDown -> 1
                    Key.DirectionLeft, Key.DirectionUp -> -1
                    else -> 0
                }
                if (event.type != KeyEventType.KeyDown || step == 0 || options.isEmpty()) {
                    false
                } else {
                    val at = options.indexOfFirst { it.value == selected }
                    onChange(options[(at + step + options.size) % options.size].value)
                    true
                }
            }
            .horizontalScroll(rememberScrollState())
            .padding(start = 16.dp, end = 16.dp, bottom = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        options.forEach { option ->
            val chosen = option.value == selected
            val fill = if (chosen) Nv.surface2 else Nv.surface
            val edge = if (chosen) Nv.borderStrong else Nv.border
            val ink = if (chosen) Nv.text else Nv.text2
            Row(
                Modifier
                    .height(34.dp)
                    .clip(NvShapes.pill)
                    .background(fill, NvShapes.pill)
                    .border(Hairline, edge, NvShapes.pill)
                    .selectable(selected = chosen, role = Role.RadioButton) { onChange(option.value) }
                    .padding(horizontal = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = option.label,
                    style = NvType.meta.copy(fontSize = 13.sp, fontWeight = if (chosen) FontWeight.SemiBold else FontWeight.Medium),
                    color = ink,
                    maxLines = 1,
                )
                if (option.count != null) {
                    Text(
                        text = option.count.toString(),
                        style = NvType.monoSm.tabular(),
                        color = if (chosen) Nv.accentText else Nv.text3,
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

@Composable
private fun NvPhoneProjectCard(
    project: ProjectDto,
    meta: String,
    description: String?,
    detail: String?,
    host: String?,
    deployTag: String?,
    onOpen: (() -> Unit)?,
    onFix: (() -> Unit)?,
    onSelect: () -> Unit,
    onMore: () -> Unit,
) {
    val state = project.state()
    val (badgeLabel, badgeTone) = when (state) {
        ProjectState.Live -> "Live" to NvBadgeTone.Accent
        ProjectState.Working -> "Building" to NvBadgeTone.Warn
        ProjectState.Failed -> "Failed" to NvBadgeTone.Danger
        ProjectState.Idle -> "Draft" to NvBadgeTone.Neutral
    }
    Column(
        Modifier
            .fillMaxWidth()
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
            .clickable(role = Role.Button, onClick = onSelect),
    ) {
        Column(
            Modifier.fillMaxWidth().padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Mascot(Crew.Koda, 20.dp, working = state == ProjectState.Working)
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                    Text(
                        text = project.name,
                        style = NvType.title,
                        color = Nv.text,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    if (!host.isNullOrEmpty()) {
                        Text(
                            text = host,
                            style = NvType.monoSm,
                            color = Nv.text3,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                NvBadge(label = badgeLabel, tone = badgeTone, dot = true)
                Box(
                    Modifier
                        .size(36.dp)
                        .clip(NvShapes.sm)
                        .clickable(role = Role.Button, onClick = onMore)
                        .semantics { contentDescription = "${project.name} actions" },
                    contentAlignment = Alignment.Center,
                ) {
                    DsIcon(Lucide.Ellipsis, 16.dp, Nv.text2)
                }
            }
            if (!description.isNullOrEmpty()) {
                Text(
                    text = description,
                    style = NvType.body,
                    color = Nv.text2,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            if (detail != null) {
                val stripBg = when (state) {
                    ProjectState.Failed -> Nv.dangerSoft
                    ProjectState.Working -> Nv.warnSoft
                    else -> Nv.bg
                }
                val stripEdge = when (state) {
                    ProjectState.Failed -> Nv.danger.copy(alpha = 0.25f)
                    ProjectState.Working -> Nv.warn.copy(alpha = 0.25f)
                    else -> Nv.border
                }
                val stripInk = if (state == ProjectState.Failed) Nv.danger else Nv.text2
                Row(
                    Modifier
                        .fillMaxWidth()
                        .clip(NvShapes.sm)
                        .background(stripBg, NvShapes.sm)
                        .border(Hairline, stripEdge, NvShapes.sm)
                        .padding(horizontal = 10.dp, vertical = 7.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = detail,
                        style = NvType.meta.tabular(),
                        color = stripInk,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (deployTag != null) {
                        Text(
                            text = deployTag,
                            style = NvType.monoSm.tabular(),
                            color = Nv.text3,
                        )
                    }
                }
            }
        }
        Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
        Row(
            Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = meta,
                style = NvType.meta.tabular(),
                color = Nv.text3,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            when {
                state == ProjectState.Failed && onFix != null -> NvButton(
                    label = "Ask Koda to fix",
                    onClick = onFix,
                    variant = NvButtonVariant.Danger,
                    size = NvButtonSize.Sm,
                    leadingIcon = Lucide.Wrench,
                )
                state == ProjectState.Live && onOpen != null -> NvButton(
                    label = "Open",
                    onClick = onOpen,
                    variant = NvButtonVariant.Secondary,
                    size = NvButtonSize.Sm,
                    trailingIcon = Lucide.ArrowUpRight,
                )
            }
        }
    }
}

@Composable
private fun NvPhoneProjectCardLoading() {
    Column(
        Modifier
            .fillMaxWidth()
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = false)
            .semantics {
                contentDescription = LOADING_CARD_DESC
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
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                NvSkeleton(Modifier.fillMaxWidth(0.55f), height = 14.dp)
                NvSkeleton(Modifier.fillMaxWidth(0.35f), height = 10.dp)
            }
            NvSkeleton(Modifier.width(54.dp), height = 22.dp, shape = NvShapes.pill)
        }
        NvSkeleton(Modifier.fillMaxWidth(0.90f), height = 12.dp)
        NvSkeleton(Modifier.fillMaxWidth(0.65f), height = 10.dp)
        Box(Modifier.fillMaxWidth().height(Hairline).background(Nv.border))
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NvSkeleton(Modifier.width(120.dp), height = 10.dp)
            NvSkeleton(Modifier.width(72.dp), height = 28.dp, shape = NvShapes.sm)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun NvPhoneNewProjectComposer(
    prompt: String,
    onPrompt: (String) -> Unit,
    onStart: () -> Unit,
    starting: Boolean,
    error: String?,
) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        NvTextarea(
            value = prompt,
            onValueChange = onPrompt,
            placeholder = "Describe an app to build, e.g. a booking page for my barbershop…",
            error = error,
            enabled = !starting,
            minLines = 3,
            maxLines = 5,
        )
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
            itemVerticalAlignment = Alignment.CenterVertically,
        ) {
            NvBadge(label = "git repo", tone = NvBadgeTone.Neutral)
            NvBadge(label = "database · optional", tone = NvBadgeTone.Neutral)
        }
        NvButton(
            label = "Start building",
            onClick = { if (prompt.trim().isNotEmpty() && !starting) onStart() },
            variant = NvButtonVariant.Primary,
            size = NvButtonSize.Lg,
            fullWidth = true,
            enabled = prompt.trim().isNotEmpty(),
            loading = starting,
            trailingIcon = Lucide.ArrowUp,
        )
    }
}

@Composable
private fun NvSheetPickRow(
    label: String,
    icon: ai.nomi.designsystem.icon.NomiGlyph,
    chosen: Boolean,
    onClick: () -> Unit,
) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = NvTouchFloor)
            .clip(NvShapes.sm)
            .background(if (chosen) Nv.surface2 else Nv.elevated)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(icon, 18.dp, if (chosen) Nv.accentText else Nv.text2)
        Text(
            text = label,
            style = NvType.body.copy(fontWeight = if (chosen) FontWeight.SemiBold else FontWeight.Normal),
            color = Nv.text,
            modifier = Modifier.weight(1f),
        )
        if (chosen) {
            DsIcon(Lucide.Check, 16.dp, Nv.accentText)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun NvPhoneBottomSheet(
    open: Boolean,
    onDismiss: () -> Unit,
    title: String,
    subtitle: String? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    if (!open) return
    ModalBottomSheet(
        onDismissRequest = onDismiss,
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
            Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(start = 16.dp, end = 16.dp, bottom = 20.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(
                        text = title,
                        style = NvType.title,
                        color = Nv.text,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    if (!subtitle.isNullOrEmpty()) {
                        Text(
                            text = subtitle,
                            style = NvType.meta.tabular(),
                            color = Nv.text3,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                Box(
                    Modifier
                        .size(36.dp)
                        .clip(NvShapes.sm)
                        .clickable(role = Role.Button, onClick = onDismiss)
                        .semantics { contentDescription = "Close" },
                    contentAlignment = Alignment.Center,
                ) {
                    DsIcon(Lucide.X, 16.dp, Nv.text2)
                }
            }
            content()
        }
    }
}

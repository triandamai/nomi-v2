package ai.nomi.app.screens.projects

import ai.nomi.core.fill
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsPhoneToastRegion
import ai.nomi.designsystem.ds.DsSheetOption
import ai.nomi.designsystem.ds.DsToasts
import ai.nomi.designsystem.ds.ToastKind
import ai.nomi.designsystem.ds.projects.PhoneEmptyAction
import ai.nomi.designsystem.ds.projects.PhoneFilterOption
import ai.nomi.designsystem.ds.projects.PhoneFilters
import ai.nomi.designsystem.ds.projects.PhoneLoadError
import ai.nomi.designsystem.ds.projects.PhoneProjectBoxEmpty
import ai.nomi.designsystem.ds.projects.PhoneProjectCard
import ai.nomi.designsystem.ds.projects.PhoneProjectCardLoading
import ai.nomi.designsystem.ds.projects.PhoneProjectComposer
import ai.nomi.designsystem.ds.projects.PhoneProjectEmpty
import ai.nomi.designsystem.ds.projects.PhoneProjectMenu
import ai.nomi.designsystem.ds.projects.PhoneProjectSearch
import ai.nomi.designsystem.ds.projects.PhoneProjectStatus
import ai.nomi.designsystem.ds.projects.PhoneProjectsHeader
import ai.nomi.designsystem.ds.projects.PhoneProjectsLabels
import ai.nomi.designsystem.ds.projects.PhoneWorkspace
import ai.nomi.designsystem.ds.projects.PhoneWorkspaceList
import ai.nomi.designsystem.ds.projects.ProjectActions
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.network.ProjectDto
import ai.nomi.network.WorkspaceDto
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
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
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp

// Projects on a phone: the `phone.current` branch of frontend-new `(app)/projects/+page.svelte`. The header draws the workspace chip (its sheet
// switches where projects come from), the title, New and the theme; native has no people count, Invite or workspace settings yet, so the sheet
// leaves out "Create a workspace" and "Workspace settings & members". The card menu holds what the app can do (open the workspace, visit the live site).

private val ListSide = 16.dp
private val ListGap = 12.dp
private val ListBottom = 24.dp
private val FirstTop = 8.dp
private val NewSheetSide = 16.dp
private val NewSheetTop = 4.dp
private val NewSheetBottom = 8.dp
private const val SKELETON_CARDS = 3

private const val TITLE = "Projects" // nav_projects
private const val SEARCH = "Search projects" // projects_search
private const val SORT = "Sort" // projects_phone_sort
private const val FILTER = "Show projects" // projects_filter
private const val NEW = "New" // projects_phone_new
private const val NEW_TITLE = "New project" // projects_phone_new_title
private const val NEW_BODY = "Koda builds it and gives it a URL" // projects_phone_new_body
private const val SORT_TITLE = "Sort projects" // projects_phone_sort_title
private const val SORT_UPDATED = "Updated" // projects_sort_updated
private const val SORT_NAME = "Name · A–Z" // projects_phone_sort_name
private const val FILTER_ALL = "All" // projects_filter_all
private const val FILTER_LIVE = "Live" // projects_filter_live
private const val FILTER_BUILDING = "Building" // projects_filter_building
private const val FILTER_ATTENTION = "Needs you" // projects_phone_needs_you
private const val FIRST_TITLE = "No projects yet" // projects_phone_first_title
private const val FIRST_BODY = "Describe an app and Koda builds it, with its own code, URL and chats." // projects_phone_first_body
private const val NO_MATCH_TITLE = "No projects match “%s”" // projects_no_match_title
private const val NO_MATCH_BODY = "Search looks at names and descriptions." // projects_no_match_body, without the workspace native has none of
private const val CLEAR_SEARCH = "Clear search" // projects_clear_search
private const val TAB_EMPTY_TITLE = "Nothing here right now" // projects_tab_empty_title
private const val TAB_EMPTY_BODY = "No project is in this state." // projects_tab_empty_body
private const val LIVE_EMPTY_TITLE = "Nothing is live yet" // projects_live_empty_title
private const val LIVE_EMPTY_BODY = "Publish a project and it shows up here, with its address." // projects_live_empty_body
private const val BUILDING_EMPTY_TITLE = "Nothing is building" // projects_building_empty_title
private const val BUILDING_EMPTY_BODY = "When Koda builds a project, it shows up here with the step it’s on." // projects_building_empty_body
private const val ATTENTION_EMPTY_TITLE = "Nothing needs attention" // projects_attention_empty_title
private const val ATTENTION_EMPTY_BODY = "When a deploy fails or Koda is waiting on you, the project shows up here." // projects_attention_empty_body
private const val DRAFT_EMPTY = "not deployed yet" // projects_draft_empty
private const val DRAFT_FILES = "not deployed yet · %s" // projects_draft_detail
private const val FILES_ONE = "1 file" // projects_files_one
private const val FILES_MANY = "%d files" // projects_files
private const val LIVE_STAYS = "deploy #%d stays live" // projects_live_stays
private const val FAILED_LIVE = "The last deploy failed · #%d is still live" // projects_failed_live
private const val FAILED_FIRST = "The first deploy failed" // projects_failed_first
private const val STARTED_BY = "Started by %s" // projects_started_by
private const val DEPLOY_NUMBER = "deploy #%d" // projects_deploy
private const val WORKSPACE = "Workspace: %s" // projects_phone_workspace
private const val WORKSPACES_TITLE = "Workspaces" // projects_phone_workspaces
private const val WORKSPACES_BODY = "Projects and their chats live in a workspace" // projects_phone_workspaces_body
private const val CHOOSE_WORKSPACE = "Choose a workspace" // projects_choose_workspace
private const val NO_WORKSPACE_TITLE = "Choose where your projects live" // projects_no_workspace_title
private const val NO_WORKSPACE_BODY = "Projects belong to a workspace, so the people in it can build them with you." // projects_no_workspace_body
private const val WORKSPACE_CHOSEN = "Projects now come from %s" // workspace_chosen
private const val WORKSPACE_CHOOSE_FAILED = "Couldn’t change where projects come from" // workspace_choose_failed
private const val ROLE_OWNER = "Owner" // workspace_role_owner
private const val ROLE_ADMIN = "Admin" // workspace_role_admin
private const val ROLE_MEMBER = "Member" // workspace_role_member
private const val ONLY_YOU = "only you" // workspace_only_you
private const val MEMBERS = "%d members" // workspace_members
private const val PROJECTS_ONE = "1 project" // workspace_projects_one
private const val PROJECTS_MANY = "%d projects" // workspace_projects
private const val META_SEPARATOR = " · "

private enum class PhoneSheet { None, New, Sort, Card, Workspace }

/** A workspace row's line, as the web's `workspaceRows` says it: the role, who's in it and how many projects. */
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

/** The web's chips: Needs you leads while anything needs you, and counts what the search finds. */
private fun filterOptions(state: ProjectsUiState.Ready): List<PhoneFilterOption> {
    fun option(filter: ProjectFilter) = PhoneFilterOption(filter.name, filter.phoneLabel(), state.searchCount(filter))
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

/** The status box's second line, as the web's `stateOf` says it; null where it says none (live shows its address instead). */
internal fun ProjectDto.phoneDetail(): String? {
    val deploys = deploysCount ?: 0
    return when (state()) {
        ProjectState.Working -> deployUrl?.let { LIVE_STAYS.fill(deploys) }
        ProjectState.Failed -> if (deployUrl != null) FAILED_LIVE.fill(deploys) else FAILED_FIRST
        ProjectState.Live -> null
        ProjectState.Idle -> filesCount?.takeIf { it > 0 }?.let { DRAFT_FILES.fill(if (it == 1L) FILES_ONE else FILES_MANY.fill(it)) } ?: DRAFT_EMPTY
    }
}

/** The card's line: the description, or who started it. */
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
    /** The workspaces and the one projects come from; the chip is drawn only when there's one to name. */
    workspaces: WorkspacesState = WorkspacesState(),
    /** The sheet's pick: the workspace's id, then what to say once it's chosen (its name) or couldn't be. */
    onChooseWorkspace: ((id: String, onChosen: (String) -> Unit, onFailed: () -> Unit) -> Unit)? = null,
) {
    val uri = LocalUriHandler.current
    val toasts = remember { DsToasts() }
    // The chip shows whenever there are workspaces to choose from; with none chosen it says to choose one (the web's would read an empty name).
    val workspaceName = if (onChooseWorkspace == null || workspaces.workspaces.isEmpty()) null else workspaces.chosen?.name ?: CHOOSE_WORKSPACE
    val needsChoice = onChooseWorkspace != null && workspaces.needsChoice
    var sheet by rememberSaveable { mutableStateOf(PhoneSheet.None) }
    var menuId by rememberSaveable { mutableStateOf<String?>(null) }
    // The search and filters stay while the list loads or fails; there is no list to find in, so they keep their own words.
    var waitingQuery by rememberSaveable { mutableStateOf("") }
    var waitingFilter by rememberSaveable { mutableStateOf(ProjectFilter.All.name) }
    val ready = state as? ProjectsUiState.Ready
    // What was typed or chosen while there was no list goes to the list once it's there.
    val listReady = ready != null
    LaunchedEffect(listReady) {
        if (!listReady) return@LaunchedEffect
        if (waitingQuery.isNotEmpty()) onQuery(waitingQuery)
        if (waitingFilter != ProjectFilter.All.name) onFilter(ProjectFilter.valueOf(waitingFilter))
        waitingQuery = ""
        waitingFilter = ProjectFilter.All.name
    }
    fun openChat(project: ProjectDto) = if (project.sessionId.isNotBlank()) { { onOpenChat(project.sessionId) } } else null

    Box(modifier.fillMaxSize().background(Ds.bg).statusBarsPadding()) {
    Column(Modifier.fillMaxSize().testTag(PROJECTS_SCREEN_TAG)) {
        Column(Modifier.background(Ds.bg)) {
            PhoneProjectsHeader(
                title = TITLE,
                labels = PhoneProjectsLabels(workspace = workspaceName?.let { WORKSPACE.fill(it) }.orEmpty(), new = NEW),
                workspace = workspaceName,
                onWorkspace = workspaceName?.let { { sheet = PhoneSheet.Workspace } },
                onNew = { sheet = PhoneSheet.New },
                themeMode = themeMode,
                onThemeMode = onThemeMode,
            )
            when {
                // No workspace chosen: there's no list to search or filter yet (the web shows them only with one).
                needsChoice -> Unit
                ready == null -> {
                    PhoneProjectSearch(waitingQuery, { waitingQuery = it }, SEARCH, SORT)
                    PhoneFilters(
                        FILTER,
                        ProjectFilter.entries.sortedBy { if (it == ProjectFilter.Attention) 1 else 0 }.map { PhoneFilterOption(it.name, it.phoneLabel()) },
                        waitingFilter,
                        { waitingFilter = it },
                    )
                }
                ready.projects.isNotEmpty() -> {
                    PhoneProjectSearch(ready.query, onQuery, SEARCH, SORT, onSort = onSort?.let { { sheet = PhoneSheet.Sort } })
                    PhoneFilters(FILTER, filterOptions(ready), ready.filter.name, { onFilter(ProjectFilter.valueOf(it)) })
                }
            }
        }
        LazyColumn(
            Modifier.weight(1f).imePadding(),
            contentPadding = PaddingValues(start = ListSide, end = ListSide, bottom = ListBottom),
            verticalArrangement = Arrangement.spacedBy(ListGap),
        ) {
            if (needsChoice) item(key = "no-workspace") {
                Box(Modifier.padding(top = FirstTop)) {
                    PhoneProjectBoxEmpty(Lucide.Building, NO_WORKSPACE_TITLE, NO_WORKSPACE_BODY, action = PhoneEmptyAction(CHOOSE_WORKSPACE, { sheet = PhoneSheet.Workspace }))
                }
            } else when (state) {
                ProjectsUiState.Loading -> items(SKELETON_CARDS) { PhoneProjectCardLoading() }
                is ProjectsUiState.Error -> item(key = "error") { PhoneLoadError(state.message, onRetry = onRetry) }
                is ProjectsUiState.Ready -> {
                    val shown = state.filteredProjects
                    when {
                        state.projects.isEmpty() -> item(key = "first") {
                            Box(Modifier.padding(top = FirstTop)) {
                                PhoneProjectBoxEmpty(Lucide.FolderPlus, FIRST_TITLE, FIRST_BODY, action = PhoneEmptyAction(NEW_TITLE, { sheet = PhoneSheet.New }))
                            }
                        }
                        shown.isEmpty() -> item(key = "empty") {
                            if (state.query.isNotBlank()) {
                                PhoneProjectEmpty(
                                    Lucide.SearchX, NO_MATCH_TITLE.fill(state.query.trim()), NO_MATCH_BODY,
                                    action = PhoneEmptyAction(CLEAR_SEARCH, { onQuery("") }, Lucide.X),
                                )
                            } else {
                                PhoneProjectEmpty(
                                    if (state.filter == ProjectFilter.Attention) Lucide.CircleCheck else Lucide.FolderSearch,
                                    state.filter.emptyTitle(), state.filter.emptyBody(),
                                )
                            }
                        }
                        else -> items(shown, key = { it.id }) { project ->
                            val open = openChat(project)
                            PhoneProjectCard(
                                name = project.name,
                                description = project.phoneDescription(),
                                tone = toneFor(project.name),
                                status = project.phoneStatus(),
                                footer = project.meta(nowMs),
                                meta = project.deploysCount?.takeIf { it > 0 && project.state() == ProjectState.Live }?.let { DEPLOY_NUMBER.fill(it) },
                                detail = project.phoneDetail(),
                                url = project.host().takeIf { project.state() == ProjectState.Live },
                                onOpen = open,
                                // Failed's "Ask Koda to fix" goes to the chat; the other states' actions (stop, deploy) have no native call yet.
                                onAction = open.takeIf { project.state() == ProjectState.Failed },
                                onSelect = { onOpenProject(project.id) },
                                onMore = { menuId = project.id; sheet = PhoneSheet.Card },
                            )
                        }
                    }
                }
            }
        }
    }
    DsPhoneToastRegion(toasts, Modifier.align(Alignment.TopCenter))
    }

    val close = { sheet = PhoneSheet.None }
    DsBottomSheet(sheet == PhoneSheet.New, { close() }, NEW_TITLE, subtitle = NEW_BODY) {
        Box(Modifier.padding(start = NewSheetSide, end = NewSheetSide, top = NewSheetTop, bottom = NewSheetBottom)) {
            PhoneProjectComposer(newProject.prompt, onPrompt, { onStartBuilding() }, starting = newProject.starting, error = newProject.error)
        }
    }
    DsBottomSheet(sheet == PhoneSheet.Sort, { close() }, SORT_TITLE) {
        DsSheetOption(SORT_UPDATED, { onSort?.invoke(ProjectSort.Updated); close() }, icon = Lucide.Clock, chosen = ready?.sort == ProjectSort.Updated)
        DsSheetOption(SORT_NAME, { onSort?.invoke(ProjectSort.Name); close() }, icon = Lucide.ArrowDownAZ, chosen = ready?.sort == ProjectSort.Name)
    }
    DsBottomSheet(sheet == PhoneSheet.Workspace, { close() }, WORKSPACES_TITLE, subtitle = WORKSPACES_BODY) {
        PhoneWorkspaceList(
            workspaces.workspaces.map { PhoneWorkspace(it.id, it.name, workspaceMeta(it)) },
            { id ->
                close()
                onChooseWorkspace?.invoke(
                    id,
                    { name -> toasts.show(ToastKind.Success, WORKSPACE_CHOSEN.fill(name)) },
                    { toasts.show(ToastKind.Error, WORKSPACE_CHOOSE_FAILED) },
                )
            },
            chosen = workspaces.chosenId,
        )
    }
    val menu = ready?.projects?.firstOrNull { it.id == menuId }
    if (menu != null) {
        DsBottomSheet(sheet == PhoneSheet.Card, { close() }, menu.name, subtitle = menu.meta(nowMs)) {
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

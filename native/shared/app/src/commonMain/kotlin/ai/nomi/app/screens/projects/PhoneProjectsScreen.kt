package ai.nomi.app.screens.projects

import ai.nomi.designsystem.i18n.textTemplate
import ai.nomi.designsystem.i18n.resolve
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
import ai.nomi.app.resources.Res
import ai.nomi.app.resources.proj_phonepro_attention_empty_body
import ai.nomi.app.resources.proj_phonepro_attention_empty_title
import ai.nomi.app.resources.proj_phonepro_building_empty_body
import ai.nomi.app.resources.proj_phonepro_building_empty_title
import ai.nomi.app.resources.proj_phonepro_choose_workspace
import ai.nomi.app.resources.proj_phonepro_clear_search
import ai.nomi.app.resources.proj_phonepro_deploy_number
import ai.nomi.app.resources.proj_phonepro_draft_empty
import ai.nomi.app.resources.proj_phonepro_draft_files
import ai.nomi.app.resources.proj_phonepro_failed_first
import ai.nomi.app.resources.proj_phonepro_failed_live
import ai.nomi.app.resources.proj_phonepro_files_many
import ai.nomi.app.resources.proj_phonepro_files_one
import ai.nomi.app.resources.proj_phonepro_filter
import ai.nomi.app.resources.proj_phonepro_filter_all
import ai.nomi.app.resources.proj_phonepro_filter_attention
import ai.nomi.app.resources.proj_phonepro_filter_building
import ai.nomi.app.resources.proj_phonepro_filter_live
import ai.nomi.app.resources.proj_phonepro_first_body
import ai.nomi.app.resources.proj_phonepro_first_title
import ai.nomi.app.resources.proj_phonepro_live_empty_body
import ai.nomi.app.resources.proj_phonepro_live_empty_title
import ai.nomi.app.resources.proj_phonepro_live_stays
import ai.nomi.app.resources.proj_phonepro_members
import ai.nomi.app.resources.proj_phonepro_new
import ai.nomi.app.resources.proj_phonepro_new_body
import ai.nomi.app.resources.proj_phonepro_new_title
import ai.nomi.app.resources.proj_phonepro_no_match_title
import ai.nomi.app.resources.proj_phonepro_no_workspace_body
import ai.nomi.app.resources.proj_phonepro_no_workspace_title
import ai.nomi.app.resources.proj_phonepro_only_you
import ai.nomi.app.resources.proj_phonepro_projects_many
import ai.nomi.app.resources.proj_phonepro_projects_one
import ai.nomi.app.resources.proj_phonepro_role_admin
import ai.nomi.app.resources.proj_phonepro_role_member
import ai.nomi.app.resources.proj_phonepro_role_owner
import ai.nomi.app.resources.proj_phonepro_search
import ai.nomi.app.resources.proj_phonepro_sort
import ai.nomi.app.resources.proj_phonepro_sort_name
import ai.nomi.app.resources.proj_phonepro_sort_title
import ai.nomi.app.resources.proj_phonepro_sort_updated
import ai.nomi.app.resources.proj_phonepro_started_by
import ai.nomi.app.resources.proj_phonepro_tab_empty_body
import ai.nomi.app.resources.proj_phonepro_tab_empty_title
import ai.nomi.app.resources.proj_phonepro_title
import ai.nomi.app.resources.proj_phonepro_workspace
import ai.nomi.app.resources.proj_phonepro_workspace_choose_failed
import ai.nomi.app.resources.proj_phonepro_workspace_chosen
import ai.nomi.app.resources.proj_phonepro_workspaces_body
import ai.nomi.app.resources.proj_phonepro_workspaces_title
import org.jetbrains.compose.resources.stringResource
import ai.nomi.app.resources.proj_phonepro_no_match_body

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

private val TITLE: String

    @Composable get() = stringResource(Res.string.proj_phonepro_title)
private val SEARCH: String
    @Composable get() = stringResource(Res.string.proj_phonepro_search)
private val SORT: String
    @Composable get() = stringResource(Res.string.proj_phonepro_sort)
private val FILTER: String
    @Composable get() = stringResource(Res.string.proj_phonepro_filter)
private val NEW: String
    @Composable get() = stringResource(Res.string.proj_phonepro_new)
private val NEW_TITLE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_new_title)
private val NEW_BODY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_new_body)
private val SORT_TITLE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_sort_title)
private val SORT_UPDATED: String
    @Composable get() = stringResource(Res.string.proj_phonepro_sort_updated)
private val SORT_NAME: String
    @Composable get() = stringResource(Res.string.proj_phonepro_sort_name)
private val FILTER_ALL: String
    @Composable get() = stringResource(Res.string.proj_phonepro_filter_all)
private val FILTER_LIVE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_filter_live)
private val FILTER_BUILDING: String
    @Composable get() = stringResource(Res.string.proj_phonepro_filter_building)
private val FILTER_ATTENTION: String
    @Composable get() = stringResource(Res.string.proj_phonepro_filter_attention)
private val FIRST_TITLE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_first_title)
private val FIRST_BODY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_first_body)
// projects_no_match_body, without the workspace native has none of
private val NO_MATCH_BODY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_no_match_body)
private val CLEAR_SEARCH: String
    @Composable get() = stringResource(Res.string.proj_phonepro_clear_search)
private val TAB_EMPTY_TITLE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_tab_empty_title)
private val TAB_EMPTY_BODY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_tab_empty_body)
private val LIVE_EMPTY_TITLE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_live_empty_title)
private val LIVE_EMPTY_BODY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_live_empty_body)
private val BUILDING_EMPTY_TITLE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_building_empty_title)
private val BUILDING_EMPTY_BODY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_building_empty_body)
private val ATTENTION_EMPTY_TITLE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_attention_empty_title)
private val ATTENTION_EMPTY_BODY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_attention_empty_body)
private val DRAFT_EMPTY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_draft_empty)
private val FILES_ONE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_files_one)
private val FAILED_FIRST: String
    @Composable get() = stringResource(Res.string.proj_phonepro_failed_first)
private val WORKSPACES_TITLE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_workspaces_title)
private val WORKSPACES_BODY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_workspaces_body)
private val CHOOSE_WORKSPACE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_choose_workspace)
private val NO_WORKSPACE_TITLE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_no_workspace_title)
private val NO_WORKSPACE_BODY: String
    @Composable get() = stringResource(Res.string.proj_phonepro_no_workspace_body)
private val WORKSPACE_CHOOSE_FAILED: String
    @Composable get() = stringResource(Res.string.proj_phonepro_workspace_choose_failed)
private val ROLE_OWNER: String
    @Composable get() = stringResource(Res.string.proj_phonepro_role_owner)
private val ROLE_ADMIN: String
    @Composable get() = stringResource(Res.string.proj_phonepro_role_admin)
private val ROLE_MEMBER: String
    @Composable get() = stringResource(Res.string.proj_phonepro_role_member)
private val ONLY_YOU: String
    @Composable get() = stringResource(Res.string.proj_phonepro_only_you)
private val PROJECTS_ONE: String
    @Composable get() = stringResource(Res.string.proj_phonepro_projects_one)
private const val META_SEPARATOR = " · "

private enum class PhoneSheet { None, New, Sort, Card, Workspace }

/** A workspace row's line, as the web's `workspaceRows` says it: the role, who's in it and how many projects. */
@Composable
internal fun workspaceMeta(workspace: WorkspaceDto): String = listOf(
    when (workspace.role) {
        "owner" -> ROLE_OWNER
        "admin" -> ROLE_ADMIN
        "member" -> ROLE_MEMBER
        else -> workspace.role
    },
    if (workspace.members == 1L) ONLY_YOU else stringResource(Res.string.proj_phonepro_members, workspace.members),
    if (workspace.projects == 1L) PROJECTS_ONE else stringResource(Res.string.proj_phonepro_projects_many, workspace.projects),
).joinToString(META_SEPARATOR)

@Composable
private fun ProjectFilter.phoneLabel() = when (this) {
    ProjectFilter.All -> FILTER_ALL
    ProjectFilter.Live -> FILTER_LIVE
    ProjectFilter.Building -> FILTER_BUILDING
    ProjectFilter.Attention -> FILTER_ATTENTION
}

@Composable
private fun ProjectFilter.emptyTitle() = when (this) {
    ProjectFilter.All -> TAB_EMPTY_TITLE
    ProjectFilter.Live -> LIVE_EMPTY_TITLE
    ProjectFilter.Building -> BUILDING_EMPTY_TITLE
    ProjectFilter.Attention -> ATTENTION_EMPTY_TITLE
}

@Composable
private fun ProjectFilter.emptyBody() = when (this) {
    ProjectFilter.All -> TAB_EMPTY_BODY
    ProjectFilter.Live -> LIVE_EMPTY_BODY
    ProjectFilter.Building -> BUILDING_EMPTY_BODY
    ProjectFilter.Attention -> ATTENTION_EMPTY_BODY
}

/** The web's chips: Needs you leads while anything needs you, and counts what the search finds. */
@Composable
private fun filterOptions(state: ProjectsUiState.Ready): List<PhoneFilterOption> {
    @Composable
    fun option(filter: ProjectFilter) = PhoneFilterOption(filter.name, filter.phoneLabel(), state.searchCount(filter))
    val attention = option(ProjectFilter.Attention)
    val rest = listOf(ProjectFilter.All, ProjectFilter.Live, ProjectFilter.Building).map { option(it) }
    return if ((attention.count ?: 0) > 0) listOf(attention) + rest else rest + attention
}

internal fun ProjectDto.phoneStatus() = when (state()) {
    ProjectState.Live -> PhoneProjectStatus.Live
    ProjectState.Working -> PhoneProjectStatus.Building
    ProjectState.Failed -> PhoneProjectStatus.Failed
    ProjectState.Idle -> PhoneProjectStatus.Draft
}

/** The status box's second line, as the web's `stateOf` says it; null where it says none (live shows its address instead). */
@Composable
internal fun ProjectDto.phoneDetail(): String? {
    val deploys = deploysCount ?: 0
    return when (state()) {
        ProjectState.Working -> deployUrl?.let { stringResource(Res.string.proj_phonepro_live_stays, deploys) }
        ProjectState.Failed -> if (deployUrl != null) stringResource(Res.string.proj_phonepro_failed_live, deploys) else FAILED_FIRST
        ProjectState.Live -> null
        ProjectState.Idle -> filesCount?.takeIf { it > 0 }?.let { stringResource(Res.string.proj_phonepro_draft_files, if (it == 1L) FILES_ONE else stringResource(Res.string.proj_phonepro_files_many, it)) } ?: DRAFT_EMPTY
    }
}

/** The card's line: the description, or who started it. */
@Composable
private fun ProjectDto.phoneDescription(): String? =
    description?.trim()?.ifEmpty { null } ?: createdBy.takeIf { it.isNotBlank() }?.let { stringResource(Res.string.proj_phonepro_started_by, it) }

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
                labels = PhoneProjectsLabels(workspace = workspaceName?.let { stringResource(Res.string.proj_phonepro_workspace, it) }.orEmpty(), new = NEW),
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
                is ProjectsUiState.Error -> item(key = "error") { PhoneLoadError(state.message.resolve(), onRetry = onRetry) }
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
                                    Lucide.SearchX, stringResource(Res.string.proj_phonepro_no_match_title, state.query.trim()), NO_MATCH_BODY,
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
                                meta = project.deploysCount?.takeIf { it > 0 && project.state() == ProjectState.Live }?.let { stringResource(Res.string.proj_phonepro_deploy_number, it) },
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
    // Read here: the workspace toasts are shown from callbacks, outside composition.
    val chosenText = textTemplate(Res.string.proj_phonepro_workspace_chosen)
    val chooseFailed = WORKSPACE_CHOOSE_FAILED
    DsBottomSheet(sheet == PhoneSheet.New, { close() }, NEW_TITLE, subtitle = NEW_BODY) {
        Box(Modifier.padding(start = NewSheetSide, end = NewSheetSide, top = NewSheetTop, bottom = NewSheetBottom)) {
            PhoneProjectComposer(newProject.prompt, onPrompt, { onStartBuilding() }, starting = newProject.starting, error = newProject.error?.resolve())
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
                    { name -> toasts.show(ToastKind.Success, chosenText(name)) },
                    { toasts.show(ToastKind.Error, chooseFailed) },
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

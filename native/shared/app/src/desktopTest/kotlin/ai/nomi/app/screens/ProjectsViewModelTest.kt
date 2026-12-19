package ai.nomi.app.screens

import ai.nomi.app.screens.projects.ProjectFilter
import ai.nomi.app.screens.projects.ProjectsUiState
import ai.nomi.app.screens.projects.ProjectsViewModel
import ai.nomi.app.screens.projects.WorkspacesState
import ai.nomi.data.ProjectDto
import ai.nomi.data.SnapshotJson
import ai.nomi.data.WorkspaceDto
import ai.nomi.driver.AccountSnapshot
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.NetworkErrorKind
import ai.nomi.driver.ProjectItemView
import ai.nomi.driver.ProjectsSnapshot
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.filterIsInstance
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private val DefaultProjects = listOf(
    ProjectDto(
        id = "p1",
        sessionId = "s1",
        name = "Project Alpha",
        description = "Alpha desc",
        status = "ready",
        createdBy = "Ana",
        openIssues = 2,
    ),
    ProjectDto(
        id = "p2",
        sessionId = "s2",
        name = "Project Beta",
        description = "Beta desc",
        status = "building",
        createdBy = "Bob",
        openIssues = 0,
    ),
)

private val BudiWorkspaces = listOf(
    WorkspaceDto("o1", "Budi Santoso", "owner", members = 1, projects = 3),
    WorkspaceDto("o2", "Warung Kopi Budi", "member", members = 4, projects = 1),
)

private class FakeProjectsDriver {
    val driver = FakeChatCoreDriver()
    var projects: List<ProjectDto> = DefaultProjects
    var workspaces: List<WorkspaceDto> = emptyList()
    var activeOrgId: String? = null
    var createError: CoreDriverException? = null
    var switchWorkspaceError: CoreDriverException? = null
    var refreshWorkspacesError: CoreDriverException? = null
    val created = mutableListOf<CoreCommand.CreateProject>()
    val sent = mutableListOf<Pair<String, String>>()
    val chosen = mutableListOf<String>()
    var projectsRefreshed = 0
    var sessionsRefreshed = 0

    init {
        driver.setSnapshotProvider { query, _ ->
            when (query) {
                is SnapshotQuery.Projects -> SnapshotData.Projects(
                    ProjectsSnapshot(
                        items = projects.map { p ->
                            ProjectItemView(
                                id = p.id,
                                name = p.name,
                                description = p.description,
                                state = p.status,
                                raw = SnapshotJson.encodeToJsonElement(ProjectDto.serializer(), p),
                            )
                        },
                        query = query.query.orEmpty(),
                    ),
                )
                SnapshotQuery.Account -> SnapshotData.Account(
                    AccountSnapshot(
                        activeOrgId = activeOrgId,
                        workspaces = workspaces.map { SnapshotJson.encodeToJsonElement(WorkspaceDto.serializer(), it) },
                    ),
                )
                else -> SnapshotData.Account(AccountSnapshot())
            }
        }
        driver.onCommand { cmd ->
            when (cmd) {
                is CoreCommand.Refresh -> {
                    when (cmd.scope) {
                        SyncScope.Projects -> projectsRefreshed++
                        SyncScope.Sessions -> sessionsRefreshed++
                        SyncScope.Workspaces -> refreshWorkspacesError?.let { throw it }
                        else -> Unit
                    }
                    CommandResultData.Accepted
                }
                is CoreCommand.CreateProject -> {
                    created += cmd
                    createError?.let { throw it }
                    CommandResultData.Created(
                        id = "p-new",
                        payload = buildJsonObject {
                            put("project_id", "p-new")
                            put("session_id", "s-new")
                        },
                    )
                }
                is CoreCommand.SendMessage -> {
                    sent += cmd.sessionId to cmd.text
                    CommandResultData.Queued("local-1", "outbox-1")
                }
                is CoreCommand.SwitchWorkspace -> {
                    chosen += cmd.orgId.orEmpty()
                    switchWorkspaceError?.let { throw it }
                    activeOrgId = cmd.orgId
                    driver.emitEvent(DomainEventType.WorkspaceChanged, DomainEvent.WorkspaceChanged(cmd.orgId))
                    CommandResultData.Accepted
                }
                else -> null
            }
        }
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class ProjectsViewModelTest {
    @BeforeTest
    fun setUp() {
        Dispatchers.setMain(UnconfinedTestDispatcher())
    }

    @AfterTest
    fun tearDown() {
        Dispatchers.resetMain()
    }

    @Test
    fun loadProjectsSetsReadyState() = runTest {
        val fake = FakeProjectsDriver()
        val vm = ProjectsViewModel(fake.driver)

        val state = vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        assertTrue(vm.isProjectChat("s1"))
        assertTrue(vm.isProjectChat("s2"))
        assertEquals(2, state.projects.size)
        assertEquals("Project Alpha", state.projects[0].name)
        assertEquals("ready", state.projects[0].status)
    }

    @Test
    fun searchFiltersProjects() = runTest {
        val vm = ProjectsViewModel(FakeProjectsDriver().driver)

        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        vm.setSearchQuery("Beta")
        val state = vm.uiState.value as ProjectsUiState.Ready
        assertEquals(1, state.filteredProjects.size)
        assertEquals("Project Beta", state.filteredProjects[0].name)
    }

    @Test
    fun filtersCountAndNarrowByState() = runTest {
        val vm = ProjectsViewModel(FakeProjectsDriver().driver)
        val ready = vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()

        assertEquals(2, ready.count(ProjectFilter.All))
        assertEquals(0, ready.count(ProjectFilter.Live))
        assertEquals(1, ready.count(ProjectFilter.Building))
        assertEquals(1, ready.count(ProjectFilter.Attention))
        vm.setFilter(ProjectFilter.Attention)
        assertEquals(listOf("Project Alpha"), (vm.uiState.value as ProjectsUiState.Ready).filteredProjects.map { it.name })
    }

    @Test
    fun sortTogglesBetweenUpdatedAndName() = runTest {
        val fake = FakeProjectsDriver().apply {
            projects = listOf(
                ProjectDto(id = "a", name = "Zebra", updatedAt = "2026-11-07T10:00:00Z"),
                ProjectDto(id = "b", name = "apple", updatedAt = "2026-11-01T10:00:00Z"),
            )
        }
        val vm = ProjectsViewModel(fake.driver)
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()

        assertEquals(listOf("Zebra", "apple"), (vm.uiState.value as ProjectsUiState.Ready).filteredProjects.map { it.name })
        vm.toggleSort()
        assertEquals(listOf("apple", "Zebra"), (vm.uiState.value as ProjectsUiState.Ready).filteredProjects.map { it.name })
    }

    @Test
    fun startBuildingCreatesAProjectSendsThePromptAndOpensIt() = runTest {
        val fake = FakeProjectsDriver()
        var opened: String? = null
        val vm = ProjectsViewModel(fake.driver)
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()

        vm.setPrompt("  a booking page  ")
        vm.startBuilding { opened = it }
        vm.newProject.first { !it.starting }

        assertEquals(1, fake.created.size)
        assertEquals(listOf("s-new" to "a booking page"), fake.sent)
        assertEquals("s-new", opened)
        assertEquals("", vm.newProject.value.prompt)
    }

    @Test
    fun aProjectThatCantStartSaysSo() = runTest {
        val fake = FakeProjectsDriver().apply {
            createError = CoreDriverException(CoreError.ConflictError("conflict", "Couldn't create"))
        }
        var opened: String? = null
        val vm = ProjectsViewModel(fake.driver)
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()

        vm.setPrompt("x")
        vm.startBuilding { opened = it }
        vm.newProject.first { !it.starting }

        assertEquals(null, opened)
        assertEquals(false, vm.newProject.value.starting)
        assertEquals("Couldn't start a new project. Try again.", vm.newProject.value.error)
        assertEquals("x", vm.newProject.value.prompt)
    }

    @Test
    fun theChipNamesTheWorkspaceProjectsComeFrom() = runTest {
        val fake = FakeProjectsDriver().apply {
            workspaces = BudiWorkspaces
            activeOrgId = "o1"
        }
        val vm = ProjectsViewModel(fake.driver)

        val state = vm.workspaces.first { it.workspaces.isNotEmpty() }
        assertEquals("Budi Santoso", state.chosen?.name)
        assertEquals(listOf("o1", "o2"), state.workspaces.map { it.id })
    }

    @Test
    fun noWorkspacesOrAListThatFailsHasNoChip() = runTest {
        val empty = ProjectsViewModel(FakeProjectsDriver().driver)
        empty.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        assertEquals(null, empty.workspaces.value.chosen)

        val fake = FakeProjectsDriver().apply {
            refreshWorkspacesError = CoreDriverException(CoreError.NetworkError(NetworkErrorKind.Offline, userMessage = "offline"))
        }
        val failed = ProjectsViewModel(fake.driver)
        assertEquals(2, failed.uiState.filterIsInstance<ProjectsUiState.Ready>().first().projects.size)
        assertEquals(null, failed.workspaces.value.chosen)
        assertTrue(failed.workspaces.value.workspaces.isEmpty())
    }

    @Test
    fun choosingAWorkspaceListsItsProjectsAndSaysSo() = runTest {
        val fake = FakeProjectsDriver().apply {
            workspaces = BudiWorkspaces
            activeOrgId = "o1"
        }
        val vm = ProjectsViewModel(fake.driver)
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        vm.workspaces.first { it.workspaces.isNotEmpty() }
        val refreshedBefore = fake.projectsRefreshed
        fake.projects = fake.projects.take(1)

        val said = CompletableDeferred<String>()
        vm.chooseWorkspace("o2", onChosen = { said.complete(it) }, onFailed = { said.complete("failed") })

        assertEquals("Warung Kopi Budi", said.await())
        assertEquals(listOf("o2"), fake.chosen)
        assertEquals("Warung Kopi Budi", vm.workspaces.first { it.chosenId == "o2" }.chosen?.name)
        vm.uiState.first { (it as? ProjectsUiState.Ready)?.projects?.size == 1 }
        assertTrue(fake.projectsRefreshed > refreshedBefore)
    }

    @Test
    fun aWorkspaceThatCantBeChosenSaysSoAndKeepsTheList() = runTest {
        val fake = FakeProjectsDriver().apply {
            workspaces = BudiWorkspaces
            activeOrgId = "o1"
            switchWorkspaceError = CoreDriverException(CoreError.NotFoundError("org", "o2", "Not found"))
        }
        val vm = ProjectsViewModel(fake.driver)
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        vm.workspaces.first { it.workspaces.isNotEmpty() }

        val said = CompletableDeferred<String>()
        vm.chooseWorkspace("o2", onChosen = { said.complete(it) }, onFailed = { said.complete("failed") })

        assertEquals("failed", said.await())
        assertEquals("o1", vm.workspaces.value.chosenId)
    }

    @Test
    fun choosingTheWorkspaceAlreadyChosenDoesNothing() = runTest {
        val fake = FakeProjectsDriver().apply {
            workspaces = BudiWorkspaces
            activeOrgId = "o1"
        }
        val vm = ProjectsViewModel(fake.driver)
        vm.workspaces.first { it.workspaces.isNotEmpty() }

        vm.chooseWorkspace("o1", onChosen = {}, onFailed = {})

        assertTrue(fake.chosen.isEmpty())
    }

    @Test
    fun aWorkspaceRowSaysTheRoleWhoIsInItAndHowManyProjects() {
        assertEquals("Owner · only you · 3 projects", ai.nomi.app.screens.projects.workspaceMeta(WorkspaceDto("o1", "Budi Santoso", "owner", 1, 3)))
        assertEquals("Member · 4 members · 1 project", ai.nomi.app.screens.projects.workspaceMeta(WorkspaceDto("o2", "Warung Kopi Budi", "member", 4, 1)))
        assertEquals("guest · 2 members · 0 projects", ai.nomi.app.screens.projects.workspaceMeta(WorkspaceDto("o3", "Toko Batik", "guest", 2, 0)))
    }

    @Test
    fun aListWithNoneChosenStillOffersTheChoice() = runTest {
        val fake = FakeProjectsDriver().apply {
            workspaces = BudiWorkspaces
            activeOrgId = null
        }
        val vm = ProjectsViewModel(fake.driver)

        val state = vm.workspaces.first { it.workspaces.isNotEmpty() }
        assertEquals(null, state.chosen)
        assertTrue(state.needsChoice)
        assertTrue(!vm.workspaces.value.copy(workspaces = emptyList()).needsChoice)
        assertTrue(!WorkspacesState(BudiWorkspaces, "o1").needsChoice)
    }

    @Test
    fun choosingAWorkspaceReadsTheChatsAgain() = runTest {
        val fake = FakeProjectsDriver().apply {
            workspaces = BudiWorkspaces
            activeOrgId = "o1"
        }
        val vm = ProjectsViewModel(fake.driver)
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        vm.workspaces.first { it.workspaces.isNotEmpty() }
        val sessionsBefore = fake.sessionsRefreshed

        val said = CompletableDeferred<String>()
        vm.chooseWorkspace("o2", onChosen = { said.complete(it) }, onFailed = { said.complete("failed") })
        said.await()
        vm.workspaces.first { it.chosenId == "o2" }

        assertEquals(sessionsBefore + 1, fake.sessionsRefreshed)
    }

    @Test
    fun aChoiceThatFailsLeavesTheChatsAlone() = runTest {
        val fake = FakeProjectsDriver().apply {
            workspaces = BudiWorkspaces
            activeOrgId = "o1"
            switchWorkspaceError = CoreDriverException(CoreError.NotFoundError("org", "o2", "Not found"))
        }
        val vm = ProjectsViewModel(fake.driver)
        vm.workspaces.first { it.workspaces.isNotEmpty() }
        val sessionsBefore = fake.sessionsRefreshed

        val said = CompletableDeferred<String>()
        vm.chooseWorkspace("o2", onChosen = { said.complete(it) }, onFailed = { said.complete("failed") })
        said.await()

        assertEquals(sessionsBefore, fake.sessionsRefreshed)
    }
}

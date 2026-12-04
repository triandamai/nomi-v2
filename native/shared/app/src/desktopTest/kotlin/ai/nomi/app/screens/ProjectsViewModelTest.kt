package ai.nomi.app.screens

import ai.nomi.app.composed
import ai.nomi.app.screens.projects.ProjectFilter
import ai.nomi.app.screens.projects.ProjectsUiState
import ai.nomi.app.screens.projects.ProjectsViewModel
import ai.nomi.app.screens.projects.WorkspacesState
import ai.nomi.data.ProjectsRepository
import ai.nomi.designsystem.i18n.text
import ai.nomi.data.SessionScope
import ai.nomi.network.ProjectDto
import ai.nomi.network.ProjectsApi
import ai.nomi.network.WorkspaceDto
import ai.nomi.network.WorkspaceListDto
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.filterIsInstance
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class FakeProjectsApi : ProjectsApi {
    val created = mutableListOf<String?>()
    var nextCreate: Result<ai.nomi.network.CreatedProjectDto> = Result.success(ai.nomi.network.CreatedProjectDto("p-new", "s-new"))

    override suspend fun create(orgId: String?): ai.nomi.network.CreatedProjectDto {
        created += orgId
        return nextCreate.getOrThrow()
    }

    var projects = listOf(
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
        )
    )

    var listed = 0

    override suspend fun list(orgId: String?): List<ProjectDto> {
        listed++
        return projects
    }

    var workspaceList: Result<WorkspaceListDto> = Result.success(WorkspaceListDto(emptyList(), null))
    var nextChoose: Result<Unit> = Result.success(Unit)
    val chosen = mutableListOf<String>()

    override suspend fun workspaces(): WorkspaceListDto = workspaceList.getOrThrow()

    override suspend fun chooseWorkspace(orgId: String) {
        chosen += orgId
        nextChoose.getOrThrow()
        workspaceList = workspaceList.map { it.copy(projectWorkspaceId = orgId) }
    }
}

private val BudiWorkspaces = WorkspaceListDto(
    listOf(
        WorkspaceDto("o1", "Budi Santoso", "owner", members = 1, projects = 3),
        WorkspaceDto("o2", "Warung Kopi Budi", "member", members = 4, projects = 1),
    ),
    projectWorkspaceId = "o1",
)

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
        val fakeApi = FakeProjectsApi()
        val session = SessionScope(backgroundScope).also { it.open() }
        val repo = ProjectsRepository(fakeApi, session)
        var projectChats = emptyList<String>()
        val vm = ProjectsViewModel(repo, onProjectChats = { projectChats = it })

        val state = vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        assertEquals(listOf("s1", "s2"), projectChats)
        assertEquals(2, state.projects.size)
        assertEquals("Project Alpha", state.projects[0].name)
        assertEquals("ready", state.projects[0].status)
    }

    @Test
    fun searchFiltersProjects() = runTest {
        val fakeApi = FakeProjectsApi()
        val session = SessionScope(backgroundScope).also { it.open() }
        val repo = ProjectsRepository(fakeApi, session)
        val vm = ProjectsViewModel(repo)

        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        vm.setSearchQuery("Beta")
        val state = vm.uiState.value as ProjectsUiState.Ready
        assertEquals(1, state.filteredProjects.size)
        assertEquals("Project Beta", state.filteredProjects[0].name)
    }

    @Test
    fun filtersCountAndNarrowByState() = runTest {
        val session = SessionScope(backgroundScope).also { it.open() }
        val vm = ProjectsViewModel(ProjectsRepository(FakeProjectsApi(), session))
        val ready = vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()

        // Alpha is "ready" but has open issues: it needs attention, not live.
        assertEquals(2, ready.count(ProjectFilter.All))
        assertEquals(0, ready.count(ProjectFilter.Live))
        assertEquals(1, ready.count(ProjectFilter.Building))
        assertEquals(1, ready.count(ProjectFilter.Attention))
        vm.setFilter(ProjectFilter.Attention)
        assertEquals(listOf("Project Alpha"), (vm.uiState.value as ProjectsUiState.Ready).filteredProjects.map { it.name })
    }

    @Test
    fun sortTogglesBetweenUpdatedAndName() = runTest {
        val api = FakeProjectsApi().apply {
            projects = listOf(
                ProjectDto(id = "a", name = "Zebra", updatedAt = "2026-11-07T10:00:00Z"),
                ProjectDto(id = "b", name = "apple", updatedAt = "2026-11-01T10:00:00Z"),
            )
        }
        val session = SessionScope(backgroundScope).also { it.open() }
        val vm = ProjectsViewModel(ProjectsRepository(api, session))
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()

        assertEquals(listOf("Zebra", "apple"), (vm.uiState.value as ProjectsUiState.Ready).filteredProjects.map { it.name })
        vm.toggleSort()
        assertEquals(listOf("apple", "Zebra"), (vm.uiState.value as ProjectsUiState.Ready).filteredProjects.map { it.name })
    }

    @Test
    fun startBuildingCreatesAProjectSendsThePromptAndOpensIt() = runTest {
        val api = FakeProjectsApi()
        val session = SessionScope(backgroundScope).also { it.open() }
        val sent = mutableListOf<Pair<String, String>>()
        var opened: String? = null
        val vm = ProjectsViewModel(ProjectsRepository(api, session), sendFirstMessage = { id, text -> sent += id to text })
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()

        vm.setPrompt("  a booking page  ")
        vm.startBuilding { opened = it }
        vm.newProject.first { !it.starting }

        assertEquals(listOf<String?>(null), api.created)
        assertEquals(listOf("s-new" to "a booking page"), sent)
        assertEquals("s-new", opened)
        assertEquals("", vm.newProject.value.prompt)
    }

    @Test
    fun aProjectThatCantStartSaysSo() = runTest {
        val api = FakeProjectsApi().apply { nextCreate = Result.failure(IllegalStateException("409")) }
        val session = SessionScope(backgroundScope).also { it.open() }
        var opened: String? = null
        val vm = ProjectsViewModel(ProjectsRepository(api, session))
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()

        vm.setPrompt("x")
        vm.startBuilding { opened = it }
        vm.newProject.first { !it.starting }

        assertEquals(null, opened)
        assertEquals(false, vm.newProject.value.starting)
        assertEquals("Couldn't start a new project. Try again.", vm.newProject.value.error?.text())
        assertEquals("x", vm.newProject.value.prompt)
    }

    @Test
    fun theChipNamesTheWorkspaceProjectsComeFrom() = runTest {
        val api = FakeProjectsApi().apply { workspaceList = Result.success(BudiWorkspaces) }
        val vm = ProjectsViewModel(ProjectsRepository(api, SessionScope(backgroundScope).also { it.open() }))

        val state = vm.workspaces.first { it.workspaces.isNotEmpty() }
        assertEquals("Budi Santoso", state.chosen?.name)
        assertEquals(listOf("o1", "o2"), state.workspaces.map { it.id })
    }

    @Test
    fun noWorkspacesOrAListThatFailsHasNoChip() = runTest {
        val empty = ProjectsViewModel(ProjectsRepository(FakeProjectsApi(), SessionScope(backgroundScope).also { it.open() }))
        empty.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        assertEquals(null, empty.workspaces.value.chosen)

        val api = FakeProjectsApi().apply { workspaceList = Result.failure(IllegalStateException("offline")) }
        val failed = ProjectsViewModel(ProjectsRepository(api, SessionScope(backgroundScope).also { it.open() }))
        // The projects still load when the workspaces can't.
        assertEquals(2, failed.uiState.filterIsInstance<ProjectsUiState.Ready>().first().projects.size)
        assertEquals(null, failed.workspaces.value.chosen)
        assertTrue(failed.workspaces.value.workspaces.isEmpty())
    }

    @Test
    fun choosingAWorkspaceListsItsProjectsAndSaysSo() = runTest {
        val api = FakeProjectsApi().apply { workspaceList = Result.success(BudiWorkspaces) }
        val vm = ProjectsViewModel(ProjectsRepository(api, SessionScope(backgroundScope).also { it.open() }))
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        vm.workspaces.first { it.workspaces.isNotEmpty() }
        val listedBefore = api.listed
        api.projects = api.projects.take(1)

        val said = CompletableDeferred<String>()
        vm.chooseWorkspace("o2", onChosen = { said.complete(it) }, onFailed = { said.complete("failed") })

        assertEquals("Warung Kopi Budi", said.await())
        assertEquals(listOf("o2"), api.chosen)
        assertEquals("Warung Kopi Budi", vm.workspaces.first { it.chosenId == "o2" }.chosen?.name)
        vm.uiState.first { (it as? ProjectsUiState.Ready)?.projects?.size == 1 }
        assertTrue(api.listed > listedBefore)
    }

    @Test
    fun aWorkspaceThatCantBeChosenSaysSoAndKeepsTheList() = runTest {
        val api = FakeProjectsApi().apply {
            workspaceList = Result.success(BudiWorkspaces)
            nextChoose = Result.failure(IllegalStateException("404"))
        }
        val vm = ProjectsViewModel(ProjectsRepository(api, SessionScope(backgroundScope).also { it.open() }))
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        vm.workspaces.first { it.workspaces.isNotEmpty() }

        val said = CompletableDeferred<String>()
        vm.chooseWorkspace("o2", onChosen = { said.complete(it) }, onFailed = { said.complete("failed") })

        assertEquals("failed", said.await())
        assertEquals("o1", vm.workspaces.value.chosenId)
    }

    @Test
    fun choosingTheWorkspaceAlreadyChosenDoesNothing() = runTest {
        val api = FakeProjectsApi().apply { workspaceList = Result.success(BudiWorkspaces) }
        val vm = ProjectsViewModel(ProjectsRepository(api, SessionScope(backgroundScope).also { it.open() }))
        vm.workspaces.first { it.workspaces.isNotEmpty() }

        vm.chooseWorkspace("o1", onChosen = {}, onFailed = {})

        assertTrue(api.chosen.isEmpty())
    }

    @Test
    fun aWorkspaceRowSaysTheRoleWhoIsInItAndHowManyProjects() = composed {
        assertEquals("Owner · only you · 3 projects", ai.nomi.app.screens.projects.workspaceMeta(WorkspaceDto("o1", "Budi Santoso", "owner", 1, 3)))
        assertEquals("Member · 4 members · 1 project", ai.nomi.app.screens.projects.workspaceMeta(WorkspaceDto("o2", "Warung Kopi Budi", "member", 4, 1)))
        assertEquals("guest · 2 members · 0 projects", ai.nomi.app.screens.projects.workspaceMeta(WorkspaceDto("o3", "Toko Batik", "guest", 2, 0)))
    }

    @Test
    fun aListWithNoneChosenStillOffersTheChoice() = runTest {
        val api = FakeProjectsApi().apply { workspaceList = Result.success(BudiWorkspaces.copy(projectWorkspaceId = null)) }
        val vm = ProjectsViewModel(ProjectsRepository(api, SessionScope(backgroundScope).also { it.open() }))

        val state = vm.workspaces.first { it.workspaces.isNotEmpty() }
        assertEquals(null, state.chosen)
        assertTrue(state.needsChoice)
        assertTrue(!vm.workspaces.value.copy(workspaces = emptyList()).needsChoice)
        assertTrue(!BudiWorkspaces.let { WorkspacesState(it.workspaces, it.projectWorkspaceId) }.needsChoice)
    }

    @Test
    fun choosingAWorkspaceReadsTheChatsAgain() = runTest {
        val api = FakeProjectsApi().apply { workspaceList = Result.success(BudiWorkspaces) }
        var chatsRead = 0
        val vm = ProjectsViewModel(ProjectsRepository(api, SessionScope(backgroundScope).also { it.open() }), refreshChats = { chatsRead++ })
        vm.uiState.filterIsInstance<ProjectsUiState.Ready>().first()
        vm.workspaces.first { it.workspaces.isNotEmpty() }

        val said = CompletableDeferred<String>()
        vm.chooseWorkspace("o2", onChosen = { said.complete(it) }, onFailed = { said.complete("failed") })
        said.await()
        vm.workspaces.first { it.chosenId == "o2" }

        assertEquals(1, chatsRead)
    }

    @Test
    fun aChoiceThatFailsLeavesTheChatsAlone() = runTest {
        val api = FakeProjectsApi().apply {
            workspaceList = Result.success(BudiWorkspaces)
            nextChoose = Result.failure(IllegalStateException("404"))
        }
        var chatsRead = 0
        val vm = ProjectsViewModel(ProjectsRepository(api, SessionScope(backgroundScope).also { it.open() }), refreshChats = { chatsRead++ })
        vm.workspaces.first { it.workspaces.isNotEmpty() }

        val said = CompletableDeferred<String>()
        vm.chooseWorkspace("o2", onChosen = { said.complete(it) }, onFailed = { said.complete("failed") })
        said.await()

        assertEquals(0, chatsRead)
    }
}

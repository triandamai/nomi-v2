package ai.nomi.app.screens

import ai.nomi.app.NomiShell
import ai.nomi.app.TestGraph
import ai.nomi.app.nav.Home as HomeRoute
import ai.nomi.app.nav.Profile as ProfileRoute
import ai.nomi.app.nav.Settings as SettingsRoute
import ai.nomi.app.screens.projects.NewProjectState
import ai.nomi.app.screens.projects.PhoneProjectDetailContent
import ai.nomi.app.screens.projects.PhoneProjectsContent
import ai.nomi.app.screens.projects.ProjectFilter
import ai.nomi.app.screens.projects.ProjectsUiState
import ai.nomi.app.screens.you.YouActions
import ai.nomi.app.screens.you.YouContent
import ai.nomi.app.screens.you.YouPerson
import ai.nomi.app.screens.you.YouPlan
import ai.nomi.data.AppStateStore
import ai.nomi.data.CrewMemberDto
import ai.nomi.data.ProfileDayDto
import ai.nomi.data.ProfileStatsDto
import ai.nomi.data.ProjectDto
import ai.nomi.data.Session
import ai.nomi.data.WorkspaceDto
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.ds.mobile.Tab
import ai.nomi.designsystem.ds.mobile.TabBar
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.feature.home.HomeContent
import ai.nomi.feature.home.HomeUiState
import ai.nomi.app.screens.projects.WorkspacesState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import io.github.takahirom.roborazzi.captureRoboImage
import kotlinx.coroutines.runBlocking
import org.junit.Rule
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test

private val PhoneW = 375.dp
private val PhoneH = 812.dp
private const val SETTLE_MS = 900L
private const val MINUTE_MS = 60_000L
private const val HOUR_MS = 60 * MINUTE_MS
private fun agoIso(ms: Long) = kotlin.time.Instant.fromEpochMilliseconds(SNAPSHOT_NOW - ms).toString()

private fun phoneTabs(current: String) = listOf(
    Tab("home", "Home", Lucide.House, current == "home"),
    Tab("chats", "Chats", Lucide.MessageCircle, current == "chats"),
    Tab("projects", "Projects", Lucide.Folder, current == "projects"),
    Tab("inbox", "Inbox", Lucide.Inbox, current == "inbox"),
    Tab("you", "You", Lucide.User, current == "you"),
)

private val BudiProjects = listOf(
    ProjectDto(
        id = "p1", sessionId = "s1", name = "warung-kopi-budi", description = "Pesan kopi dari meja, bayar di kasir.", status = "ready",
        updatedAt = agoIso(3 * HOUR_MS), createdBy = "Budi Santoso", stack = "sveltekit", backend = "drizzle", chatsCount = 3, deploysCount = 4,
        filesCount = 41, deployUrl = "https://warung-kopi-budi.nomi.app", createdAt = "2026-07-20T08:00:00Z",
    ),
    ProjectDto(
        id = "p2", sessionId = "s2", name = "kasir-warung-budi", description = "Kasir dan stok untuk warung.", status = "building",
        updatedAt = agoIso(20 * MINUTE_MS), createdBy = "Budi Santoso", stack = "sveltekit", chatsCount = 1,
    ),
    ProjectDto(
        id = "p3", sessionId = "s3", name = "katalog-batik", description = null, status = "ready", openIssues = 2,
        updatedAt = agoIso(30 * HOUR_MS), createdBy = "Budi Santoso", deploysCount = 6,
    ),
)

private val BudiWorkspaces = WorkspacesState(
    listOf(
        WorkspaceDto("o1", "Budi Santoso", "owner", members = 1, projects = 3),
        WorkspaceDto("o2", "Warung Kopi Budi", "member", members = 4, projects = 1),
    ),
    chosenId = "o1",
)

/** Captures [screen] at the phone's 375 x 812, on a finger, in light or dark; [act] runs first (opens a sheet), and an open sheet is what's captured. */
private fun ComposeContentTestRule.capturePhone(name: String, dark: Boolean, act: (ComposeContentTestRule.() -> Unit)? = null, screen: @Composable () -> Unit) {
    mainClock.autoAdvance = false
    setContent {
        NomiTheme(accent = "green", dark = dark, reducedMotion = false, coarsePointer = true) {
            CompositionLocalProvider(LocalWindowWidth provides PhoneW) { Box(Modifier.size(PhoneW, PhoneH)) { screen() } }
        }
    }
    mainClock.advanceTimeBy(SETTLE_MS)
    if (act != null) {
        act()
        mainClock.advanceTimeBy(SETTLE_MS)
    }
    val target = if (act != null) onAllNodes(isRoot()).onLast() else onRoot()
    target.captureRoboImage("src/desktopTest/snapshots/phone_${name}_${if (dark) "dark" else "light"}.png")
}

/** The phone's screens at 375 x 812, light and dark (frontend-new's `phone.current` branches), each tab screen over the tab bar. */
class PhoneScreenshotTest {
    @get:Rule val rule = createComposeRule()

    private val home = HomeUiState(
        greeting = "Selamat sore, Budi.",
        crew = listOf(
            CrewMemberDto("chitchat", "Nomi", "Talks things through with you", false, null, null, null, "working", "Planning your Saturday"),
            CrewMemberDto("money", "Dana", "Keeps an eye on your money", false, null, null, null, "waiting", "Approve the gym refund"),
        ),
        recent = listOf(Session("s1", "Harga menu kopi", "Latte oat Rp 28.000, kopi susu Rp 18.000.", SNAPSHOT_NOW - 4 * MINUTE_MS, unread = true)),
    )

    private fun tabbed(current: String, content: @Composable (Modifier) -> Unit): @Composable () -> Unit = {
        Column {
            content(Modifier.weight(1f))
            TabBar("Main", phoneTabs(current), {})
        }
    }

    private fun homeScreen(dark: Boolean) = rule.capturePhone("home", dark, screen = tabbed("home") { m ->
        HomeContent(home, {}, {}, {}, {}, {}, m, nowMs = SNAPSHOT_NOW)
    })

    private fun projects(name: String, dark: Boolean, state: ProjectsUiState, act: (ComposeContentTestRule.() -> Unit)? = null) =
        rule.capturePhone(name, dark, act, tabbed("projects") { m ->
            PhoneProjectsContent(
                state, NewProjectState(), {}, {}, {}, {}, {}, {}, {}, null, "system", {}, SNAPSHOT_NOW, m,
                workspaces = BudiWorkspaces, onChooseWorkspace = { _, _, _ -> },
            )
        })

    private val openWorkspaces: ComposeContentTestRule.() -> Unit = { onNodeWithContentDescription("Workspace: Budi Santoso").performClick() }

    private fun detail(dark: Boolean) = rule.capturePhone("project_detail", dark) {
        PhoneProjectDetailContent(ProjectsUiState.Ready(BudiProjects), "p1", {}, {}, { _, _, _ -> }, null, "https://nomi.test", nowMs = SNAPSHOT_NOW)
    }

    private fun you(dark: Boolean) = rule.capturePhone("you", dark, screen = tabbed("you") { m ->
        YouContent(
            YouPerson("Budi Santoso", "@budi · Profile"), YouPlan("Free plan", 0.0218f, "21.8K / 1M tokens this month"),
            YouActions({}, {}, {}, {}, {}, {}, {}, {}), "system", {}, m,
        )
    })

    @Test fun homeLight() = homeScreen(false)
    @Test fun homeDark() = homeScreen(true)
    @Test fun projectsLight() = projects("projects", false, ProjectsUiState.Ready(BudiProjects))
    @Test fun projectsDark() = projects("projects", true, ProjectsUiState.Ready(BudiProjects))
    @Test fun projectsWorkspacesLight() = projects("projects_workspaces", false, ProjectsUiState.Ready(BudiProjects), openWorkspaces)
    @Test fun projectsWorkspacesDark() = projects("projects_workspaces", true, ProjectsUiState.Ready(BudiProjects), openWorkspaces)
    @Test fun projectsEmptyLight() = projects("projects_empty", false, ProjectsUiState.Ready(emptyList()))
    @Test fun projectsEmptyDark() = projects("projects_empty", true, ProjectsUiState.Ready(emptyList()))
    @Test fun projectDetailLight() = detail(false)
    @Test fun projectDetailDark() = detail(true)
    @Test fun youLight() = you(false)
    @Test fun youDark() = you(true)
}

/** Profile on a phone, through the shell so it reads the profile the way the app does: Budi with a month of activity, and with none yet. */
class PhoneProfileScreenshotTest {
    @get:Rule val rule = createComposeRule()
    private lateinit var graph: TestGraph

    @BeforeTest
    fun start() {
        graph = TestGraph().also { it.home.displayName = "Budi Santoso"; it.home.username = "budi"; it.home.joinedAt = "2026-07-26T08:00:00Z" }
        graph.markSignedIn("test-user")
        val app = startKoin { modules(graph.modules) }
        runBlocking { app.koin.get<AppStateStore>().bootstrap() }
    }

    @AfterTest
    fun stop() {
        runBlocking { graph.driver.shutdown() }
        stopKoin()
    }

    private fun profile(name: String, dark: Boolean, active: Boolean) {
        if (active) {
            graph.home.stats = ProfileStatsDto(
                lifetimeTokens = 412_300, peakDayTokens = 38_400, peakDayDate = "2026-11-12", longestStreakDays = 9, longestStreakRange = "3 Nov-11 Nov",
                currentStreakDays = 4, bestStreakTarget = 9,
            )
            graph.home.activity = BudiActivity
        }
        val appState = org.koin.mp.KoinPlatformTools.defaultContext().get().get<AppStateStore>()
        runBlocking {
            graph.driver.emitEvent(DomainEventType.ProfileUpdated, DomainEvent.ProfileUpdated)
            appState.refreshAccount()
        }
        rule.capturePhone(name, dark) { NomiShell(signedIn = true, initialBackStack = listOf(HomeRoute, SettingsRoute, ProfileRoute)) }
    }

    @Test fun profileLight() = profile("profile", false, active = true)
    @Test fun profileDark() = profile("profile", true, active = true)
    @Test fun profileNoActivityLight() = profile("profile_no_activity", false, active = false)
    @Test fun profileNoActivityDark() = profile("profile_no_activity", true, active = false)
}

/** Budi's last few weeks up to Thursday 26 Nov 2026: weekdays at the warung's code, quieter weekends, a four-day streak now. */
private val BudiActivity: List<ProfileDayDto> = listOf(
    "2026-09-01" to 4_200L, "2026-09-02" to 7_900L, "2026-09-08" to 2_300L, "2026-09-15" to 11_400L, "2026-09-16" to 5_600L,
    "2026-09-22" to 3_100L, "2026-09-29" to 8_800L, "2026-10-06" to 14_200L, "2026-10-07" to 6_300L, "2026-10-13" to 9_700L,
    "2026-10-14" to 2_900L, "2026-10-20" to 18_600L, "2026-10-21" to 12_100L, "2026-10-27" to 7_400L, "2026-11-03" to 21_500L,
    "2026-11-04" to 16_800L, "2026-11-05" to 9_200L, "2026-11-10" to 26_300L, "2026-11-11" to 19_400L, "2026-11-12" to 38_400L,
    "2026-11-17" to 13_800L, "2026-11-18" to 6_100L, "2026-11-23" to 15_700L, "2026-11-24" to 22_900L, "2026-11-25" to 8_400L,
    "2026-11-26" to 3_600L,
).map { (date, tokens) -> ProfileDayDto(date, tokens) }

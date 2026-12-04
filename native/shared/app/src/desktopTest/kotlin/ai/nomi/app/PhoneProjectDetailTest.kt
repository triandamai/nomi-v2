package ai.nomi.app

import ai.nomi.designsystem.i18n.UiText
import ai.nomi.app.nav.Home
import ai.nomi.app.screens.FakeProjectsApi
import ai.nomi.app.screens.projects.PROJECTS_SCREEN_TAG
import ai.nomi.app.screens.projects.PhoneProjectDetailContent
import ai.nomi.app.screens.projects.ProjectsUiState
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.ds.projects.PHONE_PROJECT_DETAIL_TAG
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.network.ProjectDto
import ai.nomi.network.ProjectsApi
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.click
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.unit.dp
import org.junit.Rule
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import org.koin.dsl.module
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals

private val Live = ProjectDto(
    id = "p1", sessionId = "s1", name = "Kasir Warung Budi", description = "Kasir dan stok untuk warung", status = "ready", stack = "sveltekit", backend = "drizzle",
    createdAt = "2026-07-20T08:00:00Z", updatedAt = "2026-07-26T08:00:00Z", createdBy = "Budi Santoso", chatsCount = 2, filesCount = 41, deploysCount = 4,
    deployUrl = "https://kasir-budi.nomi.app",
)
private val Failed = Live.copy(id = "p2", sessionId = "s2", name = "Katalog Batik", openIssues = 2, deploysCount = 6)
private const val NOW_MS = 1_785_052_800_000L // 2026-07-26T08:00:00Z, so a project updated at 08:00 reads "now"
private const val TAB_BAR = "Main"
private const val NAME_ROW_Y = 30f
private val PhoneWidth = 390.dp

/** A project on a phone (frontend-new `(app)/projects/+page.svelte`, the `phone.current && selected` branch), on its own and in the shell. */
@OptIn(ExperimentalTestApi::class)
class PhoneProjectDetailTest {
    @get:Rule val rule = createComposeRule()

    @BeforeTest
    fun start() {
        val app = startKoin { modules(TestGraph().modules + module { single<ProjectsApi> { FakeProjectsApi().apply { projects = listOf(Live, Failed) } } }) }
        app.koin.get<ai.nomi.data.SessionScope>().open()
        kotlinx.coroutines.runBlocking { app.koin.get<ai.nomi.data.NomiEngine>().get().openAccount("test-user") }
    }

    @AfterTest
    fun stop() {
        kotlinx.coroutines.runBlocking {
            org.koin.mp.KoinPlatformTools.defaultContext().getOrNull()?.get<ai.nomi.data.SessionScope>()?.close()
        }
        stopKoin()
    }

    private fun showContent(
        state: ProjectsUiState,
        id: String = "p1",
        onBack: () -> Unit = {},
        onOpenChat: (String) -> Unit = {},
        onAsk: (String, String, () -> Unit) -> Unit = { _, _, _ -> },
        onRetry: (() -> Unit)? = null,
        webUrl: String? = "https://nomi.test",
    ) = rule.setContent {
        NomiTheme(reducedMotion = true, coarsePointer = true) {
            CompositionLocalProvider(LocalWindowWidth provides PhoneWidth) {
                PhoneProjectDetailContent(state, id, onBack, onOpenChat, onAsk, onRetry, webUrl, nowMs = NOW_MS)
            }
        }
    }

    @Test
    fun a_live_project_reads_its_state_its_parts_and_its_own_chat() {
        showContent(ProjectsUiState.Ready(listOf(Live)))
        rule.onNodeWithText("Kasir Warung Budi").assertIsDisplayed()
        rule.onNodeWithText("live · deploy #4").assertIsDisplayed()
        rule.onNodeWithText("41 files · SvelteKit").assertIsDisplayed()
        rule.onNodeWithText("kasir-budi.nomi.app", substring = true).assertExists()
        rule.onNodeWithText("Postgres").assertIsDisplayed()
        rule.onNodeWithText("Building it with Koda").assertIsDisplayed()
        rule.onNodeWithText("now").assertIsDisplayed()
        // Native does not know who can open it, so there is no Members row.
        rule.onAllNodesWithText("Members").assertCountEquals(0)
    }

    @Test
    fun the_buttons_and_the_ask_bar_reach_the_project_chat() {
        val opened = mutableListOf<String>()
        val asked = mutableListOf<Pair<String, String>>()
        showContent(ProjectsUiState.Ready(listOf(Live)), onOpenChat = { opened += it }, onAsk = { id, text, _ -> asked += id to text })
        rule.onNode(hasText("Open workspace") and hasClickAction()).performClick()
        rule.onNode(hasText("Building it with Koda") and hasClickAction()).performClick()
        assertEquals(listOf("s1", "s1"), opened)
        rule.onNodeWithContentDescription("Ask Koda to change something").performTextInput("Add a Maghrib reminder")
        rule.onNodeWithContentDescription("Send").performClick()
        assertEquals(listOf("s1" to "Add a Maghrib reminder"), asked)
    }

    @Test
    fun an_ask_that_fails_to_send_says_so_and_keeps_the_words() {
        showContent(ProjectsUiState.Ready(listOf(Live)), onAsk = { _, _, failed -> failed() })
        rule.onNodeWithContentDescription("Ask Koda to change something").performTextInput("Add a Maghrib reminder")
        rule.onNodeWithContentDescription("Send").performClick()
        rule.onNodeWithText("That didn’t go through. Try again.").assertIsDisplayed()
        rule.onNodeWithText("Add a Maghrib reminder").assertIsDisplayed()
    }

    @Test
    fun a_failed_deploy_says_what_broke_and_asks_koda_to_fix_it_in_the_chat() {
        val opened = mutableListOf<String>()
        showContent(ProjectsUiState.Ready(listOf(Failed)), id = "p2", onOpenChat = { opened += it })
        rule.onAllNodesWithText("Deploy failed").assertCountEquals(1)
        rule.onAllNodesWithText("The last deploy failed · #6 is still live").assertCountEquals(2)
        rule.onNode(hasText("Ask Koda to fix") and hasClickAction()).performClick()
        assertEquals(listOf("s2"), opened)
    }

    @Test
    fun the_back_bar_goes_back() {
        var back = 0
        showContent(ProjectsUiState.Ready(listOf(Live)), onBack = { back++ })
        rule.onNode(hasText("Projects") and hasClickAction()).performClick()
        assertEquals(1, back)
    }

    @Test
    fun export_opens_the_export_sheet() {
        showContent(ProjectsUiState.Ready(listOf(Live)))
        rule.onNode(hasText("Export") and hasClickAction()).performClick()
        rule.onNodeWithText("Download zip").assertIsDisplayed()
    }

    @Test
    fun without_the_web_address_there_is_no_export() {
        showContent(ProjectsUiState.Ready(listOf(Live)), webUrl = null)
        rule.onAllNodesWithText("Export").assertCountEquals(0)
    }

    @Test
    fun a_failed_load_says_so_under_the_back_bar_and_retries() {
        var retries = 0
        showContent(ProjectsUiState.Error(UiText.Raw("503 from Nomi’s server")), onRetry = { retries++ })
        rule.onNodeWithText("503 from Nomi’s server").assertIsDisplayed()
        rule.onNode(hasText("Projects") and hasClickAction()).assertExists()
        rule.onNode(hasText("Retry") and hasClickAction()).performClick()
        assertEquals(1, retries)
    }

    @Test
    fun a_project_that_is_gone_goes_back() {
        var back = 0
        showContent(ProjectsUiState.Ready(listOf(Live)), id = "gone", onBack = { back++ })
        rule.waitForIdle()
        assertEquals(1, back)
    }

    private fun showShell() = rule.setContent {
        NomiTheme(reducedMotion = true, coarsePointer = true) {
            CompositionLocalProvider(LocalWindowWidth provides PhoneWidth) { NomiShell(signedIn = true, initialBackStack = listOf(Home, ai.nomi.app.nav.Projects)) }
        }
    }

    @Test
    fun tapping_a_project_on_a_phone_shows_its_screen_and_hides_the_tab_bar_and_back_returns_to_the_list() {
        showShell()
        rule.waitUntil(5_000) { rule.onAllNodesWithText("Kasir Warung Budi").fetchSemanticsNodes().isNotEmpty() }
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
        // On the name, away from the live address and the pill, which are controls of their own.
        rule.onNode(hasText("Kasir Warung Budi") and hasClickAction()).performTouchInput { click(Offset(centerX, NAME_ROW_Y)) }
        rule.waitUntil(5_000) { rule.onAllNodesWithTag(PHONE_PROJECT_DETAIL_TAG).fetchSemanticsNodes().isNotEmpty() }
        rule.onNodeWithTag(PHONE_PROJECT_DETAIL_TAG).assertIsDisplayed()
        rule.onNodeWithContentDescription(TAB_BAR).assertDoesNotExist()

        rule.onNode(hasText("Projects") and hasClickAction()).performClick()
        rule.waitUntil(5_000) { rule.onAllNodesWithTag(PROJECTS_SCREEN_TAG).fetchSemanticsNodes().isNotEmpty() }
        rule.onNodeWithTag(PHONE_PROJECT_DETAIL_TAG).assertDoesNotExist()
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
    }
}

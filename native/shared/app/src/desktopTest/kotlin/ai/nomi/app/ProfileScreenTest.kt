package ai.nomi.app

import ai.nomi.app.nav.Home
import ai.nomi.app.nav.NomiRoute
import ai.nomi.app.nav.Settings
import ai.nomi.app.screens.profile.PROFILE_SCREEN_TAG
import ai.nomi.app.screens.you.YOU_SCREEN_TAG
import ai.nomi.data.AppearanceRepository
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.network.ApiException
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.runBlocking
import org.junit.Rule
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals

private const val TEST_ACCOUNT = "test-user"
private const val TAB_BAR = "Main"
private const val NAME_ROW = "Display name"
private const val USERNAME_ROW = "Username"

/** Profile on a phone: opened from You with the tab bar hidden, and the two fields saved through the profile update. */
class ProfileScreenTest {
    @get:Rule val rule = createComposeRule()
    private lateinit var graph: TestGraph
    private lateinit var repository: AppearanceRepository

    @BeforeTest
    fun start() {
        graph = TestGraph()
        val app = startKoin { modules(graph.modules) }
        app.koin.get<ai.nomi.data.SessionScope>().open()
        runBlocking {
            app.koin.get<ai.nomi.data.NomiEngine>().get().openAccount(TEST_ACCOUNT)
        }
        repository = app.koin.get()
    }

    @AfterTest
    fun stop() {
        runBlocking { org.koin.mp.KoinPlatformTools.defaultContext().getOrNull()?.get<ai.nomi.data.SessionScope>()?.close() }
        stopKoin()
    }

    private fun show(start: List<NomiRoute> = listOf(Home, Settings), load: Boolean = true) {
        if (load) runBlocking { repository.refresh() }
        render(start)
    }

    private fun render(start: List<NomiRoute>) = rule.setContent {
        NomiTheme(reducedMotion = true, coarsePointer = true) {
            CompositionLocalProvider(LocalWindowWidth provides 390.dp) { NomiShell(signedIn = true, initialBackStack = start) }
        }
    }

    private fun openField(row: String) {
        show()
        rule.onNodeWithText("Ana Lima").performClick()
        rule.onNode(hasText(row) and hasClickAction()).performClick()
    }

    private fun type(text: String) = rule.onNode(hasSetTextAction()).performTextReplacement(text)

    private fun save() = rule.onNode(hasText("Save") and hasClickAction())

    @Test
    fun the_you_person_opens_profile_with_the_tab_bar_kept_and_back_returns_to_you() {
        show()
        rule.onNodeWithText("Ana Lima").performClick()
        rule.onNodeWithTag(PROFILE_SCREEN_TAG).assertExists()
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
        rule.onNode(hasText("You") and hasClickAction() and !androidx.compose.ui.test.isSelectable()).performClick()
        rule.onNodeWithTag(YOU_SCREEN_TAG).assertExists()
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
    }

    @Test
    fun editing_the_name_saves_the_trimmed_value() {
        openField(NAME_ROW)
        type("  Budi Santoso ")
        save().assertIsEnabled().performClick()
        rule.waitUntil { graph.home.profileSaves.isNotEmpty() }
        assertEquals(listOf<Pair<String?, String?>>("Budi Santoso" to null), graph.home.profileSaves)
        rule.waitUntil { rule.onAllNodes(hasText("Budi Santoso")).fetchSemanticsNodes().isNotEmpty() }
        rule.onNodeWithText("Profile saved").assertExists()
    }

    @Test
    fun the_header_line_has_the_username_and_when_they_joined() {
        graph.home.username = "ana"
        graph.home.joinedAt = "2026-10-03T08:15:00Z"
        show()
        rule.onNodeWithText("Ana Lima").performClick()
        rule.onNodeWithText("@ana · joined 3 Oct 2026").assertExists()
    }

    @Test
    fun a_profile_that_cannot_load_says_so_and_retry_loads_it() {
        graph.home.failProfile = true
        show(listOf(Home, Settings, ai.nomi.app.nav.Profile), load = false)
        rule.waitUntil { rule.onAllNodes(hasText("Your profile couldn’t load. Try again in a moment.")).fetchSemanticsNodes().isNotEmpty() }
        graph.home.failProfile = false
        rule.onNode(hasText("Retry") and hasClickAction()).performClick()
        rule.waitUntil { rule.onAllNodes(hasText("Ana Lima")).fetchSemanticsNodes().isNotEmpty() }
    }

    @Test
    fun an_unchanged_name_cannot_be_saved() {
        openField(NAME_ROW)
        save().assertIsNotEnabled()
    }

    @Test
    fun an_invalid_username_says_why_and_disables_save() {
        openField(USERNAME_ROW)
        type("ana lima!")
        rule.onNodeWithText("Letters, numbers, underscores and periods only.").assertExists()
        save().assertIsNotEnabled()
        assertEquals(emptyList(), graph.home.profileSaves)
    }

    @Test
    fun a_taken_username_says_so() {
        graph.home.nextProfileSave = Result.failure(ApiException(409, "that username is already taken"))
        openField(USERNAME_ROW)
        type("@siti")
        save().assertIsEnabled().performClick()
        rule.waitUntil { rule.onAllNodes(hasText("That username is taken. Try another.")).fetchSemanticsNodes().isNotEmpty() }
        assertEquals(listOf<Pair<String?, String?>>(null to "siti"), graph.home.profileSaves)
        save().assertIsNotEnabled()
    }
}

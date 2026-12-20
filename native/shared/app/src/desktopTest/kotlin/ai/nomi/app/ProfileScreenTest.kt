package ai.nomi.app

import ai.nomi.app.nav.Home
import ai.nomi.app.nav.NomiRoute
import ai.nomi.app.nav.Settings
import ai.nomi.app.screens.profile.PROFILE_SCREEN_TAG
import ai.nomi.app.screens.you.YOU_SCREEN_TAG
import ai.nomi.data.AppStateStore
import ai.nomi.data.ProfileDayDto
import ai.nomi.data.ProfileStatsDto
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.ds.profile.PHONE_ACTIVITY_DAY_TAG
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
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

class ProfileScreenTest {
    @get:Rule val rule = createComposeRule()
    private lateinit var graph: TestGraph
    private lateinit var appState: AppStateStore

    @BeforeTest
    fun start() {
        graph = TestGraph().apply { markSignedIn(TEST_ACCOUNT) }
        val app = startKoin { modules(graph.modules) }
        appState = app.koin.get()
        runBlocking { appState.bootstrap() }
    }

    @AfterTest
    fun stop() {
        stopKoin()
    }

    private fun show(start: List<NomiRoute> = listOf(Home, Settings), load: Boolean = true) {
        if (load) {
            runBlocking {
                graph.driver.emitEvent(ai.nomi.driver.DomainEventType.ProfileUpdated, ai.nomi.driver.DomainEvent.ProfileUpdated)
                appState.refreshAccount()
            }
        }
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
    fun activity_shows_lifetime_tokens_the_current_streak_and_the_quarter() {
        graph.home.joinedAt = "2026-07-26T08:00:00Z"
        graph.home.stats = ProfileStatsDto(lifetimeTokens = 412_300, currentStreakDays = 4, bestStreakTarget = 9, longestStreakDays = 7)
        graph.home.activity = listOf(
            ProfileDayDto("2026-11-24", 12_800),
            ProfileDayDto("2026-11-25", 3_200),
            ProfileDayDto("2026-11-17", 6_400),
        )
        show(listOf(Home, Settings, ai.nomi.app.nav.Profile))
        rule.onNodeWithText("TOKEN ACTIVITY").assertExists()
        listOf("Lifetime tokens", "412.3K", "since 26 Jul", "Current streak", "4 days", "best is 9 — 5 to go", "22.4K tokens in the last 13 weeks", "Most active Tue")
            .forEach { rule.onNodeWithText(it).assertExists() }
        rule.onAllNodesWithTag(PHONE_ACTIVITY_DAY_TAG, useUnmergedTree = true).assertCountEquals(13 * 7 - 3)
    }

    @Test
    fun a_profile_with_no_activity_yet_says_to_start_a_streak() {
        graph.home.joinedAt = "2026-07-26T08:00:00Z"
        show(listOf(Home, Settings, ai.nomi.app.nav.Profile))
        listOf("0", "0 days", "use Nomi today to start one", "0 tokens in the last 13 weeks").forEach { rule.onNodeWithText(it).assertExists() }
        rule.onAllNodes(hasText("Most active", substring = true)).assertCountEquals(0)
        rule.onAllNodes(hasText("to go", substring = true)).assertCountEquals(0)
    }

    @Test
    fun a_profile_that_cannot_load_says_so_and_retry_loads_it() {
        graph.home.failProfile = true
        runBlocking {
            graph.driver.emitEvent(ai.nomi.driver.DomainEventType.ProfileUpdated, ai.nomi.driver.DomainEvent.ProfileUpdated)
            withTimeout(5_000L) { appState.profile.first { it == null } }
        }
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
        graph.home.nextProfileSaveError = CoreDriverException(CoreError.ConflictError("username_taken", "that username is already taken"))
        openField(USERNAME_ROW)
        type("@siti")
        save().assertIsEnabled().performClick()
        rule.waitUntil { rule.onAllNodes(hasText("That username is taken. Try another.")).fetchSemanticsNodes().isNotEmpty() }
        assertEquals(listOf<Pair<String?, String?>>(null to "siti"), graph.home.profileSaves)
        save().assertIsNotEnabled()
    }
}

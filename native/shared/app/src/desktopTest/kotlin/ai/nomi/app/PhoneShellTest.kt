package ai.nomi.app

import ai.nomi.app.nav.Chat
import ai.nomi.app.nav.Connections
import ai.nomi.app.nav.GeneralSettings
import ai.nomi.app.nav.Money
import ai.nomi.app.nav.currentPhoneTab
import ai.nomi.app.nav.hidesTabBar
import ai.nomi.app.screens.profile.PROFILE_SCREEN_TAG
import ai.nomi.app.nav.Settings
import ai.nomi.app.screens.you.YOU_SCREEN_TAG
import ai.nomi.feature.settings.SETTINGS_SCREEN_TAG
import ai.nomi.app.nav.Home
import ai.nomi.app.nav.NewChat
import ai.nomi.app.nav.NomiRoute
import ai.nomi.app.screens.projects.PROJECTS_SCREEN_TAG
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.feature.chat.CHAT_SCREEN_TAG
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.junit.Rule
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals

private const val TEST_ACCOUNT = "test-user"
private val PhoneWidth = 390.dp
private val DesktopWidth = 1024.dp
private const val TAB_BAR = "Main"
private val TabLabels = listOf("Home", "Chats", "Projects", "Inbox", "You")

/** The phone shell: the tab bar under the content in place of the top bar and drawer, and the desktop's sidebar unchanged. */
class PhoneShellTest {
    @get:Rule val rule = createComposeRule()

    @BeforeTest
    fun start() {
        val app = startKoin { modules(TestGraph().modules) }
        app.koin.get<ai.nomi.data.SessionScope>().open()
        kotlinx.coroutines.runBlocking { app.koin.get<ai.nomi.data.NomiEngine>().get().openAccount(TEST_ACCOUNT) }
    }

    @AfterTest
    fun stop() {
        kotlinx.coroutines.runBlocking {
            org.koin.mp.KoinPlatformTools.defaultContext().getOrNull()?.get<ai.nomi.data.SessionScope>()?.close()
        }
        stopKoin()
    }

    private val systemBack = androidx.navigationevent.DirectNavigationEventInput()

    private fun show(width: () -> Dp, coarse: Boolean, start: List<NomiRoute> = listOf(Home)) = rule.setContent {
        androidx.navigationevent.compose.LocalNavigationEventDispatcherOwner.current!!.navigationEventDispatcher.addInput(systemBack)
        NomiTheme(reducedMotion = true, coarsePointer = coarse) {
            CompositionLocalProvider(LocalWindowWidth provides width()) { NomiShell(signedIn = true, initialBackStack = start) }
        }
    }

    private fun tab(label: String) = rule.onNode(hasText(label) and hasClickAction() and isSelectable())
    private fun back(label: String) = rule.onNode(hasText(label) and hasClickAction() and !isSelectable())

    @Test
    fun a_phone_window_shows_the_five_tabs_in_order_and_no_drawer_button_or_wordmark() {
        show({ PhoneWidth }, coarse = true)
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
        val lefts = TabLabels.map { tab(it).fetchSemanticsNode().boundsInRoot.left }
        assertEquals(lefts.sorted(), lefts)
        tab("Home").assertIsSelected()
        rule.onNodeWithContentDescription("Open navigation menu").assertDoesNotExist()
        rule.onNodeWithText("nomi").assertDoesNotExist()
    }

    @Test
    fun selecting_projects_shows_projects() {
        show({ PhoneWidth }, coarse = true)
        tab("Projects").performClick()
        rule.onNodeWithTag(PROJECTS_SCREEN_TAG).assertExists()
        tab("Projects").assertIsSelected()
    }

    @Test
    fun an_open_chat_hides_the_tab_bar() {
        show({ PhoneWidth }, coarse = true, start = listOf(Home, Chat("abc")))
        rule.onNodeWithTag(CHAT_SCREEN_TAG).assertExists()
        rule.onNodeWithContentDescription(TAB_BAR).assertDoesNotExist()
    }

    @Test
    fun a_blank_chat_hides_the_tab_bar() {
        show({ PhoneWidth }, coarse = true, start = listOf(Home, NewChat))
        rule.onNodeWithContentDescription(TAB_BAR).assertDoesNotExist()
    }

    @Test
    fun a_wide_window_with_a_fine_pointer_shows_the_sidebar_and_no_tab_bar() {
        show({ DesktopWidth }, coarse = false)
        rule.onNodeWithContentDescription(TAB_BAR).assertDoesNotExist()
        rule.onNodeWithText("Money").assertExists()
    }

    @Test
    fun resizing_from_a_phone_to_a_desktop_on_projects_keeps_projects() {
        var width by mutableStateOf(PhoneWidth)
        show({ width }, coarse = false)
        tab("Projects").performClick()
        rule.onNodeWithTag(PROJECTS_SCREEN_TAG).assertExists()

        rule.runOnIdle { width = DesktopWidth }
        rule.waitForIdle()
        rule.onNodeWithContentDescription(TAB_BAR).assertDoesNotExist()
        rule.onNodeWithTag(PROJECTS_SCREEN_TAG).assertExists()
    }

    @Test
    fun on_a_phone_the_you_tab_shows_the_you_screen_with_its_groups() {
        show({ PhoneWidth }, coarse = true)
        tab("You").performClick()
        rule.onNodeWithTag(YOU_SCREEN_TAG).assertExists()
        rule.onNodeWithTag(SETTINGS_SCREEN_TAG).assertDoesNotExist()
        tab("You").assertIsSelected()
        listOf("ACCOUNT", "AI", "WORKSPACE", "LIFE").forEach { rule.onNodeWithText(it).assertExists() }
        listOf("General", "Memory & context", "Connections", "Money", "Reminders", "Log out").forEach { rule.onNodeWithText(it).assertExists() }
    }

    @Test
    fun opening_general_from_you_keeps_the_tab_bar_with_you_current_and_the_back_bar_returns_to_you() {
        show({ PhoneWidth }, coarse = true)
        tab("You").performClick()
        rule.onNodeWithText("General").performClick()
        rule.onNodeWithTag(SETTINGS_SCREEN_TAG).assertExists()
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
        tab("You").assertIsSelected()
        back("You").performClick()
        rule.onNodeWithTag(YOU_SCREEN_TAG).assertExists()
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
    }

    @Test
    fun money_opened_from_you_keeps_the_tab_bar_and_goes_back_to_you() {
        show({ PhoneWidth }, coarse = true, start = listOf(Home, Settings))
        rule.onNodeWithText("Money").performClick()
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
        tab("You").assertIsSelected()
        back("You").performClick()
        rule.onNodeWithTag(YOU_SCREEN_TAG).assertExists()
    }

    @Test
    fun the_pages_under_you_keep_the_five_tabs_with_you_current() {
        listOf<NomiRoute>(ai.nomi.app.nav.Profile, ai.nomi.app.nav.Memory, Connections, GeneralSettings).forEach { page ->
            assertEquals(false, listOf(Home, Settings, page).hidesTabBar, "$page")
            assertEquals(Settings, listOf(Home, Settings, page).currentPhoneTab, "$page")
        }
        assertEquals(true, listOf(Home, Chat("abc")).hidesTabBar)
        assertEquals(true, listOf(Home, NewChat).hidesTabBar)
        assertEquals(true, listOf(Home, ai.nomi.app.nav.Projects, ai.nomi.app.nav.ProjectDetail("p1")).hidesTabBar)
    }

    @Test
    fun a_profile_page_shows_the_tab_bar_until_a_field_form_opens_and_system_back_closes_the_form_first() {
        show({ PhoneWidth }, coarse = true, start = listOf(Home, Settings, ai.nomi.app.nav.Profile))
        rule.onNodeWithTag(PROFILE_SCREEN_TAG).assertExists()
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
        rule.onNode(hasText("Display name") and hasClickAction()).performClick()
        rule.onNodeWithContentDescription(TAB_BAR).assertDoesNotExist()

        // What the platform's back (Android's gesture, the desktop window's Escape) sends the scene's navigation event dispatcher.
        rule.runOnIdle { systemBack.backCompleted() }
        rule.waitForIdle()
        rule.onNodeWithTag(PROFILE_SCREEN_TAG).assertExists()
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
        rule.onNode(hasText("Display name") and hasClickAction()).assertExists()
    }

    @Test
    fun a_page_reached_by_a_link_names_home_in_its_back_bar_and_goes_there() {
        show({ PhoneWidth }, coarse = true, start = listOf(Home, Money))
        back("Home").performClick()
        rule.onNodeWithContentDescription(TAB_BAR).assertExists()
        tab("Home").assertIsSelected()
    }

    @Test
    fun a_desktop_window_still_shows_the_old_settings_screen() {
        show({ DesktopWidth }, coarse = false, start = listOf(Home, Settings))
        rule.onNodeWithTag(SETTINGS_SCREEN_TAG).assertExists()
        rule.onNodeWithTag(YOU_SCREEN_TAG).assertDoesNotExist()
    }
}

package ai.nomi.feature.home

import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.ds.mobile.Tab
import ai.nomi.designsystem.ds.mobile.TabBar
import ai.nomi.designsystem.ds.thread.PHONE_ASK_CARD_TAG
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.data.CrewMemberDto
import ai.nomi.data.Session
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private val PhoneWidth = 390.dp
private val PhoneHeight = 760.dp

/** Home on a phone: the ask card is held at the foot above the tab bar, and sending starts a chat. */
class PhoneHomeTest {
    @get:Rule val rule = createComposeRule()

    private val crew = listOf(
        CrewMemberDto("chitchat", "Nomi", "Talks with you", false, null, null, null, "idle", ""),
        CrewMemberDto("money", "Dana", "Money and subscriptions", false, null, null, null, "idle", ""),
    )
    private var draft by mutableStateOf("")
    private val started = mutableListOf<String>()
    private val openedChats = mutableListOf<String>()
    private var openedAllChats = 0

    private fun show(state: () -> HomeUiState = { HomeUiState(greeting = "Morning, Budi.", crew = crew) }, withTabBar: Boolean = true) = rule.setContent {
        NomiTheme(reducedMotion = true, coarsePointer = true) {
            CompositionLocalProvider(LocalWindowWidth provides PhoneWidth) {
                Column(Modifier.width(PhoneWidth).height(PhoneHeight)) {
                    Box(Modifier.weight(1f).fillMaxWidth()) {
                        HomeContent(
                            state = state().copy(draft = draft, homeLayout = "stage"),
                            onDraftChange = { draft = it },
                            onSend = { started += draft.trim(); draft = "" },
                            onStartWith = { started += it },
                            onSuggestion = {},
                            onOpenChat = { openedChats += it },
                            onOpenChats = { openedAllChats++ },
                        )
                    }
                    if (withTabBar) TabBar("Main", listOf(Tab("home", "Home", Lucide.Home, current = true)), onSelect = {})
                }
            }
        }
    }

    @Test
    fun the_ask_card_sits_above_the_tab_bar_and_the_status_cards_are_left_out() {
        show()
        val card = rule.onNodeWithTag(PHONE_ASK_CARD_TAG).fetchSemanticsNode().boundsInRoot
        val bar = rule.onNodeWithContentDescription("Main").fetchSemanticsNode().boundsInRoot
        assertTrue(card.bottom <= bar.top, "ask card bottom ${card.bottom} is above the tab bar top ${bar.top}")
        rule.onNodeWithText("Morning, Budi.").assertExists()
        rule.onNodeWithText("While you were out").assertDoesNotExist()
        rule.onNodeWithText("Your crew").assertDoesNotExist()
    }

    @Test
    fun sending_what_is_typed_starts_a_chat() {
        show()
        rule.onNode(hasSetTextAction()).performTextInput("Plan my Saturday")
        rule.waitForIdle()
        rule.onNodeWithContentDescription("Send").performClick()
        rule.waitForIdle()
        assertEquals(listOf("Plan my Saturday"), started)
    }

    @Test
    fun a_blank_draft_sends_nothing() {
        show()
        rule.onNodeWithContentDescription("Send").assertIsNotEnabled()
        rule.onNode(hasSetTextAction()).performTextInput("   ")
        rule.waitForIdle()
        rule.onNodeWithContentDescription("Send").assertIsNotEnabled().performClick()
        assertEquals(emptyList(), started)
    }

    @Test
    fun a_starter_starts_its_chat_straight_away() {
        show()
        rule.onNodeWithText("Plan my Saturday").performClick()
        rule.waitForIdle()
        assertEquals(listOf("@Rena Plan my Saturday"), started)
    }

    @Test
    fun a_starter_goes_to_its_own_crew_member_and_leaves_the_typed_draft() {
        show()
        rule.onNode(hasSetTextAction()).performTextInput("Draft untuk Budi")
        rule.onNodeWithContentDescription("Send to Nomi, change").performClick()
        rule.onNodeWithText("Dana").performClick()
        rule.onNodeWithText("Plan my Saturday").performClick()
        rule.waitForIdle()
        assertEquals(listOf("@Rena Plan my Saturday"), started)
        assertEquals("Draft untuk Budi", draft)
    }

    @Test
    fun the_dana_starter_sends_an_at_dana_message() {
        show()
        rule.onNodeWithText("Summarize this week’s spending").performClick()
        rule.waitForIdle()
        assertEquals(listOf("@Dana Summarize this week’s spending"), started)
        assertEquals("", draft)
    }

    @Test
    fun choosing_a_crew_member_in_the_To_sheet_mentions_them() {
        show()
        rule.onNodeWithContentDescription("Send to Nomi, change").performClick()
        rule.onNodeWithText("Dana").performClick()
        rule.onNodeWithContentDescription("Send to Dana, change").assertExists()
        rule.onNode(hasSetTextAction()).performTextInput("What did I spend?")
        rule.waitForIdle()
        rule.onNodeWithContentDescription("Send").performClick()
        rule.waitForIdle()
        assertEquals(listOf("@Dana What did I spend?"), started)
    }

    @Test
    fun the_Nomi_To_chip_shows_before_the_crew_loads() {
        show({ HomeUiState(greeting = "Morning, Budi.") })
        rule.onNodeWithContentDescription("Send to Nomi, change").assertExists()
    }

    @Test
    fun a_double_tap_on_a_starter_starts_one_chat() {
        show()
        rule.onNodeWithText("Plan my Saturday").performClick()
        rule.onNodeWithText("Plan my Saturday").performClick()
        rule.waitForIdle()
        assertEquals(listOf("@Rena Plan my Saturday"), started)
    }

    @Test
    fun the_send_button_keeps_its_36_layout_size_on_a_finger() {
        show()
        val height = rule.onNodeWithContentDescription("Send").fetchSemanticsNode().size.height
        assertEquals(with(rule.density) { 36.dp.roundToPx() }, height)
    }

    @Test
    fun composer_sits_below_greeting_and_above_starter_chips() {
        show()
        val greeting = rule.onNodeWithText("Morning, Budi.").fetchSemanticsNode().boundsInRoot
        val card = rule.onNodeWithTag(PHONE_ASK_CARD_TAG).fetchSemanticsNode().boundsInRoot
        val starter = rule.onNodeWithText("Plan my Saturday").fetchSemanticsNode().boundsInRoot
        assertTrue(greeting.bottom <= card.top, "composer top ${card.top} should sit below greeting bottom ${greeting.bottom}")
        assertTrue(card.bottom <= starter.top, "starter top ${starter.top} should sit below composer bottom ${card.bottom}")
    }

    @Test
    fun recent_tray_shows_at_the_bottom_and_opens_a_chat_or_all_chats() {
        val recent = listOf(
            Session("s1", "Dana", "Total pemasukan Oktober Rp 12.450.000", 1_700_000_000_000L, false),
            Session("s2", "Koda", "Koda siap sambungkan Dana ke dashboard", 1_700_000_000_000L, false),
        )
        show({ HomeUiState(greeting = "Morning, Budi.", crew = crew, recent = recent) })

        val starter = rule.onNodeWithText("Plan my Saturday").fetchSemanticsNode().boundsInRoot
        val trayHeading = rule.onNodeWithText("Recent").fetchSemanticsNode().boundsInRoot
        assertTrue(starter.bottom <= trayHeading.top, "recent tray top ${trayHeading.top} should sit below starters ${starter.bottom}")

        rule.onNodeWithText("Total pemasukan Oktober Rp 12.450.000").performClick()
        rule.waitForIdle()
        assertEquals(listOf("s1"), openedChats)

        rule.onNodeWithText("All crew").performClick()
        rule.waitForIdle()
        assertEquals(1, openedAllChats)
    }
}

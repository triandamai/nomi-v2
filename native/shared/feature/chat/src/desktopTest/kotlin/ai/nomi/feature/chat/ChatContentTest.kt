package ai.nomi.feature.chat

import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.data.ChatState
import ai.nomi.data.Draft
import ai.nomi.data.MESSAGE_STATUS_FAILED
import ai.nomi.data.MESSAGE_STATUS_SENDING
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.Dp
import ai.nomi.data.MESSAGE_STATUS_SENT
import ai.nomi.data.Message
import ai.nomi.designsystem.generated.NomiPenColors
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.SoftwareKeyboardController
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.dp
import kotlinx.datetime.TimeZone
import org.junit.Rule
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private const val PARAGRAPHS = 200
/** Off-main-thread parse wait for replies longer than ProseMarkdown's immediate-parse cap. */
private const val PARSE_TIMEOUT_MS = 5_000L
/** Taller than the window, short enough to scroll quickly. */
private const val FOLLOW_PARAGRAPHS = 50
private const val CHANNEL_TOLERANCE = 3f / 255f
private val PhoneWidth = 390.dp
private val PhoneHeight = 844.dp
private val DeskWidth = 1280.dp
private val DeskHeight = 820.dp
/** The design system's phone composer bar and its pill (`ds/thread/Composer.kt`). */
private const val PHONE_COMPOSER_TAG = "phone-composer"
private const val PHONE_PILL_TAG = "phone-composer-pill"
private const val PHONE_WHO_TAG = "phone-chat-who"
/** A 1024 window with the app's 300 sidebar: a 724 pane. */
private val DeskWindowWidth = 1024.dp
private val SidebarWidth = 300.dp
/** A phone's quick reply spans the thread; the desktop's chips hug their words. */
private val PhoneReplyMinWidth = 300.dp
/** Inside the phone composer's pill, short of its 14 start padding. */
private val InsidePill = 6.dp

/** The chat screen drawn with the pen thread: a long reply, a send that failed, the dark phone composer. */
class ChatContentTest {
    @get:Rule val rule = createComposeRule()

    private fun message(id: String, role: String, text: String, at: Long, status: String = MESSAGE_STATUS_SENT) =
        Message(id, "s1", role, if (role == "user") null else "chitchat", if (role == "user") null else "Nomi", text, null, at, status)

    private fun chat(vararg messages: Message) = ChatState(messages = messages.toList(), draft = null, activeAgent = null)

    private fun show(state: ChatState, dark: Boolean = false, phone: Boolean = false, onRetry: (String) -> Unit = {}, size: Dp? = null) {
        rule.setContent {
            NomiTheme(dark = dark, reducedMotion = true, coarsePointer = phone) {
                CompositionLocalProvider(LocalWindowWidth provides if (phone) PhoneWidth else DeskWindowWidth) {
                    Box(Modifier.size(size ?: if (phone) PhoneWidth else DeskWidth, if (phone) PhoneHeight else DeskHeight)) {
                        Screen(state, onRetry)
                    }
                }
            }
        }
    }

    @Composable
    private fun Screen(state: ChatState, onRetry: (String) -> Unit) =
        ChatContent("Saturday plan", state, ChatComposerState(), {}, {}, {}, onBack = {}, timeZone = TimeZone.UTC, onSendAnswer = {}, onRetrySend = onRetry)

    /** Replies longer than ProseMarkdown's immediate-parse cap parse off the main thread; wait before scrolling. */
    private fun awaitLongReply() {
        rule.waitUntil(PARSE_TIMEOUT_MS) {
            rule.onAllNodesWithText("Paragraph $PARAGRAPHS of", substring = true).fetchSemanticsNodes().isNotEmpty()
        }
    }

    @Test
    fun longReplyKeepsReplyBarReachable() {
        val long = (1..PARAGRAPHS).joinToString("\n\n") { "Paragraph $it of the market plan, with the stalls in order." }
        show(chat(message("u1", "user", "Plan my Saturday", 1), message("r1", "assistant", long, 2)))
        awaitLongReply()

        rule.onNode(hasScrollToNodeAction()).performScrollToNode(hasContentDescription("Good reply"))
        rule.onNode(hasContentDescription("Good reply")).assertIsDisplayed()
    }

    @Test
    fun longReplyKeepsPhoneComposerAndReplyBarReachable() {
        val long = (1..PARAGRAPHS).joinToString("\n\n") { "Paragraph $it of the market plan, with the stalls in order." }
        show(chat(message("u1", "user", "Plan my Saturday", 1), message("r1", "assistant", long, 2)), phone = true)
        awaitLongReply()

        rule.onNode(hasScrollToNodeAction()).performScrollToNode(hasContentDescription("Reply actions"))
        rule.onNode(hasContentDescription("Reply actions")).assertIsDisplayed()
        rule.onNodeWithTag(PHONE_COMPOSER_TAG).assertIsDisplayed()
    }

    @Test
    fun failedSendRetriesOnce() {
        val retried = mutableListOf<String>()
        var state by mutableStateOf(chat(message("local-a", "user", "Book the 8am train", 1, MESSAGE_STATUS_FAILED)))
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = true) {
              CompositionLocalProvider(LocalWindowWidth provides PhoneWidth) {
                Box(Modifier.size(PhoneWidth, PhoneHeight)) {
                    ChatContent(
                        "Saturday plan", state, ChatComposerState(), {}, {}, {}, onBack = {}, timeZone = TimeZone.UTC,
                        onRetrySend = { id ->
                            retried += id
                            // The outbox takes it back: the same message, on its way again.
                            state = chat(message(id, "user", "Book the 8am train", 1, MESSAGE_STATUS_SENDING))
                        },
                    )
                }
              }
            }
        }

        rule.onNodeWithTag(PHONE_COMPOSER_TAG).assertExists()
        rule.onAllNodesWithText("Book the 8am train").assertCountEquals(1)
        rule.onNodeWithText("Retry").performClick()
        rule.waitForIdle()

        assertEquals(listOf("local-a"), retried)
        rule.onAllNodesWithText("Book the 8am train").assertCountEquals(1)
        rule.onAllNodesWithText("Retry").assertCountEquals(0)
    }

    @Test
    fun aMessageOnItsWayIsAPlainBubbleOnAPhone() {
        show(chat(message("local-b", "user", "On its way", 1, MESSAGE_STATUS_SENDING)), phone = true)

        rule.onNodeWithText("On its way").assertExists()
        rule.onAllNodesWithText("queued", substring = true).assertCountEquals(0)
    }

    @Test
    fun aFineWindowDrawsTheDesktopEvenInANarrowPane() {
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = false) {
                CompositionLocalProvider(LocalWindowWidth provides DeskWindowWidth) {
                    Row(Modifier.size(DeskWindowWidth, DeskHeight)) {
                        Spacer(Modifier.width(SidebarWidth))
                        Box(Modifier.weight(1f)) { Screen(chat(message("u1", "user", "Plan my Saturday", 1)), {}) }
                    }
                }
            }
        }

        rule.onNodeWithTag(PHONE_COMPOSER_TAG).assertDoesNotExist()
        rule.onNodeWithText("Ask anything…", useUnmergedTree = true).assertExists()
    }

    @Test
    fun aNarrowWindowDrawsThePhone() {
        show(chat(message("u1", "user", "Plan my Saturday", 1)), phone = true)
        rule.onNodeWithTag(PHONE_COMPOSER_TAG).assertExists()
    }

    @Test
    fun aCoarsePointerInAWideWindowDrawsTheDesktop() {
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = true) {
                CompositionLocalProvider(LocalWindowWidth provides DeskWindowWidth) {
                    Box(Modifier.size(DeskWindowWidth, DeskHeight)) { Screen(chat(message("u1", "user", "Plan my Saturday", 1)), {}) }
                }
            }
        }
        rule.onNodeWithTag(PHONE_COMPOSER_TAG).assertDoesNotExist()
    }

    @Test
    fun followingANewMessageNeverScrollsBack() {
        val long = (1..FOLLOW_PARAGRAPHS).joinToString("\n\n") { "Paragraph $it of the market plan, with the stalls in order." }
        val first = listOf(message("u1", "user", "First question", 1), message("r1", "assistant", long, 2))
        var state by mutableStateOf(chat(*first.toTypedArray()))
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = false) {
                Box(Modifier.size(DeskWidth, DeskHeight)) { Screen(state, {}) }
            }
        }
        state = chat(*(first + message("u2", "user", "Second question", 3)).toTypedArray())
            .copy(draft = Draft("t1", "Looking", phase = null, updatedAt = 4))
        rule.waitForIdle()
        val before = scrolled()

        // The reply on its way grows while its row is on screen: the thread follows it down, never back up.
        state = state.copy(draft = Draft("t1", "Looking at the stalls", phase = null, updatedAt = 5))
        rule.waitForIdle()

        assertTrue(scrolled() <= before, "scrolled up from $before to ${scrolled()}")
        rule.onNodeWithText("Second question").assertIsDisplayed()
    }

    @Test
    fun newActivityScrollsToLatestMessage() {
        val long = (1..FOLLOW_PARAGRAPHS).joinToString("\n\n") { "Paragraph $it of the market plan, with the stalls in order." }
        val first = listOf(message("u1", "user", "First question", 1), message("r1", "assistant", long, 2))
        var state by mutableStateOf(chat(*first.toTypedArray()).copy(draft = Draft("t1", "Looking", phase = null, updatedAt = 3)))
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = false) {
                Box(Modifier.size(DeskWidth, DeskHeight)) { Screen(state, {}) }
            }
        }
        // Scroll back into the long reply so the reader is away from the end.
        rule.onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Paragraph 3 of", substring = true))
        rule.waitForIdle()
        rule.onNodeWithText("Jump to latest").assertExists()

        // New streaming activity scrolls back to the latest bubble.
        state = state.copy(draft = Draft("t1", "Looking at the stalls on Saturday", phase = null, updatedAt = 4))
        rule.waitForIdle()
        rule.onNodeWithText("Looking at the stalls on Saturday").assertIsDisplayed()

        // Scroll back up again, then arrive with a brand new message: scrolls straight to it.
        rule.onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Paragraph 3 of", substring = true))
        rule.waitForIdle()
        state = chat(*(first + message("r2", "assistant", "All done.", 9)).toTypedArray())
        rule.waitForIdle()
        rule.onNodeWithText("All done.").assertIsDisplayed()
        rule.onAllNodesWithText("new repl", substring = true).assertCountEquals(0)
    }

    @Test
    fun suggestionsRenderNativelyWithoutWebFallbackBanner() {
        val sent = mutableListOf<String>()
        val suggestionsJson = """[{"kind":"suggestions","items":["Publish it","Add checkout"]}]"""
        val messages = listOf(
            message("u1", "user", "Build a shop", 1),
            message("r1", "assistant", "Your shop is ready.", 2),
            Message("s-msg", "s1", "assistant", "chitchat", "Nomi", "Publish it · Add checkout", suggestionsJson, 3, MESSAGE_STATUS_SENT),
        )
        var state by mutableStateOf(chat(*messages.toTypedArray()))
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = true) {
                CompositionLocalProvider(LocalWindowWidth provides PhoneWidth) {
                    Box(Modifier.size(PhoneWidth, PhoneHeight)) {
                        ChatContent("Shop", state, ChatComposerState(), {}, {}, {}, onBack = {}, timeZone = TimeZone.UTC, onSendAnswer = { sent += it })
                    }
                }
            }
        }
        rule.onNodeWithText("Publish it").assertIsDisplayed()
        rule.onNodeWithText("Add checkout").assertIsDisplayed()
        rule.onAllNodesWithText("SHOWN IN FULL ON THE WEB").assertCountEquals(0)

        // Once the user replies, older suggestions disappear cleanly.
        state = chat(*(messages + message("u2", "user", "Publish it", 4)).toTypedArray())
        rule.waitForIdle()
        rule.onAllNodesWithText("Add checkout").assertCountEquals(0)
        rule.onAllNodesWithText("SHOWN IN FULL ON THE WEB").assertCountEquals(0)
    }

    @Test
    fun streamingDraftMatchingPersistedReplyIsNotDuplicated() {
        val state = chat(
            message("u1", "user", "hi", 1),
            message("r1", "assistant", "Hi! What can I do for you today?", 2),
        ).copy(draft = Draft("t1", "Hi! What can I do for you today?", phase = null, updatedAt = 3))
        show(state)

        rule.onAllNodesWithText("Hi! What can I do for you today?").assertCountEquals(1)
    }

    private fun scrolled(): Float =
        rule.onNode(hasScrollToNodeAction()).fetchSemanticsNode().config[SemanticsProperties.VerticalScrollAxisRange].value()

    @Test
    fun longPressingYourMessageOpensItsSheet() {
        show(chat(message("u1", "user", "Plan my Saturday", 1)), phone = true)

        rule.onNodeWithText("Plan my Saturday").performTouchInput { longClick() }
        rule.waitForIdle()

        rule.onNodeWithText("Your message").assertExists()
        rule.onNodeWithText("Copy text").assertExists()
    }

    @Test
    fun aFailedMessageOfFilesOnlyStillOffersRetryAndDiscard() {
        val files = """<attachment id="f1" name="menu.pdf" kind="pdf" mime="application/pdf" size="1200"/>"""
        show(chat(message("local-a", "user", files, 1, MESSAGE_STATUS_FAILED)), phone = true)

        rule.onNodeWithText("Retry").assertExists()
        rule.onNodeWithText("Discard").assertExists()
    }

    @Test
    fun aPhoneDrawsApprovalDecisionAndQuickRepliesAsItsOwn() {
        val approval = """[{"kind":"approval_request","id":"a1","tool_name":"delete_file","description":"Delete the old page",
            "input":{},"status":"pending","decided_at":null}]"""
        val decision = """[{"kind":"view","view":"decision","question":"How should we host the app?","options":[
            {"label":"Shipyard","detail":"One click","recommended":true},{"label":"Export the code"}]}]"""
        val replies = """[{"kind":"view","view":"quick_replies","replies":["This week","This month"]}]"""
        show(
            chat(
                message("u1", "user", "Tidy up", 1),
                reply("r1", "Needs approval", 2, approval),
                reply("r2", "Pick one", 3, decision),
                reply("r3", "When?", 4, replies),
            ),
            phone = true,
        )

        rule.onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Decline"))
        rule.onNodeWithText("Decline").assertExists()
        rule.onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Use Shipyard"))
        rule.onNodeWithText("Use Shipyard").assertExists()
        rule.onNode(hasScrollToNodeAction()).performScrollToNode(hasText("This week"))
        val pill = rule.onNodeWithText("This week").fetchSemanticsNode().boundsInRoot
        assertTrue(with(rule.density) { pill.width.toDp() } >= PhoneReplyMinWidth, "quick reply is ${pill.width}px wide")
        rule.onNodeWithTag(PHONE_WHO_TAG, useUnmergedTree = true).assertExists()
    }

    private fun reply(id: String, text: String, at: Long, blocks: String) =
        Message(id, "s1", "assistant", "coding", "Koda", text, blocks, at, MESSAGE_STATUS_SENT)

    @Test
    fun darkPhoneComposerUsesDarkPen() {
        show(chat(message("u1", "user", "Plan my Saturday", 1)), dark = true, phone = true)

        val pill = rule.onNodeWithTag(PHONE_PILL_TAG).fetchSemanticsNode().boundsInRoot
        val field = rule.onNodeWithText("Message Nomi", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val map = rule.onRoot().captureToImage().toPixelMap()
        val x = with(rule.density) { (pill.left + InsidePill.toPx()).toInt() }
        val y = field.center.y.toInt()
        val drawn = map[x, y]
        val expected = Color(NomiPenColors.dark.surface)
        val close = abs(expected.red - drawn.red) <= CHANNEL_TOLERANCE &&
            abs(expected.green - drawn.green) <= CHANNEL_TOLERANCE &&
            abs(expected.blue - drawn.blue) <= CHANNEL_TOLERANCE
        assertTrue(close, "composer fill: expected $expected, drew $drawn")
    }

    @Test
    fun sendingAndTappingBubbleOrChatScreenHidesSoftKeyboardOnPhone() {
        var hides = 0
        val keyboard = object : SoftwareKeyboardController {
            override fun show() {}
            override fun hide() { hides++ }
        }
        var draft by mutableStateOf("")
        var sent = 0
        val state = chat(
            message("u1", "user", "Plan my Saturday", 1),
            message("r1", "assistant", "Let's check the weather first.", 2),
        )
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = true) {
                CompositionLocalProvider(
                    LocalWindowWidth provides PhoneWidth,
                    LocalSoftwareKeyboardController provides keyboard,
                ) {
                    Box(Modifier.size(PhoneWidth, PhoneHeight)) {
                        ChatContent(
                            "Saturday plan",
                            state,
                            ChatComposerState(draft = draft),
                            onDraftChange = { draft = it },
                            onSend = { sent++; draft = "" },
                            onSuggestion = {},
                            onBack = {},
                            timeZone = TimeZone.UTC,
                        )
                    }
                }
            }
        }
        val field = rule.onNode(hasSetTextAction())

        field.requestFocus()
        field.performTextInput("Sounds good")
        rule.waitForIdle()
        field.assertIsFocused()

        rule.onNodeWithText("Plan my Saturday").performClick()
        rule.waitForIdle()
        field.assertIsNotFocused()
        assertEquals(1, hides)

        field.requestFocus()
        rule.waitForIdle()
        field.assertIsFocused()

        rule.onNodeWithText("Let's check the weather first.").performClick()
        rule.waitForIdle()
        field.assertIsNotFocused()
        assertEquals(2, hides)

        field.requestFocus()
        rule.waitForIdle()
        field.assertIsFocused()

        rule.onNode(hasScrollToNodeAction()).performTouchInput { click(Offset(centerX, top + 24f)) }
        rule.waitForIdle()
        field.assertIsNotFocused()
        assertEquals(3, hides)

        field.requestFocus()
        rule.waitForIdle()
        field.assertIsFocused()

        rule.onNodeWithContentDescription("Send").performClick()
        rule.waitForIdle()
        assertEquals(1, sent)
        field.assertIsNotFocused()
        assertEquals(4, hides)
    }

    @Test
    fun activeRunShowsStopButtonLiveThinkingAndModelSelectorOnPhone() {
        var stopped = 0
        val activeState = ChatState(
            messages = listOf(
                message("u1", "user", "okay check", 1),
                Message(
                    id = "t1",
                    sessionId = "s1",
                    role = "assistant",
                    agentType = "chitchat",
                    agentDisplayName = "Nomi",
                    content = "",
                    contentJson = null,
                    createdAt = 2,
                    status = MESSAGE_STATUS_SENT,
                    thinking = listOf("Checking current weather source"),
                    thinkingOnly = true,
                ),
            ),
            draft = null,
            activeAgent = ai.nomi.data.AgentActivity("a1", "s1", "chitchat", "thinking", null, 2),
        )
        val composer = ChatComposerState(
            modelLabel = "Gemini 2.5 Flash",
            models = listOf(
                ai.nomi.designsystem.ds.thread.ModelMenuGroup(
                    group = "Nomi",
                    models = listOf(ai.nomi.designsystem.ds.thread.ModelMenuOption("m1", "Gemini 2.5 Flash", "admin", chosen = true)),
                ),
            ),
        )
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = true) {
                CompositionLocalProvider(LocalWindowWidth provides PhoneWidth) {
                    Box(Modifier.size(PhoneWidth, PhoneHeight)) {
                        ChatContent(
                            title = "Weather",
                            chat = activeState,
                            composer = composer,
                            onDraftChange = {},
                            onSend = {},
                            onStop = { stopped++ },
                            onSelectModel = {},
                            onSuggestion = {},
                            onBack = {},
                            timeZone = TimeZone.UTC,
                        )
                    }
                }
            }
        }

        rule.onNodeWithText("Checking current weather source").assertExists()
        rule.onNodeWithContentDescription("Model: Gemini 2.5 Flash").assertExists()
        rule.onNodeWithContentDescription("Stop reply").performClick()
        rule.waitForIdle()
        assertEquals(1, stopped)
    }

    @Test
    fun workingRowShowsLiveThinkingAndToolSubjectOnPhone() {
        val state = ChatState(
            messages = listOf(message("u1", "user", "check Jakarta weather", 1)),
            draft = null,
            activeAgent = ai.nomi.data.AgentActivity(
                agentSessionId = "a1",
                sessionId = "s1",
                agentType = "chitchat",
                phase = "calling_tool",
                detail = "web_search",
                updatedAt = 2,
                subject = "Jakarta forecast",
            ),
            liveThinking = "Comparing two weather sources",
        )
        show(state, phone = true)

        rule.onNodeWithText("Comparing two weather sources").assertExists()
        rule.onNodeWithText("Nomi is using web search · Jakarta forecast…").assertExists()
    }

    @Test
    fun streamingStripsInlineSuggestTagsAndRendersSuggestionChips() {
        val state = ChatState(
            messages = listOf(message("u1", "user", "where?", 1)),
            draft = ai.nomi.data.Draft(
                turnJobId = "t1",
                text = "No spending logged yet.\n\n<suggest>Log my first expense</suggest>\n<suggest>Connect my bank",
                phase = "writing",
                updatedAt = 2,
            ),
            activeAgent = null,
        )
        show(state, phone = true)

        rule.onNodeWithText("No spending logged yet.").assertExists()
        rule.onNodeWithText("Log my first expense").assertExists()
        rule.onAllNodesWithText("<suggest>", substring = true).assertCountEquals(0)
    }
}

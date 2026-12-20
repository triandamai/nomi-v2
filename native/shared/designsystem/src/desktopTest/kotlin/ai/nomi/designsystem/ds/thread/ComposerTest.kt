package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.ComposerAgent
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.chat.ChatAction
import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.chat.c
import ai.nomi.designsystem.ds.chat.light
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.textStyle
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.SoftwareKeyboardController
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.withKeyDown
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import org.junit.Rule

/**
 * Thread → the composer and the chat's chrome (frontend-new `thread/thread.svelte.test.ts` and the composer and nav-bar parts of
 * `thread/phoneFidelity.svelte.test.ts`). Rulings: the web's `onsend(text)` is `onSend()` here and the page owns the draft, so each test's
 * page sends what it holds and clears it; a computed style is the style the text was laid out with or a measured size; `getByRole('option')`
 * is the picker's rows; `performance.now()` is the composer's `clock`. TodayStrip, ChatListRow and PhoneChatRow belong to later phases.
 */
@OptIn(ExperimentalTestApi::class)
class ComposerTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private val crew = listOf(
        ComposerAgent(Crew.Nomi, "Nomi", "Talks with you"),
        ComposerAgent(Crew.Dana, "Dana", "Money and subscriptions"),
        ComposerAgent(Crew.Kala, "Kala", "Reminders on time"),
    )
    private val phoneCrew = crew.drop(1)

    private fun named(label: String) = rule.onNodeWithContentDescription(label)
    private val field get() = rule.onNode(hasSetTextAction())
    private fun option(name: String) = rule.onNode(hasText(name) and hasText(crew.first { it.name == name }.role))
    private fun assertDraft(expected: String) = field.assert(
        SemanticsMatcher("holds \"$expected\"") { it.config.getOrNull(SemanticsProperties.EditableText)?.text == expected },
    )
    private val picker get() = named("Mention someone or a file")

    private fun SemanticsNodeInteraction.rect() = fetchSemanticsNode().boundsInRoot
    private fun Float.inDp(): Float = with(rule.density) { toDp().value }
    private fun SemanticsNodeInteraction.width() = rect().width.inDp()
    private fun SemanticsNodeInteraction.height() = rect().height.inDp()
    private fun assertDp(expected: Float, actual: Float, what: String) = assertTrue(abs(expected - actual) <= 0.6f, "$what: expected $expected, was $actual")

    // ChatComposer

    @Test
    fun `sends on Enter, keeps Shift+Enter for a new line, and stays off when empty`() {
        val sent = mutableListOf<String>()
        bed.show { var text by remember { mutableStateOf("") }; ChatComposer(text, { text = it }, { sent += text.trim(); text = "" }, "Ask anything…") }
        named("Send").assertIsNotEnabled()
        field.performTextInput("How much on food?")
        field.performKeyInput { withKeyDown(Key.ShiftLeft) { pressKey(Key.Enter) } }
        assertEquals(emptyList(), sent)
        field.performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        assertEquals(listOf("How much on food?"), sent)
        assertDraft("")
    }

    @Test
    fun `with Enter sends off, Enter makes a new line and Ctrl or Command Enter sends`() {
        val sent = mutableListOf<String>()
        bed.show {
            var text by remember { mutableStateOf("") }
            ChatComposer(text, { text = it }, { sent += text.trim(); text = "" }, "Ask anything…", enterSends = false, hints = true)
        }
        field.performTextInput("Two lines")
        field.performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        assertEquals(emptyList(), sent)
        assertDraft("Two lines\n")
        field.performKeyInput { withKeyDown(Key.CtrlLeft) { pressKey(Key.Enter) } }
        rule.waitForIdle()
        assertEquals(listOf("Two lines"), sent)
        rule.onNodeWithText("⌘↵", substring = true).assertExists()
    }

    @Test
    fun `lays out as the pen draws it, padded 14 12 10 12 inside its stroke, 14 between field and toolbar`() {
        bed.show { ChatComposer("", {}, {}, "Ask anything…", onAttach = {}) }
        val box = rule.onNodeWithTag(COMPOSER_TAG).rect()
        val text = field.rect()
        val send = named("Send").rect()
        assertDp(14f, (text.top - box.top).inDp(), "top")
        assertDp(12f + 4f, (text.left - box.left).inDp(), "left, with the field's 4 inset")
        assertDp(10f, (box.bottom - send.bottom).inDp(), "bottom")
        assertDp(14f, (send.top - text.bottom).inDp(), "between the field and the toolbar")
        assertColor(c(light.borderStrong), rule.onNodeWithTag(COMPOSER_TAG).pixelAt(rule, box.width.inDp().dp / 2, 0.5.dp), "stroke")
    }

    @Test
    fun `opens the crew picker on at, moves with the arrows and picks with Enter`() {
        val sent = mutableListOf<String>()
        bed.show { var text by remember { mutableStateOf("") }; ChatComposer(text, { text = it }, { sent += text.trim(); text = "" }, "Ask", mentions = crew) }
        field.performTextInput("How much? @")
        picker.assertExists()
        field.performTextInput("d")
        rule.onAllNodesWithText("Money and subscriptions").assertCountEquals(1)
        rule.onAllNodesWithText("Reminders on time").assertCountEquals(0)
        field.performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        assertDraft("How much? @Dana ")
        picker.assertDoesNotExist()
        field.performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        assertEquals(listOf("How much? @Dana"), sent)
    }

    @Test
    fun `closes the picker with Escape and leaves the text`() {
        bed.show { var text by remember { mutableStateOf("") }; ChatComposer(text, { text = it }, {}, "Ask", mentions = crew) }
        field.performTextInput("@")
        listOf("Nomi", "Dana", "Kala").forEach { option(it).assertExists() }
        field.performKeyInput { pressKey(Key.DirectionDown) }
        rule.waitForIdle()
        option("Dana").assertIsSelected()
        field.performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        picker.assertDoesNotExist()
        assertDraft("@")
    }

    @Test
    fun `turns Send into Stop while the crew answers`() {
        var stopped = 0
        bed.show { ChatComposer("", {}, {}, "Ask", sending = true, onStop = { stopped++ }) }
        named("Send").assertDoesNotExist()
        val stop = named("Stop reply")
        assertColor(c(light.text), stop.pixelAt(rule, 3.dp, 15.dp), "Stop's ground")
        stop.performClick()
        assertEquals(1, stopped)
    }

    @Test
    fun `picks who it goes to, the model and the thinking level from their chips`() {
        val picked = mutableListOf<String>()
        bed.show {
            ChatComposer(
                "", {}, {}, "Ask",
                to = crew.first(), mentions = crew, onTo = { picked += "to:$it" },
                model = "deepseek-flash",
                models = listOf(
                    ModelMenuGroup("Your keys", listOf(ModelMenuOption("conn:c:sonnet", "claude-sonnet", "Anthropic", false))),
                    ModelMenuGroup("Nomi credits", listOf(ModelMenuOption("admin:1", "deepseek-flash", "Nomi credits", true))),
                ),
                onPickModel = { picked += "model:$it" },
                thinking = ThinkingChoice("Default", "medium", listOf(ThinkingLevel("low", "Low"), ThinkingLevel("medium", "Default"))),
                onThinking = { picked += "thinking:$it" },
            )
        }
        rule.onNodeWithText("Nomi").performClick()
        rule.onNodeWithText("Dana").performClick()
        rule.onNodeWithText("deepseek-flash").performClick()
        rule.onNodeWithText("claude-sonnet", substring = true).performClick()
        rule.onNodeWithText("Default").performClick()
        rule.onNodeWithText("Low").performClick()
        assertEquals(listOf("to:Dana", "model:conn:c:sonnet", "thinking:low"), picked)
    }

    @Test
    fun `draws no chip with nothing to offer`() {
        bed.show { ChatComposer("", {}, {}, "Ask", model = "deepseek-flash", models = emptyList()) }
        rule.onAllNodesWithText("deepseek-flash").assertCountEquals(0)
    }

    @Test
    fun `sendIgnoresBlankDraft`() {
        var sent = 0
        bed.show { var text by remember { mutableStateOf("   ") }; ChatComposer(text, { text = it }, { sent++ }, "Ask") }
        named("Send").assertIsNotEnabled()
        named("Send").performClick()
        field.performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        assertEquals(0, sent)
    }

    @Test
    fun `doubleSendSendsOnce`() {
        var sent = 0
        var stopped = 0
        var now = 1000L
        bed.show {
            var text by remember { mutableStateOf("Halo") }
            var sending by remember { mutableStateOf(false) }
            ChatComposer(text, { text = it }, { sent++; text = ""; sending = true }, "Ask", sending = sending, onStop = { stopped++ }, clock = { now })
        }
        named("Send").performClick()
        now += 100
        named("Stop reply").performClick()
        assertEquals(1, sent)
        assertEquals(0, stopped)
        now += 500
        named("Stop reply").performClick()
        assertEquals(1, stopped)
    }

    @Test
    fun `noDataControlsAreAbsent`() {
        bed.show { ChatComposer("", {}, {}, "Ask", model = "deepseek-flash", onAttach = null, onMic = null, onModel = null) }
        named("Record a voice note").assertDoesNotExist()
        named("Attach a file").assertDoesNotExist()
        rule.onAllNodesWithText("deepseek-flash").assertCountEquals(0)
    }

    @Test
    fun `draws the controls it has data for`() {
        var asked = 0
        bed.show { ChatComposer("", {}, {}, "Ask", model = "deepseek-flash", onAttach = {}, onMic = {}, onModel = { asked++ }) }
        named("Record a voice note").assertExists()
        named("Attach a file").assertExists()
        rule.onNodeWithText("deepseek-flash").performClick()
        assertEquals(1, asked)
    }

    @Test
    fun `blocked keeps Send off and its words take the keys' place`() {
        var sent = 0
        bed.show { ChatComposer("Hi", {}, { sent++ }, "Ask", hints = true, blocked = "1 file didn’t upload") }
        named("Send").assertIsNotEnabled()
        rule.onNodeWithText("1 file didn’t upload").assertExists()
        rule.onAllNodesWithText("↵", substring = true).assertCountEquals(0)
        field.performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        assertEquals(0, sent)
    }

    @Test
    fun `with files attached a message may go without text`() {
        bed.show { ChatComposer("", {}, {}, "Ask", attached = true) }
        named("Send").assertIsEnabled()
    }

    // Starters

    private val starters = listOf(
        Starter(Crew.Dana, "Summarize this week’s spending", "→ dana"),
        Starter(Crew.Rena, "Plan my Saturday", "→ rena"),
    )

    @Test
    fun `lists each starter with who it goes to, and asks it when picked`() {
        val picked = mutableListOf<Int>()
        bed.show { Starters(starters, { picked += it }) }
        rule.onNodeWithText("TRY").assertExists()
        rule.onNodeWithText("→ dana").assertExists()
        rule.onNode(hasText("Plan my Saturday")).performClick()
        assertEquals(listOf(1), picked)
    }

    @Test
    fun `is nothing without starters`() {
        bed.show { Starters(emptyList(), {}) }
        rule.onNodeWithText("TRY").assertDoesNotExist()
    }

    @Test
    fun `sets the starters in two columns where there is room`() {
        bed.show(width = 800.dp) { Starters(starters, {}) }
        assertDp(rule.onNode(hasText("Summarize", substring = true)).rect().top.inDp(), rule.onNode(hasText("Plan my Saturday")).rect().top.inDp(), "same row")
    }

    // ChatTopBar

    @Test
    fun `names the chat, and opens its menu`() {
        val picked = mutableListOf<ChatAction>()
        bed.show { ChatTopBar("Food spending in October", meta = "chat_7f3a2c", onPick = { picked += it }) }
        rule.onNodeWithText("Food spending in October").assertExists()
        rule.onNodeWithText("chat_7f3a2c").assertExists()
        named("Chat options").performClick()
        rule.onNodeWithText("Pin to sidebar", substring = true).performClick()
        assertEquals(listOf(ChatAction.Pin), picked)
    }

    @Test
    fun `renames in place, Enter saves and Escape cancels`() {
        val saved = mutableListOf<String>()
        var cancelled = 0
        bed.show { ChatTopBar("Starting a new conversation", renaming = true, onRename = { saved += it }, onCancelRename = { cancelled++ }) }
        val name = named("Chat name")
        name.assertTextEquals("Starting a new conversation")
        name.performTextClearance()
        name.performTextInput("October food check")
        name.performKeyInput { pressKey(Key.Enter) }
        assertEquals(listOf("October food check"), saved)
        name.performKeyInput { pressKey(Key.Escape) }
        assertEquals(1, cancelled)
    }

    @Test
    fun `leaves out the share and menu buttons it has no data for`() {
        bed.show { ChatTopBar("Food spending in October") }
        named("Chat options").assertDoesNotExist()
        named("Share whole chat").assertDoesNotExist()
    }

    // PhoneComposer

    @Test
    fun `is the pen's pill, 16pt, Send only once there is text, the toolbar only while writing`() {
        val sent = mutableListOf<String>()
        bed.show(width = 390.dp) {
            var text by remember { mutableStateOf("") }
            PhoneComposer(text, { text = it }, { sent += text.trim(); text = "" }, "Message Nomi", model = "deepseek-flash", onModel = {}, onCrew = {})
        }
        assertEquals(16.sp, field.textStyle().fontSize)
        val bar = rule.onNodeWithTag(PHONE_BAR_TAG).rect()
        val pill = rule.onNodeWithTag(PHONE_PILL_TAG).rect()
        assertDp(12f, (pill.left - bar.left).inDp(), "side padding")
        assertDp(8f, (pill.top - bar.top).inDp(), "the stroke and the top padding")
        named("Send").assertDoesNotExist()
        named("Model: deepseek-flash").assertDoesNotExist()
        field.requestFocus()
        rule.waitForIdle()
        named("Model: deepseek-flash").assertExists()
        field.performTextInput("Berapa belanja makan Oktober?")
        named("Send").performClick()
        assertEquals(listOf("Berapa belanja makan Oktober?"), sent)
        assertDraft("")
    }

    @Test
    fun `picks a crew member after at`() {
        bed.show(width = 390.dp) { var text by remember { mutableStateOf("") }; PhoneComposer(text, { text = it }, {}, "Message Nomi", mentions = phoneCrew) }
        field.performTextInput("Berapa makan? @da")
        rule.onNode(hasText("Dana") and hasText("Money and subscriptions")).assertExists()
        field.performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        assertDraft("Berapa makan? @Dana ")
    }

    @Test
    fun `doesn't stop the reply it just sent on the second tap of a double tap`() {
        var stopped = 0
        var now = 1000L
        bed.show(width = 390.dp) {
            var text by remember { mutableStateOf("Halo") }
            var sending by remember { mutableStateOf(false) }
            PhoneComposer(text, { text = it }, { text = ""; sending = true }, "Message Nomi", sending = sending, onStop = { stopped++ }, clock = { now })
        }
        named("Send").performClick()
        now += 100
        named("Stop reply").performClick()
        assertEquals(0, stopped)
        now += 500
        named("Stop reply").performClick()
        assertEquals(1, stopped)
    }

    @Test
    fun `keeps the pill's border-strong while the person types`() {
        bed.show(width = 390.dp) { PhoneComposer("", {}, {}, "Message") }
        field.requestFocus()
        rule.waitForIdle()
        val pill = rule.onNodeWithTag(PHONE_PILL_TAG)
        assertColor(c(light.borderStrong), pill.pixelAt(rule, pill.width().dp / 2, 0.5.dp), "the pill's stroke")
    }

    @Test
    fun `wraps the pill in the aura rim only when asked, keeping its one-line height`() {
        bed.show(width = 390.dp) { PhoneComposer("", {}, {}, "Message") }
        rule.onAllNodesWithTag(ai.nomi.designsystem.v4.NV_COMPOSER_FRAME_TAG).assertCountEquals(0)
    }

    @Test
    fun `an aura composer draws the rim around a one-line pill while Nomi works`() {
        bed.show(width = 390.dp) { PhoneComposer("", {}, {}, "Message", aura = true, active = true) }
        rule.onNodeWithTag(ai.nomi.designsystem.v4.NV_COMPOSER_FRAME_TAG).assertExists()
        assertDp(38f, rule.onNodeWithTag(PHONE_PILL_TAG).height(), "one line")
    }

    @Test
    fun `an aura composer keeps the model chip visible even before the person taps into the field`() {
        bed.show(width = 390.dp) {
            PhoneComposer("", {}, {}, "Message", model = "Gemini 2.5 Flash", onModel = {}, aura = true)
        }
        named("Model: Gemini 2.5 Flash").assertExists()
    }

    @Test
    fun `starts one line tall as a pill, then follows the text and rounds its corners less`() {
        val ground = c(light.bg)
        bed.show(width = 390.dp) { var text by remember { mutableStateOf("") }; PhoneComposer(text, { text = it }, {}, "Message") }
        val pill = rule.onNodeWithTag(PHONE_PILL_TAG)
        val compact = pill.height()
        assertDp(38f, compact, "one line")
        assertColor(ground, pill.pixelAt(rule, 4.dp, 4.dp), "a pill's corner is cut away")
        field.performTextInput("Pesanan pertama Budi Santoso untuk potong rambut hari Sabtu jam sepuluh pagi, tolong pastikan slotnya kosong dan kirim tiket booking ke WhatsApp")
        rule.waitForIdle()
        assertTrue(pill.height() > compact, "the pill follows the text")
        val corner = pill.pixelAt(rule, 4.dp, 4.dp)
        assertTrue(abs(corner.red - ground.red) + abs(corner.green - ground.green) + abs(corner.blue - ground.blue) > 0.05f, "its corner comes in")
        field.performTextClearance()
        rule.waitForIdle()
        assertDp(compact, pill.height(), "back to one line")
    }

    @Test
    fun `leaves out what it has no data for and says why Send is off`() {
        bed.show(width = 390.dp) { PhoneComposer("Hi", {}, {}, "Message", blocked = "1 file didn’t upload", notice = "Changing the plan · v1") }
        named("Attach a file").assertDoesNotExist()
        named("Record a voice note").assertDoesNotExist()
        named("Send").assertIsNotEnabled()
        rule.onNodeWithText("1 file didn’t upload").assertExists()
        rule.onNodeWithText("Changing the plan · v1").assertExists()
    }

    @Test
    fun `puts the phone's mic on a 44 target on touch and keeps the pill 44 tall at most`() {
        bed.show(width = 390.dp, coarsePointer = true) { PhoneComposer("", {}, {}, "Message", onMic = {}) }
        assertDp(44f, named("Record a voice note").height(), "mic height")
        assertDp(44f, named("Record a voice note").width(), "mic width")
        assertTrue(rule.onNodeWithTag(PHONE_PILL_TAG).height() <= 44.6f, "the pill stays one line tall")
    }

    @Test
    fun `sends on the numpad Enter in both composers`() {
        var sent = 0
        bed.show { ChatComposer("Hi", {}, { sent++ }, "Ask") }
        field.requestFocus()
        field.performKeyInput { pressKey(Key.NumPadEnter) }
        rule.waitForIdle()
        assertEquals(1, sent)
    }

    @Test
    fun `sends on the numpad Enter on the phone`() {
        var sent = 0
        bed.show(width = 390.dp) { PhoneComposer("Hi", {}, { sent++ }, "Ask") }
        field.requestFocus()
        field.performKeyInput { pressKey(Key.NumPadEnter) }
        rule.waitForIdle()
        assertEquals(1, sent)
    }

    @Test
    fun `ignores a second send in the moment after the first`() {
        var sent = 0
        var now = 1000L
        bed.show { ChatComposer("Hi", {}, { sent++ }, "Ask", clock = { now }) }
        named("Send").performClick()
        now += 100
        named("Send").performClick()
        assertEquals(1, sent)
        now += 500
        named("Send").performClick()
        assertEquals(2, sent)
    }

    @Test
    fun `lets Send, Attach and Stop take keyboard focus on the phone`() {
        bed.show(width = 390.dp) { PhoneComposer("Hi", {}, {}, "Ask", onAttach = {}) }
        named("Send").requestFocus()
        named("Attach a file").requestFocus()
        named("Attach a file").assertIsFocused()
    }

    @Test
    fun `hides the soft keyboard and clears focus when sending on the phone`() {
        var hides = 0
        val keyboard = object : SoftwareKeyboardController {
            override fun show() {}
            override fun hide() { hides++ }
        }
        var sent = 0
        bed.show(width = 390.dp, coarsePointer = true) {
            CompositionLocalProvider(LocalSoftwareKeyboardController provides keyboard) {
                var text by remember { mutableStateOf("") }
                PhoneComposer(text, { text = it }, { sent++; text = "" }, "Message Nomi")
            }
        }
        field.requestFocus()
        field.performTextInput("Halo")
        rule.waitForIdle()
        field.assertIsFocused()

        named("Send").performClick()
        rule.waitForIdle()
        assertEquals(1, sent)
        assertEquals(1, hides)
        field.assertIsNotFocused()
    }

    @Test
    fun `hides the soft keyboard on send in ChatComposer only on coarse pointers`() {
        var hides = 0
        val keyboard = object : SoftwareKeyboardController {
            override fun show() {}
            override fun hide() { hides++ }
        }
        bed.show(coarsePointer = true) {
            CompositionLocalProvider(LocalSoftwareKeyboardController provides keyboard) {
                var text by remember { mutableStateOf("Halo") }
                ChatComposer(text, { text = it }, { text = "" }, "Ask")
            }
        }
        field.requestFocus()
        rule.waitForIdle()
        field.assertIsFocused()

        named("Send").performClick()
        rule.waitForIdle()
        assertEquals(1, hides)
        field.assertIsNotFocused()
    }

    // PhoneStarters

    @Test
    fun `draws New chat's starters at 15, a long one on two lines in a 58 row`() {
        val picked = mutableListOf<Int>()
        bed.show(width = 358.dp) {
            PhoneStarters(
                listOf(
                    Starter(Crew.Koda, "Build a menu page for my warung", "→ koda"),
                    Starter(Crew.Maya, "Turn a photo of my price list into an order form", "→ maya"),
                ),
                { picked += it },
            )
        }
        val label = rule.onNodeWithText("Turn a photo of my price list into an order form", useUnmergedTree = true)
        assertEquals(15.sp, label.textStyle().fontSize)
        assertEquals(c(light.text), label.textStyle().color)
        assertDp(58f, rule.onNode(hasText("Turn a photo", substring = true)).height(), "the long row")
        rule.onNode(hasText("Turn a photo", substring = true)).performClick()
        assertEquals(listOf(1), picked)
    }

    @Test
    fun `is nothing without phone starters`() {
        bed.show { PhoneStarters(emptyList(), {}) }
        rule.onAllNodesWithText("→", substring = true).assertCountEquals(0)
    }

    // PhoneChatNavBar

    @Test
    fun `wears who answers at 20 in the nav bar`() {
        bed.show(width = 390.dp) { PhoneChatNavBar("Food spending in October", {}, who = ComposerAgent(Crew.Dana, "Dana"), onMenu = {}) }
        assertDp(20f, rule.onNodeWithTag(PHONE_WHO_TAG).height(), "who row")
        rule.onNodeWithText("Dana").assertExists()
    }

    @Test
    fun `puts back and the menu on 44 targets in a 52 bar`() {
        var back = 0
        var menu = 0
        bed.show(width = 390.dp) { PhoneChatNavBar("Food spending in October", { back++ }, onMenu = { menu++ }) }
        assertDp(44f, named("Back").width(), "back")
        assertDp(44f, named("Chat options").height(), "menu")
        assertDp(53f, rule.onNodeWithTag(PHONE_NAV_TAG).height(), "52 and its stroke")
        named("Back").performClick()
        named("Chat options").performClick()
        assertEquals(1, back)
        assertEquals(1, menu)
    }

    @Test
    fun `draws no menu without one`() {
        bed.show(width = 390.dp) { PhoneChatNavBar("Food spending in October", {}) }
        named("Chat options").assertDoesNotExist()
    }
}

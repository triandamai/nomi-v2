package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.textStyle
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private val PhoneWidth = 390.dp
private const val SETTLE_PLUS = 10_000L

/** Mirrors frontend-new `ds/thread/phoneHome.svelte.test.ts` (PhoneAskCard, PhoneAskCard roomy, PhoneHomeHero). */
class PhoneHomeTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun named(label: String) = rule.onNodeWithContentDescription(label)
    private val field get() = rule.onNode(hasSetTextAction())
    private fun SemanticsNodeInteraction.rect() = fetchSemanticsNode().boundsInRoot
    private fun Float.inDp(): Float = with(rule.density) { toDp().value }

    // PhoneAskCard

    @Test
    fun `sends what is typed, filled only once there is something, and opens who it goes to and the model`() {
        val sent = mutableListOf<String>()
        var to = 0
        var model = 0
        bed.show(PhoneWidth) {
            var text by remember { mutableStateOf("") }
            PhoneAskCard(
                text, { text = it }, "Ask Nomi", { sent += it },
                to = PhoneAskTarget(Crew.Nomi, "Nomi"), onTo = { to++ }, model = "deepseek-flash", onModel = { model++ },
            )
        }
        named("Send").assertIsNotEnabled()
        field.performTextInput("Plan my weekend")
        named("Send").assertIsEnabled()
        rule.waitForIdle()
        named("Send").performClick()
        assertEquals(listOf("Plan my weekend"), sent)
        named("Send to Nomi, change").performClick()
        assertEquals(1, to)
        rule.onNodeWithText("deepseek-flash").performClick()
        assertEquals(1, model)
    }

    @Test
    fun `the send button is the accent once there is something to send, and the surface before`() {
        var surface = Color.Unspecified
        var accent = Color.Unspecified
        bed.show(PhoneWidth) {
            surface = Ds.surface2
            accent = Ds.accent
            var text by remember { mutableStateOf("") }
            PhoneAskCard(text, { text = it }, "Ask Nomi", {})
        }
        val before = named("Send").pixelAt(rule, 22.dp, 22.dp)
        assertColor(surface, before, "Send before typing")
        field.performTextInput("Hi")
        rule.waitForIdle()
        assertColor(accent, named("Send").pixelAt(rule, 22.dp, 22.dp), "Send with text")
    }

    @Test
    fun `a double tap on Send sends once`() {
        var now = 0L
        val sent = mutableListOf<String>()
        bed.show(PhoneWidth) { PhoneAskCard("Plan my weekend", {}, "Ask Nomi", { sent += it }, clock = { now }) }
        now += SETTLE_PLUS
        named("Send").performClick()
        named("Send").performClick()
        assertEquals(listOf("Plan my weekend"), sent)
    }

    @Test
    fun `controls without data are not drawn`() {
        bed.show(PhoneWidth) { PhoneAskCard("", {}, "Ask Nomi", {}, to = PhoneAskTarget(Crew.Nomi, "Nomi")) }
        named("Send to Nomi, change").assertDoesNotExist()
        named("Attach a file").assertDoesNotExist()
    }

    // PhoneAskCard, roomy

    @Test
    fun `roomy has room to write and a plus at the start of its row that attaches a file`() {
        var attach = 0
        bed.show(PhoneWidth) {
            PhoneAskCard("", {}, "Ask Nomi", {}, to = PhoneAskTarget(Crew.Nomi, "Nomi"), onTo = {}, model = "Gemini 3.6 Flash", onModel = {}, roomy = true, onAttach = { attach++ })
        }
        field.assertHeightIsAtLeast(64.dp)
        val plus = named("Attach a file")
        assertEquals(36f, plus.rect().width.inDp(), 0.6f)
        assertTrue(plus.rect().left < named("Send to Nomi, change").rect().left, "the plus comes first")
        plus.performClick()
        assertEquals(1, attach)
    }

    @Test
    fun `sends with files and no text, and holds Send while a file is blocked`() {
        val sent = mutableListOf<String>()
        var blocked by mutableStateOf(false)
        bed.show(PhoneWidth) { PhoneAskCard("", {}, "Ask Nomi", { sent += it }, onAttach = {}, attached = true, blocked = blocked) }
        named("Send").performClick()
        assertEquals(listOf(""), sent)
        rule.runOnIdle { blocked = true }
        named("Send").assertIsNotEnabled()
    }

    // PhoneHomeHero

    @Test
    fun `hero is Nomi at 96 over the greeting and the line under it, centred, over a grid that fades out`() {
        var border = Color.Unspecified
        var bg = Color.Unspecified
        bed.show(PhoneWidth) {
            border = Ds.border
            bg = Ds.bg
            PhoneHomeHero("Morning, Budi.", "What should we get done?")
        }
        assertEquals(96f, onTag("home-mark").rect().width.inDp(), 0.6f)
        val title = rule.onNodeWithText("Morning, Budi.")
        assertEquals(TextAlign.Center, title.textStyle().textAlign)
        assertEquals(TextAlign.Center, rule.onNodeWithText("What should we get done?").textStyle().textAlign)
        assertTrue(title.fetchSemanticsNode().config.contains(SemanticsProperties.Heading), "the greeting is a heading")
        // A grid line runs down the middle of a tile (x = 178 of 390) and across every 34: strong near the top, gone at the foot.
        val grid = onTag("home-grid")
        val height = grid.rect().height.inDp()
        assertColor(border, grid.pixelAt(rule, 178.dp, 10.dp), "line near the top")
        assertColor(bg, grid.pixelAt(rule, 178.dp, (height - 2).dp), "line faded out at the foot")
    }

    private fun onTag(tag: String) = rule.onNodeWithTag(tag)
}

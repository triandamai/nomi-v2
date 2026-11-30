package ai.nomi.designsystem.ds.projects

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.pixelAtMiddle
import ai.nomi.designsystem.ds.pixelLeftOf
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.generated.NomiPenColors
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.input.key.Key
import androidx.compose.foundation.layout.Box
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/**
 * The phone project detail, its ask bar, tile and note (frontend-new `projects/cards.svelte.test.ts` "PhoneProjectDetail", `phoneFidelity.svelte.test.ts`
 * "Project detail" and `phoneBuild.svelte.test.ts` "PhoneAskBar" and "PhoneTile and PhoneNote"). Rulings: a computed style is the style the text was
 * laid out with or a measured size; corner radii and the web's outline strokes are drawn, not measurable here.
 */
@OptIn(ExperimentalTestApi::class)
class PhoneProjectDetailTest {
    @get:org.junit.Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun SemanticsNodeInteraction.rect() = fetchSemanticsNode().boundsInRoot
    private fun Float.inDp(): Float = with(rule.density) { toDp().value }
    private fun SemanticsNodeInteraction.width() = rect().width.inDp()
    private fun SemanticsNodeInteraction.height() = rect().height.inDp()
    private fun close(expected: Float, actual: Float) = assertTrue(abs(expected - actual) <= 1f, "expected $expected, was $actual")

    private val parts = ProjectParts("41 files · Svelte", "invoice-sinar-jaya.trian.space", "Postgres · 3 tables", "6 · last built in 41s", "Trian (owner), you")

    @Test
    fun `is the pen's screen - back, the 56 hero, what broke with its action, the 46 buttons and the 52 rows`() {
        var back = 0
        var fix = 0
        bed.show(width = 390.dp) {
            PhoneProjectDetail(
                name = "invoice-sinar-jaya", tone = Crew.Kala, status = "deploy #6 failed · #5 still live", dot = PhoneProjectDot.Failed,
                parts = parts, chats = listOf(PhoneProjectChat("Build an invoice tracker", "5d") {}),
                backLabel = "Projects", onBack = { back++ }, onOpenWorkspace = {},
                alert = PhoneProjectAlert("Deploy failed", "build error in src/lib/pdf.ts", PhoneProjectAlertAction("Ask Koda to fix", { fix++ })),
                url = "invoice-sinar-jaya.trian.space", onVisit = {}, onExport = {},
            )
        }
        assertEquals(20f, rule.onNodeWithText("invoice-sinar-jaya", useUnmergedTree = true).textStyle().fontSize.value)
        close(56f, rule.onNodeWithTag(PHONE_PROJECT_TILE_TAG).width())
        rule.onNode(hasText("Ask Koda to fix") and hasClickAction()).performClick()
        assertEquals(1, fix)
        close(46f, rule.onNode(hasText("Open workspace") and hasClickAction()).height())
        rule.onNodeWithText("WHAT’S IN THIS PROJECT").assertExists()
        rule.onNodeWithText("CHATS IN THIS PROJECT").assertExists()
        rule.onAllNodesWithTag(PHONE_PROJECT_PART_TAG).assertCountEquals(5)
        close(52f, rule.onAllNodesWithTag(PHONE_PROJECT_PART_TAG)[0].height())
        rule.onNode(hasText("Projects") and hasClickAction()).performClick()
        assertEquals(1, back)
    }

    @Test
    fun `marks Koda at work with the warning dot`() {
        bed.show(width = 390.dp) {
            PhoneProjectDetail(
                name = "salah-tracker", tone = Crew.Kala, status = "Koda is changing it · #15 stays live", dot = PhoneProjectDot.Working,
                parts = ProjectParts("1", "a", "b", "c"), chats = emptyList(), backLabel = "Projects", onBack = {}, onOpenWorkspace = {},
            )
        }
        assertColor(Color(NomiPenColors.light.warning), rule.onNodeWithTag(PHONE_PROJECT_DOT_TAG).pixelAtMiddle(rule, 3.dp), "the working dot")
    }

    @Test
    fun `draws only what there is to do - no Visit without an address, no Export, no members, no chats, no more`() {
        bed.show(width = 390.dp) {
            PhoneProjectDetail(
                name = "salah-tracker", tone = Crew.Kala, status = "draft", dot = PhoneProjectDot.Idle,
                parts = ProjectParts("1", "a", "b", "c"), chats = emptyList(), backLabel = "Projects", onBack = {}, onOpenWorkspace = {},
            )
        }
        rule.onAllNodes(hasText("Visit")).assertCountEquals(0)
        rule.onAllNodes(hasText("Export")).assertCountEquals(0)
        rule.onAllNodes(hasText("Members")).assertCountEquals(0)
        rule.onAllNodes(hasText("Chats in this project", ignoreCase = true)).assertCountEquals(0)
        rule.onAllNodesWithContentDescription("salah-tracker actions").assertCountEquals(0)
        rule.onAllNodesWithTag(PHONE_PROJECT_PART_TAG).assertCountEquals(4)
    }

    @Test
    fun `visits the address, exports the code and opens a chat`() {
        val calls = mutableListOf<String>()
        bed.show(width = 390.dp, coarsePointer = true) {
            PhoneProjectDetail(
                name = "invoice-sinar-jaya", tone = Crew.Kala, status = "live", dot = PhoneProjectDot.Live, parts = parts,
                chats = listOf(PhoneProjectChat("Build an invoice tracker", "5d") { calls += "chat" }),
                backLabel = "Projects", onBack = {}, onOpenWorkspace = { calls += "open" },
                url = "invoice-sinar-jaya.trian.space", onVisit = { calls += "visit $it" }, onExport = { calls += "export" }, onMore = { calls += "more" },
            )
        }
        rule.onNode(hasText("Visit") and hasClickAction()).performClick()
        rule.onNode(hasText("Export") and hasClickAction()).performClick()
        rule.onNode(hasText("Build an invoice tracker") and hasClickAction()).performClick()
        rule.onNode(hasText("Open workspace") and hasClickAction()).performClick()
        rule.onNodeWithContentDescription("invoice-sinar-jaya actions").performClick()
        assertEquals(listOf("visit invoice-sinar-jaya.trian.space", "export", "chat", "open", "more"), calls)
        // The 32 Export pill keeps its drawn size and reaches 44 on a finger (the node's bounds hold what is drawn).
        close(32f, rule.onNode(hasText("Export") and hasClickAction()).height())
        close(44f, rule.onNodeWithContentDescription("invoice-sinar-jaya actions").height())
    }

    @Test
    fun `asks Koda from the pen's ask bar - 66 under a top stroke, the 52 bar, the mascot, send once typed`() {
        val sent = mutableListOf<String>()
        bed.show(width = 390.dp) { PhoneAskBar(placeholder = "Ask Koda to change something", onSend = { sent += it }) }
        val field = rule.onNodeWithContentDescription("Ask Koda to change something")
        rule.onAllNodesWithContentDescription("Send").assertCountEquals(0)
        field.performTextInput("Add a Maghrib reminder")
        close(40f, rule.onNodeWithContentDescription("Send").width())
        field.performKeyInput { pressKey(Key.Enter) }
        assertEquals(listOf("Add a Maghrib reminder"), sent)
        rule.onAllNodesWithContentDescription("Send").assertCountEquals(0)
    }

    @Test
    fun `the typing bar is 66 high and sends with its button`() {
        val sent = mutableListOf<String>()
        var text by mutableStateOf("")
        bed.show(width = 390.dp) {
            Box(Modifier.testTag("root")) {
                PhoneAskBar(placeholder = "Ask Koda to change something", value = text, onValueChange = { text = it }, onSend = { sent += it })
            }
        }
        close(66f, rule.onNodeWithTag("root").height())
        rule.onNodeWithContentDescription("Ask Koda to change something").performTextInput("Add a Maghrib reminder")
        rule.onNodeWithContentDescription("Send").performClick()
        assertEquals(listOf("Add a Maghrib reminder"), sent)
        assertEquals("", text)
    }

    @Test
    fun `floats at 52 with Koda and the pen's Ask Koda for a change, one tap to the chat`() {
        var asks = 0
        bed.show(width = 390.dp) { PhoneAskBar(onAsk = { asks++ }) }
        val bar = rule.onNode(hasText("Ask Koda for a change…") and hasClickAction())
        close(52f, bar.height())
        bar.performClick()
        assertEquals(1, asks)
    }

    @Test
    fun `shows a number at 22 with what it counts, and says Not measured rather than 0`() {
        bed.show(width = 390.dp) {
            PhoneTile("Requests", "128", "Not measured", note = "today")
        }
        assertEquals(22f, rule.onNodeWithText("128", useUnmergedTree = true).textStyle().fontSize.value)
        rule.onNodeWithText("today").assertIsDisplayed()
        rule.onNodeWithText("REQUESTS").assertIsDisplayed()
    }

    @Test
    fun `a tile that wasn't measured says so, never 0`() {
        bed.show(width = 390.dp) { PhoneTile("Errors", null, "Not measured") }
        rule.onNodeWithText("Not measured").assertIsDisplayed()
        rule.onAllNodesWithText("0").assertCountEquals(0)
    }

    @Test
    fun `a boxed note sits on surface-2`() {
        bed.show(width = 390.dp) { PhoneNote("Read-only here. Ask Koda to change columns.", boxed = true) }
        rule.onNodeWithText("Read-only here. Ask Koda to change columns.").assertIsDisplayed()
        assertColor(Color(NomiPenColors.light.surface2), rule.onNodeWithText("Read-only here. Ask Koda to change columns.").pixelLeftOf(rule, 4.dp), "the boxed note's ground")
    }
}

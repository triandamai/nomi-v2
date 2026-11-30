package ai.nomi.designsystem.ds

import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.chat.c
import ai.nomi.designsystem.ds.chat.hasGlyph
import ai.nomi.designsystem.ds.chat.light
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private const val MESSAGE_FONT = 15
private const val MESSAGE_LINE = 24
private const val BUBBLE_PADDING = 14
private const val HARNESS_PADDING = 8
private const val HARNESS_WIDTH = 480

/**
 * Agent activity is legible, never theatrical: real tool, real target, real time (frontend-new
 * `conversation/conversation.svelte.test.ts`). Rulings: a web link that opens a tab is a callback here; the bubble's
 * `border-radius: 10px` is read as which corner pixels it cuts; `text-overflow: ellipsis` is the laid-out text being
 * one ellipsised line.
 */
@OptIn(ExperimentalTestApi::class)
class ConversationTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String) = rule.onNodeWithText(value, useUnmergedTree = true)
    private val ground = c(light.bg)

    private fun SemanticsNodeInteraction.layout(): TextLayoutResult {
        val results = mutableListOf<TextLayoutResult>()
        fetchSemanticsNode().config[SemanticsActions.GetTextLayoutResult].action?.invoke(results)
        return results.single()
    }

    @Test
    fun `sits on the right in a surface-2 bubble`() {
        bed.show { MessageUser("hey") }
        val bubble = text("hey")
        assertEquals(MESSAGE_FONT.sp, bubble.textStyle().fontSize)
        assertColor(c(light.surface2), bubble.pixelLeftOf(rule, 6.dp), "bubble fill")
        // The 10dp corner: the pixel two in from the corner is cut away, three and a half in is filled.
        assertColor(ground, bubble.pixelAt(rule, (-BUBBLE_PADDING + 2).dp, (-8 + 2).dp), "cut corner")
        assertColor(c(light.surface2), bubble.pixelAt(rule, (-BUBBLE_PADDING + 3.5f).dp, (-8 + 3.5f).dp), "filled corner")
        val right = with(rule.density) { bubble.fetchSemanticsNode().boundsInRoot.right.toDp() } + BUBBLE_PADDING.dp
        assertEquals((HARNESS_PADDING + HARNESS_WIDTH).toFloat(), right.value, 0.5f)
    }

    @Test
    fun `still offers delete on a sent message with nothing else to show`() {
        var deleted = 0
        bed.show { MessageUser("Kirim", onDelete = { deleted++ }) }
        rule.onNodeWithContentDescription("Delete message").performClick()
        assertEquals(1, deleted)
    }

    @Test
    fun `says who answered and when, then the answer in 15px text-2`() {
        bed.show { MessageAgent(Crew.Nomi, "Nomi", meta = "14:02 · deepseek-flash", text = "Hello there.") }
        text("14:02 · deepseek-flash").assertExists()
        val body = text("Hello there.").textStyle()
        assertEquals(MESSAGE_FONT.sp, body.fontSize)
        assertEquals(c(light.text2), body.color)
        assertEquals(MESSAGE_LINE.sp, body.lineHeight)
    }

    @Test
    fun `names the cause, quotes the provider in mono and offers the fix`() {
        var retried = 0
        var credits = 0
        bed.show {
            ErrorCallout(
                "Provider error", code = "402 insufficient_balance", requestId = "req_9d41e0b2",
                details = listOf(ErrorDetail("reason", "Insufficient Balance", strong = true), ErrorDetail("provider", "api.deepseek.com")),
                actions = listOf(ErrorAction("Retry", Lucide.RotateCcw) { retried++ }, ErrorAction("Add credits on DeepSeek", Lucide.ArrowUpRight) { credits++ }),
            )
        }
        val title = text("Provider error")
        assertEquals(c(light.danger), title.textStyle().color)
        assertColor(c(light.dangerBg).compositeOver(ground), title.pixelLeftOf(rule, 4.dp), "header ground")
        listOf("402 insufficient_balance", "req_9d41e0b2", "Insufficient Balance", "api.deepseek.com").forEach {
            assertEquals(bed.mono, text(it).textStyle().fontFamily, it)
        }
        // The first action is the inverse one, its icon after the label.
        val retry = rule.onNode(hasClickAction() and hasText("Retry"))
        assertColor(c(light.text), retry.pixelAtMiddle(rule, 4.dp), "inverse fill")
        rule.onAllNodes(hasGlyph(Lucide.RotateCcw), useUnmergedTree = true).assertCountEquals(1)
        retry.performClick()
        assertEquals(1, retried)
        // The fix is a secondary button, next to the inverse Retry: its edge is border-strong.
        val fix = rule.onNode(hasClickAction() and hasText("Add credits on DeepSeek"))
        assertColor(c(light.borderStrong), fix.pixelAtMiddle(rule, 0.5.dp), "secondary edge")
        fix.performClick()
        assertEquals(1, credits)
    }

    @Test
    fun `counts down to its own retry, which you can still start now`() {
        var clicked = 0
        bed.show { ErrorCallout("Rate limited", actions = listOf(ErrorAction("Retrying in 0:24", Lucide.Hourglass) { clicked++ })) }
        text("Retrying in 0:24").performClick()
        assertEquals(1, clicked)
    }

    @Test
    fun `sums up what was written, file by file, in mono`() {
        bed.show {
            ActivityBlock(
                "Wrote 3 files", listOf(ActivityFile("src/routes/+page.svelte", "+214"), ActivityFile("src/lib/prayer-times.ts", "+162"), ActivityFile("src/lib/storage.ts", "+48")),
                total = "+424",
            )
        }
        // The title's check is in the accent; each file carries its own mark under it.
        rule.onAllNodes(hasGlyph(Lucide.Check, c(light.accent)), useUnmergedTree = true).assertCountEquals(1)
        listOf("src/routes/+page.svelte", "src/lib/prayer-times.ts", "src/lib/storage.ts").forEach { text(it).assertExists() }
        assertEquals(bed.mono, text("src/lib/storage.ts").textStyle().fontFamily)
        text("+424").assertExists()
    }

    @Test
    fun `keeps a long path to one line`() {
        bed.show(width = 240.dp) { FileRow("src/routes/(app)/projects/[projectId]/settings/domain/+page.svelte", change = "+3") }
        val layout = text("src/routes/(app)/projects/[projectId]/settings/domain/+page.svelte").layout()
        assertEquals(1, layout.lineCount)
        assertEquals(TextOverflow.Ellipsis, layout.layoutInput.overflow)
        assertTrue(layout.getLineEnd(0, visibleEnd = true) < layout.layoutInput.text.text.length, "the path is cut short, not wrapped")
    }

    @Test
    fun `shows the real step and the time so far, with a way to stop`() {
        var stopped = 0
        bed.show { LiveStep("Writing src/routes/menu/+page.svelte", elapsed = "01:12", stopLabel = "Stop", onStop = { stopped++ }) }
        rule.onAllNodes(hasGlyph(Lucide.Loader), useUnmergedTree = true).assertCountEquals(1)
        text("Writing src/routes/menu/+page.svelte").assertExists()
        text("01:12").assertExists()
        rule.onNode(hasClickAction() and hasText("Stop")).performClick()
        assertEquals(1, stopped)
    }

    @Test
    fun `logs an event in mono with its time`() {
        bed.show { EventRow(EventKind.Deploy, "deploy #14 · main@a3f9c21 · built in 41s", "15:38") }
        val line = text("deploy #14 · main@a3f9c21 · built in 41s")
        assertEquals(bed.mono, line.textStyle().fontFamily)
        assertColor(c(light.surface), line.pixelLeftOf(rule, 4.dp), "row ground")
        text("15:38").assertExists()
    }

    @Test
    fun `pairs a plain key with a machine value`() {
        bed.show { KVRow("Code", "23 files · main@a3f9c21", icon = Lucide.GitBranch) }
        assertTrue(text("Code").textStyle().fontFamily != bed.mono)
        assertEquals(bed.mono, text("23 files · main@a3f9c21").textStyle().fontFamily)
    }
}

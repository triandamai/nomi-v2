package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.MessageVersion
import ai.nomi.designsystem.ds.chat.ReplyFeedback
import ai.nomi.designsystem.ds.chat.RegenerateChoice
import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.chat.DislikeReason
import ai.nomi.designsystem.ds.ErrorAction
import ai.nomi.designsystem.ds.chat.c
import ai.nomi.designsystem.ds.chat.hasRole
import ai.nomi.designsystem.ds.chat.light
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.pixelAtMiddle
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.hasAnyDescendant
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import org.junit.Rule

/**
 * Thread → the reply's pieces (frontend-new `thread/thread.svelte.test.ts` and `thread/overflow.svelte.test.ts`): a reply says who
 * and when, sets its prose as the pen does, ends in the quiet action bar and, when a turn failed, says so in plain words. Rulings:
 * the web's server-rendered `html` is the markdown the app holds, a computed style is the style the text was laid out with, and an
 * element's `opacity` is the pixel it leaves on the page ground. `aria-pressed` is Compose's `selected`. A picture has no loader
 * here, so a wide one draws nothing and the column stays as wide as it was.
 */
@OptIn(ExperimentalTestApi::class)
class ReplyTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String, unmerged: Boolean = true) = rule.onNodeWithText(value, substring = true, useUnmergedTree = unmerged)
    private fun named(label: String) = rule.onNodeWithContentDescription(label)
    private val ground = c(light.bg)

    private fun SemanticsNodeInteraction.height(): Dp = with(rule.density) { fetchSemanticsNode().size.height.toDp() }
    private fun SemanticsNodeInteraction.width(): Dp = with(rule.density) { fetchSemanticsNode().size.width.toDp() }

    // Prose

    @Test
    fun `shows the reply the server rendered, in the pen's body style`() {
        bed.show { Prose("Rp 2,1 jt on **food**.\n\n- GoFood") }
        val style = text("Rp 2,1 jt on food.").textStyle()
        assertEquals(15.sp, style.fontSize)
        assertEquals(24.sp, style.lineHeight)
        assertEquals(c(light.text2), style.color)
        text("GoFood").assertExists()
    }

    @Test
    fun `sets the prose at 16 on 1,55 in text, and the reply's parts 12 apart under the mobile byline`() {
        bed.show(width = 358.dp) {
            Column {
                Prose("Rp 2,1 jt on food in October.", phone = true)
                AgentReply(Crew.Dana, "Dana", meta = "14:02 · 9s", phone = true) { Box(Modifier.size(PROBE).testTag("probe")) }
                AgentReply(Crew.Kala, "Kala", meta = "14:02 · 9s", phone = true)
            }
        }
        val style = text("Rp 2,1 jt on food in October.").textStyle()
        assertEquals(listOf(16.sp, 24.8.sp, c(light.text)), listOf(style.fontSize, style.lineHeight, style.color))
        assertEquals(PROBE + 12.dp, named("Dana").height() - named("Kala").height())
        assertEquals(14.sp, text("Dana").textStyle().fontSize)
    }

    // A phone thread never scrolls sideways

    @Test
    fun `wraps a long link and an unbroken word in a reply`() {
        bed.show(width = PHONE_COLUMN) { Box(Modifier.testTag("column")) { Prose("Buka [$LONG_URL]($LONG_URL) lalu cek ${"Rp249.000".repeat(12)}", phone = true) } }
        assertNothingPastColumn()
    }

    // N/A: "fits a wide picture to the column". The app has no image loader, so markdown images draw nothing and there is
    // no width to fit; recorded in the task report.

    @Test
    fun `scrolls a long code line inside its own block, not the thread`() {
        bed.show(width = PHONE_COLUMN) { Box(Modifier.testTag("column")) { Prose("```\nconst url = \"$LONG_URL\";\n```", phone = true) } }
        rule.onNodeWithText("1 line").performClick()
        rule.waitForIdle()
        rule.onNode(SemanticsMatcher("scrolls sideways") { node -> (node.config.getOrNull(SemanticsProperties.HorizontalScrollAxisRange)?.maxValue?.invoke() ?: 0f) > 0f }).assertExists()
        assertNothingPastColumn()
    }

    @Test
    fun `colours the keywords of a fenced code block`() {
        bed.show(width = PHONE_COLUMN) { Prose("```kotlin\nval x = 1\n```", phone = true) }
        rule.onNodeWithText("kotlin").performClick()
        rule.waitForIdle()
        val colours = rule.onAllNodes(hasText("val", substring = true), useUnmergedTree = true).fetchSemanticsNodes()
            .flatMap { node -> node.config.getOrNull(SemanticsProperties.Text).orEmpty().flatMap { it.spanStyles } }
            .mapNotNull { it.item.color.takeIf { colour -> colour != Color.Unspecified } }
        assertTrue(c(light.codeKeyword) in colours, "the keyword keeps the plain text colour: $colours")
    }

    private fun assertNothingPastColumn() {
        // A line that didn't break (or a block that didn't scroll) would lay out wider than the column it sits in.
        val edge = rule.onNodeWithTag("column").fetchSemanticsNode().boundsInRoot.right
        rule.onAllNodes(hasText("", substring = true), useUnmergedTree = true).fetchSemanticsNodes().forEach {
            assertTrue(it.boundsInRoot.right <= edge + 1f, "a line runs past the column: ${it.boundsInRoot.right} > $edge")
        }
    }

    // TurnNote

    @Test
    fun `is a quiet mono line, or a bordered row with an action`() {
        var details = 0
        var shown by mutableStateOf(false)
        bed.show {
            if (!shown) TurnNote(Lucide.RotateCcw, "sent after you signed in · 10:31")
            else TurnNote(Lucide.RotateCcw, "First try failed.", kind = TurnNoteKind.Box, action = TurnNoteAction("Details") { details++ })
        }
        assertEquals(bed.mono, text("sent after you signed in · 10:31").textStyle().fontFamily)
        shown = true
        text("Details", false).performClick()
        assertEquals(1, details)
        rule.runOnIdle {
            val note = rule.onNodeWithText("First try failed.", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            // The row starts where the bed's own padding ends, and the text sits 8 inside its top edge.
            assertEquals(BED_PADDING.value + 8f, with(rule.density) { note.top.toDp().value }, 1f)
        }
    }

    // AgentReply

    @Test
    fun `says who answered and when, with the version arrows, its parts 16 apart`() {
        var previous = 0
        bed.show {
            Column {
                AgentReply(Crew.Dana, "Dana", meta = "14:05 · 9s", version = MessageVersion(2, 2, { previous++ }, {})) { Box(Modifier.size(PROBE)) }
                AgentReply(Crew.Kala, "Kala", meta = "14:05 · 9s", version = MessageVersion(2, 2, {}, {}))
            }
        }
        text("Dana").assertExists()
        rule.onAllNodesWithText("14:05 · 9s", useUnmergedTree = true).assertCountEquals(2)
        rule.onAllNodes(androidx.compose.ui.test.hasContentDescription("Previous version")).onFirst().performClick()
        assertEquals(1, previous)
        assertEquals(PROBE + 16.dp, named("Dana").height() - named("Kala").height())
    }

    @Test
    fun `dims while the message it answers is edited`() {
        bed.show { AgentReply(Crew.Dana, "Dana", dimmed = true) { Box(Modifier.size(PROBE).background(Color.Black).testTag("probe")) } }
        assertColor(Color.Black.copy(alpha = 0.4f).compositeOver(ground), rule.onNodeWithTag("probe").pixelAtMiddle(rule, PROBE / 2), "dimmed reply")
    }

    @Test
    fun `dims to 0,35 on a phone, as Message controls draws it (bRx3K)`() {
        bed.show { AgentReply(Crew.Dana, "Dana", dimmed = true, phone = true) { Box(Modifier.size(PROBE).background(Color.Black).testTag("probe")) } }
        assertColor(Color.Black.copy(alpha = 0.35f).compositeOver(ground), rule.onNodeWithTag("probe").pixelAtMiddle(rule, PROBE / 2), "dimmed phone reply")
    }

    // ReplyBar

    @Test
    fun `likes in one tap and takes it back on the next`() {
        val rated = mutableListOf<ReplyFeedback?>()
        bed.show { ReplyBar("Rp 2,1 jt", onFeedback = { rated += it; true }, onDislike = { true }) }
        named("Good reply").performClick()
        named("Good reply").assertIsSelected()
        named("Good reply").performClick()
        named("Good reply").assertIsNotSelected()
        assertEquals(listOf(ReplyFeedback.Liked, null), rated)
    }

    @Test
    fun `puts the like back when the server says no`() {
        bed.show { ReplyBar("x", onFeedback = { false }, onDislike = { true }) }
        named("Good reply").performClick()
        named("Good reply").assertIsNotSelected()
    }

    @Test
    fun `asks why after a dislike, and thanks once it's sent`() {
        val sent = mutableListOf<Dislike>()
        bed.show { ReplyBar("x", onFeedback = { true }, onDislike = { sent += it; true }) }
        named("Bad reply").performClick()
        rule.onNode(hasRole(Role.Checkbox) and hasText("Not accurate")).performClick()
        text("Send feedback", false).performClick()
        assertEquals(listOf(Dislike(listOf(DislikeReason.Inaccurate), "", false)), sent)
        text("Thanks. Feedback sent with this reply only.").assertExists()
    }

    @Test
    fun `regenerates in a style from its menu, and closes it with Escape`() {
        val picked = mutableListOf<RegenerateChoice.Style>()
        bed.show { ReplyBar("x", onFeedback = { true }, onDislike = { true }, onRegenerate = { picked += it }) }
        named("Regenerate").performClick()
        text("Try again", false).assertIsFocused()
        rule.onAllNodesWithText("With another model", substring = true, ignoreCase = true).assertCountEquals(0)
        text("Try again", false).performKeyInput { pressKey(Key.DirectionDown) }
        text("Shorter", false).assertIsFocused()
        text("Shorter", false).performKeyInput { pressKey(Key.Enter) }
        assertEquals(listOf(RegenerateChoice.Style.Shorter), picked)
        named("Regenerate").performClick()
        text("Try again", false).performKeyInput { pressKey(Key.Escape) }
        rule.onAllNodesWithText("Try again", substring = true).assertCountEquals(0)
    }

    // FailedReply

    @Test
    fun `says what happened in the backend's words, then names it with the next moves`() {
        var retried = 0
        bed.show {
            FailedReply(
                "DeepSeek is having trouble right now.", "Provider unavailable",
                actions = listOf(ErrorAction("Retry", Lucide.RotateCcw) { retried++ }),
            )
        }
        text("DeepSeek is having trouble right now.").assertExists()
        rule.onNode(SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Assertive) and hasAnyDescendant(hasText("Provider unavailable"))).assertExists()
        text("Retry", false).performClick()
        assertEquals(1, retried)
    }

    @Test
    fun `offers Retry first only when it can retry`() {
        var retried = 0
        var retryable by mutableStateOf<(() -> Unit)?>({ retried++ })
        bed.show { FailedReply("It failed.", "Provider unavailable", onRetry = retryable) }
        text("Retry", false).performClick()
        assertEquals(1, retried)
        retryable = null
        rule.onAllNodesWithText("Retry", substring = true).assertCountEquals(0)
    }

    // The pen's prose styles that the web draws in CSS

    @Test
    fun `draws strong in text colour at 600, a list's markers in text-3, and a quote behind a border-strong hairline`() {
        bed.show { Prose("Rp **food**.\n\n- GoFood\n\n> Quoted") }
        val strong = rule.onNodeWithText("Rp food.", substring = true, useUnmergedTree = true).fetchSemanticsNode().config[SemanticsProperties.Text].first()
        val span = strong.spanStyles.single { it.start == 3 }.item
        assertEquals(listOf(androidx.compose.ui.text.font.FontWeight.SemiBold, c(light.text)), listOf(span.fontWeight, span.color))
        assertEquals(c(light.text3), text("•").textStyle().color)
        assertEquals(c(light.text3), text("Quoted").textStyle().color)
        assertColor(c(light.borderStrong), text("Quoted").pixelAtMiddle(rule, (-13.5).dp), "quote bar")
    }

    @Test
    fun `keeps a phone's headings at the 15 body size`() {
        bed.show { Prose("# Heading", phone = true) }
        assertEquals(15.sp, text("Heading").textStyle().fontSize)
    }

    private companion object {
        val PROBE = 10.dp
        val BED_PADDING = 8.dp
        val PHONE_COLUMN = 358.dp
        const val LONG_URL = "https://warung-kopi-budi.nomi.build/menu/pesanan?id=8f3c2a91b7e64d0fa5c1e9b2d4f6a8c0&ref=whatsapp-broadcast-jakarta-selatan"
    }
}

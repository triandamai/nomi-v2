package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.MessageUser
import ai.nomi.designsystem.ds.SendStatus
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.pixelLeftOf
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

/**
 * Chat responses → States & errors (frontend-new `chat/states.svelte.test.ts`): a message says whether it went, a reply says
 * whether it's still coming, stopped or cut off, and banners above the thread say what's wrong around it. Ruling: opacity and
 * outline are read as the pixel they leave on the page ground, the `aria-busy` of a streaming reply as its "Writing…" caret.
 */
@OptIn(ExperimentalTestApi::class)
class ChatStatesTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String, unmerged: Boolean = true) = rule.onNodeWithText(value, useUnmergedTree = unmerged)
    private val ground = c(light.bg)

    @Test
    fun `shows it is sending, a little faded`() {
        bed.show { MessageUser("Kirim bukti transfer ke Bu Sri ya", status = SendStatus.Sending) }
        text("sending…").assertExists()
        rule.onAllNodes(hasGlyph(Lucide.Loader), useUnmergedTree = true).assertCountEquals(1)
        assertColor(c(light.surface2).copy(alpha = 0.85f).compositeOver(ground), text("Kirim bukti transfer ke Bu Sri ya").pixelLeftOf(rule, 6.dp), "faded bubble")
    }

    @Test
    fun `waits in the outbox while offline, and can be cancelled`() {
        var cancelled = 0
        bed.show { MessageUser("Kirim", status = SendStatus.Queued, onCancel = { cancelled++ }) }
        text("queued · sends when you're back online").assertExists()
        text("Cancel", false).performClick()
        assertEquals(1, cancelled)
    }

    @Test
    fun `says plainly it was not sent, with retry and edit`() {
        var retried = 0
        var edited = 0
        bed.show { MessageUser("Kirim", status = SendStatus.Failed, onRetry = { retried++ }, onEdit = { edited++ }) }
        assertEquals(c(light.danger), text("not sent").textStyle().color)
        val faded = c(light.dangerBorder).compositeOver(c(light.surface2)).copy(alpha = 0.85f).compositeOver(ground)
        assertColor(faded, text("Kirim").pixelLeftOf(rule, 13.5.dp), "bubble outline")
        text("Retry", false).performClick()
        text("Edit", false).performClick()
        assertEquals(1 to 1, retried to edited)
    }

    @Test
    fun `shows nothing extra once sent`() {
        bed.show { MessageUser("Kirim") }
        rule.onAllNodes(hasClickAction()).assertCountEquals(0)
        assertColor(c(light.surface2), text("Kirim").pixelLeftOf(rule, 6.dp), "bubble at full strength")
    }

    private val reply = "Food is October's biggest jump: Rp 2,1 jt against Rp 1,4 jt in September. Most of the difference is GoFood after"

    @Test
    fun `streams with a mint caret, busy until done`() {
        bed.show { ReplyText(reply, status = ReplyStatus.Streaming) }
        val caret = rule.onNode(hasContentDescription("Writing…"), useUnmergedTree = true)
        caret.assertExists()
        assertColor(c(light.accent), caret.pixelLeftOf(rule, (-2).dp), "caret")
    }

    @Test
    fun `marks where you stopped it, how long it ran, and continues`() {
        var continued = 0
        bed.show { ReplyText(reply, status = ReplyStatus.Stopped, elapsed = "00:03", onContinue = { continued++ }) }
        rule.onAllNodes(hasContentDescription("Writing…"), useUnmergedTree = true).assertCountEquals(0)
        assertEquals(bed.mono, text("stopped by you · 00:03").textStyle().fontFamily)
        text("Continue", false).performClick()
        assertEquals(1, continued)
    }

    @Test
    fun `says why it was cut off, with start over and continue`() {
        var restarted = 0
        var continued = 0
        bed.show {
            ReplyText(
                reply, status = ReplyStatus.Interrupted, reason = "Reply cut off after 18s. DeepSeek closed the stream.",
                onRestart = { restarted++ }, onContinue = { continued++ },
            )
        }
        // The notice sits on the warning ground, 12 in from its edge and past the 14 icon and its gap.
        assertColor(c(light.warningBg).compositeOver(ground), text("Reply cut off after 18s. DeepSeek closed the stream.").pixelLeftOf(rule, 3.dp), "notice ground")
        text("Start over", false).performClick()
        text("Continue", false).performClick()
        assertEquals(1 to 1, restarted to continued)
    }

    @Test
    fun `warns you are offline and offers a retry`() {
        var retried = 0
        bed.show { Banner(BannerKind.Offline, "You're offline. New messages wait in the outbox and send when you reconnect.", actionLabel = "Retry now", onAction = { retried++ }) }
        assertColor(c(light.warningBg).compositeOver(ground), text("You're offline. New messages wait in the outbox and send when you reconnect.").pixelLeftOf(rule, 2.dp), "banner ground")
        rule.onAllNodes(hasGlyph(Lucide.WifiOff), useUnmergedTree = true).assertCountEquals(1)
        text("Retry now", false).performClick()
        assertEquals(1, retried)
    }

    @Test
    fun `says you are back online in mint`() {
        bed.show { Banner(BannerKind.Online, "Back online. 1 queued message sent.") }
        assertColor(c(light.accentBg).compositeOver(ground), text("Back online. 1 queued message sent.").pixelLeftOf(rule, 2.dp), "banner ground")
    }

    @Test
    fun `points to the provider's status page and to usage, on a bordered surface`() {
        var opened = 0
        bed.show { Banner(BannerKind.Slow, "DeepSeek is slow right now (replies ~14s). Your chats still work.", actionLabel = "DeepSeek status", onAction = { opened++ }) }
        rule.onAllNodes(hasGlyph(Lucide.Activity), useUnmergedTree = true).assertCountEquals(1)
        // The edge is 12 padding, a 14 icon and an 8 gap before the text.
        assertColor(c(light.border), text("DeepSeek is slow right now (replies ~14s). Your chats still work.").pixelLeftOf(rule, 33.5.dp), "banner outline")
        text("DeepSeek status", false).performClick()
        assertEquals(1, opened)
    }

    @Test
    fun `has a key and a quota kind`() {
        var kind by mutableStateOf(BannerKind.Expiring)
        bed.show { Banner(kind, "Your DeepSeek key expires in 3 days.") }
        rule.onAllNodes(hasGlyph(Lucide.KeyRound), useUnmergedTree = true).assertCountEquals(1)
        kind = BannerKind.Quota
        rule.waitForIdle()
        rule.onAllNodes(hasGlyph(Lucide.Gauge), useUnmergedTree = true).assertCountEquals(1)
    }
}

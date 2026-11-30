package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.pixelAtMiddle
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

/**
 * Chat responses → Response feedback (frontend-new `chat/feedback.svelte.test.ts`): every reply ends with the same quiet bar.
 * Like is one tap; dislike asks why; share masks your numbers by default; delete confirms and can be undone. Ruling: the web's
 * `aria-pressed` is Compose's `selected`, and a link that copies is a button that copies.
 */
@OptIn(ExperimentalTestApi::class)
class ChatFeedbackTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String, unmerged: Boolean = true) = rule.onNodeWithText(value, useUnmergedTree = unmerged)
    private fun named(label: String) = rule.onNodeWithContentDescription(label)
    private fun checkbox(title: String) = rule.onNode(hasRole(Role.Checkbox) and hasText(title, substring = true))

    private val preview = SharePreview(Crew.Nomi, "Nomi", "14:02", "Food is October's biggest jump: Rp ••• against Rp ••• in September.")

    @Test
    fun `names every action and shows the model, time and tokens in mono`() {
        bed.show { ResponseActions("Food is the jump.", meta = "deepseek-flash · 1.4s · 812 tokens", onLike = {}, onDislike = {}, onShare = {}, onRegenerate = {}, onDelete = {}) }
        listOf("Copy", "Good reply", "Bad reply", "Share", "Regenerate", "Delete reply").forEach { named(it).assertExists() }
        assertEquals(bed.mono, text("deepseek-flash · 1.4s · 812 tokens").textStyle().fontFamily)
    }

    @Test
    fun `marks a like in mint and a dislike in text colour, each a pressed toggle`() {
        var liked = 0
        var feedback by mutableStateOf<ReplyFeedback?>(ReplyFeedback.Liked)
        bed.show { ResponseActions("x", feedback = feedback, onLike = { liked++ }, onDislike = {}) }
        named("Good reply").assertIsSelected()
        named("Bad reply").assertIsNotSelected()
        assertColor(c(light.surface2), named("Good reply").pixelAtMiddle(rule, 2.dp), "pressed like fill")
        rule.onAllNodes(hasGlyph(Lucide.ThumbsUp, c(light.accent)), useUnmergedTree = true).assertCountEquals(1)
        named("Good reply").performClick()
        assertEquals(1, liked)
        feedback = ReplyFeedback.Disliked
        named("Bad reply").assertIsSelected()
        rule.onAllNodes(hasGlyph(Lucide.ThumbsDown, c(light.text)), useUnmergedTree = true).assertCountEquals(1)
    }

    @Test
    fun `copies the reply and says so`() {
        bed.show { ResponseActions("Food is the jump.") }
        named("Copy").performClick()
        rule.waitForIdle()
        assertEquals("Food is the jump.", bed.clipboard.getText()?.text)
        named("Copied").assertExists()
    }

    @Test
    fun `thanks you and says exactly what was sent`() {
        var retried = 0
        bed.show { FeedbackSent(retryLabel = "Try again with Claude Sonnet", onRetry = { retried++ }) }
        text("Thanks. Feedback sent with this reply only.").assertExists()
        text("Try again with Claude Sonnet", false).performClick()
        assertEquals(1, retried)
    }

    @Test
    fun `says when the whole chat went with it`() {
        bed.show { FeedbackSent(withChat = true) }
        text("Thanks. Feedback sent with the whole chat.").assertExists()
    }

    @Test
    fun `leaves a trace of a deleted reply, with undo and regenerate`() {
        var undone = 0
        var regenerated = 0
        bed.show { DeletedReply("Nomi", onUndo = { undone++ }, onRegenerate = { regenerated++ }) }
        assertEquals(FontStyle.Italic, text("You deleted Nomi's reply").textStyle().fontStyle)
        text("Undo", false).performClick()
        text("Regenerate", false).performClick()
        assertEquals(1 to 1, undone to regenerated)
    }

    @Test
    fun `asks what went wrong, then optional detail, the chat left out by default`() {
        var sent: Triple<List<DislikeReason>, String, Boolean>? = null
        bed.show { DislikeFeedback({ reasons, note, chat -> sent = Triple(reasons, note, chat) }, {}) }
        text("What went wrong?").assertExists()
        text("Send feedback", false).assertIsNotEnabled()
        val inaccurate = rule.onNode(hasRole(Role.Checkbox) and hasText("Not accurate"))
        inaccurate.performClick().assertIsOn()
        assertColor(c(light.text), inaccurate.pixelAtMiddle(rule, 1.5.dp), "chosen reason fill")
        rule.onNode(hasRole(Role.Checkbox) and hasText("Wrong crew member")).performClick()
        rule.onNode(hasSetTextAction()).performTextInput("It counted office lunches.")
        checkbox("Include the whole chat").assertIsOff()
        text("Send feedback", false).performClick()
        assertEquals(Triple(listOf(DislikeReason.Inaccurate, DislikeReason.WrongCrew), "It counted office lunches.", false), sent)
    }

    @Test
    fun `closes without sending`() {
        var cancelled = 0
        bed.show { DislikeFeedback({ _, _, _ -> }, { cancelled++ }) }
        named("Close").performClick()
        text("Cancel", false).performClick()
        assertEquals(2, cancelled)
    }

    @Test
    fun `masks amounts and names by default and shows the link in mono`() {
        bed.show { SharePanel(preview, 6, "https://nomi.app/s/k7Qe2-r4", "in 7 days", {}) }
        rule.onNode(hasRole(Role.RadioButton) and hasText("This reply")).assertIsSelected()
        val scope = named("What to share")
        assertColor(c(light.bg), scope.pixelAtMiddle(rule, 3.dp), "scope ground")
        assertColor(c(light.border), scope.pixelAtMiddle(rule, 0.5.dp), "scope edge")
        rule.onNode(hasRole(Role.RadioButton) and hasText("Whole chat") and hasText("6 msgs")).assertExists()
        rule.onNode(hasRole(Role.Switch) and hasContentDescription("Hide amounts and names")).assertIsOn()
        rule.onNode(hasRole(Role.Switch) and hasContentDescription("Anyone with the link can view")).assertIsOn()
        text("Food is October's biggest jump: Rp ••• against Rp ••• in September.").assertExists()
        assertEquals(bed.mono, text("nomi.app/s/k7Qe2-r4").textStyle().fontFamily)
        rule.onNode(hasText("in 7 days")).assertExists()
        text("You can revoke this link any time in Settings › Data").assertExists()
    }

    @Test
    fun `reports each change and copies the link`() {
        val changes = mutableListOf<ShareSettings>()
        var copied = 0
        bed.show { SharePanel(preview, 6, "https://nomi.app/s/k7Qe2-r4", "in 7 days", {}, onChange = { changes += it }, onCopy = { copied++ }) }
        rule.onNode(hasRole(Role.Switch) and hasContentDescription("Hide amounts and names")).performClick()
        assertEquals(ShareSettings(ShareScope.Reply, mask = false, anyone = true), changes.last())
        rule.onNode(hasRole(Role.RadioButton) and hasText("Whole chat")).performClick()
        assertEquals(ShareSettings(ShareScope.Chat, mask = false, anyone = true), changes.last())
        text("Copy link", false).performClick()
        rule.waitForIdle()
        assertEquals("https://nomi.app/s/k7Qe2-r4", bed.clipboard.getText()?.text)
        assertEquals(1, copied)
    }

    @Test
    fun `opens as a modal dialog named Share, and closes`() {
        var open by mutableStateOf(true)
        var closed = 0
        bed.show { ShareDialog(open, { open = false; closed++ }, preview, 6, "https://nomi.app/s/k7Qe2-r4", "in 7 days") }
        rule.onNode(isDialog()).assertExists()
        text("Share").assertExists()
        named("Close").performClick()
        rule.onNode(isDialog()).assertDoesNotExist()
        assertEquals(1, closed)
    }

    @Test
    fun `says what leaves and what stays, then deletes`() {
        var open by mutableStateOf(true)
        var deleted = 0
        bed.show { DeleteReplyDialog(open, "Nomi", { deleted++ }, { open = false }) }
        rule.onNode(isDialog()).assertExists()
        text("Delete this reply?").assertExists()
        rule.onNode(hasText("Nomi's reply and its cards leave this chat", substring = true)).assertExists()
        text("Delete reply", false).performClick()
        assertEquals(1, deleted)
        rule.onNode(isDialog()).assertDoesNotExist()
    }

    @Test
    fun `cancels with Escape`() {
        var open by mutableStateOf(true)
        var deleted = 0
        bed.show { DeleteReplyDialog(open, "Nomi", { deleted++ }, { open = false }) }
        text("Delete reply", false).performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        rule.onNode(isDialog()).assertDoesNotExist()
        assertEquals(0, deleted)
    }
}

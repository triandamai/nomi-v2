package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.AttachedFile
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsIconButton
import ai.nomi.designsystem.ds.DsIconButtonVariant
import ai.nomi.designsystem.ds.MessageUser
import ai.nomi.designsystem.ds.MessageVersion
import ai.nomi.designsystem.ds.VersionSwitcher
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.pixelAtMiddle
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/**
 * Chat responses → Message controls & composer (frontend-new `chat/controls.svelte.test.ts`). Ruling: the web's hover-only
 * reveal of a message's copy and edit has no native twin (a finger has no hover), so they are always there.
 */
@OptIn(ExperimentalTestApi::class)
class ChatControlsTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String, unmerged: Boolean = true) = rule.onNodeWithText(value, useUnmergedTree = unmerged)

    @Test
    fun `steps between versions, each end disabled`() {
        var prev = 0
        var next = 0
        bed.show { VersionSwitcher(2, 2, { prev++ }, { next++ }) }
        text("2 / 2").assertExists()
        rule.onNodeWithContentDescription("Next version").assertIsNotEnabled()
        rule.onNodeWithContentDescription("Previous version").performClick()
        assertEquals(1 to 0, prev to next)
    }

    @Test
    fun `offers copy and edit with the time, shown on hover`() {
        var edited = 0
        bed.show { MessageUser("How much did I spend on food in October?", time = "14:02", onEdit = { edited++ }) }
        text("14:02").assertExists()
        rule.onNode(hasGlyph(Lucide.Copy), useUnmergedTree = true).assertWidthIsEqualTo(13.dp)
        rule.onNodeWithContentDescription("Copy message").performClick()
        rule.waitForIdle()
        assertEquals("How much did I spend on food in October?", bed.clipboard.getText()?.text)
        rule.onNodeWithContentDescription("Edit message").performClick()
        assertEquals(1, edited)
    }

    @Test
    fun `says it was edited and switches between versions`() {
        var prev = 0
        bed.show { MessageUser("Without office lunches?", time = "14:05", edited = true, version = MessageVersion(2, 2, { prev++ }, {})) }
        text("edited · 14:05").assertExists()
        rule.onNodeWithContentDescription("Previous version").performClick()
        assertEquals(1, prev)
    }

    @Test
    fun `shows the files sent with it above the bubble`() {
        // Ruling: the web's `images` prop is the `above` slot here, which a screen fills with an AttachmentImage.
        bed.show {
            MessageUser(
                "What did I spend on rent and food these two months?",
                files = listOf(AttachedFile("bca-sep-2026.pdf", "PDF · 12 pages"), AttachedFile("bca-oct-2026.pdf", "PDF · 11 pages")),
                above = { AttachmentImage("Receipt photo") { Box(Modifier.size(44.dp).background(Color.Gray)) } },
            )
        }
        text("bca-sep-2026.pdf").assertExists()
        text("bca-oct-2026.pdf").assertExists()
        assertEquals(bed.mono, text("bca-sep-2026.pdf").textStyle().fontFamily)
        rule.onNode(hasContentDescription("Receipt photo")).assertExists()
    }

    @Test
    fun `edits in place and sends as a new version, never overwriting`() {
        var saved: String? = null
        bed.show { MessageEditor("How much did I spend on food in October?", { saved = it }, {}, version = "1 / 2") }
        text("Sends as a new version. The old reply stays in 1 / 2.").assertExists()
        val field = rule.onNode(hasSetTextAction())
        field.assertIsFocused()
        text("Save & send", false).assertIsNotEnabled()
        field.performTextReplacement("How much did I spend on food in October, without office lunches?")
        text("Save & send", false).assertIsEnabled().performClick()
        assertEquals("How much did I spend on food in October, without office lunches?", saved)
    }

    @Test
    fun `cancels with Escape`() {
        var cancelled = 0
        bed.show { MessageEditor("Hi", {}, { cancelled++ }) }
        rule.onNode(hasSetTextAction()).performKeyInput { pressKey(Key.Escape) }
        assertEquals(1, cancelled)
    }

    @Test
    fun `regenerates the same way, shorter, longer, as a list, or with another model`() {
        val picked = mutableListOf<RegenerateChoice>()
        bed.show {
            RegenerateMenu(
                { picked += it },
                models = listOf(RegenerateModel("claude-sonnet", "your key", Lucide.Cpu), RegenerateModel("deepseek-flash", "Nomi credits", Lucide.Sparkles)),
            ) { open, _ -> DsButton("Regenerate", open, variant = DsButtonVariant.Secondary) }
        }
        text("Regenerate", false).performClick()
        text("⌘R").assertExists()
        // The group label is drawn in capitals, as every menu group is.
        text("WITH ANOTHER MODEL").assertExists()
        assertEquals(bed.mono, text("your key").textStyle().fontFamily)
        text("Shorter", false).performClick()
        assertEquals(RegenerateChoice.WithStyle(RegenerateChoice.Style.Shorter), picked.last())
        text("Regenerate", false).performClick()
        text("claude-sonnet", false).performClick()
        assertEquals(RegenerateChoice.WithModel("claude-sonnet"), picked.last())
    }

    @Test
    fun `confirms a copy in an inverse note`() {
        bed.show { CopiedNote(label = "Copied as Markdown") }
        text("Copied as Markdown").assertExists()
        assertColor(c(light.text), rule.onNode(hasText("Copied as Markdown")).pixelAt(rule, 2.dp, 2.dp), "note fill")
    }

    @Test
    fun `stops the reply, with its key`() {
        var stopped = 0
        bed.show { StopHint({ stopped++ }) }
        text("esc").assertExists()
        text("Stop reply", false).performClick()
        assertEquals(1, stopped)
    }

    @Test
    fun `offers what you can attach and the limits`() {
        var picked: AttachSource? = null
        bed.show {
            AttachMenu("20 MB", { picked = it }, driveBy = "Tara") { open, _ -> DsIconButton(Lucide.Paperclip, "Attach", open, variant = DsIconButtonVariant.Ghost) }
        }
        rule.onNodeWithContentDescription("Attach").performClick()
        text("PDF, images, sheets, zip · max 20 MB").assertExists()
        rule.onNode(hasText("From Google Drive") and hasText("Tara")).assertExists()
        text("Paste a link", false).performClick()
        assertEquals(AttachSource.Link, picked)
    }

    @Test
    fun `shows real upload progress, and cancels it`() {
        var removed = 0
        bed.show { AttachmentChip("bca-oct-2026.pdf", "62% · 3,1 of 5 MB", progress = 0.62f, onRemove = { removed++ }) }
        // The web's progressbar named by the file, valuenow 62: here a described bar, filled in the accent.
        val bar = rule.onNode(hasContentDescription("bca-oct-2026.pdf 62%"))
        bar.assertExists()
        assertColor(c(light.accent), bar.pixelAt(rule, 4.dp, 1.5.dp), "bar fill")
        rule.onNodeWithContentDescription("Cancel upload of bca-oct-2026.pdf").performClick()
        assertEquals(1, removed)
    }

    @Test
    fun `removes a ready file`() {
        var removed = 0
        bed.show { AttachmentChip("bca-sep-2026.pdf", "PDF · 4,2 MB", onRemove = { removed++ }) }
        rule.onAllNodes(hasContentDescription("%", substring = true)).assertCountEquals(0)
        rule.onNodeWithContentDescription("Remove bca-sep-2026.pdf").performClick()
        assertEquals(1, removed)
    }

    @Test
    fun `shows an attached picture as a small square, removable`() {
        var removed = 0
        bed.show { AttachmentImage("Receipt photo", onRemove = { removed++ }) { Box(Modifier.size(44.dp).background(Color.Gray)) } }
        rule.onNode(hasContentDescription("Receipt photo")).assertWidthIsEqualTo(44.dp)
        rule.onNodeWithContentDescription("Remove Receipt photo").performClick()
        assertEquals(1, removed)
    }

    @Test
    fun `records with a live level, the time and the language, and can be discarded or used`() {
        var cancelled = 0
        var done = 0
        bed.show { VoiceRecorder("00:14", listOf(0.2f, 0.6f, 1f, 0.4f), "Bahasa Indonesia", { cancelled++ }, { done++ }, fading = 1) }
        rule.onNode(hasContentDescription("Recording")).assertExists()
        assertEquals(bed.mono, text("00:14").textStyle().fontFamily)
        val bars = rule.onAllNodesWithTag(DS_LEVEL_BAR_TAG)
        bars.assertCountEquals(4)
        val older = bars[0]
        val newest = bars[3]
        assertColor(c(light.text2), older.pixelAtMiddle(rule, 1.5.dp), "settled bar")
        assertColor(c(light.borderStrong), newest.pixelAtMiddle(rule, 1.5.dp), "settling bar")
        assertTrue(bars[2].fetchSemanticsNode().size.height > older.fetchSemanticsNode().size.height, "a louder bar is taller")
        rule.onNodeWithContentDescription("Discard recording").performClick()
        rule.onNodeWithContentDescription("Use recording").performClick()
        assertEquals(1 to 1, cancelled to done)
    }

    @Test
    fun `notes the text came from audio`() {
        bed.show { VoiceTranscribed("0:14") }
        text("transcribed from 0:14 of audio · edit before sending").assertExists()
    }

    @Test
    fun `says a message is too long, by how much, and what to do`() {
        var filed = 0
        bed.show { ComposerLimit("12.480", "10.000", onFile = { filed++ }) }
        assertEquals(c(light.danger), text("12.480 / 10.000").textStyle().color)
        text("Too long for one message.").assertExists()
        text("Send as a file instead", false).performClick()
        assertEquals(1, filed)
    }
}

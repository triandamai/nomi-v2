package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.chat.c
import ai.nomi.designsystem.ds.chat.light
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.IconGlyph
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.layout.Column
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.test.click
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.hasAnyDescendant
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isFocusable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals
import kotlin.test.assertTrue
import org.junit.Rule

/**
 * Thread -> files (frontend-new `thread/files.svelte.test.ts`): the composer's chips, the fix line and the menu of models that can see,
 * the files of a sent message, and the viewers. Rulings: a computed style is the style the text was laid out with; `role=menuitem`
 * is a pressable row, `role=link` with an `href` is a callback (the app has no URL to hand the system); a picture has no loader, so
 * its frame is what is drawn; `outline` is the stroke the pixel leaves on the chip's ground. Not here (other tasks' pieces): the
 * web's `ChatComposer with files` (2) and `PhoneComposer with files` (1) cases.
 */
@OptIn(ExperimentalTestApi::class)
class FilesTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun named(label: String) = rule.onNodeWithContentDescription(label)
    private fun text(value: String) = rule.onNodeWithText(value, useUnmergedTree = true)
    private fun pressable(label: String) = rule.onNode(hasClickAction() and hasText(label, substring = true))
    private fun group(name: String) = rule.onNode(hasContentDescription(name) and isFocusable())
    private fun SemanticsNodeInteraction.rect() = fetchSemanticsNode().boundsInRoot
    private fun Float.inDp(): Float = with(rule.density) { toDp().value }
    private fun SemanticsNodeInteraction.width(): Dp = rect().width.inDp().dp
    private fun SemanticsNodeInteraction.height(): Dp = rect().height.inDp().dp
    private fun assertDp(expected: Float, actual: Float, what: String) = assertTrue(abs(expected - actual) <= 0.6f, "$what: expected $expected, was $actual")
    private val ground = c(light.bg)

    private val picture = "https://example.test/struk.jpg"
    private val groups = listOf(
        VisionGroup("Your keys", listOf(VisionModel("k1", "claude-sonnet", "Anthropic · reads images"))),
        VisionGroup("Nomi credits", listOf(VisionModel("n1", "gemini-flash", "Nomi credits · reads images"))),
    )

    // ComposerFile

    @Test
    fun `a failed upload says why in danger, with Retry and Remove, padded 6 8 6 10 in the danger stroke`() {
        var retried = 0
        var removed = 0
        bed.show { ComposerFile("bca-oct-2026.pdf", FileStatus.Failed, "Upload failed · connection lost", onRetry = { retried++ }, onRemove = { removed++ }) }
        val box = rule.onNodeWithTag(FILE_CHIP_BOX_TAG).rect()
        // The icon is 16 with 10 after it, so the name starts 10 + 16 + 10 in; the actions end 2 inside their 8.
        assertDp(10f + 16f + 10f, (text("bca-oct-2026.pdf").rect().left - box.left).inDp(), "left")
        assertDp(6f, (text("bca-oct-2026.pdf").rect().top - box.top).inDp(), "top")
        assertDp(6f, (box.bottom - text("Upload failed · connection lost").rect().bottom).inDp(), "bottom")
        assertDp(8f + 2f, (box.right - text("Remove").rect().right).inDp(), "right")
        val node = rule.onNodeWithTag(FILE_CHIP_BOX_TAG)
        val fill = c(light.dangerBg).compositeOver(ground)
        assertColor(fill, node.pixelAt(rule, 3.dp, node.height() / 2), "ground")
        assertColor(c(light.dangerBorder).compositeOver(fill), node.pixelAt(rule, node.width() / 2, 0.5.dp), "stroke")
        assertEquals(c(light.danger), text("Upload failed · connection lost").textStyle().color)
        named("Retry bca-oct-2026.pdf").performClick()
        assertEquals(1, retried)
        named("Remove bca-oct-2026.pdf").performClick()
        assertEquals(1, removed)
    }

    @Test
    fun `on a phone a failed chip offers its sheet in place of the actions`() {
        var more = 0
        bed.show { ComposerFile("bca-oct-2026.pdf", FileStatus.Failed, "Upload failed · connection lost", phone = true, onRetry = {}, onRemove = {}, onMore = { more++ }) }
        named("Retry bca-oct-2026.pdf").assertDoesNotExist()
        named("Retry or remove bca-oct-2026.pdf").performClick()
        assertEquals(1, more)
    }

    @Test
    fun `a refused file has Remove only, and Backspace on the focused chip removes it`() {
        var removed = 0
        bed.show { ComposerFile("kasir-setup.dmg", FileStatus.Rejected, ".dmg files can’t be read", onRemove = { removed++ }) }
        rule.onAllNodes(SemanticsMatcher("a Retry") { it.config.getOrNull(SemanticsProperties.ContentDescription)?.any { text -> text.startsWith("Retry") } == true }).assertCountEquals(0)
        group("kasir-setup.dmg").requestFocus()
        group("kasir-setup.dmg").performKeyInput { pressKey(Key.Backspace) }
        assertEquals(1, removed)
        group("kasir-setup.dmg").performKeyInput { pressKey(Key.Delete) }
        assertEquals(2, removed)
    }

    @Test
    fun `a picture the model can’t see shows its thumb and the warning in the warning colour`() {
        bed.show { ComposerFile("struk-belanja-nov.jpg", FileStatus.Warning, "deepseek-v3 can’t see images", thumb = picture, onRemove = {}) }
        val box = rule.onNodeWithTag(FILE_CHIP_BOX_TAG)
        assertColor(c(light.warningBg).compositeOver(ground), box.pixelAt(rule, 3.dp, box.height() / 2), "ground")
        assertEquals(c(light.warning), text("deepseek-v3 can’t see images").textStyle().color)
        assertEquals(28.dp, rule.onNodeWithTag(FILE_THUMB_TAG).width())
    }

    @Test
    fun `uploading and ready are the design system’s own chips`() {
        bed.show { ComposerFile("bca-oct-2026.pdf", FileStatus.Uploading, "Uploading again · 0% · 0 of 5 MB", progress = 0f, onRemove = {}) }
        rule.onNode(SemanticsMatcher("a progress bar at 0") { it.config.getOrNull(SemanticsProperties.ProgressBarRangeInfo)?.current == 0f }).assertExists()
        text("Uploading again · 0% · 0 of 5 MB").assertExists()
        named("Cancel upload of bca-oct-2026.pdf").assertExists()
    }

    @Test
    fun `an upload with no byte count turns a spinner and draws no bar it can't fill`() {
        bed.show { ComposerFile("mutasi-bca-okt-2026.pdf", FileStatus.Uploading, "Uploading · 4,2 MB", onRemove = {}) }
        rule.onNode(SemanticsMatcher("a progress bar") { it.config.getOrNull(SemanticsProperties.ProgressBarRangeInfo) != null }).assertDoesNotExist()
        rule.onNodeWithTag(FILE_SPINNER_TAG, useUnmergedTree = true).assertExists()
        text("Uploading · 4,2 MB").assertExists()
        named("Cancel upload of mutasi-bca-okt-2026.pdf").assertExists()
    }

    @Test
    fun `clicking a previewable image or file chip opens its preview without removing it`() {
        var previewed = 0
        var removed = 0
        bed.show {
            Column {
                ComposerFile("struk.jpg", FileStatus.Ready, "JPG · 70 B", thumb = picture, onPreview = { previewed++ }, onRemove = { removed++ })
                ComposerFile("bca-sep-2026.pdf", FileStatus.Ready, "PDF · 4,2 MB", onPreview = { previewed += 10 }, onRemove = { removed += 10 })
            }
        }
        named("Open struk.jpg").performClick()
        assertEquals(listOf(1, 0), listOf(previewed, removed))
        named("Open bca-sep-2026.pdf").performClick()
        assertEquals(listOf(11, 0), listOf(previewed, removed))
        assertTrue(rule.onAllNodes(SemanticsMatcher.expectValue(SemanticsProperties.TestTag, FILE_CHIP_BOX_TAG))[0].width() < 300.dp, "the file chip keeps to its words")
    }

    // ModelFix

    @Test
    fun `says what to do, and takes focus on Switch model as it appears`() {
        var textOnly = 0
        bed.show { ModelFix(onSwitch = {}, onTextOnly = { textOnly++ }, focus = true) }
        text("Switch to a model that can see images, or send your message without the photo.").assertExists()
        pressable("Switch model").assertIsFocused()
        pressable("Send text only").performClick()
        assertEquals(1, textOnly)
    }

    @Test
    fun `on a phone drops your message`() {
        bed.show { ModelFix(onSwitch = {}, onTextOnly = {}, phone = true) }
        text("Switch to a model that can see images, or send without the photo.").assertExists()
    }

    // VisionModelMenu

    @Test
    fun `lists the models that can see, counts the hidden ones, focuses the first and moves with the arrows`() {
        val picked = mutableListOf<String>()
        var closed = 0
        var settings = 0
        bed.show { VisionModelMenu(groups, onPick = { picked += it }, onTextOnly = {}, onClose = { closed++ }, hidden = "deepseek-v3 hidden · can’t see images", onOpenSettings = { settings++ }) }
        pressable("claude-sonnet").assertIsFocused()
        text("deepseek-v3 hidden · can’t see images").assertExists()
        pressable("Models & providers").performClick()
        assertEquals(1, settings)
        pressable("claude-sonnet").requestFocus()
        pressable("claude-sonnet").performKeyInput { pressKey(Key.DirectionDown) }
        rule.waitForIdle()
        pressable("gemini-flash").assertIsFocused()
        pressable("gemini-flash").performKeyInput { pressKey(Key.NumPadEnter) }
        assertEquals(listOf("n1"), picked)
        pressable("gemini-flash").performKeyInput { pressKey(Key.Escape) }
        assertEquals(1, closed)
    }

    @Test
    fun `with no model that can see, says so, focuses Add one, and keeps Send text only`() {
        var textOnly = 0
        bed.show { VisionModelMenu(emptyList(), onPick = {}, onTextOnly = { textOnly++ }, onClose = {}, hidden = "deepseek-v3 and 2 others hidden · can’t see images", onOpenSettings = {}) }
        text("No model here can see images").assertExists()
        pressable("Add one in Models & providers").assertIsFocused()
        pressable("Send text only").performClick()
        assertEquals(1, textOnly)
    }

    @Test
    fun `on a phone is the sheet Switch model, Models that can see images`() {
        bed.show { VisionModelMenu(groups, onPick = {}, onTextOnly = {}, onClose = {}, hidden = "deepseek-v3 hidden · can’t see images", phone = true) }
        named("Switch model").assertExists()
        text("Models that can see images").assertExists()
        pressable("gemini-flash").assertExists()
    }

    @Test
    fun `draws no menu without models`() {
        bed.show { VisionModelMenu(emptyList(), onPick = {}, onTextOnly = {}, onClose = {}) }
        named("Switch model").assertDoesNotExist()
        named("No model here can see images").assertDoesNotExist()
        rule.onAllNodes(hasClickAction()).assertCountEquals(0)
    }

    // FileSheetHeader

    @Test
    fun `names the file in mono and the reason in danger`() {
        var closed = 0
        bed.show { FileSheetHeader("bca-oct-2026.pdf", "Upload failed · connection lost", { closed++ }) }
        assertEquals(bed.mono, text("bca-oct-2026.pdf").textStyle().fontFamily)
        assertEquals(c(light.danger), text("Upload failed · connection lost").textStyle().color)
        named("Close").performClick()
        assertEquals(1, closed)
    }

    // SentFiles

    @Test
    fun `lists a message’s files, 200 wide, each opening when it can`() {
        var opened = 0
        bed.show {
            SentFiles(listOf(SentFileItem("bca-sep-2026.pdf", "PDF · 4,2 MB", onOpen = { opened++ }), SentFileItem("struk.jpg", "JPG · 70 B", image = picture, onOpen = {})))
        }
        // Two files make the grid: 408 wide, so each column is 200.
        assertEquals(200.dp, named("Open bca-sep-2026.pdf").width())
        named("Open bca-sep-2026.pdf").performClick()
        assertEquals(1, opened)
        named("Open struk.jpg").assertExists()
    }

    @Test
    fun `a lone file is 200 wide`() {
        bed.show { SentFiles(listOf(SentFileItem("bca-sep-2026.pdf", "PDF · 4,2 MB", onOpen = {}))) }
        assertEquals(200.dp, named("Open bca-sep-2026.pdf").width())
    }

    @Test
    fun `a private file is its lock and name only, not a button`() {
        bed.show { SentFiles(listOf(SentFileItem("bca-sep-2026.pdf", "PDF · private", locked = true))) }
        text("PDF · private").assertExists()
        rule.onAllNodes(hasClickAction()).assertCountEquals(0)
    }

    @Test
    fun `renders 2 images in a 2-column grid with equal width and height`() {
        bed.show(width = 358.dp) { SentFiles(listOf(SentFileItem("a.jpg", "JPG · 10 KB", image = picture, onOpen = {}), SentFileItem("b.jpg", "JPG · 10 KB", image = picture, onOpen = {})), phone = true) }
        val first = named("Open a.jpg")
        val second = named("Open b.jpg")
        assertEquals(first.width(), second.width())
        assertEquals(first.height(), second.height())
        assertEquals(first.rect().top, second.rect().top)
        assertTrue(first.rect().right <= second.rect().left)
    }

    @Test
    fun `renders 3 images with 2 equal columns on row 1 and full width on row 2`() {
        bed.show(width = 358.dp) {
            SentFiles(
                listOf("a.jpg", "b.jpg", "c.jpg").map { SentFileItem(it, "JPG · 10 KB", image = picture, onOpen = {}) },
                phone = true,
            )
        }
        val list = named("Files sent with this message")
        assertEquals(named("Open a.jpg").width(), named("Open b.jpg").width())
        assertEquals(list.width(), named("Open c.jpg").width())
        assertEquals(named("Open a.jpg").height(), named("Open c.jpg").height())
    }

    // FileNote

    @Test
    fun `is a quiet line in mono, with its icon`() {
        bed.show { FileNote("Sent without struk-belanja-nov.jpg · deepseek-v3 can’t see images", icon = Lucide.Image, mono = true) }
        val style = rule.onNodeWithText("Sent without", substring = true, useUnmergedTree = true).textStyle()
        assertEquals(bed.mono, style.fontFamily)
        assertEquals(c(light.text3), style.color)
    }

    @Test
    fun `or in sans, for a sentence`() {
        bed.show { FileNote("M. kept the files in this reply private. You see their names only.", icon = Lucide.Lock) }
        assertNotEquals(bed.mono, rule.onNodeWithText("M. kept", substring = true, useUnmergedTree = true).textStyle().fontFamily)
    }

    // FileViewer

    @Test
    fun `opening shows the real step and time over a page-shaped skeleton, focus on Close`() {
        var downloaded = 0
        bed.show {
            FileViewer(
                "bca-sep-2026.pdf", "PDF · 12 pages · your attachment", FileViewerStatus.Loading, onClose = {},
                step = "Opening page 1 of 12", elapsed = "0:02", note = "The answer stays usable while this opens.", onDownload = { downloaded++ },
            )
        }
        assertEquals(440.dp, named("bca-sep-2026.pdf").width())
        text("Opening page 1 of 12").assertExists()
        text("· 0:02").assertExists()
        named("Close").assertIsFocused()
        named("Download bca-sep-2026.pdf").performClick()
        assertEquals(1, downloaded)
    }

    @Test
    fun `the error says what happened, its code, and offers Try again and Download, Escape closes`() {
        var retried = 0
        var closed = 0
        bed.show {
            FileViewer(
                "bca-sep-2026.pdf", "PDF · 12 pages · your attachment", FileViewerStatus.Error, onClose = { closed++ },
                error = FileViewerError("Your file is fine and still in this chat. Try again, or download it and open page 1 yourself.", "preview_timeout · 30 s"),
                onDownload = {}, onRetry = { retried++ },
            )
        }
        text("The preview didn’t load").assertExists()
        text("preview_timeout · 30 s").assertExists()
        pressable("Try again").performClick()
        assertEquals(1, retried)
        named("Close").performKeyInput { pressKey(Key.Escape) }
        assertEquals(1, closed)
    }

    @Test
    fun `on a phone is the whole screen`() {
        bed.show(width = 390.dp) { FileViewer("bca-sep-2026.pdf", "PDF · 12 pages · yours", FileViewerStatus.Loading, onClose = {}, step = "Opening page 1 of 12", elapsed = "0:01", onDownload = {}, phone = true) }
        assertEquals(390.dp, named("bca-sep-2026.pdf").width())
    }

    @Test
    fun `draws the text it was given, and the can’t preview state without it`() {
        bed.show { FileViewer("notes.txt", "TXT · 1 KB", FileViewerStatus.Ready, onClose = {}, text = "hello page") }
        text("hello page").assertExists()
        text("The preview didn’t load").assertDoesNotExist()
    }

    @Test
    fun `says the preview didn’t load when a ready file has no text`() {
        bed.show { FileViewer("notes.txt", "TXT · 1 KB", FileViewerStatus.Ready, onClose = {}, text = null) }
        text("The preview didn’t load").assertExists()
    }

    // PhotoViewer

    @Test
    fun `zooms, downloads and closes on Escape, saying so`() {
        var closed = 0
        bed.show { PhotoViewer("struk.jpg", "JPG · 1,8 MB · your attachment", picture, "1 of 1 photo in this message", onClose = { closed++ }, onDownload = {}) }
        named("Close").assertIsFocused()
        text("100%").assertExists()
        named("Zoom in").performClick()
        text("125%").assertExists()
        text("esc closes").assertExists()
        named("Close").performKeyInput { pressKey(Key.Escape) }
        assertEquals(1, closed)
    }

    // gate 3

    @Test
    fun `every chip is drawn 43 high, a 44 target is the hit area and never a bigger chip`() {
        bed.show {
            Column {
                ComposerFile("bca-sep-2026.pdf", FileStatus.Ready, "PDF · 4,2 MB", onRemove = {})
                ComposerFile("bca-oct-2026.pdf", FileStatus.Failed, "Upload failed · connection lost", phone = true, onRetry = {}, onRemove = {}, onMore = {})
                ComposerFile("kasir-setup.dmg", FileStatus.Rejected, ".dmg files can’t be read", onRemove = {})
            }
        }
        rule.onAllNodes(SemanticsMatcher.expectValue(SemanticsProperties.TestTag, FILE_CHIP_BOX_TAG)).assertCountEquals(3)
        (0 until 3).forEach { index ->
            val box = rule.onAllNodes(SemanticsMatcher.expectValue(SemanticsProperties.TestTag, FILE_CHIP_BOX_TAG))[index]
            assertDp(43f, box.height().value, "chip $index")
        }
        assertEquals(24.dp, named("Retry or remove bca-oct-2026.pdf").height())
    }

    @Test
    fun `the phone fix line’s pills are 32 high, 13 medium`() {
        bed.show { ModelFix(onSwitch = {}, onTextOnly = {}, phone = true) }
        listOf("Switch model", "Send text only").forEach { label ->
            assertEquals(32.dp, pressable(label).height())
            val style = text(label).textStyle()
            assertEquals(listOf(13.sp, 500), listOf(style.fontSize, style.fontWeight?.weight))
        }
    }

    @Test
    fun `the phone sheet focuses the first model, not Close`() {
        bed.show { VisionModelMenu(groups.drop(1), onPick = {}, onTextOnly = {}, onClose = {}, phone = true) }
        rule.waitForIdle()
        pressable("gemini-flash").assertIsFocused()
    }

    @Test
    fun `with none, the sheet focuses Add one, and Send text only has no icon`() {
        bed.show { VisionModelMenu(emptyList(), onPick = {}, onTextOnly = {}, onClose = {}, hidden = "deepseek-v3 hidden · can’t see images", onOpenSettings = {}, phone = true) }
        rule.waitForIdle()
        pressable("Add one in Models & providers").assertIsFocused()
        rule.onNode(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button) and hasAnyDescendant(hasText("Send text only")), useUnmergedTree = true)
            .assert(SemanticsMatcher("has no icon") { node -> node.children.none { IconGlyph in it.config } })
    }

    @Test
    fun `the viewer error’s Try again puts its label before its icon`() {
        bed.show {
            FileViewer("a.pdf", "PDF", FileViewerStatus.Error, onClose = {}, error = FileViewerError("x", "preview_timeout · 30 s"), onDownload = {}, onRetry = {})
        }
        val label = text("Try again").rect()
        val glyph = rule.onNode(SemanticsMatcher("the button's icon") { IconGlyph in it.config && it.config[IconGlyph] === Lucide.RotateCcw }, useUnmergedTree = true).rect()
        assertTrue(label.left < glyph.left, "label ${label.left} before icon ${glyph.left}")
    }

    @Test
    fun `grows a phone’s fix pills to 44 on a finger`() {
        bed.show(coarsePointer = true) { ModelFix(onSwitch = {}, onTextOnly = {}, phone = true) }
        assertEquals(44.dp, pressable("Switch model").height())
    }

    @Test
    fun `writes a file the way the pen does`() {
        assertEquals("PDF · 4,2 MB", ThreadFile("bca-sep-2026.pdf", 4_404_019, "application/pdf", null).meta())
        assertEquals("JPG · 70 B", ThreadFile("struk.jpg", 70, "image/jpeg", "https://example.test/x").meta())
        assertEquals("18 KB", formatFileSize(18 * 1024))
        assertEquals("15 MB", formatFileSize(15L * 1024 * 1024))
        assertTrue(ThreadFile("struk.jpg", 70, "image/jpeg", null).isImage)
    }

    @Test
    fun `keeps every chip 43 high on a finger and still takes a tap outside the drawn button`() {
        var removed = 0
        var more = 0
        bed.show(coarsePointer = true) {
            Column {
                ComposerFile("kasir-setup.dmg", FileStatus.Rejected, ".dmg files can’t be read", onRemove = { removed++ })
                ComposerFile("bca-oct-2026.pdf", FileStatus.Failed, "Upload failed · connection lost", phone = true, onRetry = {}, onRemove = {}, onMore = { more++ })
                ComposerFile("bca-sep-2026.pdf", FileStatus.Ready, "PDF · 4,2 MB", onRemove = {})
            }
        }
        val boxes = rule.onAllNodes(SemanticsMatcher.expectValue(SemanticsProperties.TestTag, FILE_CHIP_BOX_TAG))
        (0 until 3).forEach { assertDp(43f, boxes[it].height().value, "chip $it on a finger") }
        val remove = named("Remove kasir-setup.dmg")
        assertTrue(remove.height() < 30.dp, "the button is drawn small")
        remove.performTouchInput { click(Offset(width / 2f, -10.dp.toPx())) }
        assertEquals(1, removed)
        named("Retry or remove bca-oct-2026.pdf").performTouchInput { click(Offset(-10.dp.toPx(), height / 2f)) }
        assertEquals(1, more)
    }

    @Test
    fun `a previewable file chip stays as wide as its words`() {
        bed.show { ComposerFile("bca-sep-2026.pdf", FileStatus.Ready, "PDF · 4,2 MB", onPreview = {}, onRemove = {}) }
        assertTrue(rule.onNodeWithTag(FILE_CHIP_BOX_TAG).width() < 300.dp)
    }

    @Test
    fun `draws a picture’s remove badge 20 and takes a finger outside it`() {
        var removed = 0
        bed.show(coarsePointer = true) { ComposerFile("struk.jpg", FileStatus.Ready, "JPG · 70 B", thumb = picture, onPreview = {}, onRemove = { removed++ }) }
        val badge = named("Remove struk.jpg")
        assertEquals(20.dp, badge.width())
        badge.performTouchInput { click(Offset(width + 10.dp.toPx(), height / 2f)) }
        assertEquals(1, removed)
    }

    @Test
    fun `clips the zoomed photo to its stage`() {
        bed.show { PhotoViewer("struk.jpg", "JPG", picture, "1 of 1 photo", onClose = {}) }
        repeat(4) { named("Zoom in").performClick() }
        text("200%").assertExists()
        val header = named("Close").fetchSemanticsNode().boundsInWindow
        val photo = rule.onNode(SemanticsMatcher("the photo") { it.config.getOrNull(SemanticsProperties.Role) == Role.Image }).fetchSemanticsNode().boundsInWindow
        assertTrue(photo.top >= header.bottom, "photo top ${photo.top} under the header ${header.bottom}")
    }
}

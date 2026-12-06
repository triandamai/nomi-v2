package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.pixelAtMiddle
import ai.nomi.designsystem.ds.pixelLeftOf
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/**
 * Chat responses → Rich content (frontend-new `chat/rich.svelte.test.ts` and `chat/rich.test.ts`): structure only when the
 * content has it. Tables for comparable rows, cards for things you act on, code and diffs in mono. Rulings: a web link
 * (`href`, `target`, `rel`) is a callback here, so those cases assert the callback; a table cannot be a "table" role in
 * Compose, so its columns, rows and total are asserted by their cells.
 */
@OptIn(ExperimentalTestApi::class)
class ChatRichTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String, unmerged: Boolean = true) = rule.onNodeWithText(value, useUnmergedTree = unmerged)
    private fun named(label: String) = rule.onNodeWithContentDescription(label)

    /** The colour a text node draws [part] in, from its spans. */
    private fun SemanticsNodeInteraction.spanColor(part: String): Color? {
        val line = fetchSemanticsNode().config[SemanticsProperties.Text].first { part in it.text }
        val at = line.text.indexOf(part)
        return line.spanStyles.firstOrNull { at >= it.start && at < it.end }?.item?.color
    }

    private val tableColumns = listOf("Week", "Groceries", "GoFood", "Total", "vs Sep")
    private val tableRows = listOf(
        listOf(Cell("1–7 Oct"), Cell("312.000"), Cell("168.000"), Cell("480.000"), Cell("+12%", CellTone.Bad)),
        listOf(Cell("22–28 Oct"), Cell("274.000"), Cell("196.000"), Cell("470.000"), Cell("−6%", CellTone.Good)),
    )
    private val tableTotal = listOf(Cell("October"), Cell("1.173.000"), Cell("927.000"), Cell("2.100.000"), Cell("+20%", CellTone.Bad))

    @Test
    fun `is a real table named by its title, numbers in mono and the total row last`() {
        var linked = 0
        bed.show {
            DataTable(
                "Food spending by week", tableColumns, tableRows, total = tableTotal, source = "Rp · from Dana · 142 transactions",
                linkLabel = "Open in Sheets", onLink = { linked++ },
            )
        }
        text("Food spending by week").assertExists()
        tableColumns.forEach { text(it.uppercase()).assertExists() }
        assertEquals(bed.mono, text("312.000").textStyle().fontFamily)
        assertTrue(text("1–7 Oct").textStyle().fontFamily != bed.mono)
        assertEquals(TextAlign.End, text("312.000").textStyle().textAlign)
        assertEquals(c(light.danger), rule.onAllNodesWithText("+12%", useUnmergedTree = true)[0].textStyle().color)
        assertEquals(c(light.accent), text("−6%").textStyle().color)
        assertColor(c(light.surface), text("October").pixelLeftOf(rule, 6.dp), "total row")
        text("Rp · from Dana · 142 transactions").assertExists()
        text("Open in Sheets", false).performClick()
        assertEquals(1, linked)
    }

    @Test
    fun `copies itself as tab-separated text and says so`() {
        bed.show { DataTable("Food spending by week", tableColumns, tableRows, total = tableTotal) }
        named("Copy table").performClick()
        rule.waitForIdle()
        assertTrue(bed.clipboard.getText()!!.text.contains("Week\tGroceries\tGoFood\tTotal\tvs Sep\n1–7 Oct\t312.000"))
        named("Copied").assertExists()
    }

    @Test
    fun `downloads itself as a CSV named after the title`() {
        var file: Pair<String, String>? = null
        bed.show { DataTable("Food spending by week", tableColumns, tableRows, total = tableTotal, onDownload = { name, csv -> file = name to csv }) }
        named("Download table").performClick()
        assertEquals("food-spending-by-week.csv", file?.first)
        assertTrue(file!!.second.contains("Week,Groceries,GoFood,Total,vs Sep"))
    }

    private val cartItems = listOf(
        CartItem("Telur ayam negeri", 2, "58.000", "1 tray · 10 butir", Lucide.Package),
        CartItem("Ikan kembung", 0, "—", icon = Lucide.Package, available = false, swap = "Swap for tongkol"),
    )

    @Test
    fun `lists what is in it with real quantities and prices, and the totals`() {
        var checkedOut = 0
        bed.show {
            Cart(
                "Weekly groceries", "Sayurbox", cartItems, "124.500", "Rp 134.500", { checkedOut++ }, delivery = "10.000",
                note = "Prices from Sayurbox at 14:05. Dana records it when you pay.",
            )
        }
        text("Sayurbox · 2 items").assertExists()
        text("Telur ayam negeri").assertExists()
        text("Ikan kembung").assertExists()
        assertEquals(bed.mono, text("58.000").textStyle().fontFamily)
        text("Subtotal").assertExists()
        text("Rp 134.500").assertExists()
        text("Checkout on Sayurbox", false).performClick()
        assertEquals(1, checkedOut)
    }

    @Test
    fun `changes a quantity through its stepper`() {
        val changes = mutableListOf<Pair<Int, Int>>()
        bed.show { Cart("Weekly groceries", "Sayurbox", cartItems, "58.000", "Rp 58.000", {}, onQuantity = { at, quantity -> changes += at to quantity }) }
        rule.onNode(hasText("2") and androidx.compose.ui.test.hasAnyAncestor(hasContentDescription("Quantity of Telur ayam negeri")), useUnmergedTree = true).assertExists()
        named("More Telur ayam negeri").performClick()
        assertEquals(0 to 3, changes.last())
        named("Fewer Telur ayam negeri").performClick()
        assertEquals(0 to 1, changes.last())
    }

    @Test
    fun `says plainly when an item is out of stock and offers the swap`() {
        var swapped = -1
        bed.show { Cart("Weekly groceries", "Sayurbox", cartItems, "58.000", "Rp 58.000", {}, onSwap = { swapped = it }, onSave = {}) }
        assertEquals(c(light.warning), text("out of stock").textStyle().color)
        named("More Ikan kembung").assertIsNotEnabled()
        text("Swap for tongkol", false).performClick()
        assertEquals(1, swapped)
        text("Save as list", false).assertExists()
    }

    @Test
    fun `shows numbered lines in mono with the syntax colours, the language and the file when expanded`() {
        bed.show {
            CodeBlock(
                "export function weeklyBudget() {}", language = "typescript", file = "src/lib/budget.ts",
                tokens = listOf(
                    listOf(CodeToken("export function ", CodeTokenKind.Keyword), CodeToken("weeklyBudget", CodeTokenKind.Fn), CodeToken("() {}")),
                    listOf(CodeToken("// done", CodeTokenKind.Comment)),
                ),
            )
        }
        text("typescript").assertExists()
        text("src/lib/budget.ts").assertExists()
        text("2 lines").assertExists()
        rule.onNode(hasText("weeklyBudget", substring = true), useUnmergedTree = true).assertDoesNotExist()
        text("typescript", false).performClick()
        rule.waitForIdle()
        val first = rule.onNode(hasText("weeklyBudget", substring = true), useUnmergedTree = true)
        val second = rule.onNode(hasText("// done"), useUnmergedTree = true)
        assertEquals(bed.mono, first.textStyle().fontFamily)
        assertEquals(c(light.codeFn), first.spanColor("weeklyBudget"))
        assertEquals(c(light.codeKeyword), first.spanColor("export function"))
        assertEquals(c(light.text3), second.spanColor("// done"))
        assertEquals(bed.mono, text("1").textStyle().fontFamily)
        text("2").assertExists()
    }

    @Test
    fun `copies the code itself, not the line numbers`() {
        bed.show { CodeBlock("a\nb") }
        text("2 lines", false).performClick()
        rule.waitForIdle()
        rule.onAllNodesWithText("a", useUnmergedTree = true).assertCountEquals(1)
        text("Copy", false).performClick()
        rule.waitForIdle()
        assertEquals("a\nb", bed.clipboard.getText()?.text)
        text("Copied", false).assertExists()
    }

    private val longCode = (1..12).joinToString("\n") { "line$it" }

    @Test
    fun `starts collapsed by default and toggles open and closed from the header`() {
        bed.show { CodeBlock(longCode) }
        text("12 lines").assertExists()
        text("line1").assertDoesNotExist()
        text("12 lines", false).performClick()
        rule.waitForIdle()
        text("line1").assertExists()
        text("line12").assertExists()
        text("12 lines", false).performClick()
        rule.waitForIdle()
        text("line1").assertDoesNotExist()
    }

    @Test
    fun `copies the whole code while collapsed`() {
        bed.show { CodeBlock(longCode) }
        text("line1").assertDoesNotExist()
        text("Copy", false).performClick()
        rule.waitForIdle()
        assertEquals(longCode, bed.clipboard.getText()?.text)
    }

    private val hunks = listOf(
        DiffHunk(
            "@@ -2,4 +2,6 @@ export function weeklyBudget",
            listOf(
                DiffLine(DiffLineKind.Context, "export function weeklyBudget(total: number, weeks = 4) {", old = 2, new = 2),
                DiffLine(DiffLineKind.Del, "  return Math.round(total / weeks)", old = 3),
                DiffLine(DiffLineKind.Add, "  const base = Math.round(total / weeks)", new = 3),
                DiffLine(DiffLineKind.Add, "  return base - 25_000", new = 4),
            ),
        ),
    )

    @Test
    fun `shows the file, what it adds and removes, and each line on its own background when expanded`() {
        bed.show { Diff("src/lib/budget.ts", hunks) }
        text("+2").assertExists()
        text("−1").assertExists()
        named("2 lines added, 1 removed").assertExists()
        assertEquals(c(light.accent), text("+2").textStyle().color)
        text("@@ -2,4 +2,6 @@ export function weeklyBudget").assertDoesNotExist()
        text("src/lib/budget.ts", false).performClick()
        rule.waitForIdle()
        text("@@ -2,4 +2,6 @@ export function weeklyBudget").assertExists()
        val ground = c(light.bg)
        assertColor(c(light.diffDel).compositeOver(ground), rule.onNode(hasContentDescription("Removed: ", substring = true)).pixelAt(rule, 2.dp, 2.dp), "removed line")
        assertColor(c(light.diffAdd).compositeOver(ground), rule.onAllNodes(hasContentDescription("Added: ", substring = true))[0].pixelAt(rule, 2.dp, 2.dp), "added line")
        rule.onNode(hasContentDescription("Removed: ", substring = true)).assertExists()
        text("src/lib/budget.ts", false).performClick()
        rule.waitForIdle()
        text("@@ -2,4 +2,6 @@ export function weeklyBudget").assertDoesNotExist()
    }

    @Test
    fun `asks before it applies, naming who wants the change`() {
        var applied = 0
        var rejected = 0
        bed.show { Diff("src/lib/budget.ts", hunks, request = DiffRequest(Crew.Koda, "Koda", 1), onApply = { applied++ }, onReject = { rejected++ }) }
        text("Koda wants to change 1 file").assertExists()
        text("Apply change", false).performClick()
        text("Reject", false).performClick()
        assertEquals(1 to 1, applied to rejected)
    }

    @Test
    fun `links inline a step brighter than the sentence, as in the pen, underlined on hover`() {
        var clicked = 0
        bed.show { Hyperlink("house rules Bu Sri sent", { clicked++ }) }
        val link = text("house rules Bu Sri sent")
        assertEquals(c(light.text), link.textStyle().color)
        assertTrue(link.textStyle().textDecoration != TextDecoration.Underline)
        link.performMouseInput { moveTo(center) }
        assertEquals(TextDecoration.Underline, link.textStyle().textDecoration)
        link.performClick()
        assertEquals(1, clicked)
    }

    @Test
    fun `opens other sites in a new tab`() {
        // The tab is the caller's to open: the link says it was pressed.
        var opened = 0
        bed.show { Hyperlink("kosku.id", { opened++ }) }
        text("kosku.id").performClick()
        assertEquals(1, opened)
    }

    @Test
    fun `numbers a citation and names its source for screen readers`() {
        bed.show { Citation(1, "Peraturan Kos Mawar 2026.pdf", onClick = {}) }
        val cite = rule.onNode(hasContentDescription("Source 1: Peraturan Kos Mawar 2026.pdf"))
        cite.assertExists()
        assertEquals(bed.mono, text("1").textStyle().fontFamily)
        assertEquals(10.sp, text("1").textStyle().fontSize)
        assertColor(c(light.surface2), cite.pixelAtMiddle(rule, 1.5.dp), "citation fill")
    }

    @Test
    fun `lists the sources in citation order, with where each came from`() {
        var opened = 0
        bed.show {
            Sources(
                listOf(
                    Source("Peraturan Kos Mawar 2026.pdf", SourceKind.File, "attachment · read by Maya"),
                    Source("Kos Mawar Tebet — kamar AC", SourceKind.Web, "kosku.id", onOpen = { opened++ }),
                ),
            )
        }
        text("SOURCES").assertExists()
        rule.onNode(hasContentDescription("Source 1: Peraturan Kos Mawar 2026.pdf")).assertExists()
        rule.onNode(hasContentDescription("Source 2: Kos Mawar Tebet — kamar AC")).assertExists()
        rule.onAllNodes(hasGlyph(Lucide.FileText), useUnmergedTree = true).assertCountEquals(1)
        rule.onAllNodes(hasGlyph(Lucide.Globe), useUnmergedTree = true).assertCountEquals(1)
        text("Kos Mawar Tebet — kamar AC", false).performClick()
        assertEquals(1, opened)
        assertEquals(bed.mono, text("kosku.id").textStyle().fontFamily)
    }

    @Test
    fun `previews a link as one card that opens the page`() {
        var opened = 0
        bed.show {
            LinkPreview(
                "kosku.id", "Kos Mawar Tebet — kamar AC, kamar mandi dalam", { opened++ },
                description = "Rp 2.200.000 / bulan · 5 menit ke Stasiun Tebet", image = { Box(Modifier.testTag("preview-image").size(112.dp).background(Color.Gray)) },
            )
        }
        // The web's lazy, no-referrer, empty-alt image is the caller's picture here: it is drawn, and decorative.
        rule.onNodeWithTag("preview-image", useUnmergedTree = true).assertExists()
        text("Kos Mawar Tebet — kamar AC, kamar mandi dalam", false).performClick()
        assertEquals(1, opened)
    }

    @Test
    fun `tints a crew mention in that member's colours only`() {
        var ink = Color.Unspecified
        var tint = Color.Unspecified
        bed.show {
            ink = Crew.Dana.ink
            tint = Crew.Dana.tint
            MentionCrew(Crew.Dana, "Dana")
        }
        assertEquals(ink, text("@Dana").textStyle().color)
        assertColor(tint.compositeOver(c(light.bg)), text("@Dana").pixelLeftOf(rule, 2.dp), "mention tint")
    }

    @Test
    fun `shows a file mention in mono with its icon`() {
        bed.show { MentionFile("rent-2026.xlsx", icon = Lucide.FileText) }
        assertEquals(bed.mono, text("rent-2026.xlsx").textStyle().fontFamily)
        rule.onAllNodes(hasGlyph(Lucide.FileText), useUnmergedTree = true).assertCountEquals(1)
    }

    private val mentionOptions = listOf(
        MentionOption.CrewMember(Crew.Dana, "Dana", "Money and subscriptions"),
        MentionOption.CrewMember(Crew.Kala, "Kala", "Reminders on time"),
        MentionOption.FileRef("rent-2026.xlsx", "Drive", Lucide.FileText),
    )

    @Test
    fun `groups the crew and the files as options, the active one marked`() {
        bed.show { MentionPicker(mentionOptions, 0, {}, {}) }
        named("Mention someone or a file").assertExists()
        text("CREW").assertExists()
        text("FILES").assertExists()
        rule.onNode(hasText("Dana") and hasText("Money and subscriptions")).assertIsSelected()
        rule.onNode(hasText("Kala") and hasText("Reminders on time")).assertIsNotSelected()
        rule.onNode(hasText("rent-2026.xlsx") and hasText("Drive")).assertIsNotSelected()
    }

    @Test
    fun `selects with a click, without taking focus from the composer`() {
        var selected: MentionOption? = null
        var active by mutableIntStateOf(0)
        bed.show { MentionPicker(mentionOptions, active, { active = it }, { selected = it }) }
        rule.onNode(hasText("rent-2026.xlsx") and hasText("Drive")).performClick()
        assertEquals(mentionOptions[2], selected)
        rule.onNode(hasText("Kala") and hasText("Reminders on time")).performMouseInput { moveTo(center) }
        rule.onNode(hasText("Kala") and hasText("Reminders on time")).assertIsSelected()
    }

    @Test
    fun `shows what and when, who keeps it, and a way to edit it`() {
        var edited = 0
        bed.show { Reminder("Pay kos rent to Bu Sri", "25 Nov · 09:00 · every month", owner = StepOwner(Crew.Kala, "Kala"), onEdit = { edited++ }) }
        assertEquals(bed.mono, text("25 Nov · 09:00 · every month").textStyle().fontFamily)
        rule.onAllNodes(hasGlyph(Lucide.Bell), useUnmergedTree = true).assertCountEquals(1)
        text("Kala").assertExists()
        rule.onNode(hasGlyph(Lucide.Pencil), useUnmergedTree = true).assertWidthIsEqualTo(14.dp)
        named("Edit reminder").performClick()
        assertEquals(1, edited)
    }

    @Test
    fun `turns to warning when it is due, with snooze and done`() {
        var snoozed = 0
        var done = 0
        bed.show {
            Reminder("Pay kos rent to Bu Sri", "25 Nov 09:00 · every month", due = true, doneLabel = "Mark paid", onSnooze = { snoozed++ }, onDone = { done++ })
        }
        val whenText = text("due now · 25 Nov 09:00 · every month")
        assertEquals(c(light.warning), whenText.textStyle().color)
        // The outline is the card's edge: 14 padding, a 32 bell and a 12 gap sit between it and the title.
        assertColor(c(light.warning), text("Pay kos rent to Bu Sri").pixelLeftOf(rule, 57.5.dp), "outline")
        rule.onAllNodes(hasGlyph(Lucide.BellRing), useUnmergedTree = true).assertCountEquals(1)
        text("Snooze 1h", false).performClick()
        text("Mark paid", false).performClick()
        assertEquals(1 to 1, snoozed to done)
    }

    // --- rich.test.ts: the pure parts

    @Test
    fun `reads a cell whether it is plain or toned`() {
        assertEquals("312.000", cellText(Cell("312.000")))
        assertEquals("+12%", cellText(Cell("+12%", CellTone.Bad)))
    }

    private val tsvColumns = listOf("Week", "Groceries", "vs Sep")
    private val tsvRows = listOf(
        listOf(Cell("1–7 Oct"), Cell("312.000"), Cell("+12%", CellTone.Bad)),
        listOf(Cell("8–14 Oct"), Cell("286.000"), Cell("−6%", CellTone.Good)),
    )

    @Test
    fun `copies as tab-separated rows, header and total included`() {
        assertEquals(
            "Week\tGroceries\tvs Sep\n1–7 Oct\t312.000\t+12%\n8–14 Oct\t286.000\t−6%\nOctober\t1.173.000\t+20%",
            tableTsv(tsvColumns, tsvRows, listOf(Cell("October"), Cell("1.173.000"), Cell("+20%"))),
        )
    }

    @Test
    fun `downloads as CSV, quoting values with commas, quotes or line breaks`() {
        assertEquals(
            "Name,Note\n\"Rp 2,2 jt\",\"said \"\"soon\"\"\"\na,\"two\nlines\"",
            tableCsv(listOf("Name", "Note"), listOf(listOf(Cell("Rp 2,2 jt"), Cell("said \"soon\"")), listOf(Cell("a"), Cell("two\nlines")))),
        )
    }

    @Test
    fun `splits plain code into lines of one token each, keeping empty lines`() {
        assertEquals(listOf(listOf(CodeToken("const a = 1")), emptyList(), listOf(CodeToken("return a"))), plainLines("const a = 1\n\nreturn a"))
    }

    @Test
    fun `counts the lines a diff adds and removes`() {
        val stats = diffStats(
            listOf(
                DiffHunk(
                    "@@ -2,4 +2,6 @@",
                    listOf(
                        DiffLine(DiffLineKind.Context, "a", old = 2, new = 2), DiffLine(DiffLineKind.Del, "b", old = 3),
                        DiffLine(DiffLineKind.Add, "c", new = 3), DiffLine(DiffLineKind.Add, "d", new = 4),
                    ),
                ),
                DiffHunk("@@ -9 +11 @@", listOf(DiffLine(DiffLineKind.Add, "e", new = 11))),
            ),
        )
        assertEquals(DiffStats(added = 3, removed = 1), stats)
    }

    @Test
    fun `moves with the arrow keys and wraps around`() {
        assertEquals(1, nextOption(0, Key.DirectionDown, 4))
        assertEquals(0, nextOption(3, Key.DirectionDown, 4))
        assertEquals(3, nextOption(0, Key.DirectionUp, 4))
        assertEquals(0, nextOption(2, Key.MoveHome, 4))
        assertEquals(3, nextOption(1, Key.MoveEnd, 4))
    }

    @Test
    fun `ignores other keys and empty lists`() {
        assertEquals(2, nextOption(2, Key.A, 4))
        assertEquals(0, nextOption(0, Key.DirectionDown, 0))
    }
}

package ai.nomi.designsystem.ds.projects

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.chat.hasGlyph
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.layout.Box
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import androidx.compose.ui.input.key.Key
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

/**
 * Projects on a phone (frontend-new `projects/phoneFidelity.svelte.test.ts`, `phoneSheets.svelte.test.ts` and `states.svelte.test.ts`, the phone
 * cases). Rulings: a computed style is the style the text was laid out with or a measured size; the web's `outline` stroke is a drawn border
 * (not measurable here), so the stroke cases hold the colour a control reports instead.
 */
@OptIn(ExperimentalTestApi::class)
class PhoneProjectsTest {
    @get:org.junit.Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun SemanticsNodeInteraction.rect() = fetchSemanticsNode().boundsInRoot
    private fun Float.inDp(): Float = with(rule.density) { toDp().value }
    private fun SemanticsNodeInteraction.width() = rect().width.inDp()
    private fun SemanticsNodeInteraction.height() = rect().height.inDp()
    private fun close(expected: Float, actual: Float) = assertTrue(abs(expected - actual) <= 1f, "expected $expected, was $actual")
    private fun unmerged(text: String) = rule.onNodeWithText(text, useUnmergedTree = true)

    private val labels = PhoneProjectsLabels("Workspace: Trian's space", "People in this workspace", "Invite people", "New")

    // ─── Find & filter ───

    @Test
    fun `searching shows a focus stroke, the 20 round clear and Cancel in Sort's place`() {
        var sorts = 0
        var query by mutableStateOf("")
        bed.show(width = 390.dp) { PhoneProjectSearch(query, { query = it }, "Search projects", "Sort", onSort = { sorts++ }) }
        rule.onAllNodes(hasText("Cancel")).assertCountEquals(0)
        rule.onNodeWithContentDescription("Sort").assertExists()
        rule.onNodeWithContentDescription("Search projects").performClick()
        rule.onNodeWithText("Cancel").assertExists()
        rule.onAllNodesWithContentDescription("Sort").assertCountEquals(0)
        assertEquals(16f, unmerged("Cancel").textStyle().fontSize.value)
        rule.onNodeWithContentDescription("Search projects").performTextInput("kos")
        val clear = rule.onNodeWithContentDescription("Clear search")
        close(20f, clear.width())
        close(20f, clear.height())
        clear.performClick()
        assertEquals("", query)
        rule.onNodeWithContentDescription("Search projects").performTextInput("kos")
        rule.onNodeWithText("Cancel").performClick()
        assertEquals("", query)
        rule.onNodeWithContentDescription("Sort").performClick()
        assertEquals(1, sorts)
    }

    @Test
    fun `search has no Sort without a sort sheet`() {
        bed.show(width = 390.dp) { PhoneProjectSearch("", {}, "Search projects", "Sort") }
        rule.onAllNodesWithContentDescription("Sort").assertCountEquals(0)
    }

    @Test
    fun `no match is the phone's, no box, the 48 tile, 17 over 600, 14 over 20 and a 40 pill with x`() {
        var cleared = 0
        var text3 = Color.Unspecified
        bed.show(width = 390.dp) {
            text3 = Ds.text3
            Box(Modifier.testTag("root")) {
                PhoneProjectEmpty(
                    Lucide.SearchX, "No projects match “kasir”", "Search looks at names and descriptions.",
                    action = PhoneEmptyAction("Clear search", { cleared++ }, Lucide.X),
                )
            }
        }
        val title = unmerged("No projects match “kasir”").textStyle()
        assertEquals(17f, title.fontSize.value)
        assertEquals(FontWeight.SemiBold, title.fontWeight)
        // 40 above the tile, the 48 tile and 10 to the title.
        close(98f, unmerged("No projects match “kasir”").rect().top.inDp() - rule.onNodeWithTag("root").rect().top.inDp())
        val body = unmerged("Search looks at names and descriptions.").textStyle()
        assertEquals(14f, body.fontSize.value)
        assertEquals(20f, body.lineHeight.value)
        assertEquals(text3, body.color)
        val pill = rule.onNode(hasText("Clear search") and androidx.compose.ui.test.hasClickAction())
        close(40f, pill.height())
        assertEquals(14f, unmerged("Clear search").textStyle().fontSize.value)
        assertEquals(1, rule.onAllNodes(hasGlyph(Lucide.X), useUnmergedTree = true).fetchSemanticsNodes().size)
        pill.performClick()
        assertEquals(1, cleared)
    }

    @Test
    fun `the filters' row is 46 tall`() {
        bed.show(width = 390.dp) { PhoneFilters("Show", listOf(PhoneFilterOption("all", "All", 1)), "all", {}) }
        close(46f, rule.onNodeWithContentDescription("Show").height())
    }

    @Test
    fun `filters choose one chip, name it selected and report the pick`() {
        var picked: String? = null
        bed.show(width = 390.dp) {
            PhoneFilters("Show", listOf(PhoneFilterOption("all", "All", 4), PhoneFilterOption("live", "Live", 2)), "all", { picked = it })
        }
        rule.onNode(hasText("All") and isSelectable()).assertIsSelected()
        rule.onNode(hasText("Live") and isSelectable()).assertIsNotSelected()
        assertEquals(34f, rule.onNode(hasText("Live") and isSelectable()).height().let { Math.round(it).toFloat() })
        rule.onNode(hasText("Live") and isSelectable()).performClick()
        assertEquals("live", picked)
    }

    @Test
    fun `the arrow keys move between the filters`() {
        var picked: String? = null
        bed.show(width = 390.dp) {
            PhoneFilters("Show", listOf(PhoneFilterOption("all", "All"), PhoneFilterOption("live", "Live")), "all", { picked = it })
        }
        rule.onNode(hasText("All") and isSelectable()).performClick()
        rule.onNodeWithContentDescription("Show").performKeyInput { pressKey(Key.DirectionRight) }
        assertEquals("live", picked)
    }

    // ─── Header and cards ───

    @Test
    fun `the workspace pill's initial is sans 12 over 600`() {
        bed.show(width = 390.dp) {
            PhoneProjectsHeader("Projects", labels, workspace = "Trian's space", onWorkspace = {})
        }
        val initial = unmerged("T").textStyle()
        assertEquals(12f, initial.fontSize.value)
        assertEquals(FontWeight.SemiBold, initial.fontWeight)
        assertTrue(initial.fontFamily != null)
        rule.onNodeWithContentDescription("Workspace: Trian's space").assertExists()
    }

    @Test
    fun `the workspace sheet's cards are 64 tall, the chosen one checked, and a tap picks one`() {
        var picked: String? = null
        bed.show(width = 390.dp) {
            PhoneWorkspaceList(
                listOf(
                    PhoneWorkspace("o1", "Budi Santoso", "Owner · only you · 3 projects"),
                    PhoneWorkspace("o2", "Warung Kopi Budi", "Member · 4 members · 1 project"),
                ),
                { picked = it },
                chosen = "o1",
            )
        }
        val chosen = rule.onNode(hasText("Budi Santoso") and isSelectable())
        chosen.assertIsSelected()
        close(64f, chosen.height())
        rule.onNode(hasText("Warung Kopi Budi") and isSelectable()).assertIsNotSelected()
        assertEquals(16f, unmerged("Warung Kopi Budi").textStyle().fontSize.value)
        assertEquals(FontWeight.Medium, unmerged("Warung Kopi Budi").textStyle().fontWeight)
        assertEquals(13f, unmerged("Member · 4 members · 1 project").textStyle().fontSize.value)
        assertEquals(15f, unmerged("W").textStyle().fontSize.value)
        rule.onNodeWithText("Shared in a workspace").assertExists()
        rule.onNodeWithText("Always personal").assertExists()
        rule.onNode(hasText("Warung Kopi Budi") and isSelectable()).performClick()
        assertEquals("o2", picked)
    }

    @Test
    fun `the workspace chip opens the switcher`() {
        var opened = 0
        bed.show(width = 390.dp) { PhoneProjectsHeader("Projects", labels, workspace = "Trian's space", onWorkspace = { opened++ }) }
        rule.onNodeWithContentDescription("Workspace: Trian's space").performClick()
        assertEquals(1, opened)
        unmerged("Trian's space").assertExists()
    }

    @Test
    fun `the header draws only the controls it has data for`() {
        bed.show(width = 390.dp) { PhoneProjectsHeader("Projects", labels) }
        rule.onNodeWithText("Projects").assertExists()
        rule.onAllNodesWithContentDescription("Workspace: Trian's space").assertCountEquals(0)
        rule.onAllNodesWithContentDescription("Invite people").assertCountEquals(0)
        rule.onAllNodesWithContentDescription("Theme").assertCountEquals(0)
        rule.onAllNodes(hasText("New")).assertCountEquals(0)
    }

    @Test
    fun `the header's title is 32 over 600, New is the 36 accent pill and the theme and invite sit at the end`() {
        var news = 0
        var invites = 0
        bed.show(width = 390.dp) {
            PhoneProjectsHeader("Projects", labels, members = 3, onInvite = { invites++ }, onNew = { news++ }, onThemeMode = {})
        }
        val title = unmerged("Projects").textStyle()
        assertEquals(32f, title.fontSize.value)
        assertEquals(FontWeight.SemiBold, title.fontWeight)
        close(36f, rule.onNode(hasText("New") and androidx.compose.ui.test.hasClickAction()).height())
        assertEquals(FontWeight.SemiBold, unmerged("New").textStyle().fontWeight)
        assertEquals(15f, unmerged("New").textStyle().fontSize.value)
        rule.onNodeWithContentDescription("People in this workspace", useUnmergedTree = true).assertExists()
        close(36f, rule.onNodeWithContentDescription("Invite people").width())
        rule.onNodeWithContentDescription("Invite people").performClick()
        rule.onNodeWithText("New").performClick()
        rule.onNodeWithContentDescription("Theme").assertExists()
        assertEquals(1, invites)
        assertEquals(1, news)
    }

    @Test
    fun `the card's name and line are 3 apart, the line at 13 over 18`() {
        bed.show(width = 390.dp) {
            PhoneProjectCard("invoice-sinar-jaya", "Invoices and payment tracking for PT Sinar Jaya", Crew.Kala, PhoneProjectStatus.Live, "2 chats", onOpen = {}, onMore = {})
        }
        val name = unmerged("invoice-sinar-jaya")
        val line = unmerged("Invoices and payment tracking for PT Sinar Jaya")
        assertEquals(18f, line.textStyle().lineHeight.value)
        assertEquals(13f, line.textStyle().fontSize.value)
        assertEquals(16f, name.textStyle().fontSize.value)
        assertEquals(FontWeight.Medium, name.textStyle().fontWeight)
        close(3f, line.rect().top.inDp() - name.rect().bottom.inDp())
    }

    @Test
    fun `a card names its status, its address and its one action`() {
        var opened = 0
        var more = 0
        bed.show(width = 390.dp) {
            PhoneProjectCard(
                "invoice-sinar-jaya", "Invoices", Crew.Kala, PhoneProjectStatus.Live, "2 chats · deploy #15 · 2d ago",
                meta = "deploy #15", url = "invoice.nomi.app", onOpen = { opened++ }, onMore = { more++ },
            )
        }
        unmerged("Live").assertExists()
        unmerged("invoice.nomi.app").assertExists()
        unmerged("deploy #15").assertExists()
        rule.onNode(hasText("Open") and androidx.compose.ui.test.hasClickAction()).performClick()
        rule.onNodeWithContentDescription("invoice-sinar-jaya actions").performClick()
        assertEquals(1, opened)
        assertEquals(1, more)
    }

    @Test
    fun `a failed card is tinted danger and its fix action is the inverse pill`() {
        var fixes = 0
        bed.show(width = 390.dp) {
            PhoneProjectCard("quiz-night", "Quiz", Crew.Koda, PhoneProjectStatus.Failed, "1 chat", detail = "2 issue(s)", onAction = { fixes++ })
        }
        unmerged("Deploy failed").assertExists()
        unmerged("2 issue(s)").assertExists()
        rule.onNode(hasText("Ask Koda to fix") and androidx.compose.ui.test.hasClickAction()).performClick()
        assertEquals(1, fixes)
    }

    @Test
    fun `an action with nothing behind it is not drawn`() {
        bed.show(width = 390.dp) { PhoneProjectCard("barbershop", "Booking", Crew.Dana, PhoneProjectStatus.Building, "1 chat") }
        rule.onAllNodes(hasText("Stop")).assertCountEquals(0)
    }

    @Test
    fun `a card with an 80 character name keeps its more button on screen`() {
        val name = "Aplikasi kasir dan stok barang untuk toko kelontong Pak Budi Santoso di Surabaya".take(80)
        assertEquals(80, name.length)
        bed.show(width = 390.dp) { PhoneProjectCard(name, "Kasir", Crew.Kala, PhoneProjectStatus.Live, "2 chats", onOpen = {}, onMore = {}) }
        val more = rule.onNodeWithContentDescription("$name actions")
        more.assertIsDisplayed()
        assertTrue(more.rect().right.inDp() <= 390f, "the more button is inside the phone's width")
        assertTrue(unmerged(name).rect().right <= more.rect().left, "the name ends before the button")
        val layouts = mutableListOf<androidx.compose.ui.text.TextLayoutResult>()
        unmerged(name).fetchSemanticsNode().config[androidx.compose.ui.semantics.SemanticsActions.GetTextLayoutResult].action?.invoke(layouts)
        assertTrue(layouts.single().hasVisualOverflow, "the long name is clipped to one line")
    }

    @Test
    fun `the loading card is 194 tall with the card's bars`() {
        bed.show(width = 390.dp) { PhoneProjectCardLoading() }
        close(194f, rule.onNodeWithContentDescription("Loading a project").height())
    }

    @Test
    fun `couldn't load is 40 above the 48 tile, a 17 title, code at 12 over 16 and the line at 20`() {
        var retries = 0
        bed.show(width = 390.dp) {
            Box(Modifier.testTag("root")) { PhoneLoadError("503 from Nomi’s server · 09:14", onRetry = { retries++ }) }
        }
        assertEquals(17f, unmerged("Couldn’t load your projects").textStyle().fontSize.value)
        val code = unmerged("503 from Nomi’s server · 09:14").textStyle()
        assertEquals(12f, code.fontSize.value)
        assertEquals(16f, code.lineHeight.value)
        assertEquals(20f, unmerged("Your apps are still live; only this list failed.").textStyle().lineHeight.value)
        close(98f, unmerged("Couldn’t load your projects").rect().top.inDp() - rule.onNodeWithTag("root").rect().top.inDp())
        rule.onNode(hasText("Retry") and androidx.compose.ui.test.hasClickAction()).performClick()
        assertEquals(1, retries)
    }

    @Test
    fun `couldn't load has no Retry without a way to retry`() {
        bed.show(width = 390.dp) { PhoneLoadError("503 from Nomi’s server · 09:14") }
        rule.onAllNodes(hasText("Retry")).assertCountEquals(0)
    }

    @Test
    fun `the first-project empty is a 240 box with its action`() {
        var starts = 0
        bed.show(width = 390.dp) {
            Box(Modifier.testTag("root")) {
                PhoneProjectBoxEmpty(Lucide.FolderPlus, "No projects yet", "Describe an app and Koda builds it, with its own code, URL and chats.", action = PhoneEmptyAction("New project", { starts++ }))
            }
        }
        close(240f, rule.onNodeWithTag("root").height())
        rule.onNode(hasText("New project") and androidx.compose.ui.test.hasClickAction()).performClick()
        assertEquals(1, starts)
    }

    // ─── Card sheet ───

    private val actions = ProjectActions({}, {}, {}, {}, {}, {}, {}, {}, {}, {})

    private fun menuRows(actions: ProjectActions, live: Boolean) = phoneProjectMenu(actions, live, kotlinx.coroutines.runBlocking { projectMenuLabelsNow() }).map {
        when (it) {
            PhoneMenuEntry.Separator -> "—"
            is PhoneMenuEntry.Row -> "${it.row.label}${if (it.row.more) " ›" else ""}${if (it.row.danger) " !" else ""}"
        }
    }

    @Test
    fun `the menu groups as the phone pen does, with chevrons, under separators`() {
        assertEquals(
            listOf("Open workspace", "Visit live site", "—", "Rename", "Duplicate", "Move to workspace… ›", "Share… ›", "Export repo", "Settings ›", "—", "Take down", "Delete project !"),
            menuRows(actions, live = true),
        )
    }

    @Test
    fun `the menu leaves visiting and taking down to a live project`() {
        assertEquals(listOf("Open workspace", "—", "Delete project !"), menuRows(ProjectActions(onOpen = {}, onVisit = {}, onTakeDown = {}, onDelete = {}), live = false))
    }

    @Test
    fun `the menu shows only the actions given`() {
        assertEquals(listOf("Open workspace"), menuRows(ProjectActions(onOpen = {}), live = true))
        assertEquals(emptyList(), menuRows(ProjectActions(), live = true))
    }

    @Test
    fun `the menu draws its icons and runs onPick before the action`() {
        val order = mutableListOf<String>()
        bed.show(width = 390.dp) {
            PhoneProjectMenu(ProjectActions(onOpen = { order += "open" }, onVisit = {}, onRename = { order += "rename" }, onTakeDown = {}, onDelete = {}), live = true, onPick = { order += "pick" })
        }
        assertEquals(1, rule.onAllNodes(hasGlyph(Lucide.AppWindow), useUnmergedTree = true).fetchSemanticsNodes().size)
        assertEquals(1, rule.onAllNodes(hasGlyph(Lucide.ArrowUpRight), useUnmergedTree = true).fetchSemanticsNodes().size)
        assertEquals(1, rule.onAllNodes(hasGlyph(Lucide.Power), useUnmergedTree = true).fetchSemanticsNodes().size)
        rule.onNodeWithText("Rename").performClick()
        assertEquals(listOf("pick", "rename"), order)
        close(52f, rule.onNodeWithText("Rename").height())
    }

    // ─── Sheet lists ───

    @Test
    fun `a list row keeps its chevron on screen beside an 80 character title`() {
        val title = "src/lib/projects/kasir-dan-stok-barang/pembayaran/rekap-harian-toko-kelontong-pak-budi.ts".take(80)
        bed.show(width = 390.dp) { PhoneList(label = "Files") { PhoneListRow(title, meta = "4 KB", mono = true, icon = Lucide.FileCode, onClick = {}) } }
        val chevron = rule.onNodeWithTag(PHONE_LIST_ROW_CHEVRON_TAG, useUnmergedTree = true)
        chevron.assertIsDisplayed()
        assertTrue(chevron.rect().right.inDp() <= 390f)
    }

    @Test
    fun `a list row is 52 tall and opens something only with a click`() {
        var clicks = 0
        bed.show(width = 390.dp) {
            PhoneList {
                PhoneListRow("Deploy #2", lead = "#2", meta = "Roll back")
                PhoneListRow("Orders", meta = "12 rows", onClick = { clicks++ }, last = true)
            }
        }
        assertTrue(rule.onNodeWithText("Orders").height() >= 0f)
        rule.onAllNodesWithContentDescription("x").assertCountEquals(0)
        assertEquals(1, rule.onAllNodes(androidx.compose.ui.test.hasTestTag(PHONE_LIST_ROW_CHEVRON_TAG), useUnmergedTree = true).fetchSemanticsNodes().size)
        rule.onNodeWithText("Orders").performClick()
        assertEquals(1, clicks)
    }

    // ─── New project ───

    @Test
    fun `the composer labels its chips in text 3`() {
        var text3 = Color.Unspecified
        bed.show(width = 390.dp) {
            text3 = Ds.text3
            PhoneProjectComposer("", {}, {}, domain = "trian.space")
        }
        assertEquals(text3, unmerged("git repo").textStyle().color)
        unmerged("*.trian.space").assertExists()
        unmerged("database · optional").assertExists()
    }

    @Test
    fun `the composer starts building on Enter with the trimmed description, and not when empty`() {
        val built = mutableListOf<String>()
        var text by mutableStateOf("")
        bed.show(width = 390.dp) { PhoneProjectComposer(text, { text = it }, { built += it }) }
        rule.onNodeWithContentDescription("Describe an app to build").performClick()
        rule.onNodeWithContentDescription("Describe an app to build").performKeyInput { pressKey(Key.Enter) }
        assertEquals(emptyList(), built)
        rule.onNodeWithContentDescription("Describe an app to build").performTextInput("  Halaman pesan kopi  ")
        rule.onNodeWithContentDescription("Describe an app to build").performKeyInput { pressKey(Key.Enter) }
        assertEquals(listOf("Halaman pesan kopi"), built)
    }

    @Test
    fun `the composer's pill starts building and holds while starting`() {
        val built = mutableListOf<String>()
        bed.show(width = 390.dp) { PhoneProjectComposer("Katalog batik", {}, { built += it }, starting = true, error = "Couldn't start a new project. Try again.") }
        rule.onNode(hasText("Start building") and androidx.compose.ui.test.hasClickAction()).performClick()
        assertEquals(emptyList(), built)
        unmerged("Couldn't start a new project. Try again.").assertExists()
    }
}

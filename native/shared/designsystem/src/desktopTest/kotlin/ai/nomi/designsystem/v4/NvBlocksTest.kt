package ai.nomi.designsystem.v4

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertHeightIsEqualTo
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class NvBlocksTest {
    @get:Rule val rule = createComposeRule()

    private fun show(
        dark: Boolean = true,
        windowWidth: Dp = 1024.dp,
        boxWidth: Dp? = null,
        content: @Composable () -> Unit,
    ) = rule.setContent {
        CompositionLocalProvider(LocalWindowWidth provides windowWidth) {
            NomiTheme(dark = dark) {
                val mod = if (boxWidth != null) Modifier.width(boxWidth).background(Nv.bg) else Modifier.background(Nv.bg)
                Box(mod) { content() }
            }
        }
    }

    @Test
    fun `thinking timeline toggles and renders steps diffs chips and finished node`() {
        var toggles = 0
        val steps = listOf(
            NvTimelineStep(
                id = "1",
                kind = NvStepKind.Read,
                label = "Read App.svelte",
                detail = "Checked route layout",
            ),
            NvTimelineStep(
                id = "2",
                kind = NvStepKind.Edit,
                label = "Update styles",
                addedLines = 14,
                removedLines = 3,
                chips = listOf("tokens.css", "Card.svelte"),
            ),
        )
        show {
            NvThinkingTimeline(
                summary = "Worked for 4s",
                steps = steps,
                expanded = false,
                onToggle = { toggles++ },
            )
        }
        rule.onNodeWithText("Worked for 4s").assertIsDisplayed().performClick()
        rule.onNodeWithText("Read App.svelte").assertDoesNotExist()
        assertEquals(1, toggles)

        show {
            NvThinkingTimeline(
                summary = "Worked for 4s",
                steps = steps,
                expanded = true,
                onToggle = { toggles++ },
            )
        }
        rule.onNodeWithText("Read App.svelte").assertIsDisplayed()
        rule.onNodeWithText("Checked route layout").assertIsDisplayed()
        rule.onNodeWithText("+14").assertIsDisplayed()
        rule.onNodeWithText("-3").assertIsDisplayed()
        rule.onNodeWithText("tokens.css").assertIsDisplayed()
        rule.onNodeWithText("Card.svelte").assertIsDisplayed()
        rule.onNodeWithText("Finished").assertIsDisplayed()
    }

    @Test
    fun `thinking timeline hides finished node while running`() {
        show {
            NvThinkingTimeline(
                summary = "Thinking…",
                steps = listOf(
                    NvTimelineStep(id = "1", kind = NvStepKind.Think, label = "Planning layout", active = true),
                ),
                expanded = true,
                onToggle = {},
                running = true,
            )
        }
        rule.onNodeWithText("Planning layout").assertIsDisplayed()
        rule.onNodeWithText("Finished").assertDoesNotExist()
    }

    @Test
    fun `starter chips fire onPick on desktop and phone`() {
        val chips = listOf(
            NvStarterChip(id = "pos", label = "Build POS", crew = Crew.Koda, prompt = "Build a POS app"),
            NvStarterChip(id = "tax", label = "Review budget", crew = Crew.Dana),
        )
        var picked: NvStarterChip? = null
        show(windowWidth = 1024.dp) {
            NvStarterChips(chips = chips, onPick = { picked = it })
        }
        rule.onNodeWithText("Build POS").assertIsDisplayed().performClick()
        assertEquals("Build a POS app", picked?.prompt)

        picked = null
        show(windowWidth = 390.dp, boxWidth = 390.dp) {
            NvStarterChips(chips = chips, onPick = { picked = it })
        }
        rule.onNodeWithText("Review budget").assertIsDisplayed().performClick()
        assertEquals("tax", picked?.id)
    }

    @Test
    fun `model picker groups options selects model manages keys and picks reasoning`() {
        val options = listOf(
            NvModelOption("deepseek", "DeepSeek V4 Flash", "Nomi Credits", "Everyday chat", selected = true),
            NvModelOption("gpt5", "GPT-5 Mini", "Your API keys", "Uses OpenAI key", selected = false),
        )
        var chosenModel = ""
        var chosenReasoning = ""
        var managed = 0
        show {
            NvModelPickerContent(
                options = options,
                onSelect = { chosenModel = it },
                reasoning = "Medium",
                onSelectReasoning = { chosenReasoning = it },
                onManageModels = { managed++ },
            )
        }
        rule.onNodeWithText("Nomi Credits").assertIsDisplayed()
        rule.onNodeWithText("Included").assertIsDisplayed()
        rule.onNodeWithText("Your API keys").assertIsDisplayed()
        rule.onNodeWithText("GPT-5 Mini").performClick()
        assertEquals("gpt5", chosenModel)
        rule.onNodeWithText("Manage").performClick()
        assertEquals(1, managed)
        rule.onNodeWithText("Balanced speed").assertIsDisplayed()
        rule.onNodeWithText("High").performClick()
        assertEquals("High", chosenReasoning)
    }

    @Test
    fun `model picker renders empty copy cleanly`() {
        show {
            NvModelPickerContent(options = emptyList(), onSelect = {})
        }
        rule.onNodeWithText("No models to choose from yet.").assertIsDisplayed()
    }

    @Test
    fun `crew row shows role tag status precedence and multi crew cluster`() {
        var clicks = 0
        show {
            NvCrewRow(
                title = "Warung Kopi",
                preview = "Need your call on receipt header",
                crew = listOf(Crew.Koda, Crew.Dana, Crew.Kala),
                timeLabel = "14:04",
                onClick = { clicks++ },
                roleTag = "Builder",
                unreadCount = 3,
                needsYou = true,
                working = true,
                selected = false,
            )
        }
        rule.onNodeWithText("Warung Kopi").assertIsDisplayed().performClick()
        rule.onNodeWithText("Builder").assertIsDisplayed()
        rule.onNodeWithText("14:04").assertIsDisplayed()
        rule.onNodeWithContentDescription("Needs decision", useUnmergedTree = true).assertIsDisplayed()
        rule.onNodeWithContentDescription("Working", useUnmergedTree = true).assertDoesNotExist()
        rule.onNodeWithContentDescription("3 unread", useUnmergedTree = true).assertDoesNotExist()
        assertEquals(1, clicks)

        show(dark = false) {
            NvCrewRow(
                title = "Finance",
                preview = "Monthly summary ready",
                crew = listOf(Crew.Dana),
                timeLabel = "09:12",
                onClick = {},
                unreadCount = 5,
            )
        }
        rule.onNodeWithContentDescription("5 unread", useUnmergedTree = true).assertIsDisplayed()
    }

    @Test
    fun `run state card handles summary and adaptive equal-width mobile footer`() {
        show {
            NvRunStateCard(
                kind = NvRunStateKind.Summary,
                title = "12 earlier messages summarized",
                body = "",
            )
        }
        rule.onNodeWithText("12 earlier messages summarized").assertIsDisplayed()

        var primaryClicks = 0
        var secondaryClicks = 0
        show(windowWidth = 390.dp, boxWidth = 360.dp) {
            NvRunStateCard(
                kind = NvRunStateKind.Failed,
                title = "Could not finish the run",
                body = "Your connection dropped before the last file saved.",
                primaryLabel = "Try again",
                onPrimary = { primaryClicks++ },
                secondaryLabel = "Dismiss",
                onSecondary = { secondaryClicks++ },
                crew = listOf(Crew.Koda),
            )
        }
        val primaryNode = rule.onNodeWithText("Try again").assertIsDisplayed()
        val secondaryNode = rule.onNodeWithText("Dismiss").assertIsDisplayed()
        val pw = primaryNode.fetchSemanticsNode().boundsInRoot.width
        val sw = secondaryNode.fetchSemanticsNode().boundsInRoot.width
        assertTrue(abs(pw - sw) <= 4f, "Expected equal-width footer buttons on mobile, got $pw and $sw")
        primaryNode.performClick()
        secondaryNode.performClick()
        assertEquals(1, primaryClicks)
        assertEquals(1, secondaryClicks)
    }

    @Test
    fun `state banner renders all five kinds`() {
        var retried = 0
        show {
            NvStateBanner(
                kind = NvStateKind.Empty,
                title = "Nothing here yet",
                body = "Start a chat with your crew.",
                actionLabel = "New chat",
                onAction = { retried++ },
            )
        }
        rule.onNodeWithText("Nothing here yet").assertIsDisplayed()
        rule.onNodeWithText("New chat").performClick()
        assertEquals(1, retried)

        show {
            NvStateBanner(kind = NvStateKind.Loading, title = "Loading items")
        }
        rule.onNodeWithContentDescription("Loading items").assertIsDisplayed()

        show {
            NvStateBanner(
                kind = NvStateKind.Error,
                title = "Upload did not finish",
                body = "Try sending the file again.",
                actionLabel = "Retry",
                onAction = { retried++ },
            )
        }
        rule.onNodeWithText("Retry").performClick()
        assertEquals(2, retried)

        show(dark = false) {
            NvStateBanner(kind = NvStateKind.Offline, title = "Offline — changes saved locally")
        }
        rule.onNodeWithText("Offline — changes saved locally").assertIsDisplayed()

        show {
            NvStateBanner(kind = NvStateKind.Cost, title = "Estimated run: 12 credits", actionLabel = "Run", onAction = {})
        }
        rule.onNodeWithText("Estimated run: 12 credits").assertIsDisplayed()
    }

    @Test
    fun `project card renders metadata and adaptive footer actions`() {
        var opened = 0
        var exported = 0
        var menuClicks = 0
        show(boxWidth = 360.dp, windowWidth = 390.dp) {
            NvProjectCard(
                name = "Warung Kopi Menu",
                host = "warung-kopi.nomi.build",
                statusLabel = "Live",
                statusTone = NvBadgeTone.Accent,
                description = "QR ordering and daily sales dashboard.",
                meta = "3 DB tables · 4 versions",
                onOpen = { opened++ },
                onExport = { exported++ },
                onMenu = { menuClicks++ },
            )
        }
        rule.onNodeWithText("Warung Kopi Menu").assertIsDisplayed()
        rule.onNodeWithText("Live").assertIsDisplayed()
        rule.onNodeWithContentDescription("Project options").performClick()
        rule.onNodeWithText("Export").performClick()
        rule.onNodeWithText("Open workspace").performClick()
        assertEquals(1, menuClicks)
        assertEquals(1, exported)
        assertEquals(1, opened)
    }

    @Test
    fun `preview bar switches between desktop 52dp single row and mobile two row`() {
        val tabs = listOf(
            NvSegment("preview", "Preview"),
            NvSegment("code", "Code"),
        )
        var selected = "preview"
        var published = 0
        var tools = 0
        var consoleToggled = 0
        show(windowWidth = 1024.dp, boxWidth = 900.dp) {
            NvPreviewBar(
                tabs = tabs,
                selectedTab = selected,
                onSelectTab = { selected = it },
                title = "Warung Kopi",
                onPublish = { published++ },
                onTools = { tools++ },
                onToggleConsole = { consoleToggled++ },
            )
        }
        rule.onNodeWithText("Preview").assertIsDisplayed()
        rule.onNodeWithText("Publish").assertIsDisplayed().performClick()
        val desktopBarBottom = rule.onNodeWithText("Publish").fetchSemanticsNode().boundsInRoot.bottom
        val desktopBarTop = rule.onNodeWithText("Preview").fetchSemanticsNode().boundsInRoot.top
        assertTrue(desktopBarBottom - desktopBarTop <= with(rule.density) { 52.dp.toPx() })
        assertEquals(1, published)

        show(windowWidth = 390.dp, boxWidth = 390.dp) {
            NvPreviewBar(
                tabs = tabs,
                selectedTab = selected,
                onSelectTab = { selected = it },
                title = "Warung Kopi",
                onPublish = { published++ },
                onTools = { tools++ },
                onToggleConsole = { consoleToggled++ },
                consoleErrors = 2,
            )
        }
        rule.onNodeWithContentDescription("Workspace tools").performClick()
        rule.onNodeWithContentDescription("Toggle console").performClick()
        assertEquals(1, tools)
        assertEquals(1, consoleToggled)
    }

    @Test
    fun `milestone card and build console behave as designed`() {
        var restored = 0
        show {
            NvMilestoneCard(
                version = "v3",
                title = "QRIS dynamic receipt",
                meta = "14:04 · 2.4s",
                current = true,
                onRestore = { restored++ },
            )
        }
        rule.onNodeWithText("Current").assertIsDisplayed()
        rule.onNodeWithText("Restore").performClick()
        assertEquals(1, restored)

        var toggled = 0
        var cleared = 0
        show {
            NvBuildConsole(
                lines = listOf("vite build · compiling 14 modules", "v3 built cleanly · 0 errors"),
                expanded = false,
                onToggle = { toggled++ },
                errorCount = 2,
            )
        }
        rule.onNodeWithText("2 errors").assertIsDisplayed()
        rule.onNode(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Collapsed"))
            .assertHeightIsEqualTo(34.dp)
            .performClick()
        assertEquals(1, toggled)

        show {
            NvBuildConsole(
                lines = listOf("v3 built cleanly · 0 errors"),
                expanded = true,
                onToggle = { toggled++ },
                errorCount = 0,
                onClear = { cleared++ },
            )
        }
        rule.onNodeWithText("v3 built cleanly · 0 errors").assertIsDisplayed()
        rule.onNodeWithText("Clear").performClick()
        assertEquals(1, cleared)
        assertEquals(1, toggled)
    }

    @Test
    fun `tools grid invokes tile share and export actions`() {
        var tileClicks = 0
        var shared = 0
        var exported = 0
        show {
            NvToolsGridContent(
                tiles = listOf(
                    NvToolTile("db", "Database", Lucide.Database, active = true, badge = 2, onClick = { tileClicks++ }),
                    NvToolTile("code", "Code", Lucide.Code, onClick = {}),
                    NvToolTile("deploy", "Deploy", Lucide.Rocket, onClick = {}),
                    NvToolTile("logs", "Logs", Lucide.Terminal, onClick = {}),
                ),
                onShare = { shared++ },
                onExport = { exported++ },
            )
        }
        rule.onNodeWithText("Database").assertIsDisplayed().performClick()
        rule.onNodeWithText("2").assertIsDisplayed()
        rule.onNodeWithText("Share").performClick()
        rule.onNodeWithText("Export").performClick()
        assertEquals(1, tileClicks)
        assertEquals(1, shared)
        assertEquals(1, exported)
    }

    @Test
    fun `settings shell switches layout and selects section`() {
        val sections = listOf(
            NvSettingsSection("general", "General", Lucide.Sliders),
            NvSettingsSection("models", "Models", Lucide.Cpu),
        )
        var selected = "general"
        show(windowWidth = 1024.dp, boxWidth = 860.dp) {
            NvSettingsShell(
                sections = sections,
                selectedId = selected,
                onSelect = { selected = it },
                title = "Settings",
                subtitle = "Manage your workspace",
            ) {
                Text("General body")
            }
        }
        rule.onNodeWithText("General").assertIsSelected()
        rule.onNodeWithText("Models").assertIsNotSelected().performClick()
        rule.onNodeWithText("General body").assertIsDisplayed()
        assertEquals("models", selected)

        show(windowWidth = 390.dp, boxWidth = 390.dp) {
            NvSettingsShell(
                sections = sections,
                selectedId = "models",
                onSelect = { selected = it },
            ) {
                Text("Models body")
            }
        }
        rule.onNodeWithText("Models").assertIsSelected()
        rule.onNodeWithText("Models body").assertIsDisplayed()
    }

    @Test
    fun `setting row plan card and inbox row satisfy touch targets and callbacks`() {
        var rowClicks = 0
        var planClicks = 0
        var checkedToggles = 0
        var inboxOpens = 0
        show(windowWidth = 390.dp, boxWidth = 360.dp) {
            NvSettingRow(
                title = "Notifications",
                hint = "Daily digest at 08:00",
                leadingIcon = Lucide.Bell,
                onClick = { rowClicks++ },
                trailing = { Text("On") },
            )
        }
        rule.onNodeWithText("Notifications").assertIsDisplayed()
        rule.onNodeWithText("Notifications").performClick()
        assertEquals(1, rowClicks)

        show {
            NvPlanCard(
                planName = "Starter plan",
                progress = 1.4f,
                usageLabel = "62% credits used",
                resetLabel = "Resets 1 Oct",
                onClick = { planClicks++ },
            )
        }
        rule.onNodeWithText("Starter plan").assertIsDisplayed()
        rule.onNodeWithText("62% credits used").assertIsDisplayed()
        rule.onNodeWithText("Manage").performClick()
        assertEquals(1, planClicks)

        show(windowWidth = 390.dp, boxWidth = 360.dp) {
            NvInboxRow(
                title = "Approve vendor invoice",
                body = "Warung Kopi coffee beans restock",
                timeLabel = "10:15",
                checked = false,
                onToggleCheck = { checkedToggles++ },
                crew = Crew.Dana,
                onAction = { inboxOpens++ },
                read = false,
            )
        }
        rule.onNodeWithContentDescription("Mark done")
            .assertHeightIsAtLeast(44.dp)
            .performClick()
        rule.onNodeWithText("Open").performClick()
        assertEquals(1, checkedToggles)
        assertEquals(1, inboxOpens)

        show(dark = false) {
            NvInboxRow(
                title = "Completed task",
                timeLabel = "Yesterday",
                checked = true,
                onToggleCheck = {},
                read = true,
            )
        }
        rule.onNodeWithContentDescription("Mark undone").assertIsDisplayed()
    }
}

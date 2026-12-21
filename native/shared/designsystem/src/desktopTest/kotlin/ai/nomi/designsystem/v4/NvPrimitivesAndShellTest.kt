package ai.nomi.designsystem.v4

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.generated.NomiV4Colors
import ai.nomi.designsystem.generated.NomiV4Motion
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue
import org.junit.Rule

class NvPrimitivesAndShellTest {
    @get:Rule val rule = createComposeRule()

    private fun show(
        width: Dp = 1280.dp,
        height: Dp = 800.dp,
        dark: Boolean = false,
        coarsePointer: Boolean = false,
        content: @Composable () -> Unit,
    ) {
        rule.setContent {
            NomiTheme(dark = dark, coarsePointer = coarsePointer, reducedMotion = true) {
                CompositionLocalProvider(LocalWindowWidth provides width) {
                    Box(Modifier.width(width).height(height)) {
                        content()
                    }
                }
            }
        }
    }

    private fun SemanticsNodeInteraction.heightDp(): Float =
        with(rule.density) { fetchSemanticsNode().boundsInRoot.height.toDp().value }

    private fun SemanticsNodeInteraction.widthDp(): Float =
        with(rule.density) { fetchSemanticsNode().boundsInRoot.width.toDp().value }

    private fun SemanticsNodeInteraction.textStyle(): TextStyle {
        val out = mutableListOf<TextLayoutResult>()
        fetchSemanticsNode().config[SemanticsActions.GetTextLayoutResult].action?.invoke(out)
        return out.single().layoutInput.style
    }

    private fun hasRole(role: Role) = SemanticsMatcher.expectValue(SemanticsProperties.Role, role)

    @Test
    fun `nv tokens expose generated light and dark palettes and motion values`() {
        var darkBg = Color.Unspecified
        var darkAccent = Color.Unspecified
        var darkFlag = false
        var darkWash = 0f
        var lightBg = Color.Unspecified
        var lightAccent = Color.Unspecified
        var lightFlag = true
        var lightWash = 0f

        rule.setContent {
            NomiTheme(dark = true, reducedMotion = true) {
                darkBg = Nv.bg
                darkAccent = Nv.accent
                darkFlag = Nv.dark
                darkWash = Nv.auraWashOpacity
            }
            NomiTheme(dark = false, reducedMotion = true) {
                lightBg = Nv.bg
                lightAccent = Nv.accent
                lightFlag = Nv.dark
                lightWash = Nv.auraWashOpacity
            }
        }

        assertEquals(Color(NomiV4Colors.dark.bg), darkBg)
        assertEquals(Color(NomiV4Colors.dark.accent), darkAccent)
        assertEquals(true, darkFlag)
        assertEquals(NomiV4Colors.dark.auraWashOpacity, darkWash)
        assertEquals(Color(NomiV4Colors.light.bg), lightBg)
        assertEquals(Color(NomiV4Colors.light.accent), lightAccent)
        assertEquals(false, lightFlag)
        assertEquals(NomiV4Colors.light.auraWashOpacity, lightWash)
        assertEquals(NomiV4Motion.fastMs, NvMotion.fastMs)
        assertEquals(NomiV4Motion.baseMs, NvMotion.baseMs)
        assertEquals(NomiV4Motion.menuMs, NvMotion.menuMs)
        assertEquals(NomiV4Motion.sheetMs, NvMotion.sheetMs)
    }

    @Test
    fun `nv type responds to phone layout and applies tabular numerals`() {
        var desktopTitle = 0f
        var mobileTitle = 0f
        var kpiFeatures: String? = null

        rule.setContent {
            NomiTheme(reducedMotion = true) {
                CompositionLocalProvider(LocalWindowWidth provides 1280.dp) {
                    desktopTitle = NvType.title.fontSize.value
                    kpiFeatures = NvType.kpi.fontFeatureSettings
                }
                CompositionLocalProvider(LocalWindowWidth provides 390.dp) {
                    mobileTitle = NvType.title.fontSize.value
                }
            }
        }

        assertEquals(14f, desktopTitle)
        assertEquals(16f, mobileTitle)
        assertEquals("tnum", kpiFeatures)
    }

    @Test
    fun `button fires clicks, blocks while loading or disabled, and hits 44dp floor on phone`() {
        var clicks = 0
        show(width = 390.dp, coarsePointer = true) {
            Column {
                NvButton("Save", onClick = { clicks++ }, variant = NvButtonVariant.Primary)
                NvButton("Saving", onClick = { clicks++ }, variant = NvButtonVariant.Secondary, loading = true)
                NvButton("Locked", onClick = { clicks++ }, variant = NvButtonVariant.Danger, enabled = false)
            }
        }

        val saveBtn = rule.onNode(hasText("Save") and hasClickAction())
        assertTrue(saveBtn.heightDp() >= 44f)
        saveBtn.performClick()
        assertEquals(1, clicks)

        rule.onNodeWithText("Saving").performClick()
        rule.onNodeWithText("Locked").performClick()
        assertEquals(1, clicks)
    }

    @Test
    fun `button fullWidth fills container width`() {
        show(width = 320.dp) {
            NvButton("Continue", onClick = {}, fullWidth = true)
        }
        val width = rule.onNode(hasText("Continue") and hasClickAction()).widthDp()
        assertTrue(abs(width - 320f) <= 1f, "expected 320dp, got $width")
    }

    @Test
    fun `badge renders label with tabular numerals across tones`() {
        show {
            Column {
                NvBadge("12 open", tone = NvBadgeTone.Warn, dot = true)
                NvBadge("Ready", tone = NvBadgeTone.Accent)
                NvBadge("Paused", tone = NvBadgeTone.Neutral)
                NvBadge("Failed", tone = NvBadgeTone.Danger)
                NvBadge("Beta", tone = NvBadgeTone.Violet)
                NvBadge("Info", tone = NvBadgeTone.Info)
            }
        }
        val node = rule.onNodeWithText("12 open")
        node.assertExists()
        assertEquals("tnum", node.textStyle().fontFeatureSettings)
        rule.onNodeWithText("Ready").assertExists()
        rule.onNodeWithText("Info").assertExists()
    }

    @Test
    fun `card renders content and optional footer`() {
        show {
            NvCard(
                elevation = NvCardElevation.Panel,
                footer = { NvButton("Approve", onClick = {}, size = NvButtonSize.Sm) },
            ) {
                Text("Deployment plan")
            }
        }
        rule.onNodeWithText("Deployment plan").assertExists()
        rule.onNodeWithText("Approve").assertExists()
    }

    @Test
    fun `segmented switches selection and reports picked id`() {
        val items = listOf(
            NvSegment("chat", "Chat", icon = Lucide.Message),
            NvSegment("files", "Files", badge = 3),
        )
        var selected by mutableStateOf("chat")
        show {
            NvSegmented(items = items, selectedId = selected, onSelect = { selected = it })
        }

        rule.onNode(hasText("Chat") and hasRole(Role.RadioButton)).assertIsSelected()
        rule.onNode(hasText("Files") and hasRole(Role.RadioButton)).performClick()
        assertEquals("files", selected)
        rule.onNode(hasText("Files") and hasRole(Role.RadioButton)).assertIsSelected()
    }

    @Test
    fun `choice chips select item and maintain 44dp touch height on coarse pointer`() {
        val items = listOf(
            NvSegment("daily", "Daily"),
            NvSegment("weekly", "Weekly"),
        )
        var selected by mutableStateOf("daily")
        show(width = 390.dp, coarsePointer = true) {
            NvChoiceChips(items = items, selectedId = selected, onSelect = { selected = it })
        }

        val weekly = rule.onNode(hasText("Weekly") and hasRole(Role.RadioButton))
        assertTrue(weekly.heightDp() >= 44f)
        weekly.performClick()
        assertEquals("weekly", selected)
        weekly.assertIsSelected()
    }

    @Test
    fun `input shows label, helper, error, and enforces 16sp and 44dp on phone`() {
        var text by mutableStateOf("")
        show(width = 390.dp) {
            NvInput(
                value = text,
                onValueChange = { text = it },
                label = "Email",
                placeholder = "you@example.com",
                helper = "We send a six-digit code.",
                error = "Enter a valid email.",
                testTag = "email-input",
            )
        }

        val field = rule.onNodeWithTag("email-input")
        assertTrue(field.heightDp() >= 44f)
        field.performTextInput("hi@nomi.ai")
        assertEquals("hi@nomi.ai", text)
        assertEquals(16f, field.textStyle().fontSize.value)
        rule.onNodeWithText("Email").assertExists()
        rule.onNodeWithText("We send a six-digit code.").assertExists()
        rule.onNodeWithText("Enter a valid email.").assertExists()
    }

    @Test
    fun `textarea accepts multiline text and shows label`() {
        var note by mutableStateOf("")
        show(width = 640.dp) {
            NvTextarea(
                value = note,
                onValueChange = { note = it },
                label = "Notes",
                placeholder = "Add context",
                testTag = "notes-field",
            )
        }
        rule.onNodeWithTag("notes-field").performTextInput("First line")
        assertEquals("First line", note)
        rule.onNodeWithText("Notes").assertExists()
    }

    @Test
    fun `switch toggles value and exposes 44dp touch target`() {
        var checked by mutableStateOf(false)
        show {
            NvSwitch(
                checked = checked,
                onCheckedChange = { checked = it },
                contentDescription = "Notifications",
            )
        }
        val toggle = rule.onNodeWithContentDescription("Notifications")
        assertTrue(toggle.widthDp() >= 44f)
        assertTrue(toggle.heightDp() >= 44f)
        toggle.assertIsOff()
        toggle.performClick()
        assertTrue(checked)
        toggle.assertIsOn()
    }

    @Test
    fun `aura surfaces, shimmer text, and skeleton render under reduced motion`() {
        show(dark = true) {
            Column(Modifier.fillMaxWidth()) {
                Box(Modifier.nvDotCanvas().width(120.dp).height(60.dp)) {
                    NvAuraBackdrop(Modifier.fillMaxSize())
                }
                NvAuraHalo(size = 80.dp)
                NvComposerFrame(focused = true, active = true) {
                    NvShimmerText("Thinking", style = NvType.body, active = true)
                }
                NvSkeleton(height = 14.dp)
            }
        }
        rule.onNodeWithText("Thinking").assertExists()
    }

    @Test
    fun `aura surfaces breathe while Nomi works`() {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            NomiTheme(dark = true, reducedMotion = false) {
                Column(Modifier.fillMaxWidth()) {
                    Box(Modifier.width(120.dp).height(60.dp)) {
                        NvAuraBackdrop(Modifier.fillMaxSize(), active = true)
                    }
                    NvAuraHalo(size = 80.dp, active = true)
                    NvComposerFrame(focused = false, active = true) {
                        Text("Working")
                    }
                }
            }
        }
        rule.mainClock.advanceTimeBy(1_200)
        rule.onNodeWithTag(NV_COMPOSER_FRAME_TAG).assertExists()
        rule.onNodeWithText("Working").assertExists()
    }

    @Test
    fun `modal surface renders header content and dismisses on close button`() {
        var dismissed = false
        show(width = 1280.dp) {
            NvModalSurface(
                onDismiss = { dismissed = true },
                title = "Rename workspace",
                subtitle = "Shown to everyone on the team.",
            ) {
                Text("Body copy")
            }
        }
        rule.onNodeWithText("Rename workspace").assertExists()
        rule.onNodeWithText("Body copy").assertExists()
        rule.onNodeWithContentDescription("Close dialog").performClick()
        assertTrue(dismissed)
    }

    @Test
    fun `auth shell shows 5-crew strip on wide widths and hides it below 640dp`() {
        var width by mutableStateOf(800.dp)
        var errorMessage by mutableStateOf<String?>(null)
        var noticeMessage by mutableStateOf<String?>("Code sent.")
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                CompositionLocalProvider(LocalWindowWidth provides width) {
                    Box(Modifier.width(width).height(800.dp)) {
                        NvAuthShell {
                            NvAuthStep(
                                title = "Sign in",
                                subtitle = "Use your email.",
                                mood = AgentMood.Happy,
                                error = errorMessage,
                                notice = noticeMessage,
                            ) {
                                Text("Form slot")
                            }
                        }
                    }
                }
            }
        }

        listOf("Koda", "Dana", "Kala", "Sora", "Rena").forEach { name ->
            rule.onNodeWithText(name).assertExists()
        }
        rule.onNodeWithText("Code sent.").assertExists()
        assertTrue(rule.onNodeWithText("Sign in").fetchSemanticsNode().config.getOrNull(SemanticsProperties.Heading) != null)

        width = 390.dp
        noticeMessage = null
        errorMessage = "Check that code."
        rule.waitForIdle()

        listOf("Koda", "Dana", "Kala", "Sora", "Rena").forEach { name ->
            rule.onAllNodesWithText(name).assertCountEquals(0)
        }
        rule.onNodeWithText("Check that code.").assertExists()
    }

    @Test
    fun `otp input filters digits, fits at 320dp, and fires onComplete`() {
        var code by mutableStateOf("")
        var completed = 0
        show(width = 320.dp) {
            NvOtpInput(
                value = code,
                onValueChange = { code = it },
                length = 6,
                fieldTag = "otp-field",
                onComplete = { completed++ },
            )
        }

        val otp = rule.onNodeWithTag("otp-field")
        assertTrue(otp.widthDp() <= 320f)
        otp.performTextInput("12a34b56")
        assertEquals("123456", code)
        assertEquals(1, completed)
    }

    @Test
    fun `google button triggers click when idle and ignores clicks when busy`() {
        var clicks = 0
        var busy by mutableStateOf(false)
        show(width = 390.dp) {
            NvGoogleButton("Continue with Google", onClick = { clicks++ }, busy = busy)
        }

        val btn = rule.onNode(hasText("Continue with Google") and hasClickAction())
        assertTrue(btn.heightDp() >= 44f)
        btn.performClick()
        assertEquals(1, clicks)

        busy = true
        rule.waitForIdle()
        rule.onNodeWithText("Continue with Google").performClick()
        assertEquals(1, clicks)
    }

    @Test
    fun `app shell switches between desktop rail, tablet scrim drawer, and mobile bottom bar`() {
        val topItems = listOf(
            NvSpineItem("home", "Home", Lucide.House, selected = true, onClick = {}),
            NvSpineItem("inbox", "Inbox", Lucide.Inbox, badge = 4, onClick = {}),
        )
        val bottomItems = listOf(
            NvSpineItem("settings", "Settings", Lucide.Settings, onClick = {}),
        )
        var width by mutableStateOf(1280.dp)
        var railLabel by mutableStateOf("Desktop Rail")
        var toggled = 0

        rule.setContent {
            NomiTheme(reducedMotion = true) {
                CompositionLocalProvider(LocalWindowWidth provides width) {
                    Box(Modifier.width(width).height(800.dp)) {
                        NvAppShell(
                            spineTop = topItems,
                            spineBottom = bottomItems,
                            railOpen = true,
                            onToggleRail = { toggled++ },
                            railContent = { Text(railLabel) },
                            mobileBottomBar = { Text("Mobile Bar") },
                        ) {
                            Text("Stage Content")
                        }
                    }
                }
            }
        }

        rule.onNodeWithText("Desktop Rail").assertExists()
        rule.onNodeWithText("Stage Content").assertExists()
        rule.onAllNodesWithText("Mobile Bar").assertCountEquals(0)
        rule.onNodeWithContentDescription("Collapse sidebar").performClick()
        assertEquals(1, toggled)

        toggled = 0
        width = 820.dp
        railLabel = "Tablet Rail"
        rule.waitForIdle()
        rule.onNodeWithText("Tablet Rail").assertExists()
        rule.onNodeWithTag("nv-rail-scrim").performClick()
        assertEquals(1, toggled)

        width = 390.dp
        railLabel = "Hidden Rail"
        rule.waitForIdle()
        rule.onAllNodesWithText("Hidden Rail").assertCountEquals(0)
        rule.onNodeWithText("Mobile Bar").assertExists()
        rule.onNodeWithText("Stage Content").assertExists()
    }

    @Test
    fun `top bar renders 52dp bar with back callback and trailing content`() {
        var backClicks = 0
        show(width = 1280.dp) {
            NvTopBar(
                title = "Build log",
                subtitle = "Staging",
                onBack = { backClicks++ },
                trailing = { Text("Share") },
                modifier = Modifier.testTag("topbar"),
            )
        }
        rule.onNodeWithText("Build log").assertExists()
        rule.onNodeWithText("Staging").assertExists()
        rule.onNodeWithText("Share").assertExists()
        rule.onNodeWithContentDescription("Back").performClick()
        assertEquals(1, backClicks)
        assertTrue(rule.onNodeWithTag("topbar").heightDp() >= 52f)
    }

    @Test
    fun `command palette filters grouped items, selects row, and dismisses`() {
        var query by mutableStateOf("")
        var selectedId: String? = null
        var dismissed = false
        val items = listOf(
            NvCommandItem("koda", "Crew", "Ask Koda", subtitle = "Code & deploys", crew = Crew.Koda) { selectedId = "koda" },
            NvCommandItem("settings", "Pages", "Open Settings", icon = Lucide.Settings) { selectedId = "settings" },
        )

        show(width = 1280.dp) {
            NvCommandPalette(
                open = true,
                query = query,
                onQueryChange = { query = it },
                items = items,
                onDismiss = { dismissed = true },
            )
        }
        rule.onNodeWithText("Crew").assertExists()
        rule.onNodeWithText("Pages").assertExists()
        rule.onNodeWithTag("nv-command-input").performTextInput("koda")
        rule.onAllNodesWithText("Open Settings").assertCountEquals(0)
        rule.onNodeWithText("Ask Koda").performClick()
        assertEquals("koda", selectedId)
        assertTrue(dismissed)
    }

    @Test
    fun `command palette shows empty text when nothing matches and renders nothing when closed`() {
        var dismissed = false
        var open by mutableStateOf(true)
        show {
            NvCommandPalette(
                open = open,
                query = "zzzz",
                onQueryChange = {},
                items = listOf(NvCommandItem("a", "Pages", "Home", onSelect = {})),
                onDismiss = {
                    dismissed = true
                    open = false
                },
                emptyText = "No matches found.",
            )
        }
        rule.onNodeWithText("No matches found.").assertExists()
        rule.onNodeWithContentDescription("Close search").performClick()
        assertTrue(dismissed)
        assertFalse(open)
        rule.onAllNodesWithText("Home").assertCountEquals(0)
        rule.onAllNodesWithText("No matches found.").assertCountEquals(0)
    }
}

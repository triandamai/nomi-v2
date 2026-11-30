package ai.nomi.designsystem.ds.mobile

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.generated.NomiPenColors
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import org.junit.Rule

/**
 * Mobile → phone chrome (frontend-new `chrome/phone.svelte.test.ts` TabBar and LargeTitle, `chrome/themePicker.svelte.test.ts`, and
 * PhoneBackBar). Rulings: `aria-current="page"` is the selected tab; a link is the tab being clicked; a computed style is the style the
 * text was laid out with or a measured size; the theme context case is the caller's `mode` and `onSelectMode`.
 */
@OptIn(ExperimentalTestApi::class)
class PhoneChromeTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private val tabs = listOf(
        Tab("home", "Beranda", Lucide.Calendar),
        Tab("chats", "Obrolan", Lucide.MessageCircle, current = true),
        Tab("projects", "Proyek", Lucide.Folder),
        Tab("inbox", "Kotak masuk", Lucide.Inbox),
        Tab("you", "Saya", Lucide.User),
    )

    @Test
    fun the_phone_layout_follows_the_window_width_alone() {
        val seen = mutableMapOf<String, Boolean>()
        rule.setContent {
            listOf("tablet on a finger" to (TABLET to true), "phone on a mouse" to (PHONE to false)).forEach { (name, case) ->
                ai.nomi.designsystem.theme.NomiTheme(coarsePointer = case.second, reducedMotion = true) {
                    androidx.compose.runtime.CompositionLocalProvider(LocalWindowWidth provides case.first) { seen[name] = isPhoneLayout() }
                }
            }
        }
        assertEquals(false, seen["tablet on a finger"])
        assertEquals(true, seen["phone on a mouse"])
    }

    private fun SemanticsNodeInteraction.rect() = fetchSemanticsNode().boundsInRoot
    private fun Float.inDp(): Float = with(rule.density) { toDp().value }
    private fun SemanticsNodeInteraction.width() = rect().width.inDp()
    private fun SemanticsNodeInteraction.height() = rect().height.inDp()
    private fun close(expected: Float, actual: Float) = assertTrue(abs(expected - actual) <= 1f, "expected $expected, was $actual")

    private fun tab(label: String) = rule.onNode(hasText(label) and hasClickAction())
    private fun option(label: String) = rule.onNode(hasText(label) and isSelectable())

    @Test
    fun `tab bar is the pen's 50 bar of five equal tabs, the current one in text and 600`() {
        bed.show(width = 390.dp) { TabBar("Main", tabs, {}) }
        val bar = rule.onNodeWithContentDescription("Main")
        close(390f, bar.width())
        close(50f, bar.height())
        val widths = tabs.map { tab(it.label).width() }
        widths.forEach { close(widths.first(), it) }
        close((390f - 24f) / 5, widths.first())
        tab("Obrolan").assertIsSelected()
        tab("Beranda").assertIsNotSelected()
        assertEquals(FontWeight.SemiBold, rule.onNodeWithText("Obrolan").textStyle().fontWeight)
        assertTrue(rule.onNodeWithText("Beranda").textStyle().fontWeight != FontWeight.SemiBold)
    }

    private fun assertTabBarGround(dark: Boolean, bg: Long) {
        bed.show(width = 390.dp, dark = dark) { TabBar("Main", tabs, {}) }
        // Just under the top stroke, in the gutter left of the first tab.
        assertColor(Color(bg), rule.onNodeWithContentDescription("Main").pixelAt(rule, 4.dp, 4.dp), "tab bar ground, dark=$dark")
    }

    @Test
    fun `tab bar ground is the pen bg in light`() = assertTabBarGround(false, NomiPenColors.light.bg)

    @Test
    fun `tab bar ground is the dark pen bg in dark`() = assertTabBarGround(true, NomiPenColors.dark.bg)

    @Test
    fun `tab bar draws the current tab in text and the others in text 3 at 10`() {
        var text = Color.Unspecified
        var text3 = Color.Unspecified
        bed.show(width = 390.dp) {
            text = Ds.text
            text3 = Ds.text3
            TabBar("Main", tabs, {})
        }
        assertEquals(text, rule.onNodeWithText("Obrolan").textStyle().color)
        assertEquals(text3, rule.onNodeWithText("Beranda").textStyle().color)
        assertEquals(10f, rule.onNodeWithText("Beranda").textStyle().fontSize.value)
    }

    @Test
    fun `tab bar reports the tab that was pressed`() {
        var picked: Any? = null
        bed.show(width = 390.dp) { TabBar("Main", tabs, { picked = it.key }) }
        tab("Proyek").performClick()
        assertEquals("projects", picked)
    }

    @Test
    fun `tab bar tabs take a 44 target on a coarse pointer`() {
        bed.show(width = 390.dp, coarsePointer = true) { TabBar("Main", tabs, {}) }
        assertTrue(tab("Beranda").height() >= 44f, "a tab is at least 44 tall")
    }

    @Test
    fun `large title is the tab's title at 32, 600, padded 4 20 10 20`() {
        bed.show(width = 390.dp) { LargeTitle("Obrolan") }
        val title = rule.onNodeWithText("Obrolan")
        val style = title.textStyle()
        assertEquals(32f, style.fontSize.value)
        assertEquals(FontWeight.SemiBold, style.fontWeight)
        assertEquals(-0.6f, style.letterSpacing.value)
        assertTrue(title.fetchSemanticsNode().config.getOrNull(SemanticsProperties.Heading) != null, "it is a heading")
        close(20f, title.rect().left.inDp() - HARNESS_PAD)
        close(4f, title.rect().top.inDp() - HARNESS_PAD)
    }

    @Test
    fun `large title keeps its trailing action at its end`() {
        bed.show(width = 390.dp) { LargeTitle("Proyek", trailing = { Box(Modifier.size(24.dp).testTag("add")) }) }
        assertTrue(rule.onNodeWithTag("add", useUnmergedTree = true).rect().left > rule.onNodeWithText("Proyek").rect().left)
    }

    @Test
    fun `back bar is 48 high with its label, and goes back when pressed`() {
        var backs = 0
        bed.show(width = 390.dp) { PhoneBackBar("Saya", { backs++ }, trailing = { Box(Modifier.size(24.dp).testTag("action")) }) }
        rule.onNodeWithText("Saya").performClick()
        assertEquals(1, backs)
        assertTrue(rule.onNodeWithTag("action", useUnmergedTree = true).rect().left > rule.onNodeWithText("Saya").rect().right)
        assertEquals(16f, rule.onNodeWithText("Saya").textStyle().fontSize.value)
    }

    @Test
    fun `back bar takes a 44 target on a coarse pointer`() {
        bed.show(width = 390.dp, coarsePointer = true) { PhoneBackBar("Saya", {}) }
        assertTrue(rule.onNode(hasText("Saya") and hasClickAction()).height() >= 44f)
    }

    @Test
    fun `theme picker renders an icon button with the Theme label`() {
        bed.show { ThemePickerButton("system", {}) }
        rule.onNodeWithContentDescription("Theme").assertExists()
    }

    @Test
    fun `theme picker opens a sheet with system, light and dark on click, and closes on a pick`() {
        val picked = mutableListOf<String>()
        bed.show { ThemePickerButton("system", { picked += it }) }
        rule.onAllNodesWithText("Dark").assertCountEquals(0)
        rule.onNodeWithContentDescription("Theme", useUnmergedTree = true).performClick()
        option("System").assertIsSelected()
        option("Light").assertIsNotSelected()
        option("Dark").assertIsNotSelected()
        option("Dark").performClick()
        assertEquals(listOf("dark"), picked)
        rule.onAllNodesWithText("Dark").assertCountEquals(0)
    }

    @Test
    fun `theme picker reflects light as the chosen option`() {
        val picked = mutableListOf<String>()
        bed.show { ThemePickerButton("light", { picked += it }) }
        rule.onNodeWithContentDescription("Theme").performClick()
        option("Light").assertIsSelected()
        option("System").performClick()
        assertEquals(listOf("system"), picked)
    }

    @Test
    fun `theme picker reflects dark as the chosen option`() {
        val picked = mutableListOf<String>()
        bed.show { ThemePickerButton("dark", { picked += it }) }
        rule.onNodeWithContentDescription("Theme").performClick()
        option("Dark").assertIsSelected()
        option("Light").performClick()
        assertEquals(listOf("light"), picked)
    }

    private companion object {
        /** The harness pads the page by 8. */
        const val HARNESS_PAD = 8f
        val TABLET = 820.dp
        val PHONE = 390.dp
    }
}

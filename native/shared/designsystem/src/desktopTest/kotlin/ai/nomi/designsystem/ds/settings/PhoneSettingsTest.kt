package ai.nomi.designsystem.ds.settings

import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private val PhoneWidth = 390.dp

/** You on a phone (frontend-new `settings/phoneYou.svelte.test.ts` and `phoneSettings.svelte.test.ts`, the group and row cases). */
class PhoneSettingsTest {
    @get:org.junit.Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun SemanticsNodeInteraction.rect() = fetchSemanticsNode().boundsInRoot
    private fun Float.inDp(): Float = with(rule.density) { toDp().value }
    private fun close(expected: Float, actual: Float) = assertTrue(abs(expected - actual) <= 1f, "expected $expected, was $actual")

    @Test
    fun `a person is one button to the profile, initials in a 52 circle`() {
        var opened = 0
        bed.show(PhoneWidth, coarsePointer = true) { PhonePerson("Mario Prasetyo", "@mario · Profile", onClick = { opened++ }) }
        rule.onNode(hasClickAction()).assertHasClickAction()
        rule.onNodeWithText("Mario Prasetyo", substring = true).assertExists()
        rule.onNodeWithText("@mario · Profile", substring = true).assertExists()
        rule.onNodeWithText("MP", useUnmergedTree = true).assertExists()
        val initials = rule.onNodeWithTag(PHONE_PERSON_AVATAR_TAG, useUnmergedTree = true).rect()
        close(52f, initials.width.inDp())
        close(52f, initials.height.inDp())
        rule.onNode(hasClickAction()).performClick()
        assertEquals(1, opened)
    }

    @Test
    fun `a person with an 80 character name keeps its chevron on screen`() {
        val name = "Mario Prasetyo Wicaksono Hadiningrat dari Surabaya yang sangat panjang sekali namanya".take(80)
        assertEquals(80, name.length)
        bed.show(PhoneWidth, coarsePointer = true) { PhonePerson(name, "@mario · Profile", onClick = {}) }
        val chevron = rule.onNodeWithTag(PHONE_PERSON_CHEVRON_TAG, useUnmergedTree = true)
        chevron.assertIsDisplayed()
        assertTrue(chevron.rect().right.inDp() <= PhoneWidth.value)
    }

    @Test
    fun `a person without a profile to open is no button and draws no chevron`() {
        bed.show(PhoneWidth, coarsePointer = true) { PhonePerson("Mario Prasetyo", "Profile") }
        rule.onAllNodesWithTag(PHONE_PERSON_CHEVRON_TAG, useUnmergedTree = true).assertCountEquals(0)
        rule.onAllNodes(hasClickAction()).assertCountEquals(0)
    }

    @Test
    fun `a plan card reads the share used as a meter and links to plan and usage`() {
        var opened = 0
        bed.show(PhoneWidth, coarsePointer = true) {
            PhonePlanCard("Free plan", 0.0218f, "21.8K / 1M tokens this month", link = "Plan & usage", onLink = { opened++ })
        }
        val meter = rule.onNodeWithContentDescription("21.8K / 1M tokens this month")
        val range = meter.fetchSemanticsNode().config[SemanticsProperties.ProgressBarRangeInfo]
        assertEquals(2f, range.current)
        close(6f, meter.rect().height.inDp())
        rule.onNodeWithText("Plan & usage").performClick()
        assertEquals(1, opened)
    }

    @Test
    fun `a plan card with no plan page draws no link`() {
        bed.show(PhoneWidth, coarsePointer = true) { PhonePlanCard("Free plan", 0.5f, "500K / 1M tokens this month") }
        rule.onNodeWithText("Plan & usage").assertDoesNotExist()
        rule.onNodeWithText("50%").assertExists()
    }

    @Test
    fun `a group is a section named by its label, of 52 high rows, a value only where given`() {
        bed.show(PhoneWidth, coarsePointer = true) {
            PhoneSettingsGroup(
                label = "AI",
                rows = listOf(
                    SettingsRow("Crew", Lucide.User, onClick = {}, meta = "11", mono = true),
                    SettingsRow("Memory & context", Lucide.Brain, onClick = {}),
                ),
            )
        }
        rule.onNodeWithContentDescription("AI").assertExists()
        rule.onNodeWithText("AI").assertExists()
        val rows = rule.onAllNodes(hasClickAction()).fetchSemanticsNodes()
        assertEquals(2, rows.size)
        rows.forEach { close(52f, with(rule.density) { it.boundsInRoot.height.toDp().value }) }
        rule.onNodeWithText("11", useUnmergedTree = true).assertExists()
    }

    @Test
    fun `rows that share a label stay apart`() {
        var first = 0
        bed.show(PhoneWidth, coarsePointer = true) {
            PhoneSettingsGroup(
                label = "Account",
                rows = listOf(
                    SettingsRow("Profile", Lucide.User, onClick = { first++ }, key = "profile"),
                    SettingsRow("General", Lucide.Sliders, onClick = {}, key = "general"),
                ),
            )
        }
        rule.onNodeWithText("Profile").performClick()
        assertEquals(1, first)
        rule.onNodeWithText("General").assertExists()
    }

    @Test
    fun `a row shows what it has set, and opens what changes it`() {
        var opened = 0
        bed.show(PhoneWidth, coarsePointer = true) {
            PhoneSettingsGroup(
                label = "Account & sign-in",
                rows = listOf(SettingsRow("Email", Lucide.Mail, onClick = { opened++ }, meta = "si•••@nomi.test", mono = true)),
            )
        }
        rule.onNodeWithText("si•••@nomi.test", useUnmergedTree = true).assertExists()
        rule.onNode(hasClickAction()).performClick()
        assertEquals(1, opened)
    }

    @Test
    fun `a row holds a switch the row names, saved as it flips`() {
        var value: Boolean? = null
        bed.show(PhoneWidth, coarsePointer = true) {
            PhoneSettingsGroup(
                label = "Chat",
                rows = listOf(SettingsRow("Enter sends", sub = "Shift+Enter adds a new line", toggle = SettingsToggle(true, { value = it }))),
            )
        }
        val toggle = rule.onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.ToggleableState))
        toggle.assertIsOn()
        toggle.performClick()
        assertEquals(false, value)
    }

    @Test
    fun `a chosen row is ticked and a danger row has no chevron`() {
        bed.show(PhoneWidth, coarsePointer = true) {
            PhoneSettingsGroup(
                rows = listOf(
                    SettingsRow("Bahasa Indonesia", chosen = true, onClick = {}),
                    SettingsRow("Delete account", Lucide.LogOut, onClick = {}, danger = true),
                ),
            )
        }
        rule.onNodeWithText("Bahasa Indonesia").assertIsSelected()
        rule.onAllNodesWithTag(PHONE_SETTINGS_CHEVRON_TAG, useUnmergedTree = true).assertCountEquals(0)
    }

    @Test
    fun `log out is a 52 high button named by its label`() {
        var out = 0
        bed.show(PhoneWidth, coarsePointer = true) { PhoneLogOut({ out++ }) }
        val button = rule.onNodeWithText("Log out")
        close(52f, button.rect().height.inDp())
        button.performClick()
        assertEquals(1, out)
    }
}

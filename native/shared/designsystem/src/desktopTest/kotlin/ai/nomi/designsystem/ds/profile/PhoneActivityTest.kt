package ai.nomi.designsystem.ds.profile

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.chat.ChatHarness
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import kotlin.test.Test
import kotlin.test.assertEquals

private val PhoneWidth = 390.dp
private const val WEEKS = 13
private const val DAYS = 7
private const val TOTAL = "22.4K tokens in the last 13 weeks"

/** Thirteen weeks, the last ending on a Thursday, with a few busy days. */
private val Weeks: List<List<HeatDay?>> = List(WEEKS) { week ->
    List(DAYS) { day ->
        if (week == WEEKS - 1 && day > 3) null else HeatDay("2026-11-${(week + day) % 28 + 1}", if (day == 1) 6_400 else 0, if (day == 1) (week % 4) + 1 else 0)
    }
}

private val Tiles = listOf(PhoneStatTile("Lifetime tokens", "412.3K", "since 26 Jul"), PhoneStatTile("Current streak", "4 days", "best is 9 — 5 to go"))

/** The phone Profile's activity (frontend-new `ds/profile/PhoneActivity.svelte` and `ds/settings/PhoneStatGrid.svelte`). */
class PhoneActivityTest {
    @get:org.junit.Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    @Test
    fun `shows the two numbers, the total and the busiest day`() {
        bed.show(PhoneWidth, coarsePointer = true) { PhoneActivity(Tiles, TOTAL, Weeks, note = "Most active Tue") }
        listOf("Lifetime tokens", "412.3K", "since 26 Jul", "Current streak", "4 days", "best is 9 — 5 to go", "Most active Tue").forEach {
            rule.onNodeWithText(it).assertExists()
        }
        rule.onNodeWithText(TOTAL).assertExists()
        // The grid is one picture named by the total, not 91 cells to a screen reader.
        rule.onNodeWithContentDescription(TOTAL).assertExists()
    }

    @Test
    fun `draws a cell for each day up to today and leaves the rest blank`() {
        bed.show(PhoneWidth, coarsePointer = true) { PhoneActivity(Tiles, TOTAL, Weeks) }
        rule.onAllNodesWithTag(PHONE_ACTIVITY_DAY_TAG, useUnmergedTree = true).assertCountEquals(WEEKS * DAYS - 3)
        rule.onAllNodesWithTag(PHONE_ACTIVITY_WEEK_TAG, useUnmergedTree = true).assertCountEquals(WEEKS)
    }

    @Test
    fun `shades each day by its level from the heat tokens`() {
        var shades = emptyList<androidx.compose.ui.graphics.Color>()
        var drawn = emptyList<androidx.compose.ui.graphics.Color>()
        bed.show(PhoneWidth, coarsePointer = true) {
            shades = listOf(Ds.surface2, Ds.heat1, Ds.heat2, Ds.heat3, Ds.heat4)
            drawn = (0..4).map { heatShade(it) }
        }
        rule.waitForIdle()
        assertEquals(shades, drawn)
    }

    @Test
    fun `no busiest day leaves no caption`() {
        bed.show(PhoneWidth, coarsePointer = true) { PhoneActivity(emptyList(), "0 tokens in the last 13 weeks", Weeks, note = null) }
        rule.onNodeWithText("0 tokens in the last 13 weeks").assertExists()
        rule.onAllNodesWithTag(PHONE_ACTIVITY_NOTE_TAG, useUnmergedTree = true).assertCountEquals(0)
        rule.onAllNodesWithTag(PHONE_STAT_TILE_TAG, useUnmergedTree = true).assertCountEquals(0)
        assertEquals(null, rule.onNodeWithContentDescription("0 tokens in the last 13 weeks").fetchSemanticsNode().config.getOrNull(SemanticsProperties.Text))
    }
}

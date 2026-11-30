package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.StepState
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

/**
 * Chat responses → Thinking & planning (frontend-new `chat/thinking.svelte.test.ts`): how the crew shows its work. Collapsed by
 * default once the answer lands; live while it runs. Never theatrical. Rulings: `aria-expanded` is the fold button's
 * "Expanded"/"Collapsed" state; the draft plan's keyboard handle is a pair of up and down buttons (a finger has no arrow keys).
 */
@OptIn(ExperimentalTestApi::class)
class ChatThinkingTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String, unmerged: Boolean = true) = rule.onNodeWithText(value, useUnmergedTree = unmerged)
    private fun state(value: String) = SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, value)

    @Test
    fun `streams while it runs, with the time so far`() {
        bed.show { Reasoning("Thinking", "Looking at October in Dana’s records…", open = true, onToggle = {}, live = true, elapsed = "00:04") }
        rule.onAllNodes(hasGlyph(Lucide.Loader), useUnmergedTree = true).assertCountEquals(1)
        text("Looking at October in Dana’s records…").assertExists()
        assertEquals(bed.mono, text("00:04").textStyle().fontFamily)
    }

    @Test
    fun `folds away once the answer lands, and opens on request`() {
        var open by mutableStateOf(false)
        bed.show { Reasoning("Thought for 8s", "First thought.\n\nSecond thought.", open, { open = !open }) }
        val toggle = text("Thought for 8s", false)
        toggle.assert(state("Collapsed"))
        text("First thought.").assertDoesNotExist()
        toggle.performClick()
        toggle.assert(state("Expanded"))
        text("First thought.").assertExists()
        text("Second thought.").assertExists()
        assertEquals(c(light.text3), text("First thought.").textStyle().color)
    }

    @Test
    fun `notes one decision quietly`() {
        bed.show { Thought("You asked about this month only, so I'll leave last year's data out.") }
        rule.onAllNodes(hasGlyph(Lucide.Lightbulb), useUnmergedTree = true).assertCountEquals(1)
        assertEquals(c(light.text3), rule.onNode(hasText("this month only", substring = true), useUnmergedTree = true).textStyle().color)
    }

    @Test
    fun `lists the real steps with the tool, size and time of each`() {
        var open by mutableStateOf(true)
        bed.show {
            ThoughtSteps(
                "Worked through 4 steps",
                listOf(
                    ThoughtStep("Read October transactions", StepState.Done, "dana.records · 142 rows · 1.1s"),
                    ThoughtStep("Drafting the answer", StepState.Running, "nomi · now"),
                ),
                open, { open = !open }, meta = "· 12s",
            )
        }
        text("Read October transactions").assertExists()
        text("Drafting the answer").assertExists()
        assertEquals(bed.mono, text("dana.records · 142 rows · 1.1s").textStyle().fontFamily)
        rule.onAllNodes(hasGlyph(Lucide.Check), useUnmergedTree = true).assertCountEquals(1)
        // One turning loader for the step, none for the header.
        rule.onAllNodes(hasGlyph(Lucide.Loader), useUnmergedTree = true).assertCountEquals(1)
        rule.onNode(hasClickAction() and hasText("Worked through 4 steps", substring = true)).performClick()
        text("Read October transactions").assertDoesNotExist()
        text("Drafting the answer").assertDoesNotExist()
    }

    private val dana = StepOwner(Crew.Dana, "Dana")
    private val nomi = StepOwner(Crew.Nomi, "Nomi")
    private val kala = StepOwner(Crew.Kala, "Kala")
    private val runningSteps = listOf(
        PlanStep("Pull October transactions", StepState.Done, dana, "142 rows"),
        PlanStep("Find the categories that grew", StepState.Done, dana, "food +48% vs September"),
        PlanStep("Draft a weekly food budget", StepState.Running, nomi, "running · 00:06"),
        PlanStep("Set a Sunday check-in reminder", StepState.Waiting, kala, "waits for step 3"),
    )

    @Test
    fun `shows each numbered step with its real state and owner, and how far along it is`() {
        var stopped = 0
        bed.show { PlanCard("Weekly money check", runningSteps, onStop = { stopped++ }) }
        text("2 of 4 done").assertExists()
        listOf("01", "02", "03", "04").forEach { text(it).assertExists() }
        rule.onAllNodes(hasGlyph(Lucide.Check), useUnmergedTree = true).assertCountEquals(2)
        rule.onAllNodes(hasGlyph(Lucide.CircleDashed), useUnmergedTree = true).assertCountEquals(1)
        assertEquals(c(light.text2), text("Set a Sunday check-in reminder").textStyle().color)
        text("Kala").assertExists()
        text("Stop plan", false).performClick()
        assertEquals(1, stopped)
    }

    private val draftSteps = listOf(
        DraftStep("Read the rent transfers in your BCA statements", StepOwner(Crew.Maya, "Maya")),
        DraftStep("Record each month's rent as an expense", dana),
        DraftStep("Remind you on the 25th, three days before rent is due", kala),
    )

    @Test
    fun `lets the person edit before anything runs`() {
        var removed = -1
        var assigned = -1
        var added = 0
        var ran = 0
        var changes = 0
        var discarded = 0
        bed.show {
            DraftPlanCard(
                "How I'd set up the kos rent tracker. Reorder, reassign or remove steps; nothing runs until you say so.", draftSteps, "~2 min · Maya, Dana, Kala",
                onRemove = { removed = it }, onAssign = { assigned = it }, onAdd = { added++ }, onRun = { ran++ }, onChanges = { changes++ }, onDiscard = { discarded++ },
            )
        }
        text("DRAFT").assertExists()
        rule.onNodeWithContentDescription("Remove step 2").performClick()
        assertEquals(1, removed)
        rule.onNode(hasClickAction() and hasText("Maya")).performClick()
        assertEquals(0, assigned)
        text("Add a step", false).performClick()
        assertEquals(1, added)
        text("Run plan", false).performClick()
        text("Ask for changes", false).performClick()
        text("Discard", false).performClick()
        assertEquals(listOf(1, 1, 1), listOf(ran, changes, discarded))
        assertEquals(bed.mono, text("~2 min · Maya, Dana, Kala").textStyle().fontFamily)
    }

    @Test
    fun `reorders a step with the keyboard from its handle`() {
        val moves = mutableListOf<Pair<Int, Int>>()
        bed.show { DraftPlanCard("Draft", draftSteps, "~2 min", onMove = { from, to -> moves += from to to }) }
        rule.onNodeWithContentDescription("Move step 2 up").performClick()
        assertEquals(1 to 0, moves.last())
        rule.onNodeWithContentDescription("Move step 2 down").performClick()
        assertEquals(1 to 2, moves.last())
    }
}

package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.chat.DecisionOption
import ai.nomi.designsystem.ds.chat.StoppedTask
import ai.nomi.designsystem.ds.chat.TaskState
import ai.nomi.designsystem.ds.chat.c
import ai.nomi.designsystem.ds.chat.hasGlyph
import ai.nomi.designsystem.ds.chat.hasRole
import ai.nomi.designsystem.ds.chat.light
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.layout.Column
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.withKeyDown
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.text.font.FontWeight
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import org.junit.Rule

/**
 * Flow / Mobile Chat → the phone's inline pieces (frontend-new `thread/phoneFlows.svelte.test.ts` and the bubble and editor cases of
 * `thread/phoneFidelity.svelte.test.ts`). The sheet cases of both files (clarify, run, form, approval, signed-out) belong to the sheets task.
 * Rulings: a computed style is the style the text was laid out with; the web's `role="status"` is a polite live region and `role="alert"`
 * an assertive one; "no button" is "no node with a click action"; CSS capitals (Draft) are the capitals the tag draws.
 */
@OptIn(ExperimentalTestApi::class)
class PhoneFlowsTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String) = rule.onNodeWithText(value, useUnmergedTree = true)
    private fun button(label: String) = rule.onNode(hasClickAction() and hasText(label, substring = true))
    private fun SemanticsNodeInteraction.rect() = fetchSemanticsNode().boundsInRoot
    private fun Float.inDp(): Float = with(rule.density) { toDp() }.value
    private fun SemanticsNodeInteraction.width(): Dp = rect().width.inDp().dp
    private fun SemanticsNodeInteraction.height(): Dp = rect().height.inDp().dp
    private fun assertDp(expected: Float, actual: Float, what: String) = assertTrue(abs(expected - actual) <= 0.6f, "$what: expected $expected, was $actual")
    private val ground = c(light.bg)
    private val live = SemanticsProperties.LiveRegion

    // PhoneFlowBar

    @Test
    fun `says what waits, with its one action as a mint pill 36 tall and a 44 target`() {
        var clicks = 0
        bed.show(width = 390.dp, coarsePointer = true) { PhoneFlowBar("Plan ready · nothing runs yet", "Review & run", { clicks++ }) }
        val pill = button("Review & run")
        assertDp(36f, pill.height().value, "pill height")
        assertColor(c(light.accent), pill.pixelAt(rule, 8.dp, 18.dp), "mint")
        assertDp(56f, rule.onNodeWithTag(PHONE_FLOW_BAR_TAG).height().value, "bar height")
        pill.performTouchInput { click(Offset(width / 2f, -3.dp.toPx())) }
        assertEquals(1, clicks)
        pill.performTouchInput { click(Offset(width / 2f, height + 3.dp.toPx())) }
        assertEquals(2, clicks)
    }

    @Test
    fun `draws the flow bar’s icon before its label`() {
        bed.show { PhoneFlowBar("3 steps", "Review & run", {}, icon = Lucide.Play) }
        val glyph = rule.onNode(hasGlyph(Lucide.Play), useUnmergedTree = true).rect()
        assertTrue(glyph.left < text("Review & run").rect().left, "the icon comes first")
    }

    @Test
    fun `draws an error action only when it has something to do`() {
        bed.show { PhoneErrorCard("Out of credits", primary = PhoneErrorAction("Switch"), secondary = PhoneErrorAction("Retry", onClick = {})) }
        button("Switch").assertDoesNotExist()
        button("Retry").assertExists()
    }

    // PhoneDraftPlan

    @Test
    fun `draws a draft plan with no way to reorder, reassign or remove, and a revision’s new steps marked plus`() {
        bed.show {
            PhoneDraftPlan(
                title = "1–2 Nov",
                version = 2,
                intro = "Tell Nomi what to change. Nothing runs until you say so.",
                steps = listOf(
                    PhonePlanStep("Find Whoosh trains", PhonePlanOwner(Crew.Nomi, "Nomi")),
                    PhonePlanStep("Rainy-day backup", PhonePlanOwner(Crew.Nomi, "Nomi"), added = true),
                ),
            )
        }
        rule.onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading) and hasText("Draft plan · 1–2 Nov")).assertExists()
        text("V2").assertExists()
        rule.onAllNodes(hasClickAction()).assertCountEquals(0)
        val added = rule.onNode(hasContentDescription("Step 2, Nomi"))
        assertColor(c(light.accentBg).compositeOver(ground), added.pixelAt(rule, 3.dp, added.height() / 2), "added step")
        text("+").assertExists()
        text("01").assertExists()
    }

    @Test
    fun `gives a long step the row’s width, its owner under it, on a phone`() {
        val label = "Build database tables and customer booking frontend with QRIS upload"
        bed.show(width = 358.dp) { PhoneDraftPlan("Barberfi", "x", listOf(PhonePlanStep(label, PhonePlanOwner(Crew.Koda, "Koda"), added = true))) }
        val step = text(label).rect()
        val chip = text("Koda").rect()
        assertTrue(chip.top >= step.bottom, "the owner sits under the step's text")
        val row = rule.onNode(hasContentDescription("Step 1, Koda")).rect()
        assertTrue((step.left - row.left).inDp() >= 8f, "an added step has room around it")
    }

    @Test
    fun `says DRAFT on the first version`() {
        bed.show { PhoneDraftPlan("Rent", "x", listOf(PhonePlanStep("Read transfers", PhonePlanOwner(Crew.Dana, "Dana")))) }
        text("DRAFT").assertExists()
    }

    // PhoneDecision

    @Test
    fun `puts the suggested option first and picked, and answers with Use option`() {
        var answered = -1
        bed.show { PhoneDecision("When should I remind you?", listOf(DecisionOption("On the day"), DecisionOption("3 days before", suggested = true)), { answered = it }) }
        val suggested = rule.onNode(hasRole(Role.RadioButton) and hasText("3 days before", substring = true))
        val other = rule.onNode(hasRole(Role.RadioButton) and hasText("On the day", substring = true))
        suggested.assertIsSelected()
        assertTrue(suggested.rect().top < other.rect().top, "the suggested option comes first")
        text("RECOMMENDED").assertExists()
        button("Use 3 days before").performClick()
        assertEquals(1, answered)
    }

    @Test
    fun `waits for a pick when nothing is suggested, then answers with the picked option`() {
        var answered = -1
        bed.show { PhoneDecision("When?", listOf(DecisionOption("On the day"), DecisionOption("Weekly")), { answered = it }) }
        button("Use").assertIsNotEnabled()
        rule.onNode(hasRole(Role.RadioButton) and hasText("Weekly", substring = true)).performClick()
        button("Use Weekly").assertIsEnabled().performClick()
        assertEquals(1, answered)
    }

    // The thread's phone pieces

    @Test
    fun `PhoneQuickReplies - full-width pills, 44 tall`() {
        var picked = ""
        bed.show(width = 358.dp) { PhoneQuickReplies(listOf("Make it more formal", "Drop it"), { picked = it }, label = "Quick replies") }
        val pill = button("Drop it")
        assertDp(44f, pill.height().value, "pill height")
        assertDp(358f, pill.width().value, "full width")
        pill.performClick()
        assertEquals("Drop it", picked)
    }

    @Test
    fun `PhoneCrewWorking - how many work, and Stop all`() {
        var stopped = 0
        bed.show { PhoneCrewWorking(listOf(Crew.Nomi, Crew.Dana, Crew.Tara), onStop = { stopped++ }) }
        rule.onNode(SemanticsMatcher.keyIsDefined(live) and hasText("3 crew working", substring = true), useUnmergedTree = true).assertExists()
        button("Stop all").performClick()
        assertEquals(1, stopped)
    }

    @Test
    fun `PhoneCrewWorking - draws no Stop all when nothing stops them`() {
        bed.show { PhoneCrewWorking(listOf(Crew.Nomi)) }
        rule.onAllNodes(hasClickAction()).assertCountEquals(0)
    }

    @Test
    fun `PhoneSupervisor - each task’s real state, Nothing sent was undone, Resume and no Discard`() {
        var resumed = 0
        bed.show {
            PhoneSupervisor(
                listOf(
                    StoppedTask(Crew.Nomi, "Find Whoosh trains", TaskState.Done),
                    StoppedTask(Crew.Nomi, "Shortlist guesthouses", TaskState.Stopped, detail = "2 of 3"),
                    StoppedTask(Crew.Tara, "Share with Sari", TaskState.Waiting),
                ),
                onResume = { resumed++ },
            )
        }
        text("Supervisor stopped 3 tasks").assertExists()
        listOf("done", "stopped · 2 of 3", "not started", "Nothing sent was undone.").forEach { text(it).assertExists() }
        button("Discard").assertDoesNotExist()
        assertDp(50f, rule.onNodeWithTag(PHONE_SUPERVISOR_FOOTER_TAG).height().value, "footer")
        assertDp(30f, button("Resume").height().value, "Resume")
        button("Resume").performClick()
        assertEquals(1, resumed)
    }

    @Test
    fun `PhoneSupervisor - Resume keeps the pen’s 30 and takes a 44 target on a finger`() {
        var resumed = 0
        bed.show(coarsePointer = true) { PhoneSupervisor(listOf(StoppedTask(Crew.Nomi, "Find", TaskState.Stopped)), onResume = { resumed++ }) }
        text("stopped").assertExists()
        assertDp(30f, button("Resume").height().value, "Resume")
        assertDp(50f, rule.onNodeWithTag(PHONE_SUPERVISOR_FOOTER_TAG).height().value, "footer")
        button("Resume").performTouchInput { click(Offset(width / 2f, -6.dp.toPx())) }
        assertEquals(1, resumed)
        text("Supervisor stopped 1 task").assertExists()
    }

    @Test
    fun `PhoneErrorCard - the sentence, the title on danger-bg, the model, no code and no said quote`() {
        var retried = 0
        bed.show {
            PhoneErrorCard(
                title = "Out of credits",
                sentence = "I couldn’t reply: your DeepSeek account is out of credits.",
                meta = "deepseek-flash",
                primary = PhoneErrorAction("Switch to Nomi credits", onClick = {}),
                secondary = PhoneErrorAction("Retry", Lucide.RotateCcw, { retried++ }),
            )
        }
        rule.onNode(hasContentDescription("Out of credits. I couldn’t reply: your DeepSeek account is out of credits.") and SemanticsMatcher.keyIsDefined(live)).assertExists()
        assertEquals(c(light.danger), text("Out of credits").textStyle().color)
        val header = text("Out of credits")
        assertColor(c(light.dangerBg).compositeOver(ground), header.pixelAt(rule, (-8).dp, header.height() / 2), "title ground")
        rule.onAllNodesWithText("said", substring = true, ignoreCase = true).assertCountEquals(0)
        assertEquals(c(light.text3), text("deepseek-flash").textStyle().color)
        button("Retry").performClick()
        assertEquals(1, retried)
    }

    @Test
    fun `PhoneErrorCard - draws nothing under the title when there is nothing more to say`() {
        bed.show { PhoneErrorCard("Out of credits") }
        rule.onAllNodes(hasClickAction()).assertCountEquals(0)
        text("Out of credits").assertExists()
    }

    @Test
    fun `PhoneCutNotice - when it was cut off, Start over and Continue`() {
        var continued = 0
        var restarted = 0
        bed.show { PhoneCutNotice(18, { continued++ }, onRestart = { restarted++ }) }
        text("Reply cut off after 18s").assertExists()
        val notice = rule.onNode(SemanticsMatcher.keyIsDefined(live), useUnmergedTree = true)
        assertColor(c(light.warningBg).compositeOver(ground), notice.pixelAt(rule, 3.dp, 20.dp), "warning ground")
        button("Start over").performClick()
        button("Continue").performClick()
        assertEquals(1, continued)
        assertEquals(1, restarted)
    }

    @Test
    fun `PhoneCutNotice - offers Continue alone when nothing restarts it`() {
        bed.show { PhoneCutNotice(18, {}) }
        button("Start over").assertDoesNotExist()
        button("Continue").assertExists()
    }

    @Test
    fun `PhonePendingMessage - queued with Cancel, or not sent with the reason in danger`() {
        var cancelled = 0
        bed.show { PhonePendingMessage("How much on food?", PendingStatus.Queued, "queued · sends when you’re back", action = PendingAction("Cancel") { cancelled++ }) }
        button("Cancel").performClick()
        assertEquals(1, cancelled)
        assertEquals(c(light.text3), text("queued · sends when you’re back").textStyle().color)
    }

    @Test
    fun `PhonePendingMessage - a message that was not sent says why in danger`() {
        bed.show { PhonePendingMessage("Read the statements", PendingStatus.Failed, "not sent · Nomi server error 500", action = PendingAction("Retry") {}) }
        assertEquals(c(light.danger), text("not sent · Nomi server error 500").textStyle().color)
        button("Retry").assertExists()
    }

    @Test
    fun `PhonePendingMessage - the app’s failed message offers Retry, its queued one Cancel`() {
        var retried = 0
        var discarded = 0
        bed.show { Column { PhonePendingMessage("a", failed = true, onRetry = { retried++ }, onDiscard = { discarded++ }); PhonePendingMessage("b", failed = false, onRetry = { retried++ }, onDiscard = { discarded++ }) } }
        text("not sent").assertExists()
        text("queued · sends when you’re back").assertExists()
        button("Retry").performClick()
        button("Cancel").performClick()
        assertEquals(1, retried)
        assertEquals(1, discarded)
    }

    @Test
    fun `PhoneFormCard - folds a form that isn’t a reminder, a neutral tile, what’s filled in mono, and Edit title`() {
        var edited = 0
        bed.show { PhoneFormCard("Dinner booking", "28 Nov 2026 · 4 people", { edited++ }, owner = PhonePlanOwner(Crew.Nomi, "Nomi")) }
        assertEquals(bed.mono, text("28 Nov 2026 · 4 people").textStyle().fontFamily)
        rule.onNodeWithContentDescription("Edit reminder").assertDoesNotExist()
        rule.onNodeWithContentDescription("Edit Dinner booking").performClick()
        assertEquals(1, edited)
        text("Nomi").assertExists()
    }

    @Test
    fun `PhoneFormCard - draws no values line and no owner when there are none`() {
        bed.show { PhoneFormCard("Dinner booking", "", {}) }
        text("Dinner booking").assertExists()
        text("Nomi").assertDoesNotExist()
    }

    // PhoneMessageBubble

    @Test
    fun `wraps your message at 250, so the bubble is 278`() {
        bed.show(width = 390.dp) { PhoneMessageBubble("How much did I spend on food in October, without the office lunches and the coffee runs?") }
        assertDp(278f, rule.onNodeWithTag(PHONE_BUBBLE_TAG).width().value, "bubble")
    }

    @Test
    fun `a message that was not sent says so, with a retry on a finger’s 44`() {
        var retried = 0
        bed.show(coarsePointer = true) { PhoneMessageBubble("Read the statements", failed = true, onRetry = { retried++ }) }
        text("not sent").assertExists()
        assertEquals(c(light.danger), text("not sent").textStyle().color)
        assertDp(44f, button("Retry").height().value, "Retry")
        button("Retry").performClick()
        assertEquals(1, retried)
    }

    @Test
    fun `a sent message says nothing under it, and a failed one with nowhere to retry draws no Retry`() {
        bed.show { Column { PhoneMessageBubble("sent"); PhoneMessageBubble("lost", failed = true) } }
        text("not sent").assertExists()
        rule.onAllNodes(hasClickAction()).assertCountEquals(0)
    }

    // PhoneMessageEditor

    @Test
    fun `draws Cancel and Send 34 tall, 14 in - Cancel 15 over 400 in a border-strong stroke, Send 15 over 500 with a 14 arrow`() {
        bed.show(width = 390.dp) { PhoneMessageEditor("How much on food in October?", "saves as version 2", {}, {}) }
        val cancel = button("Cancel")
        val send = button("Send")
        assertDp(34f, cancel.height().value, "Cancel")
        assertDp(34f, send.height().value, "Send")
        val cancelStyle = text("Cancel").textStyle()
        assertEquals(15.sp, cancelStyle.fontSize)
        assertEquals(FontWeight.Normal, cancelStyle.fontWeight ?: FontWeight.Normal)
        assertEquals(c(light.text), cancelStyle.color)
        assertEquals(15.sp, text("Send").textStyle().fontSize)
        assertEquals(FontWeight.Medium, text("Send").textStyle().fontWeight)
        assertDp(14f, rule.onNode(hasGlyph(Lucide.ArrowUp), useUnmergedTree = true).width().value, "arrow")
        assertDp(14f, (text("Cancel").rect().left - cancel.rect().left).inDp(), "Cancel inset")
        assertDp(14f, (text("Send").rect().left - send.rect().left).inDp(), "Send inset")
        assertColor(c(light.borderStrong), cancel.pixelAt(rule, 20.dp, 0.5.dp), "Cancel stroke")
        val box = rule.onNodeWithTag(PHONE_EDITOR_TAG)
        assertColor(c(light.accent), box.pixelAt(rule, 100.dp, 0.5.dp), "accent stroke")
    }

    @Test
    fun `sends the edit on Enter, keeps Shift+Enter for a new line, cancels on Escape, and Send waits for a change`() {
        val saved = mutableListOf<String>()
        var cancelled = 0
        bed.show { PhoneMessageEditor("How much on food?", "saves as version 2", { saved += it }, { cancelled++ }) }
        val field = rule.onNode(hasSetTextAction())
        button("Send").assertIsNotEnabled()
        field.performKeyInput { pressKey(Key.Enter) }
        assertEquals(emptyList(), saved)
        field.performTextInput(" and rent ")
        button("Send").assertIsEnabled()
        field.performKeyInput { withKeyDown(Key.ShiftLeft) { pressKey(Key.Enter) } }
        assertEquals(emptyList(), saved)
        field.performKeyInput { pressKey(Key.Enter) }
        assertEquals(1, saved.size)
        assertTrue(saved.single().startsWith("How much on food? and rent"), saved.single())
        field.performKeyInput { pressKey(Key.Escape) }
        assertEquals(1, cancelled)
        button("Cancel").performClick()
        assertEquals(2, cancelled)
    }

    @Test
    fun `NumPadEnter sends the edit as Enter does`() {
        val saved = mutableListOf<String>()
        bed.show { PhoneMessageEditor("one", "saves as version 2", { saved += it }, {}) }
        val field = rule.onNode(hasSetTextAction())
        field.performTextInput(" two")
        field.performKeyInput { pressKey(Key.NumPadEnter) }
        assertEquals(listOf("one two"), saved)
    }

    @Test
    fun `grows the editor’s pills to 44 on a finger`() {
        bed.show(coarsePointer = true) { PhoneMessageEditor("one", "saves as version 2", {}, {}) }
        assertDp(44f, button("Cancel").height().value, "Cancel")
        assertDp(44f, button("Send").height().value, "Send")
    }
}

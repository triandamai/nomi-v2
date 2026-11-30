package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsTextField
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.pixelAtMiddle
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

/** Chat responses → Actions: anything that sends, spends, deletes or decides for you stops here and waits (frontend-new `chat/actions.svelte.test.ts`). */
@OptIn(ExperimentalTestApi::class)
class ChatActionsTest {
    // Ruling: tags and section labels are drawn in capitals by uppercasing the string (the web uses CSS), so those texts are matched in capitals.
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String, unmerged: Boolean = true) = rule.onNodeWithText(value, useUnmergedTree = unmerged)
    private fun radio(title: String) = rule.onNode(hasRole(Role.RadioButton) and hasText(title, substring = true))
    private fun checkbox(title: String) = rule.onNode(hasRole(Role.Checkbox) and hasText(title, substring = true))

    private val fields = listOf(KeyValue("to", "bu.sri.kosmawar@gmail.com"), KeyValue("subject", "Transfer sewa November sudah masuk"))
    private val draftBody = "Selamat siang Bu Sri, sewa kamar 3 untuk November sudah saya transfer."

    @Test
    fun `shows exactly what will happen and waits for you`() {
        var approved: Boolean? = null
        var rejected = 0
        var edited = 0
        bed.show {
            ApprovalCard(
                Crew.Tara, "Tara wants to send an email", fields = fields, body = draftBody, attachment = "bukti-transfer-nov.jpg · 212 KB",
                rememberLabel = "Don't ask again for Bu Sri", approveLabel = "Approve & send", approveIcon = Lucide.Send, rejectLabel = "Don't send",
                onApprove = { approved = it }, onReject = { rejected++ }, onEdit = { edited++ },
            )
        }
        text("NEEDS YOU").assertExists()
        assertEquals(bed.mono, text("to").textStyle().fontFamily)
        text("bu.sri.kosmawar@gmail.com").assertExists()
        text("bukti-transfer-nov.jpg · 212 KB").assertExists()
        text("Edit", false).performClick()
        text("Don't send", false).performClick()
        text("Approve & send", false).performClick()
        assertEquals(1, edited)
        assertEquals(1, rejected)
        assertEquals(false, approved)
    }

    @Test
    fun `remembers the choice for next time only when you tick it`() {
        var approved: Boolean? = null
        bed.show {
            ApprovalCard(
                Crew.Tara, "Tara wants to send an email", fields = fields, body = draftBody, rememberLabel = "Don't ask again for Bu Sri",
                approveLabel = "Approve & send", onApprove = { approved = it },
            )
        }
        checkbox("Don't ask again for Bu Sri").assertIsOff().performClick().assertIsOn()
        text("Approve & send", false).performClick()
        assertEquals(true, approved)
    }

    @Test
    fun `collapses to the outcome once approved, with where to see it`() {
        var opened = 0
        bed.show {
            ApprovalCard(
                Crew.Tara, "Tara sent the email to Bu Sri", status = ApprovalStatus.Approved, outcome = "Approved by you · sent 14:06",
                actionLabel = "View in Gmail", onAction = { opened++ },
                onApprove = {}, onReject = {}, onEdit = {},
            )
        }
        rule.onAllNodes(hasGlyph(Lucide.Check), useUnmergedTree = true).assertCountEquals(1)
        text("Approved by you · sent 14:06").assertExists()
        // Ruling: the web's "View in Gmail" is a link that opens a tab; native has no tab, so it is a text action that calls back.
        text("View in Gmail", false).performClick()
        assertEquals(1, opened)
        text("Edit", false).assertDoesNotExist()
        text("Approve", false).assertDoesNotExist()
        text("Decline", false).assertDoesNotExist()
    }

    @Test
    fun `says plainly nothing happened when you declined, and lets you undo`() {
        var undone = 0
        bed.show {
            ApprovalCard(
                Crew.Tara, "Tara's email to Bu Sri", status = ApprovalStatus.Rejected, outcome = "You chose not to send · nothing left your Gmail",
                actionLabel = "Undo", onAction = { undone++ },
            )
        }
        rule.onAllNodes(hasGlyph(Lucide.X), useUnmergedTree = true).assertCountEquals(1)
        assertEquals(c(light.text2), text("Tara's email to Bu Sri").textStyle().color)
        text("Undo", false).performClick()
        assertEquals(1, undone)
    }

    private val whenOptions = listOf(
        DecisionOption("3 days before", "25th, 09:00. Time to top up BCA if needed.", suggested = true),
        DecisionOption("On the day", "28th, 07:00. Least noise, no buffer."),
        DecisionOption("Both", "25th and 28th. Two pings a month."),
    )

    @Test
    fun `is one choice of many with the tradeoffs written out, the suggestion picked first`() {
        var confirmed = -1
        bed.show { DecisionCard("When should Kala remind you about rent?", whenOptions, { confirmed = it }) }
        text("When should Kala remind you about rent?").assertExists()
        radio("3 days before").assertIsSelected()
        text("SUGGESTED").assertExists()
        assertColor(c(light.accent), radio("3 days before").pixelAtMiddle(rule, 0.5.dp), "chosen option edge")
        radio("On the day").performClick()
        text("Use On the day", false).performClick()
        assertEquals(1, confirmed)
        text("Or type your own answer").assertExists()
    }

    @Test
    fun `moves between choices with the arrow keys, like any radio group`() {
        bed.show { DecisionCard("When?", whenOptions, {}) }
        radio("3 days before").performClick().requestFocus()
        radio("3 days before").performKeyInput { pressKey(Key.DirectionDown) }
        radio("On the day").assertIsSelected()
    }

    @Test
    fun `wraps the arrow keys from the last choice to the first, selection and focus together`() {
        bed.show { DecisionCard("When?", whenOptions, {}) }
        radio("Both").performClick().requestFocus()
        radio("Both").performKeyInput { pressKey(Key.DirectionDown) }
        radio("3 days before").assertIsSelected().assertIsFocused()
        radio("3 days before").performKeyInput { pressKey(Key.DirectionUp) }
        radio("Both").assertIsSelected().assertIsFocused()
    }

    @Test
    fun `moves the arrow keys from the focused choice, not the selected one`() {
        bed.show { DecisionCard("When?", whenOptions, {}) }
        radio("Both").requestFocus()
        radio("Both").performKeyInput { pressKey(Key.DirectionUp) }
        radio("On the day").assertIsSelected().assertIsFocused()
    }

    @Test
    fun `goes on with Enter from a focused choice`() {
        bed.show { ClarifyCard(Crew.Nomi, "Before I plan", questions, {}, {}) }
        radio("Whoosh").requestFocus()
        radio("Whoosh").performKeyInput { pressKey(Key.Enter) }
        text("2 of 2").assertExists()
    }

    @Test
    fun `goes on with Enter typed in the something else field`() {
        bed.show { ClarifyCard(Crew.Nomi, "Before I plan", questions, {}, {}) }
        rule.onNode(hasSetTextAction()).performTextInput("Fly")
        rule.onNode(hasSetTextAction()).requestFocus()
        rule.onNode(hasSetTextAction()).performKeyInput { pressKey(Key.Enter) }
        text("2 of 2").assertExists()
    }

    @Test
    fun `runs the plan with Enter from a focused choice`() {
        var ran: Pair<Int?, String?>? = null
        bed.show { PlanApproval(runOptions, { choice, keep -> ran = choice to keep }) }
        radio("Research only").performClick().requestFocus()
        radio("Research only").performKeyInput { pressKey(Key.Enter) }
        assertEquals(1 to null, ran)
    }

    private val subscriptions = listOf(
        SelectionItem("Netflix Premium", "monthly · BCA debit", "186.000"),
        SelectionItem("Spotify Duo", "monthly · GoPay", "54.990"),
        SelectionItem("Fitness First", "monthly · since Mar", "650.000"),
    )

    @Test
    fun `is many of many with a running count, and select all`() {
        var confirmed: List<Int>? = null
        bed.show {
            SelectionCard(
                Crew.Dana, "Which of these should Dana track as subscriptions?", subscriptions, "Track 2", { confirmed = it },
                initial = listOf(true, true, false), total = "Rp 240.990 / month", onSkip = {},
            )
        }
        checkbox("Netflix Premium").assertIsOn()
        checkbox("Fitness First").assertIsOff()
        text("2 selected · Rp 240.990 / month").assertExists()
        assertEquals(c(light.text3), text("650.000").textStyle().color)
        val all = text("Select all")
        assertEquals(12f, all.textStyle().fontSize.value)
        assertEquals(c(light.text2), all.textStyle().color)
        text("Select all", false).performClick()
        checkbox("Fitness First").assertIsOn()
        text("Clear").assertExists()
        text("Track 2", false).performClick()
        assertEquals(listOf(0, 1, 2), confirmed)
    }

    @Test
    fun `arrives prefilled inline and submits as a form`() {
        var submitted = 0
        var cancelled = 0
        bed.show {
            FormCard(Crew.Kala, "New reminder", "Save reminder", { submitted++ }, meta = "prefilled from chat", onCancel = { cancelled++ }) {
                DsTextField("What", "Pay kos rent to Bu Sri", {})
            }
        }
        text("prefilled from chat").assertExists()
        rule.onNode(hasSetTextAction()).assertTextContains("Pay kos rent to Bu Sri")
        text("Save reminder", false).performClick()
        assertEquals(1, submitted)
        text("Cancel", false).performClick()
        assertEquals(1, cancelled)
    }

    @Test
    fun `offers follow-ups as optional next questions`() {
        var picked: String? = null
        bed.show { FollowUps(listOf("Compare with the last three months", "Set a weekly food budget of Rp 500rb"), { picked = it }) }
        text("FOLLOW UP").assertExists()
        rule.onAllNodes(hasGlyph(Lucide.CornerDownRight), useUnmergedTree = true).assertCountEquals(2)
        text("Set a weekly food budget of Rp 500rb", false).performClick()
        assertEquals("Set a weekly food budget of Rp 500rb", picked)
    }

    @Test
    fun `answers the last question with one tap`() {
        var picked: String? = null
        bed.show { QuickReplies(listOf("Yes, set it", "Change the time", "Not now"), { picked = it }) }
        // The web asserts the radius is not the 6px of a button: a reply is a pill.
        assertColor(c(light.bg), text("Change the time", false).pixelAt(rule, 0.dp, 0.dp), "pill corner is cut away")
        text("Change the time", false).performClick()
        assertEquals("Change the time", picked)
    }

    private val questions = listOf(
        ClarifyQuestion(
            topic = "Getting there", title = "How do you want to get to Bandung?", helper = "You and Sari, from Jakarta.",
            options = listOf(ClarifyOption("Whoosh high-speed train", "45 min from Halim.", recommended = true), ClarifyOption("Drive", "3–4 hours with weekend traffic.")),
            other = true,
        ),
        ClarifyQuestion(
            topic = "What to cover", title = "What should the plan cover?", multiple = true,
            options = listOf(ClarifyOption("Train tickets"), ClarifyOption("Where to stay"), ClarifyOption("Reminders")),
        ),
    )

    private fun topic(name: String) = rule.onNode(hasRole(Role.Tab) and hasText(name))

    @Test
    fun `asks one question at a time, numbered, the recommendation picked first`() {
        bed.show { ClarifyCard(Crew.Nomi, "Before I plan: 2 quick questions", questions, {}, {}) }
        text("1 of 2").assertExists()
        text("How do you want to get to Bandung?").assertExists()
        radio("Whoosh high-speed train").assertIsSelected()
        text("RECOMMENDED").assertExists()
        rule.onNode(hasSetTextAction()).assertExists()
        text("Something else…").assertExists()
        text("1–3 to pick · ↵ next · esc skip all").assertExists()
        // The current topic is the one selected tab; a later topic has no check yet.
        topic("Getting there").assertExists()
        topic("What to cover").assert(!hasGlyph(Lucide.Check))
    }

    @Test
    fun `marks a question answered only once you have been to it`() {
        val withDefaults = listOf(questions[0], questions[0].copy(topic = "Budget"))
        bed.show { ClarifyCard(Crew.Nomi, "Before I plan", withDefaults, {}, {}) }
        topic("Budget").assert(!hasGlyph(Lucide.Check))
        text("Next", false).performClick()
        topic("Getting there").assert(hasGlyph(Lucide.Check))
    }

    @Test
    fun `picks by number, goes on, and gathers many-of-many answers to review`() {
        var finished: List<ClarifyAnswer?>? = null
        bed.show { ClarifyCard(Crew.Nomi, "Before I plan", questions, { finished = it }, {}) }
        radio("Drive").performClick().requestFocus()
        radio("Drive").performKeyInput { pressKey(Key.One) }
        radio("Whoosh").assertIsSelected()
        radio("Whoosh").performKeyInput { pressKey(Key.Two) }
        radio("Drive").assertIsSelected()
        text("Next", false).performClick()
        text("2 of 2").assertExists()
        text("0 selected · space to toggle · ↵ review").assertExists()
        checkbox("Train tickets").performClick()
        checkbox("Reminders").performClick()
        text("2 selected · space to toggle · ↵ review").assertExists()
        topic("Getting there").assert(hasGlyph(Lucide.Check))
        text("Review answers", false).performClick()
        assertEquals(listOf(ClarifyAnswer.Choice(1), ClarifyAnswer.Choices(listOf(0, 2))), finished)
    }

    @Test
    fun `goes back, skips a question, or skips them all with escape`() {
        var finished: List<ClarifyAnswer?>? = null
        var skippedAll = 0
        bed.show { ClarifyCard(Crew.Nomi, "Before I plan", questions, { finished = it }, { skippedAll++ }) }
        text("Back", false).assertIsNotEnabled()
        text("Skip", false).performClick()
        text("2 of 2").assertExists()
        text("Back", false).performClick()
        text("1 of 2").assertExists()
        rule.onNode(hasSetTextAction()).performTextInput("Fly")
        topic("What to cover").performClick()
        text("Review answers", false).performClick()
        assertEquals(listOf(ClarifyAnswer.Other("Fly"), ClarifyAnswer.Choices(emptyList())), finished)
        checkbox("Train tickets").performClick().requestFocus()
        checkbox("Train tickets").performKeyInput { pressKey(Key.Escape) }
        assertEquals(1, skippedAll)
    }

    @Test
    fun `lists your answers, marks a default it picked and says why, then makes the plan`() {
        var edited = -1
        var confirmed = 0
        bed.show {
            ClarifyReview(
                listOf(ReviewAnswer("Getting there", "Whoosh high-speed train"), ReviewAnswer("Dates", "Sat 1 – Sun 2 Nov", isDefault = true)),
                { edited = it }, {}, { confirmed++ }, assumption = "You skipped Dates, so I picked the next free weekend.",
            )
        }
        text("Your answers").assertExists()
        text("2 of 2").assertExists()
        text("DEFAULT").assertExists()
        text("You skipped Dates, so I picked the next free weekend.").assertExists()
        text("Nothing runs yet. You’ll see the plan first.").assertExists()
        rule.onNodeWithContentDescription("Change Dates").performClick()
        assertEquals(1, edited)
        text("Make the plan", false).performClick()
        assertEquals(1, confirmed)
    }

    @Test
    fun `folds to one line once answered`() {
        var opened = 0
        bed.show { ClarifyAnswered(4, "Whoosh · Rp 3,5 jt · 1–2 Nov · 5 topics", { opened++ }) }
        val row = rule.onNode(hasRole(Role.Button) and hasText("Answered 4 questions"))
        row.assertExists()
        assertEquals(bed.mono, text("Whoosh · Rp 3,5 jt · 1–2 Nov · 5 topics").textStyle().fontFamily)
        row.performClick()
        assertEquals(1, opened)
    }

    private val runOptions = listOf(
        RunOption("Run it, ask before anything leaves Nomi", "Research runs freely.", recommended = true),
        RunOption("Research only", "Nothing is drafted, shared or tracked."),
    )

    @Test
    fun `asks how to run the plan, the recommendation first`() {
        var ran: Pair<Int?, String?>? = null
        bed.show { PlanApproval(runOptions, { choice, keep -> ran = choice to keep }) }
        text("Ready to run this plan?").assertExists()
        radio("Run it, ask before anything leaves Nomi").assertIsSelected()
        text("1–3 to pick · ↵ confirm").assertExists()
        radio("Research only").performClick()
        assertColor(c(light.accentBg).compositeOver(c(light.bg)), radio("Research only").pixelAt(rule, 100.dp, 3.dp), "chosen option fill")
        text("Run plan", false).performClick()
        assertEquals(1 to null, ran)
    }

    @Test
    fun `keeps planning with what you want changed, and says so on the button`() {
        var ran: Pair<Int?, String?>? = null
        bed.show { PlanApproval(runOptions, { choice, keep -> ran = choice to keep }) }
        rule.onNode(hasSetTextAction()).performTextInput("Add a museum on Sunday")
        radio("Keep planning").assertIsSelected()
        text("Send changes", false).performClick()
        assertEquals(null to "Add a museum on Sunday", ran)
    }

    @Test
    fun `starts where it is told, with the answers so far`() {
        bed.show { ClarifyCard(Crew.Nomi, "Before I plan", questions, {}, {}, startStep = 1, given = listOf(ClarifyAnswer.Choice(1))) }
        text("2 of 2").assertExists()
        topic("Getting there").assert(hasGlyph(Lucide.Check))
    }
}

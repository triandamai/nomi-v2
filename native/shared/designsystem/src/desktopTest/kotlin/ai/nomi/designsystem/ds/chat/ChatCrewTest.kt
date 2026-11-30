package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.pixelLeftOf
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

/**
 * Chat responses → Crew behaviour (frontend-new `chat/crew.svelte.test.ts`): hand-offs are visible, limits are explained with
 * an alternative, memory is never silent, and long work can run without you watching. Ruling: where the web renders a link
 * (`href`, opens a tab) the native component takes a callback, so the case asserts the callback instead of the link target.
 */
@OptIn(ExperimentalTestApi::class)
class ChatCrewTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String, unmerged: Boolean = true) = rule.onNodeWithText(value, useUnmergedTree = unmerged)

    @Test
    fun `shows who handed the question to whom, and why, with a way back`() {
        var back = 0
        bed.show { Handoff(StepOwner(Crew.Nomi, "Nomi"), StepOwner(Crew.Dana, "Dana"), reason = "she has your transaction records", onBack = { back++ }) }
        rule.onAllNodes(hasGlyph(Lucide.ArrowRight), useUnmergedTree = true).assertCountEquals(1)
        text("Nomi handed this to Dana").assertExists()
        assertEquals(bed.mono, text("she has your transaction records").textStyle().fontFamily)
        text("Ask Nomi instead", false).performClick()
        assertEquals(1, back)
    }

    @Test
    fun `says what it can't do, why, and what it can do instead`() {
        var remind = 0
        var cancelPage = 0
        bed.show {
            Boundary(
                "I can't cancel subscriptions for you", "Nomi only records money. Here’s what I can do instead:",
                alternatives = listOf(
                    Alternative(Crew.Kala, "Remind me 3 days before the next charge", "Kala · 2 Nov, 09:00", onClick = { remind++ }),
                    Alternative(Crew.Nomi, "Open Netflix's cancel page", "netflix.com/cancelplan", external = true, onClick = { cancelPage++ }),
                ),
            )
        }
        rule.onAllNodes(hasGlyph(Lucide.Shield), useUnmergedTree = true).assertCountEquals(1)
        text("Nomi only records money. Here’s what I can do instead:").assertExists()
        text("Remind me 3 days before the next charge", false).performClick()
        assertEquals(1, remind)
        rule.onAllNodes(hasGlyph(Lucide.ArrowUpRight), useUnmergedTree = true).assertCountEquals(1)
        text("Open Netflix's cancel page", false).performClick()
        assertEquals(1, cancelPage)
    }

    @Test
    fun `says when an answer used something it remembers`() {
        var managed = 0
        bed.show { MemoryUsed("Sari is vegetarian", onManage = { managed++ }) }
        text("From memory: Sari is vegetarian").assertExists()
        text("Manage", false).performClick()
        assertEquals(1, managed)
    }

    @Test
    fun `folds several remembered facts into one line that opens to show them all`() {
        bed.show { MemoryUsed("Sari is vegetarian", more = listOf("You live in Bandung", "Payday is the 25th", "You prefer trains")) }
        val toggle = text("From memory: Sari is vegetarian and 3 more", false)
        toggle.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Collapsed"))
        text("You live in Bandung").assertDoesNotExist()
        toggle.performClick()
        toggle.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Expanded"))
        text("You live in Bandung").assertExists()
        text("Payday is the 25th").assertExists()
        text("You prefer trains").assertExists()
    }

    @Test
    fun `says when it saved something new, which you can edit or undo`() {
        var edited = 0
        var undone = 0
        bed.show { MemorySaved("you and Sari prefer trains to driving", onEdit = { edited++ }, onUndo = { undone++ }) }
        text("Saved to memory: you and Sari prefer trains to driving").assertExists()
        rule.onAllNodes(hasGlyph(Lucide.BookmarkPlus, c(light.accent)), useUnmergedTree = true).assertCountEquals(1)
        text("Edit", false).performClick()
        text("Undo", false).performClick()
        assertEquals(1 to 1, edited to undone)
    }

    @Test
    fun `asks to connect a tool, saying exactly what it can do and that you can disconnect`() {
        var later = 0
        var connected = 0
        bed.show {
            ConnectPrompt(
                Crew.Tara, Lucide.Calendar, "Google Calendar", "Tara needs it to check your weekends", "Read your events and free/busy times",
                { connected++ }, alternative = "Or tell me your free weekends", onLater = { later++ },
            )
        }
        text("Connect Google Calendar").assertExists()
        text("Nothing is created or changed without asking").assertExists()
        text("Disconnect any time in Settings › Connections").assertExists()
        text("Connect", false).performClick()
        assertEquals(1, connected)
        text("Not now", false).performClick()
        assertEquals(1, later)
    }

    @Test
    fun `lets you edit the draft, sent exactly as you wrote it`() {
        var saved: String? = null
        bed.show {
            ApprovalCard(
                Crew.Tara, "Editing Tara's email", status = ApprovalStatus.Editing, fields = listOf(KeyValue("to", "bu.sri.kosmawar@gmail.com")),
                body = "Selamat siang Bu Sri.", approveLabel = "Save & send", onSave = { saved = it }, onCancel = {},
            )
        }
        text("EDITING").assertExists()
        val draft = rule.onNode(hasSetTextAction())
        assertColor(c(light.accent), draft.pixelLeftOf(rule, 10.5.dp), "draft edge (the field is inset 11dp from its border)")
        text("Your edits are sent as written. Tara won't rewrite them.").assertExists()
        draft.performTextReplacement("Selamat siang Bu Sri. Mohon maaf telat dua hari ya, Bu.")
        text("Save & send", false).performClick()
        assertEquals("Selamat siang Bu Sri. Mohon maaf telat dua hari ya, Bu.", saved)
    }

    @Test
    fun `says you can leave while it works, and roughly how long`() {
        bed.show { BackgroundNote(eta = "~3 min") }
        text("You can leave this chat. I'll post the result here and in Inbox.").assertExists()
        assertEquals(bed.mono, text("~3 min").textStyle().fontFamily)
    }

    @Test
    fun `shows who is working and stops them all in danger`() {
        var stopped = 0
        bed.show { CrewWorking(listOf(Crew.Nomi, Crew.Dana, Crew.Tara), onStop = { stopped++ }) }
        text("3 crew working on this chat").assertExists()
        assertEquals(c(light.danger), text("Stop all").textStyle().color)
        text("Stop all", false).performClick()
        assertEquals(1, stopped)
    }

    @Test
    fun `lists what the supervisor stopped, task by task, and what was not undone`() {
        var resumed = 0
        bed.show {
            SupervisorStopped(
                listOf(
                    StoppedTask(Crew.Nomi, "Find Whoosh trains", TaskState.Done, "done before stop"),
                    StoppedTask(Crew.Nomi, "Shortlist guesthouses", TaskState.Stopped, "stopped at 2 of 3 found"),
                    StoppedTask(Crew.Tara, "Share itinerary with Sari", TaskState.Waiting, "not started · nothing sent"),
                ),
                meta = "14:31 · you asked", onDiscard = {}, onResume = { resumed++ },
            )
        }
        text("Supervisor stopped 3 tasks").assertExists()
        // The web counts three list items; native has no list role, so it counts the three tasks and their three marks.
        listOf("Find Whoosh trains", "Shortlist guesthouses", "Share itinerary with Sari").forEach { text(it).assertExists() }
        rule.onAllNodes(hasGlyph(Lucide.Check), useUnmergedTree = true).assertCountEquals(1)
        rule.onAllNodes(hasGlyph(Lucide.Square), useUnmergedTree = true).assertCountEquals(1)
        rule.onAllNodes(hasGlyph(Lucide.CircleDashed), useUnmergedTree = true).assertCountEquals(1)
        text("Nothing that left Nomi was undone.").assertExists()
        text("Resume", false).performClick()
        assertEquals(1, resumed)
    }

    @Test
    fun `says you were signed out and that your draft is kept`() {
        var signedIn = 0
        bed.show { SessionExpired({ signedIn++ }, draft = "Find Whoosh trains for Sat 1 Nov…") }
        text("You've been signed out").assertExists()
        text("draft kept").assertExists()
        // The draft sits on the page ground, inside a card on the surface.
        assertColor(c(light.bg), text("Find Whoosh trains for Sat 1 Nov…").pixelAt(rule, (-4).dp, 0.dp), "draft ground")
        text("Sign in again", false).performClick()
        assertEquals(1, signedIn)
    }
}

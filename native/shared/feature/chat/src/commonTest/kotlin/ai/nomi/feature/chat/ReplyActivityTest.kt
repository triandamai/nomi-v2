package ai.nomi.feature.chat

import ai.nomi.data.Message
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private fun message(id: String, role: String, content: String, at: Long, json: String? = null, agent: String? = null) =
    Message(id, "s1", role, null, agent, content, json, at, "sent")

private fun thought(id: String, text: String, at: Long, agent: String? = null) =
    message(id, "assistant", "", at, """[{"kind":"reasoning","text":"$text"}]""", agent)

class ReplyActivityTest {
    @Test
    fun thinkingFoldsIntoTheReplyItLedTo() {
        val entries = groupThinking(
            listOf(
                message("u1", "user", "Plan it", 1),
                thought("t1", "Check the weather", 2),
                message("legacy", "assistant", "🧠 Then the market hours", 3),
                message("a1", "assistant", "Here's the plan", 4),
            ),
        )
        assertEquals(listOf("u1", "a1"), entries.map { it.message.id })
        assertEquals(listOf("Check the weather", "Then the market hours"), entries[1].thinking)
        assertEquals(false, entries[1].thinkingOnly)
    }

    @Test
    fun thinkingWithNoReplyYetStaysWhereItBegan() {
        val entries = groupThinking(
            listOf(
                message("u1", "user", "Plan it", 1),
                thought("t1", "Working on it", 2, agent = "Koda"),
                message("a1", "assistant", "Nomi's note", 3),
            ),
        )
        assertEquals(listOf("u1", "t1", "a1"), entries.map { it.message.id })
        assertTrue(entries[1].thinkingOnly)
        assertEquals(listOf("Working on it"), entries[1].thinking)
    }

    @Test
    fun thinkingTheEngineAlreadyFoldedStaysOnTheReply() {
        val entries = groupThinking(
            listOf(
                message("u1", "user", "Plan it", 1),
                message("a1", "assistant", "Here's the plan", 4).copy(thinking = listOf("Check the weather")),
            ),
        )
        assertEquals(listOf("u1", "a1"), entries.map { it.message.id })
        assertEquals(listOf("Check the weather"), entries[1].thinking)
        assertEquals(false, entries[1].thinkingOnly)
    }

    @Test
    fun liveThinkingTheEngineFoldedShowsOnceWhereItBegan() {
        val entries = groupThinking(
            listOf(
                message("u1", "user", "Plan it", 1),
                thought("t1", "Working on it", 2, agent = "Koda").copy(thinking = listOf("Working on it", "Reading files"), thinkingOnly = true),
            ),
        )
        assertEquals(listOf("u1", "t1"), entries.map { it.message.id })
        assertTrue(entries[1].thinkingOnly)
        assertEquals(listOf("Working on it", "Reading files"), entries[1].thinking)
    }

    @Test
    fun readsTheStepsAndNamesThemAsTheWebDoes() {
        val steps = parseReplySteps(
            """[{"tool":"web_search","detail":"rust","ok":true},{"tool":"delegate_to_agent","detail":"money","ok":true},{"tool":"odd_tool","ok":false,"output":"boom"}]""",
        )
        assertEquals(
            listOf("Searched the web", "Handed it to Money", "Used odd tool"),
            steps.map(::stepLabel),
        )
        assertEquals(false, steps[2].ok)
        assertEquals("boom", steps[2].output)
        assertEquals(emptyList(), parseReplySteps("not json"))
    }

    @Test
    fun phasesReadAsWhatTheCrewIsDoing() {
        assertEquals("checking your transactions", phaseActivity("calling_tool", "list_transactions"))
        assertEquals("using web search", phaseActivity("calling_tool", "web_search"))
        assertEquals("finalizing a reply", phaseActivity("writing_reply", null))
        assertEquals("still working on it", phaseActivity("slow", null))
    }

    @Test
    fun standaloneFileChangesFoldIntoTheReplyTimelineInsteadOfNoisyBubbles() {
        val entries = groupThinking(
            listOf(
                message("u1", "user", "Update banner", 1),
                message(
                    "f1",
                    "assistant",
                    "",
                    2,
                    json = """[{"kind":"file_write","path":"src/Banner.svelte","content":"a\nb\nc"}]""",
                    agent = "Koda",
                ),
                message(
                    "f2",
                    "assistant",
                    "",
                    3,
                    json = """[{"kind":"file_delete","path":"src/Old.svelte","previous_content":"x\ny"}]""",
                    agent = "Koda",
                ),
                message("a1", "assistant", "Done updating the banner.", 4, agent = "Koda"),
            ),
        )
        assertEquals(listOf("u1", "a1"), entries.map { it.message.id })
        assertEquals(listOf("write_file", "delete_file"), entries[1].foldedSteps.map { it.tool })
        assertEquals(listOf("src/Banner.svelte", "src/Old.svelte"), entries[1].foldedSteps.map { it.detail })
    }
}

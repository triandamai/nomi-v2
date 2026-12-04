package ai.nomi.feature.chat

import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.text
import kotlinx.coroutines.runBlocking
import kotlin.test.Test
import kotlin.test.assertEquals

/** The words for the crew's steps and phases, read from the English strings as the web says them. */
class ReplyActivityLabelsTest {
    private fun UiText.shown(): String = runBlocking { text() }

    @Test
    fun stepsAreNamedAsTheWebDoes() {
        val steps = parseReplySteps(
            """[{"tool":"web_search","detail":"rust","ok":true},{"tool":"delegate_to_agent","detail":"money","ok":true},{"tool":"odd_tool","ok":false,"output":"boom"}]""",
        )
        assertEquals(listOf("Searched the web", "Handed it to Money", "Used odd tool"), steps.map { stepLabel(it).shown() })
    }

    @Test
    fun phasesReadAsWhatTheCrewIsDoing() {
        assertEquals("checking your transactions", phaseActivity("calling_tool", "list_transactions").shown())
        assertEquals("using web search", phaseActivity("calling_tool", "web_search").shown())
        assertEquals("finalizing a reply", phaseActivity("writing_reply", null).shown())
    }
}

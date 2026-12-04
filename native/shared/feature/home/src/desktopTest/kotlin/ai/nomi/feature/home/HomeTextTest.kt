package ai.nomi.feature.home

import ai.nomi.network.CrewMemberDto
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.text
import kotlinx.coroutines.runBlocking
import kotlin.test.Test
import kotlin.test.assertEquals

class HomeTextTest {
    @Test
    fun greetingFollowsTheHourAndUsesTheFirstName() {
        assertEquals("Still up, Ana.", greeting(hour = 3, displayName = "Ana Lima").shown())
        assertEquals("Morning, Ana.", greeting(hour = 9, displayName = "Ana Lima").shown())
        assertEquals("Afternoon.", greeting(hour = 14, displayName = null).shown())
        assertEquals("Evening.", greeting(hour = 20, displayName = "  ").shown())
    }

    @Test
    fun subtitleSaysWhereTheCrewIsWorking() {
        assertEquals("What should we get done?", subtitle(workingChats = 0).shown())
        assertEquals("Your crew is working in 1 chat.", subtitle(workingChats = 1).shown())
        assertEquals("Your crew is working in 3 chats.", subtitle(workingChats = 3).shown())
    }

    @Test
    fun crewIsBusiestFirstKeepingRosterOrderForTies() {
        fun m(type: String, state: String) = CrewMemberDto(type, type, "", false, null, null, null, state, "")
        val roster = listOf(m("chitchat", "idle"), m("money", "done"), m("coding", "working"), m("planning", "waiting"), m("files", "idle"))
        assertEquals(listOf("coding", "planning", "money", "chitchat", "files"), crewByActivity(roster).map { it.agentType })
    }
}

/** The words a message shows, in the test JVM's (English) language. */
private fun UiText.shown(): String = runBlocking { text() }

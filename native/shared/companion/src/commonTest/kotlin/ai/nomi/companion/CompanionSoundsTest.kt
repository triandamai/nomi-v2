package ai.nomi.companion

import kotlinx.coroutines.flow.MutableStateFlow
import kotlin.test.Test
import kotlin.test.assertEquals

class CompanionSoundsTest {
    @Test
    fun playsOnlyWhileSoundsAreOn() {
        val played = mutableListOf<CompanionSound>()
        val enabled = MutableStateFlow(true)
        val sounds = CompanionSounds(SoundPlayer { played += it }, enabled)
        sounds.play(CompanionSound.Open)
        enabled.value = false
        sounds.play(CompanionSound.Close)
        assertEquals(listOf(CompanionSound.Open), played)
    }

    @Test
    fun aMotionPlaysTheSoundForItsChange() {
        val played = mutableListOf<CompanionSound>()
        val sounds = CompanionSounds(SoundPlayer { played += it }, MutableStateFlow(true))
        sounds.changed(CompanionUiState.Idle(), CompanionUiState.Expanded(card = null))
        sounds.changed(CompanionUiState.Idle(unreadCount = 1), CompanionUiState.Idle(unreadCount = 2))
        assertEquals(listOf(CompanionSound.Open), played)
    }
}

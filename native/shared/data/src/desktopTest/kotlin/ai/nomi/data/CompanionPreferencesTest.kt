package ai.nomi.data

import kotlin.test.Test
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class CompanionPreferencesTest {
    @Test
    fun everySwitchStartsOnWhenNothingWasSaved() {
        val preferences = CompanionPreferences(InMemoryDeviceSettings())
        assertTrue(preferences.islandEnabled.value)
        assertTrue(preferences.bubbleEnabled.value)
        assertTrue(preferences.soundsEnabled.value)
    }

    @Test
    fun aSwitchTurnedOffStaysOffAfterARestart() {
        val device = InMemoryDeviceSettings()
        CompanionPreferences(device).apply {
            setIslandEnabled(false)
            setBubbleEnabled(false)
            setSoundsEnabled(false)
        }

        val restarted = CompanionPreferences(device)
        assertFalse(restarted.islandEnabled.value)
        assertFalse(restarted.bubbleEnabled.value)
        assertFalse(restarted.soundsEnabled.value)
    }
}

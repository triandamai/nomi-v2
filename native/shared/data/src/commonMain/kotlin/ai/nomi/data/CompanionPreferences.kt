package ai.nomi.data

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

private const val ISLAND_KEY = "companion.island"
private const val BUBBLE_KEY = "companion.bubble"
private const val SOUNDS_KEY = "companion.sounds"

/**
 * User toggles for the companion surfaces: the desktop Dynamic Island, the mobile/in-app Messenger chat-head bubble,
 * and the companion's sounds. They're per device and saved in [device], so they survive a restart; each starts on.
 */
class CompanionPreferences(private val device: DeviceSettings = InMemoryDeviceSettings()) {
    private val mutableIslandEnabled = MutableStateFlow(device.getBoolean(ISLAND_KEY) ?: true)
    val islandEnabled: StateFlow<Boolean> = mutableIslandEnabled.asStateFlow()

    private val mutableBubbleEnabled = MutableStateFlow(device.getBoolean(BUBBLE_KEY) ?: true)
    val bubbleEnabled: StateFlow<Boolean> = mutableBubbleEnabled.asStateFlow()

    private val mutableSoundsEnabled = MutableStateFlow(device.getBoolean(SOUNDS_KEY) ?: true)

    /** Whether the companion plays a short sound as it moves (opens, closes, peeks, is dragged, lands, is dismissed). */
    val soundsEnabled: StateFlow<Boolean> = mutableSoundsEnabled.asStateFlow()

    fun setSoundsEnabled(enabled: Boolean) {
        mutableSoundsEnabled.value = enabled
        device.putBoolean(SOUNDS_KEY, enabled)
    }

    fun setIslandEnabled(enabled: Boolean) {
        mutableIslandEnabled.value = enabled
        device.putBoolean(ISLAND_KEY, enabled)
    }

    fun setBubbleEnabled(enabled: Boolean) {
        mutableBubbleEnabled.value = enabled
        device.putBoolean(BUBBLE_KEY, enabled)
    }
}

package ai.nomi.data

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/**
 * User toggles for the companion surfaces: the desktop Dynamic Island and the mobile/in-app Messenger chat-head bubble.
 */
class CompanionPreferences {
    private val mutableIslandEnabled = MutableStateFlow(true)
    val islandEnabled: StateFlow<Boolean> = mutableIslandEnabled.asStateFlow()

    private val mutableBubbleEnabled = MutableStateFlow(true)
    val bubbleEnabled: StateFlow<Boolean> = mutableBubbleEnabled.asStateFlow()

    private val mutableSoundsEnabled = MutableStateFlow(true)

    /** Whether the companion plays a short sound as it moves (opens, closes, peeks, is dragged, lands, is dismissed). */
    val soundsEnabled: StateFlow<Boolean> = mutableSoundsEnabled.asStateFlow()

    fun setSoundsEnabled(enabled: Boolean) {
        mutableSoundsEnabled.value = enabled
    }

    fun setIslandEnabled(enabled: Boolean) {
        mutableIslandEnabled.value = enabled
    }

    fun setBubbleEnabled(enabled: Boolean) {
        mutableBubbleEnabled.value = enabled
    }
}

package ai.nomi.feature.settings

import ai.nomi.data.AppStateStore
import ai.nomi.data.CompanionPreferences
import ai.nomi.data.Executor
import ai.nomi.data.ProfileDto
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

class SettingsViewModel(
    private val driver: ChatCoreDriver,
    private val appState: AppStateStore,
    private val companionPreferences: CompanionPreferences? = null,
    private val log: (String) -> Unit = {},
) : ViewModel() {
    /** Who is signed in; null until loaded (or when it couldn't be). */
    val profile: StateFlow<ProfileDto?> = appState.profile

    val theme: StateFlow<String> = appState.theme
    val timezone: StateFlow<String> = appState.timezone
    val language: StateFlow<String> = appState.language
    val islandEnabled: StateFlow<Boolean> = companionPreferences?.islandEnabled ?: MutableStateFlow(true).asStateFlow()
    val bubbleEnabled: StateFlow<Boolean> = companionPreferences?.bubbleEnabled ?: MutableStateFlow(true).asStateFlow()
    val soundsEnabled: StateFlow<Boolean> = companionPreferences?.soundsEnabled ?: MutableStateFlow(true).asStateFlow()

    init {
        viewModelScope.launch { appState.refreshAccount() }
    }

    fun selectTheme(theme: String) {
        updatePreference("theme", theme)
    }

    fun selectTimezone(timezone: String) {
        updatePreference("timezone", timezone)
    }

    fun selectLanguage(language: String) {
        updatePreference("language", language)
    }

    fun setIslandEnabled(enabled: Boolean) {
        companionPreferences?.setIslandEnabled(enabled)
    }

    fun setSoundsEnabled(enabled: Boolean) {
        companionPreferences?.setSoundsEnabled(enabled)
    }

    fun setBubbleEnabled(enabled: Boolean) {
        companionPreferences?.setBubbleEnabled(enabled)
    }

    /** The shell returns to sign-in once [AppStateStore.signedIn] flips. */
    fun signOut() = appState.signOut()

    private fun updatePreference(key: String, value: String) {
        viewModelScope.launch {
            Executor.run(
                context = "settings: update $key",
                onError = { _, raw -> log("settings: update $key failed: $raw") },
            ) {
                driver.execute(
                    CoreCommand.UpdatePreferences(
                        patch = buildJsonObject { put(key, value) },
                    ),
                )
            }
        }
    }
}

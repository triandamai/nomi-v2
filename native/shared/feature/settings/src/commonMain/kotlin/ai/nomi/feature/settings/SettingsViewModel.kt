package ai.nomi.feature.settings

import ai.nomi.data.AppErrorHandler
import ai.nomi.data.AppearanceRepository
import ai.nomi.data.CompanionPreferences
import ai.nomi.data.SessionGate
import ai.nomi.data.THEME_SYSTEM
import ai.nomi.network.HomeApi
import ai.nomi.network.ProfileDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

class SettingsViewModel(
    private val gate: SessionGate,
    private val home: HomeApi,
    private val appearance: AppearanceRepository? = null,
    private val companionPreferences: CompanionPreferences? = null,
    private val log: (String) -> Unit = {},
) : ViewModel() {
    private val fallbackProfile = MutableStateFlow<ProfileDto?>(null)

    /** Who is signed in; null until loaded (or when it couldn't be). */
    val profile: StateFlow<ProfileDto?> = appearance?.profile ?: fallbackProfile.asStateFlow()

    val theme: StateFlow<String> = appearance?.theme ?: MutableStateFlow(THEME_SYSTEM).asStateFlow()
    val timezone: StateFlow<String> = appearance?.timezone ?: MutableStateFlow("UTC").asStateFlow()
    val language: StateFlow<String> = appearance?.language ?: MutableStateFlow(LANGUAGE_EN).asStateFlow()
    val islandEnabled: StateFlow<Boolean> = companionPreferences?.islandEnabled ?: MutableStateFlow(true).asStateFlow()
    val bubbleEnabled: StateFlow<Boolean> = companionPreferences?.bubbleEnabled ?: MutableStateFlow(true).asStateFlow()
    val soundsEnabled: StateFlow<Boolean> = companionPreferences?.soundsEnabled ?: MutableStateFlow(true).asStateFlow()

    init {
        if (appearance != null) {
            viewModelScope.launch { appearance.refresh() }
        } else {
            viewModelScope.launch {
                AppErrorHandler.run(
                    context = "settings: load profile",
                    onError = { _, raw -> log("settings: load profile failed: $raw") },
                ) {
                    fallbackProfile.value = home.profile()
                }
            }
        }
    }

    fun selectTheme(theme: String) {
        appearance?.selectTheme(theme)
    }

    fun selectTimezone(timezone: String) {
        appearance?.selectTimezone(timezone)
    }

    fun selectLanguage(language: String) {
        appearance?.selectLanguage(language)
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

    /** The shell returns to sign-in once [SessionGate.signedIn] flips. */
    fun signOut() = gate.signOut()
}

package ai.nomi.app.screens.profile

import ai.nomi.core.AppError
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppErrorHandler
import ai.nomi.data.AppearanceRepository
import ai.nomi.data.SaveProfileOutcome
import ai.nomi.network.ProfileDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlin.time.Clock

/** Why a save didn't go through: a taken username (said under the field) or anything else (said in a toast). */
sealed interface ProfileFailure {
    data object UsernameTaken : ProfileFailure
    data class Other(val message: String?) : ProfileFailure
}

/** Saves the person's name and username (`PUT /api/profile`) and holds who they are as saved. */
class ProfileViewModel(
    private val appearance: AppearanceRepository,
    private val clock: Clock = Clock.System,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    val profile: StateFlow<ProfileDto?> = appearance.profile

    /** Today (`YYYY-MM-DD`) in the person's saved zone, UTC when they saved none: the day the activity counts up to (the backend's rule). */
    val today: StateFlow<String> = appearance.timezone
        .map { todayIn(it, clock.now()) }
        .stateIn(viewModelScope, SharingStarted.Eagerly, todayIn(appearance.timezone.value, clock.now()))

    /** True when the profile couldn't be read and there is none to show. */
    val loadFailed: StateFlow<Boolean> = appearance.profileFailed

    init {
        if (appearance.profile.value == null) retryLoad()
    }

    /** Reads the profile again (the first load, and Retry). */
    fun retryLoad() {
        viewModelScope.launch { appearance.refreshProfile() }
    }

    private val mutableSaving = MutableStateFlow(false)
    val saving: StateFlow<Boolean> = mutableSaving.asStateFlow()

    private val mutableFailure = MutableStateFlow<ProfileFailure?>(null)
    val failure: StateFlow<ProfileFailure?> = mutableFailure.asStateFlow()

    /** Saves only the field given; [onSaved] runs once the backend has it and [profile] shows it. */
    fun save(displayName: String? = null, username: String? = null, onSaved: () -> Unit) {
        if (mutableSaving.value) return
        mutableFailure.value = null
        mutableSaving.value = true
        viewModelScope.launch {
            val outcome = AppErrorHandler.run(
                context = "profile: save",
                onError = { error, _ ->
                    mutableSaving.value = false
                    val serverMessage = (error as? AppError.ClientError)?.message
                    mutableFailure.value = ProfileFailure.Other(serverMessage)
                    if (error !is AppError.ClientError) {
                        errorCenter?.report(error) { save(displayName, username, onSaved) }
                    }
                },
            ) {
                appearance.updateProfile(displayName, username)
            } ?: return@launch
            mutableSaving.value = false
            when (outcome) {
                SaveProfileOutcome.Saved -> onSaved()
                SaveProfileOutcome.UsernameTaken -> mutableFailure.value = ProfileFailure.UsernameTaken
            }
        }
    }

    /** The person is typing again, or left the field: the last failure no longer applies. */
    fun clearFailure() {
        mutableFailure.value = null
    }
}

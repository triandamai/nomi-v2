package ai.nomi.app.screens.profile

import ai.nomi.core.AppError
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppStateStore
import ai.nomi.data.Executor
import ai.nomi.data.ProfileDto
import ai.nomi.data.SaveProfileOutcome
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.SyncScope
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlin.time.Clock

/** Why a save didn't go through: a taken username (said under the field) or anything else (said in a toast). */
sealed interface ProfileFailure {
    data object UsernameTaken : ProfileFailure
    data class Other(val message: String?) : ProfileFailure
}

/** Saves the person's name and username (`PUT /api/profile`) and holds who they are as saved. */
class ProfileViewModel(
    private val driver: ChatCoreDriver,
    private val appState: AppStateStore,
    private val clock: Clock = Clock.System,
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    val profile: StateFlow<ProfileDto?> = appState.profile

    /** Today (`YYYY-MM-DD`) in the person's saved zone, UTC when they saved none: the day the activity counts up to (the backend's rule). */
    val today: StateFlow<String> = appState.timezone
        .map { todayIn(it, clock.now()) }
        .stateIn(viewModelScope, SharingStarted.Eagerly, todayIn(appState.timezone.value, clock.now()))

    private val mutableLoadFailed = MutableStateFlow(false)

    /** True when the profile couldn't be read and there is none to show. */
    val loadFailed: StateFlow<Boolean> = mutableLoadFailed.asStateFlow()

    init {
        if (appState.profile.value == null) retryLoad()
    }

    /** Reads the profile again (the first load, and Retry). */
    fun retryLoad() {
        mutableLoadFailed.value = false
        viewModelScope.launch {
            Executor.run(
                context = "profile: load",
                onError = { _, _ ->
                    if (appState.profile.value == null) {
                        mutableLoadFailed.value = true
                    }
                },
            ) {
                driver.execute(CoreCommand.Refresh(SyncScope.Profile))
                mutableLoadFailed.value = false
            }
        }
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
            val outcome = Executor.run(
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
                val patch = buildJsonObject {
                    if (displayName != null) put("display_name", displayName)
                    if (username != null) put("username", username)
                }
                try {
                    driver.execute(CoreCommand.UpdateProfile(patch = patch))
                    SaveProfileOutcome.Saved
                } catch (e: CoreDriverException) {
                    if (e.error is CoreError.ConflictError) {
                        SaveProfileOutcome.UsernameTaken
                    } else {
                        throw e
                    }
                }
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

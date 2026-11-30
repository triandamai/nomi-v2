package ai.nomi.app.screens.profile

import ai.nomi.data.AppearanceRepository
import ai.nomi.network.ApiException
import ai.nomi.network.ProfileDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

/** HTTP 409 on a profile save: the username belongs to someone else. */
private const val HTTP_CONFLICT = 409

/** Why a save didn't go through: a taken username (said under the field) or anything else (said in a toast). */
sealed interface ProfileFailure {
    data object UsernameTaken : ProfileFailure
    data class Other(val message: String?) : ProfileFailure
}

/** Saves the person's name and username (`PUT /api/profile`) and holds who they are as saved. */
class ProfileViewModel(private val appearance: AppearanceRepository) : ViewModel() {
    val profile: StateFlow<ProfileDto?> = appearance.profile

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
            try {
                appearance.saveProfile(displayName, username)
                mutableSaving.value = false
                onSaved()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                mutableSaving.value = false
                mutableFailure.value = if (e is ApiException && e.status == HTTP_CONFLICT) ProfileFailure.UsernameTaken else ProfileFailure.Other(e.message)
            }
        }
    }

    /** The person is typing again, or left the field: the last failure no longer applies. */
    fun clearFailure() {
        mutableFailure.value = null
    }
}

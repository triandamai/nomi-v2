package ai.nomi.app.screens.profile

import ai.nomi.app.nav.PhoneInsideEffect
import ai.nomi.core.fill
import ai.nomi.designsystem.component.NomiLoadingIndicator
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.DsPhoneToastRegion
import ai.nomi.designsystem.ds.DsTextField
import ai.nomi.designsystem.ds.DsToasts
import ai.nomi.designsystem.ds.ToastKind
import ai.nomi.designsystem.ds.mobile.PhoneBackBar
import ai.nomi.designsystem.ds.mobile.PhoneButton
import ai.nomi.designsystem.ds.profile.PhoneActivity
import ai.nomi.designsystem.ds.profile.PhoneProfileHeader
import ai.nomi.designsystem.ds.settings.PhoneFormScreen
import ai.nomi.designsystem.ds.settings.PhoneSettingsGroup
import ai.nomi.designsystem.ds.settings.SettingsRow
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.network.ProfileDto
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.backhandler.BackHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

// Settings › Profile on a phone: the `phone.current` branch of frontend-new `(app)/settings/profile/+page.svelte`: the person, the Details group,
// and Activity (lifetime tokens, the current streak and the last 13 weeks; see ProfileOverview.kt). Native has no showcase, public switches or
// photo upload (no API or image picker yet). The two fields (name, username) each open their own screen with its own Save. The username's availability isn't checked as it's typed (no endpoint in the
// engine): a taken one is said when saving (409).

const val PROFILE_SCREEN_TAG = "profile-screen"
const val PROFILE_LOAD_FAILED_TAG = "profile-load-failed"
private const val LOADING = "Loading your profile"

private const val BACK_TO_YOU = "You" // nav_you
private const val BACK_TO_PROFILE = "Profile" // settings_profile
private const val GROUP_DETAILS = "Details" // phone_profile_details
private const val GROUP_ACTIVITY = "Token activity" // profile_activity
private const val FIELD_NAME = "Display name" // profile_display_name
private const val FIELD_USERNAME = "Username" // profile_username
private const val NAME_SUB = "How your name shows across Nomi." // phone_profile_name_sub
private const val JOINED = "joined %s" // profile_joined
private const val LOAD_FAILED = "Your profile couldn’t load. Try again in a moment." // profile_load_failed
private const val RETRY = "Retry" // action_retry
private const val SAVE = "Save" // profile_save
private const val SAVED = "Profile saved" // profile_saved
private const val ACTION_FAILED = "That didn’t go through. Try again." // action_failed
private const val USERNAME_HELP = "Letters, numbers, underscores and periods. Becomes your link." // profile_username_help
private const val USERNAME_YOURS = "%s · yours" // profile_username_yours
private const val USERNAME_TAKEN = "That username is taken. Try another." // profile_username_taken
private const val USERNAME_LONG = "At most 32 characters." // profile_username_long
private const val USERNAME_CHARS = "Letters, numbers, underscores and periods only." // profile_username_chars

private const val USERNAME_MAX = 32
private val UsernameChars = Regex("^[A-Za-z0-9_.]*$")

private val ScreenSide = 16.dp
private val ScreenBottom = 32.dp
private val ScreenGap = 20.dp
private val SectionGap = 8.dp
private val SectionLabelPad = 4.dp

private enum class Field { Name, Username }

/** What's wrong with a username before asking the backend, as it would say it; null when nothing is (the web's `usernameProblem`). */
internal fun usernameProblem(username: String): String? {
    val name = username.trim().removePrefix("@")
    return when {
        name.length > USERNAME_MAX -> USERNAME_LONG
        !UsernameChars.matches(name) -> USERNAME_CHARS
        else -> null
    }
}

/** The username as it is saved: trimmed, without a leading @. */
internal fun cleanUsername(raw: String): String = raw.trim().removePrefix("@")

/** The name Profile shows: the display name, else the username, else what's before the @ of the email. */
internal fun ProfileDto.shownName(): String =
    displayName?.ifBlank { null } ?: username?.ifBlank { null } ?: email.substringBefore('@')

private val MonthNames = listOf("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")
private const val DATE_YEAR_END = 4
private const val DATE_MONTH_START = 5
private const val DATE_MONTH_END = 7
private const val DATE_DAY_START = 8
private const val DATE_DAY_END = 10

/** The web's `dayMonth(date, 'en', true)` for an RFC 3339 instant, in UTC: "3 Oct 2026"; null when it can't be read. */
internal fun joinedDate(joinedAt: String?): String? {
    if (joinedAt == null || joinedAt.length < DATE_DAY_END) return null
    val year = joinedAt.substring(0, DATE_YEAR_END).toIntOrNull() ?: return null
    val month = joinedAt.substring(DATE_MONTH_START, DATE_MONTH_END).toIntOrNull()?.let { MonthNames.getOrNull(it - 1) } ?: return null
    val day = joinedAt.substring(DATE_DAY_START, DATE_DAY_END).toIntOrNull() ?: return null
    return "$day $month $year"
}

/** The mono line under the name: `@username · joined 3 Oct 2026` (the web's `handle`). */
internal fun ProfileDto.handle(): String =
    listOfNotNull(username?.ifBlank { null }?.let { "@$it" }, joinedDate(joinedAt)?.let { JOINED.fill(it) }).joinToString(" · ")

/**
 * The person's Profile on a phone, over You: [onBack] is the back bar's "You". [webHost] (the web app's authority, no path) makes the username's link in
 * its helper.
 */
@OptIn(ExperimentalComposeUiApi::class)
@Composable
fun ProfileScreen(viewModel: ProfileViewModel, onBack: () -> Unit, modifier: Modifier = Modifier, webHost: String? = null) {
    val profile by viewModel.profile.collectAsStateWithLifecycle()
    val saving by viewModel.saving.collectAsStateWithLifecycle()
    val failure by viewModel.failure.collectAsStateWithLifecycle()
    val loadFailed by viewModel.loadFailed.collectAsStateWithLifecycle()
    val today by viewModel.today.collectAsStateWithLifecycle()
    val toasts = remember { DsToasts() }
    var field by rememberSaveable { mutableStateOf<Field?>(null) }
    val current = profile
    // The field form is a screen of its own: it hides the tab bar, and system back closes it before it leaves Profile.
    val formOpen = current != null && field != null
    PhoneInsideEffect(formOpen)
    BackHandler(enabled = formOpen) { viewModel.clearFailure(); field = null }
    Box(modifier.fillMaxSize().background(Ds.bg).testTag(PROFILE_SCREEN_TAG)) {
        if (current != null) {
            val open = field
            if (open == null) {
                Details(current, today, onBack, onOpen = { field = it })
            } else {
                FieldForm(
                    open, current, saving, failure, webHost,
                    onBack = { viewModel.clearFailure(); field = null },
                    onEdit = viewModel::clearFailure,
                    onSave = { name, username ->
                        viewModel.save(displayName = name, username = username) {
                            toasts.show(ToastKind.Success, SAVED)
                            field = null
                        }
                    },
                )
            }
        } else {
            Column(Modifier.fillMaxSize().statusBarsPadding()) {
                PhoneBackBar(BACK_TO_YOU, onBack)
                if (loadFailed) {
                    Column(
                        Modifier.fillMaxSize().padding(horizontal = ScreenSide),
                        verticalArrangement = Arrangement.spacedBy(ScreenGap, Alignment.CenterVertically),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        DsText(LOAD_FAILED, Ds.phone, Ds.text2, Modifier.testTag(PROFILE_LOAD_FAILED_TAG))
                        PhoneButton(RETRY, onClick = viewModel::retryLoad)
                    }
                } else {
                    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { NomiLoadingIndicator(contentDescription = LOADING) }
                }
            }
        }
        val other = failure as? ProfileFailure.Other
        if (other != null) {
            LaunchedEffect(other) {
                toasts.show(ToastKind.Error, ACTION_FAILED, detail = other.message)
                viewModel.clearFailure()
            }
        }
        DsPhoneToastRegion(toasts, Modifier.align(Alignment.TopCenter).statusBarsPadding())
    }
}

@Composable
private fun Details(profile: ProfileDto, today: String, onBack: () -> Unit, onOpen: (Field) -> Unit) {
    val overview = remember(profile, today) { profileOverview(profile, today) }
    Column(Modifier.fillMaxSize().statusBarsPadding().verticalScroll(rememberScrollState())) {
        PhoneBackBar(BACK_TO_YOU, onBack)
        PhoneProfileHeader(profile.shownName(), profile.handle())
        Column(Modifier.padding(start = ScreenSide, end = ScreenSide, bottom = ScreenBottom), verticalArrangement = Arrangement.spacedBy(ScreenGap)) {
            PhoneSettingsGroup(
                label = GROUP_DETAILS,
                rows = listOf(
                    SettingsRow(FIELD_NAME, Lucide.UserRound, onClick = { onOpen(Field.Name) }, meta = profile.displayName?.ifBlank { null }, key = "name"),
                    SettingsRow(FIELD_USERNAME, Lucide.AtSign, onClick = { onOpen(Field.Username) }, meta = profile.username?.ifBlank { null }, mono = true, key = "username"),
                ),
            )
            Column(verticalArrangement = Arrangement.spacedBy(SectionGap)) {
                DsText(GROUP_ACTIVITY.uppercase(), Ds.labelCaps, Ds.text3, Modifier.padding(horizontal = SectionLabelPad).semantics { heading() })
                PhoneActivity(overview.tiles, overview.total, overview.weeks, note = overview.note)
            }
        }
    }
}

@Composable
private fun FieldForm(
    field: Field,
    profile: ProfileDto,
    saving: Boolean,
    failure: ProfileFailure?,
    webHost: String?,
    onBack: () -> Unit,
    onEdit: () -> Unit,
    onSave: (name: String?, username: String?) -> Unit,
) {
    val savedValue = if (field == Field.Name) profile.displayName.orEmpty() else profile.username.orEmpty()
    var text by rememberSaveable(field) { mutableStateOf(savedValue) }
    val wanted = if (field == Field.Name) text.trim() else cleanUsername(text)
    val unchanged = wanted == savedValue
    val problem = if (field == Field.Username) usernameProblem(wanted) else null
    val error = if (field == Field.Username) (if (failure is ProfileFailure.UsernameTaken) USERNAME_TAKEN else problem) else null
    val submit = {
        if (!saving && !unchanged && error == null) {
            if (field == Field.Name) onSave(wanted, null) else onSave(null, wanted)
        }
    }
    PhoneFormScreen(
        backLabel = BACK_TO_PROFILE,
        onBack = onBack,
        title = if (field == Field.Name) FIELD_NAME else FIELD_USERNAME,
        sub = if (field == Field.Name) NAME_SUB else null,
        action = { PhoneButton(SAVE, onClick = { submit() }, enabled = !saving && !unchanged && error == null) },
    ) {
        DsTextField(
            label = if (field == Field.Name) FIELD_NAME else FIELD_USERNAME,
            value = text,
            onValueChange = { text = it; onEdit() },
            mono = field == Field.Username,
            phone = true,
            literal = field == Field.Username,
            helper = if (field == Field.Username) usernameHelper(wanted, profile.username, webHost) else null,
            error = error,
            onDone = { submit() },
        )
    }
}

/** What sits under the username while it's fine: how it becomes a link, or that it's yours already. */
private fun usernameHelper(wanted: String, current: String?, webHost: String?): String =
    if (wanted.isNotEmpty() && wanted == current && webHost != null) USERNAME_YOURS.fill("$webHost/@$wanted") else USERNAME_HELP

package ai.nomi.app.screens.profile

import ai.nomi.app.nav.PhoneInsideEffect
import ai.nomi.core.fill
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsPhoneToastRegion
import ai.nomi.designsystem.ds.DsToasts
import ai.nomi.designsystem.ds.ToastKind
import ai.nomi.designsystem.ds.profile.HeatDay
import ai.nomi.designsystem.ds.profile.PHONE_ACTIVITY_DAY_TAG
import ai.nomi.designsystem.ds.profile.PHONE_ACTIVITY_NOTE_TAG
import ai.nomi.designsystem.ds.profile.PHONE_ACTIVITY_WEEK_TAG
import ai.nomi.designsystem.ds.profile.PHONE_PROFILE_AVATAR_TAG
import ai.nomi.designsystem.ds.profile.PHONE_STAT_TILE_TAG
import ai.nomi.designsystem.ds.profile.PhoneStatTile
import ai.nomi.designsystem.ds.profile.heatShade
import ai.nomi.designsystem.ds.settings.initialsOf
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvInput
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.tabular
import ai.nomi.network.ProfileDto
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.backhandler.BackHandler
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

const val PROFILE_SCREEN_TAG = "profile-screen"
const val PROFILE_LOAD_FAILED_TAG = "profile-load-failed"
private const val LOADING = "Loading your profile"

private const val BACK_TO_YOU = "You"
private const val BACK_TO_PROFILE = "Profile"
private const val GROUP_DETAILS = "Details"
private const val GROUP_ACTIVITY = "Token activity"
private const val FIELD_NAME = "Display name"
private const val FIELD_USERNAME = "Username"
private const val NAME_SUB = "How your name shows across Nomi."
private const val JOINED = "joined %s"
private const val LOAD_FAILED = "Your profile couldn’t load. Try again in a moment."
private const val RETRY = "Retry"
private const val SAVE = "Save"
private const val SAVED = "Profile saved"
private const val ACTION_FAILED = "That didn’t go through. Try again."
private const val USERNAME_HELP = "Letters, numbers, underscores and periods. Becomes your link."
private const val USERNAME_YOURS = "%s · yours"
private const val USERNAME_TAKEN = "That username is taken. Try another."
private const val USERNAME_LONG = "At most 32 characters."
private const val USERNAME_CHARS = "Letters, numbers, underscores and periods only."

private const val USERNAME_MAX = 32
private val UsernameChars = Regex("^[A-Za-z0-9_.]*$")

private val ScreenSide = 16.dp
private val ScreenBottom = 32.dp
private val ScreenGap = 20.dp
private val SectionGap = 8.dp
private val SectionLabelPad = 4.dp
private val HeaderAvatar = 72.dp
private val CellGap = 4.dp
private val CellHeight = 18.dp
private val TileGap = 10.dp

private enum class Field { Name, Username }

internal fun usernameProblem(username: String): String? {
    val name = username.trim().removePrefix("@")
    return when {
        name.length > USERNAME_MAX -> USERNAME_LONG
        !UsernameChars.matches(name) -> USERNAME_CHARS
        else -> null
    }
}

internal fun cleanUsername(raw: String): String = raw.trim().removePrefix("@")

internal fun ProfileDto.shownName(): String =
    displayName?.ifBlank { null } ?: username?.ifBlank { null } ?: email.substringBefore('@')

private val MonthNames = listOf("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")
private const val DATE_YEAR_END = 4
private const val DATE_MONTH_START = 5
private const val DATE_MONTH_END = 7
private const val DATE_DAY_START = 8
private const val DATE_DAY_END = 10

internal fun joinedDate(joinedAt: String?): String? {
    if (joinedAt == null || joinedAt.length < DATE_DAY_END) return null
    val year = joinedAt.substring(0, DATE_YEAR_END).toIntOrNull() ?: return null
    val month = joinedAt.substring(DATE_MONTH_START, DATE_MONTH_END).toIntOrNull()?.let { MonthNames.getOrNull(it - 1) } ?: return null
    val day = joinedAt.substring(DATE_DAY_START, DATE_DAY_END).toIntOrNull() ?: return null
    return "$day $month $year"
}

internal fun ProfileDto.handle(): String =
    listOfNotNull(username?.ifBlank { null }?.let { "@$it" }, joinedDate(joinedAt)?.let { JOINED.fill(it) }).joinToString(" · ")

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
    val formOpen = current != null && field != null
    PhoneInsideEffect(formOpen)
    BackHandler(enabled = formOpen) { viewModel.clearFailure(); field = null }

    Box(modifier.fillMaxSize().background(Nv.bg).testTag(PROFILE_SCREEN_TAG)) {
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
                ProfileBackBar(BACK_TO_YOU, onBack)
                if (loadFailed) {
                    Column(
                        Modifier.fillMaxSize().padding(horizontal = ScreenSide),
                        verticalArrangement = Arrangement.spacedBy(ScreenGap, Alignment.CenterVertically),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Text(
                            text = LOAD_FAILED,
                            style = NvType.body,
                            color = Nv.text2,
                            modifier = Modifier.testTag(PROFILE_LOAD_FAILED_TAG),
                        )
                        NvButton(
                            label = RETRY,
                            onClick = viewModel::retryLoad,
                            variant = NvButtonVariant.Secondary,
                            size = NvButtonSize.Lg,
                        )
                    }
                } else {
                    Box(Modifier.fillMaxSize().padding(horizontal = ScreenSide), contentAlignment = Alignment.Center) {
                        NvStateBanner(kind = NvStateKind.Loading, title = LOADING)
                    }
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
private fun ProfileBackBar(label: String, onBack: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().height(48.dp).padding(horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(
            Modifier
                .heightIn(min = 44.dp)
                .clip(NvShapes.pill)
                .clickable(role = Role.Button, onClick = onBack)
                .padding(start = 4.dp, end = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(2.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            DsIcon(Lucide.ChevronLeft, 20.dp, Nv.text)
            Text(
                text = label,
                style = NvType.body.copy(fontWeight = FontWeight.Medium),
                color = Nv.text,
                maxLines = 1,
            )
        }
        Spacer(Modifier.weight(1f))
    }
}

@Composable
private fun Details(profile: ProfileDto, today: String, onBack: () -> Unit, onOpen: (Field) -> Unit) {
    val overview = remember(profile, today) { profileOverview(profile, today) }
    Column(Modifier.fillMaxSize().statusBarsPadding().verticalScroll(rememberScrollState())) {
        ProfileBackBar(BACK_TO_YOU, onBack)

        Row(
            Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 4.dp, bottom = 18.dp),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                Modifier
                    .testTag(PHONE_PROFILE_AVATAR_TAG)
                    .size(HeaderAvatar)
                    .clip(CircleShape)
                    .background(Nv.surface2)
                    .border(1.dp, Nv.border, CircleShape),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = initialsOf(profile.shownName()),
                    style = NvType.kpi.copy(fontSize = 22.sp, fontWeight = FontWeight.Medium),
                    color = Nv.text,
                )
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    text = profile.shownName(),
                    style = NvType.kpi.copy(fontSize = 22.sp, lineHeight = 26.sp),
                    color = Nv.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.semantics { heading() },
                )
                Text(
                    text = profile.handle(),
                    style = NvType.monoSm,
                    color = Nv.text3,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        Column(
            Modifier.padding(start = ScreenSide, end = ScreenSide, bottom = ScreenBottom),
            verticalArrangement = Arrangement.spacedBy(ScreenGap),
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(SectionGap)) {
                Text(
                    text = GROUP_DETAILS.uppercase(),
                    style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = 0.6.sp),
                    color = Nv.text3,
                    modifier = Modifier.padding(horizontal = SectionLabelPad).semantics { heading() },
                )
                NvCard(contentPadding = PaddingValues(0.dp)) {
                    ProfileDetailRow(
                        label = FIELD_NAME,
                        icon = Lucide.UserRound,
                        meta = profile.displayName?.ifBlank { null },
                        mono = false,
                        onClick = { onOpen(Field.Name) },
                    )
                    Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                    ProfileDetailRow(
                        label = FIELD_USERNAME,
                        icon = Lucide.AtSign,
                        meta = profile.username?.ifBlank { null },
                        mono = true,
                        onClick = { onOpen(Field.Username) },
                    )
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(SectionGap)) {
                Text(
                    text = GROUP_ACTIVITY.uppercase(),
                    style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = 0.6.sp),
                    color = Nv.text3,
                    modifier = Modifier.padding(horizontal = SectionLabelPad).semantics { heading() },
                )
                ProfileActivityCard(overview.tiles, overview.total, overview.weeks, note = overview.note)
            }
        }
    }
}

@Composable
private fun ProfileDetailRow(
    label: String,
    icon: NomiGlyph,
    meta: String?,
    mono: Boolean,
    onClick: () -> Unit,
) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(icon, 17.dp, Nv.text2)
        Text(
            text = label,
            style = NvType.body.copy(fontWeight = FontWeight.Medium),
            color = Nv.text,
            modifier = Modifier.weight(1f),
        )
        if (meta != null) {
            Text(
                text = meta,
                style = if (mono) NvType.monoSm else NvType.meta,
                color = Nv.text3,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        DsIcon(Lucide.ChevronRight, 14.dp, Nv.text3)
    }
}

@Composable
private fun ProfileActivityCard(
    tiles: List<PhoneStatTile>,
    total: String,
    weeks: List<List<HeatDay?>>,
    note: String?,
) {
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
        if (tiles.isNotEmpty()) {
            Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(TileGap)) {
                tiles.chunked(2).forEach { row ->
                    Row(
                        Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                        horizontalArrangement = Arrangement.spacedBy(TileGap),
                    ) {
                        row.forEach { tile ->
                            NvCard(
                                modifier = Modifier.weight(1f).fillMaxHeight().testTag(PHONE_STAT_TILE_TAG),
                                contentPadding = PaddingValues(14.dp),
                            ) {
                                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                    Text(text = tile.label, style = NvType.meta, color = Nv.text3)
                                    Text(
                                        text = tile.value,
                                        style = NvType.kpi.copy(fontSize = 20.sp, lineHeight = 24.sp),
                                        color = Nv.text,
                                        maxLines = 1,
                                    )
                                    Text(text = tile.note, style = NvType.monoSm, color = Nv.text3)
                                }
                            }
                        }
                        repeat(2 - row.size) { Box(Modifier.weight(1f)) }
                    }
                }
            }
        }

        NvCard(modifier = Modifier.fillMaxWidth(), contentPadding = PaddingValues(14.dp)) {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(text = total, style = NvType.control.tabular(), color = Nv.text)
                Row(
                    Modifier.fillMaxWidth().clearAndSetSemantics { contentDescription = total },
                    horizontalArrangement = Arrangement.spacedBy(CellGap),
                ) {
                    weeks.forEach { week ->
                        Column(
                            Modifier.weight(1f).testTag(PHONE_ACTIVITY_WEEK_TAG),
                            verticalArrangement = Arrangement.spacedBy(CellGap),
                        ) {
                            week.forEach { day ->
                                if (day != null) {
                                    val cellColor = if (day.level <= 0) Nv.surface2 else heatShade(day.level)
                                    Box(
                                        Modifier
                                            .testTag(PHONE_ACTIVITY_DAY_TAG)
                                            .fillMaxWidth()
                                            .height(CellHeight)
                                            .clip(NvShapes.xs)
                                            .background(cellColor),
                                    )
                                } else {
                                    Box(Modifier.fillMaxWidth().height(CellHeight))
                                }
                            }
                        }
                    }
                }
                if (note != null) {
                    Text(
                        text = note,
                        style = NvType.monoSm,
                        color = Nv.text3,
                        modifier = Modifier.testTag(PHONE_ACTIVITY_NOTE_TAG),
                    )
                }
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

    Column(Modifier.fillMaxSize().background(Nv.bg).statusBarsPadding().imePadding()) {
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState())) {
            ProfileBackBar(BACK_TO_PROFILE, onBack)
            Column(
                Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 4.dp, bottom = 16.dp),
                verticalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                Text(
                    text = if (field == Field.Name) FIELD_NAME else FIELD_USERNAME,
                    style = NvType.kpi.copy(fontSize = 28.sp, lineHeight = 32.sp),
                    color = Nv.text,
                    modifier = Modifier.semantics { heading() },
                )
                if (field == Field.Name) {
                    Text(text = NAME_SUB, style = NvType.meta, color = Nv.text3)
                }
            }
            Column(Modifier.fillMaxWidth().padding(horizontal = ScreenSide)) {
                NvInput(
                    value = text,
                    onValueChange = { text = it; onEdit() },
                    label = if (field == Field.Name) FIELD_NAME else FIELD_USERNAME,
                    helper = if (field == Field.Username) usernameHelper(wanted, profile.username, webHost) else null,
                    error = error,
                    keyboardActions = KeyboardActions(onDone = { submit() }),
                )
            }
        }
        Box(
            Modifier
                .fillMaxWidth()
                .background(Nv.bg)
                .navigationBarsPadding()
                .padding(start = ScreenSide, end = ScreenSide, top = 12.dp, bottom = 16.dp),
        ) {
            NvButton(
                label = SAVE,
                onClick = { submit() },
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Lg,
                fullWidth = true,
                enabled = !saving && !unchanged && error == null,
                loading = saving,
            )
        }
    }
}

private fun usernameHelper(wanted: String, current: String?, webHost: String?): String =
    if (wanted.isNotEmpty() && wanted == current && webHost != null) USERNAME_YOURS.fill("$webHost/@$wanted") else USERNAME_HELP

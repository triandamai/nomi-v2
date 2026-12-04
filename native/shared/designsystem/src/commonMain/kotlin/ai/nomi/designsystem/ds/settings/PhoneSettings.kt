package ai.nomi.designsystem.ds.settings

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.DsToggle
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.dsOutline
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_phonesettings_account_logout
import org.jetbrains.compose.resources.stringResource

// The You tab's parts (frontend-new `ds/settings/{PhonePerson,PhonePlanCard,PhoneSettingsGroup}.svelte`), in dp (1 Tailwind unit = 4).
// Native has no i18n, so a string carries its `en.json` key in a comment. Native cannot draw a photo, so a person is always initials.

const val PHONE_PERSON_CHEVRON_TAG = "phone-person-chevron"
const val PHONE_PERSON_AVATAR_TAG = "phone-person-avatar"
const val PHONE_SETTINGS_CHEVRON_TAG = "phone-settings-chevron"

private const val FILL = 1f
private const val PERCENT = 100
private const val MIN_VISIBLE_PERCENT = 2
private const val INITIALS_MAX = 2
private const val META_MAX_SHARE = 0.4f
private const val ROW_LABEL_LINES = 2
private const val BUSY_ALPHA = 0.6f

// Person: inset 14, 12 apart, the avatar 52, the chevron 16.
private val PersonPad = 14.dp
private val PersonGap = 12.dp
private val PersonAvatar = 52.dp
private val PersonLines = 2.dp
private val PersonChevron = 16.dp
private val RingWidth = 2.dp
private val RingOffset = (-1).dp
// A row's focus ring (outline 2, offset 2) is drawn inside it: the card clips what is outside.
private val RowRingOffset = (-2).dp

// Plan card: inset 14, 10 apart, the meter 6 high.
private val PlanPad = 14.dp
private val PlanGap = 10.dp
private val PlanRowGap = 8.dp
private val PlanMeter = 6.dp
private val PlanLinkPadY = 12.dp // the link's `pointer-coarse:py-3`

// Group: the label inset 4, 8 above the card; rows 52, or 12 above and below with a second line.
private val GroupGap = 8.dp
private val GroupLabelPad = 4.dp
private val RowHeight = 52.dp
private val RowPadX = 14.dp
private val RowPadSub = 12.dp
private val RowGap = 12.dp
private val RowLines = 2.dp
private val RowGlyph = 18.dp
private val RowChevron = 14.dp

private val ACCOUNT_LOGOUT: String

    @Composable get() = stringResource(Res.string.ds_phonesettings_account_logout)

/** Who a person is by their initials: the first letter of up to two words, capitals. */
fun initialsOf(name: String): String =
    name.split(Regex("\\s+")).filter { it.isNotEmpty() }.joinToString("") { it.first().toString() }.take(INITIALS_MAX).uppercase()

/**
 * Who's signed in, opening their profile when [onClick] is given (a card: surface, border, radius 16, inset 14, 12 apart): the 52 avatar
 * in initials at 17 / 600, the [name] at 17 / 600 and the [detail] at 14 under it, and a chevron. Both lines ellipsize on one line, and the
 * chevron stays. Without [onClick] there is no chevron: it goes nowhere.
 */
@Composable
fun PhonePerson(name: String, detail: String, modifier: Modifier = Modifier, onClick: (() -> Unit)? = null) {
    var focused by remember { mutableStateOf(false) }
    Row(
        modifier
            .fillMaxWidth()
            .dsFocusRing(focused, DsShapes.xl2, Ds.focus, RingWidth, RingOffset)
            .clip(DsShapes.xl2)
            .background(Ds.surface)
            .dsOutline(Ds.border, DsShapes.xl2)
            .onFocusChanged { focused = it.isFocused }
            .then(if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick) else Modifier)
            .padding(PersonPad),
        horizontalArrangement = Arrangement.spacedBy(PersonGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.testTag(PHONE_PERSON_AVATAR_TAG).size(PersonAvatar).clip(DsShapes.full).background(Ds.surface2), contentAlignment = Alignment.Center) {
            DsText(initialsOf(name), Ds.phoneTitle, Ds.text)
        }
        Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(PersonLines)) {
            DsText(name, Ds.phoneTitle, Ds.text, singleLine = true)
            DsText(detail, Ds.phoneSm, Ds.text3, singleLine = true)
        }
        if (onClick != null) DsIcon(Lucide.ChevronRight, PersonChevron, Ds.text3, Modifier.testTag(PHONE_PERSON_CHEVRON_TAG))
    }
}

/**
 * The plan and how much of the month's tokens it has used (a card: surface, border, radius 16, inset 14, 10 apart): the [plan] at 16 / 500
 * with the share in mono, a 6 high meter (surface-2, the used part in the accent; [used] is 0..1), and the [caption] in mono with [link]
 * ("Plan & usage") where the screen has somewhere to go ([onLink]); both are given or neither is drawn.
 */
@Composable
fun PhonePlanCard(
    plan: String,
    used: Float,
    caption: String,
    modifier: Modifier = Modifier,
    link: String? = null,
    onLink: (() -> Unit)? = null,
) {
    val share = used.coerceIn(0f, 1f)
    val percent = (share * PERCENT).roundToInt()
    Column(
        modifier
            .fillMaxWidth()
            .semantics(mergeDescendants = false) { contentDescription = plan }
            .clip(DsShapes.xl2)
            .background(Ds.surface)
            .dsOutline(Ds.border, DsShapes.xl2)
            .padding(PlanPad),
        verticalArrangement = Arrangement.spacedBy(PlanGap),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(PlanRowGap), verticalAlignment = Alignment.CenterVertically) {
            DsText(plan, Ds.phone, Ds.text, Modifier.weight(FILL), singleLine = true, weight = FontWeight.Medium)
            DsText("$percent%", Ds.ui.copy(fontFamily = Ds.mono.fontFamily), Ds.text2, singleLine = true)
        }
        val fill = if (share > 0f) maxOf(percent, MIN_VISIBLE_PERCENT) / PERCENT.toFloat() else 0f
        Box(
            Modifier
                .fillMaxWidth()
                .height(PlanMeter)
                .semantics { contentDescription = caption; progressBarRangeInfo = ProgressBarRangeInfo(percent.toFloat(), 0f..PERCENT.toFloat()) }
                .clip(DsShapes.full)
                .background(Ds.surface2),
        ) {
            Box(Modifier.fillMaxWidth(fill).fillMaxHeight().clip(DsShapes.full).background(Ds.accent))
        }
        Row(horizontalArrangement = Arrangement.spacedBy(PlanRowGap), verticalAlignment = Alignment.CenterVertically) {
            DsText(caption, Ds.label, Ds.text3, Modifier.weight(FILL), singleLine = true)
            if (link != null && onLink != null) {
                DsHitArea {
                    DsText(
                        link,
                        Ds.phoneSm,
                        Ds.text,
                        Modifier.clip(DsShapes.xs).clickable(role = Role.Button, onClick = onLink).padding(vertical = if (NomiTheme.coarsePointer) PlanLinkPadY else 0.dp),
                        singleLine = true,
                        weight = FontWeight.Medium,
                    )
                }
            }
        }
    }
}

/** What a value at a row's end means: the accent (connected, working) or the warning (waiting). */
enum class SettingsTone { Accent, Warning }

/** A switch at a row's end, saved as it flips. */
data class SettingsToggle(val checked: Boolean, val onChange: (Boolean) -> Unit, val enabled: Boolean = true)

/**
 * One row of a [PhoneSettingsGroup]. [onClick] makes it a button (it goes or opens somewhere); without it, and without a [toggle], it
 * is a plain line. [meta] is what's set at the end ([mono] for machine-written values); [chosen] ticks a sheet's choice; [danger] is the
 * danger colour and no chevron; [busy] is busy with what it started.
 */
data class SettingsRow(
    val label: String,
    val icon: NomiGlyph? = null,
    val onClick: (() -> Unit)? = null,
    val sub: String? = null,
    val meta: String? = null,
    val mono: Boolean = false,
    val tone: SettingsTone? = null,
    val toggle: SettingsToggle? = null,
    val chosen: Boolean? = null,
    val danger: Boolean = false,
    val busy: Boolean = false,
    /** Keeps rows apart when two share a label. */
    val key: String? = null,
)

/**
 * A group of settings rows: its [label] in mono capitals (with a [note] at the end), then the rows in a card (surface, border, radius 14):
 * 52 high, or 12 above and below with a second line; the icon at 18, the label at 16 and its line at 14 (two lines at most), what's set
 * at 15 (mono at 11 for machine values, at most two fifths of the row), then a chevron, a switch, or the tick of a chosen choice.
 */
@Composable
fun PhoneSettingsGroup(rows: List<SettingsRow>, modifier: Modifier = Modifier, label: String? = null, note: String? = null) {
    Column(
        modifier.fillMaxWidth().semantics { contentDescription = label ?: rows.firstOrNull()?.label.orEmpty() },
        verticalArrangement = Arrangement.spacedBy(GroupGap),
    ) {
        if (label != null) {
            Row(Modifier.padding(horizontal = GroupLabelPad), horizontalArrangement = Arrangement.spacedBy(PlanRowGap), verticalAlignment = Alignment.CenterVertically) {
                DsText(label.uppercase(), Ds.labelCaps, Ds.text3, Modifier.weight(FILL).semantics { heading() })
                if (note != null) DsText(note, Ds.label, Ds.text3, singleLine = true)
            }
        }
        Column(Modifier.fillMaxWidth().clip(DsShapes.xl).background(Ds.surface).dsOutline(Ds.border, DsShapes.xl)) {
            rows.forEachIndexed { index, row -> SettingsRowItem(row, last = index == rows.lastIndex) }
        }
    }
}

@Composable
private fun SettingsRowItem(row: SettingsRow, last: Boolean) {
    val divider = Ds.border
    val onClick = row.onClick.takeIf { row.toggle == null }
    var focused by remember { mutableStateOf(false) }
    BoxWithConstraints(
        Modifier
            .fillMaxWidth()
            .then(if (last) Modifier else Modifier.drawBehind { drawRect(divider, Offset(0f, size.height - Hairline.toPx()), Size(size.width, Hairline.toPx())) })
            .dsFocusRing(focused, RectangleShape, Ds.focus, RingWidth, RowRingOffset)
            .onFocusChanged { focused = it.isFocused }
            .then(if (row.busy) Modifier.alpha(BUSY_ALPHA) else Modifier)
            .then(
                if (onClick != null && !row.busy) {
                    Modifier.semantics { if (row.chosen != null) selected = row.chosen }.clickable(role = Role.Button, onClick = onClick)
                } else {
                    Modifier
                },
            ),
    ) {
        val metaMax = maxWidth * META_MAX_SHARE
        Row(
            Modifier
                .fillMaxWidth()
                .then(if (row.sub == null) Modifier.height(RowHeight) else Modifier.heightIn(min = RowHeight).padding(vertical = RowPadSub))
                .padding(horizontal = RowPadX),
            horizontalArrangement = Arrangement.spacedBy(RowGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (row.icon != null) DsIcon(row.icon, RowGlyph, if (row.danger) Ds.danger else Ds.text2)
            Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(RowLines)) {
                ClampedText(row.label, Ds.phone, if (row.danger) Ds.danger else Ds.text)
                if (row.sub != null) ClampedText(row.sub, Ds.phoneSm, Ds.text3)
            }
            if (row.meta != null) {
                val tint = when (row.tone) {
                    SettingsTone.Accent -> Ds.accent
                    SettingsTone.Warning -> Ds.warning
                    null -> Ds.text3
                }
                DsText(row.meta, if (row.mono) Ds.label else Ds.phoneSm, tint, Modifier.widthIn(max = metaMax), singleLine = true)
            }
            when {
                row.chosen == true -> DsIcon(Lucide.Check, RowGlyph, Ds.accent)
                row.toggle != null -> DsHitArea {
                    DsToggle(row.label, row.toggle.checked, row.toggle.onChange, enabled = row.toggle.enabled)
                }
                !row.danger && row.onClick != null -> DsIcon(Lucide.ChevronRight, RowChevron, Ds.text3, Modifier.testTag(PHONE_SETTINGS_CHEVRON_TAG))
            }
        }
    }
}

/** A line of at most two, ellipsized. */
@Composable
private fun ClampedText(text: String, style: TextStyle, color: Color) {
    BasicText(
        text,
        style = style.copy(color = color),
        maxLines = ROW_LABEL_LINES,
        overflow = TextOverflow.Ellipsis,
    )
}

/**
 * The You tab's Log out: 52 high, radius 12, on the surface over a border, the LogOut icon at 18 and [label] in the danger colour at 16.
 */
@Composable
fun PhoneLogOut(onClick: () -> Unit, modifier: Modifier = Modifier, label: String = ACCOUNT_LOGOUT) {
    var focused by remember { mutableStateOf(false) }
    Row(
        modifier
            .fillMaxWidth()
            .height(RowHeight)
            .dsFocusRing(focused, DsShapes.xl, Ds.focus, RingWidth, RingOffset)
            .clip(DsShapes.xl)
            .background(Ds.surface)
            .dsOutline(Ds.border, DsShapes.xl)
            .onFocusChanged { focused = it.isFocused }
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = RowPadX),
        horizontalArrangement = Arrangement.spacedBy(RowGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.LogOut, RowGlyph, Ds.danger)
        DsText(label, Ds.phone, Ds.danger, singleLine = true)
    }
}

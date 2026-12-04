package ai.nomi.designsystem.ds.projects

import ai.nomi.designsystem.i18n.describedAs
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsPhonePill
import ai.nomi.designsystem.ds.DsPhonePillVariant
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsStatus
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.StatusKind
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.mobile.THEME_MODE_SYSTEM
import ai.nomi.designsystem.ds.mobile.ThemePickerButton
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_phoneprojects_cancel
import ai.nomi.designsystem.resources.ds_phoneprojects_clear_search
import ai.nomi.designsystem.resources.ds_phoneprojects_load_error_body
import ai.nomi.designsystem.resources.ds_phoneprojects_load_error_title
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_delete
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_duplicate
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_export
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_move
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_open
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_rename
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_settings
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_share
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_take_down
import ai.nomi.designsystem.resources.ds_phoneprojects_menu_visit
import ai.nomi.designsystem.resources.ds_phoneprojects_retry
import org.jetbrains.compose.resources.getString
import org.jetbrains.compose.resources.stringResource

// The phone's Projects (frontend-new `ds/projects/Phone*.svelte`, plus the `phone` branches of ProjectCard, ProjectCardLoading, LoadError,
// ProjectEmpty and ProjectComposer), in dp (1 Tailwind unit = 4). Native has no i18n, so a string carries its `en.json` key in a comment.

const val PHONE_LIST_ROW_CHEVRON_TAG = "phone-list-row-chevron"
const val PHONE_PROJECT_CARD_TAG = "phone-project-card"

private const val FILL = 1f

// Header: [6,16,8,20], 6 apart; the top row 36 tall, 8 apart.
private val HeaderStart = 20.dp
private val HeaderEnd = 16.dp
private val HeaderTop = 6.dp
private val HeaderBottom = 8.dp
private val HeaderGap = 6.dp
private val HeaderRow = 36.dp
private val HeaderRowGap = 8.dp
private val TileSize = 28.dp
private val ChipStart = 4.dp
private val ChipEnd = 12.dp
private val ChipGap = 8.dp
private val ChevronSmall = 16.dp
private val MembersPad = 8.dp
private val MembersGap = 6.dp
private val HeaderGlyph = 18.dp
private val TitleRowGap = 12.dp
private val NewStart = 10.dp
private val NewEnd = 14.dp
private val NewGap = 4.dp

// Search: [0,16,10,16], 8 apart; the field 40 tall.
private val SearchSide = 16.dp
private val SearchBottom = 10.dp
private val SearchGap = 8.dp
private val SearchHeight = 40.dp
private val SearchPad = 12.dp
private val SearchGlyph = 16.dp
private val ClearSize = 20.dp
private val ClearGlyph = 12.dp
private val SortGlyph = 18.dp

// Filters: [0,16,12,16], 8 apart; each chip 34 tall.
private val FilterSide = 16.dp
private val FilterBottom = 12.dp
private val FilterGap = 8.dp
private val FilterHeight = 34.dp
private val FilterPad = 14.dp
private val FilterInner = 6.dp

// List and rows.
private val RowMin = 52.dp
private val RowPadX = 14.dp
private val RowPadButtonY = 8.dp
private val RowPadPlainY = 12.dp
private val RowGapIcon = 12.dp
private val RowGapPlain = 10.dp
private val RowLead = 28.dp
private val RowGlyph = 18.dp
private val RowChevron = 14.dp
private val RowLines = 2.dp

// Empty: [40,24], 10 apart; a 48 tile with 14 corners, its 22 glyph.
private val EmptyPadX = 24.dp
private val EmptyPadY = 40.dp
private val EmptyGap = 10.dp
private val EmptyTile = 48.dp
private val EmptyGlyph = 22.dp
private val EmptyBodyLine = 20.sp
private val BoxEmptyHeight = 240.dp
private val BoxEmptyPad = 24.dp
private val BoxEmptyBody = 300.dp
private val BoxEmptyGlyph = 20.dp
private val BoxEmptyActionTop = 6.dp
private val BoxEmptyLine = 20.sp

// The card sheet's rows: 52, the icon at 20, a separator 9 tall.
private val SheetRowHeight = 52.dp
private val SheetRowPadX = 20.dp
private val SheetRowGap = 14.dp
private val SheetRowGlyph = 20.dp
private val SeparatorPadY = 4.dp

// The project card.

// The loading card: 194 tall.

// The composer.


private val RingWidth = 2.dp
private val RingOffset = 2.dp

// Copy: frontend-new/messages/en.json, by key.
private val CLEAR_SEARCH: String
    @Composable get() = stringResource(Res.string.ds_phoneprojects_clear_search)
private val CANCEL: String
    @Composable get() = stringResource(Res.string.ds_phoneprojects_cancel)

/** `font-mono text-ui`: machine output at the UI size. */
@Composable
internal fun monoUi(): TextStyle = Ds.ui.copy(fontFamily = NomiTheme.families.mono)

/** The web's `outline-offset-2` focus ring, drawn while the control has keyboard focus. */
@Composable
internal fun Modifier.ringed(shape: Shape): Modifier {
    var focused by remember { mutableStateOf(false) }
    return this.dsFocusRing(focused, shape, Ds.focus, RingWidth, RingOffset).onFocusChanged { focused = it.isFocused }
}

// ───────────────────────────── Header ─────────────────────────────

/** What the header's controls are called: the workspace chip, the people count, Invite and New. */
data class PhoneProjectsLabels(val workspace: String = "", val members: String = "", val invite: String = "", val new: String = "")

/**
 * Mobile / Projects Header: [6,16,8,20], 6 apart. The top row is 36 tall and 8 apart: the workspace (surface-2, round, its 28 tile with the
 * initial at 12 / 600, the name at 14 / 500 and a chevron), then at the end how many people are in it, Invite (36, round, border-strong) and
 * the theme. Under it the large title at 32 / 600 and New (the accent pill, 36 tall). A control with no data behind it (a [workspace] with
 * [onWorkspace], [members], [onInvite], [onNew], [onThemeMode]) isn't drawn.
 */
@Composable
fun PhoneProjectsHeader(
    title: String,
    labels: PhoneProjectsLabels,
    modifier: Modifier = Modifier,
    workspace: String? = null,
    members: Int? = null,
    onWorkspace: (() -> Unit)? = null,
    onInvite: (() -> Unit)? = null,
    onNew: (() -> Unit)? = null,
    themeMode: String = THEME_MODE_SYSTEM,
    onThemeMode: ((String) -> Unit)? = null,
) {
    Column(
        modifier.fillMaxWidth().padding(start = HeaderStart, end = HeaderEnd, top = HeaderTop, bottom = HeaderBottom),
        verticalArrangement = Arrangement.spacedBy(HeaderGap),
    ) {
        DsHitArea {
            Row(Modifier.fillMaxWidth().height(HeaderRow), horizontalArrangement = Arrangement.spacedBy(HeaderRowGap), verticalAlignment = Alignment.CenterVertically) {
                // The chip takes what it needs of the room the controls at the end leave (the web's `min-w-0` then `flex-1`), so a long name truncates only when it must.
                Box(Modifier.weight(FILL)) {
                    if (workspace != null && onWorkspace != null) WorkspaceChip(workspace, labels.workspace, onWorkspace)
                }
                if (members != null) {
                    Row(
                        Modifier.height(HeaderRow).padding(horizontal = MembersPad).semantics(mergeDescendants = true) {},
                        horizontalArrangement = Arrangement.spacedBy(MembersGap),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DsIcon(Lucide.Users, HeaderGlyph, Ds.text2, contentDescription = labels.members)
                        DsText(members.toString(), Ds.phoneSm, Ds.text2)
                    }
                }
                if (onInvite != null) {
                    Box(
                        Modifier
                            .size(HeaderRow)
                            .ringed(DsShapes.full)
                            .clip(DsShapes.full)
                            .border(Hairline, Ds.borderStrong, DsShapes.full)
                            .clickable(role = Role.Button, onClick = onInvite)
                            .semantics { contentDescription = labels.invite },
                        contentAlignment = Alignment.Center,
                    ) { DsIcon(Lucide.UserPlus, HeaderGlyph, Ds.text) }
                }
                if (onThemeMode != null) ThemePickerButton(themeMode, onThemeMode)
            }
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(TitleRowGap), verticalAlignment = Alignment.CenterVertically) {
            DsText(title, Ds.phoneLarge, Ds.text, Modifier.weight(FILL).semantics { heading() }, singleLine = true)
            if (onNew != null) {
                DsHitArea {
                    Row(
                        Modifier
                            .height(HeaderRow)
                            .ringed(DsShapes.full)
                            .clip(DsShapes.full)
                            .background(Ds.accent)
                            .clickable(role = Role.Button, onClick = onNew)
                            .padding(start = NewStart, end = NewEnd),
                        horizontalArrangement = Arrangement.spacedBy(NewGap),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DsIcon(Lucide.Plus, HeaderGlyph, Ds.accentInk)
                        DsText(labels.new, Ds.body, Ds.accentInk, singleLine = true, weight = FontWeight.SemiBold)
                    }
                }
            }
        }
    }
}

@Composable
private fun WorkspaceChip(name: String, label: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    Row(
        modifier
            .height(HeaderRow)
            .ringed(DsShapes.full)
            .clip(DsShapes.full)
            .background(Ds.surface2)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label }
            .padding(start = ChipStart, end = ChipEnd),
        horizontalArrangement = Arrangement.spacedBy(ChipGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier.size(TileSize).clip(DsShapes.full).background(Ds.surface).border(Hairline, Ds.borderStrong, DsShapes.full),
            contentAlignment = Alignment.Center,
        ) { DsText(name.take(1).uppercase(), Ds.caption, Ds.text, weight = FontWeight.SemiBold) }
        DsText(name, Ds.phoneSm, Ds.text, Modifier.weight(FILL, fill = false), singleLine = true, weight = FontWeight.Medium)
        DsIcon(Lucide.ChevronDown, ChevronSmall, Ds.text3)
    }
}

// ───────────────────────────── Search and filters ─────────────────────────────

/**
 * Mobile / Project Search: [0,16,10,16], 8 apart, the field 40 tall on surface-2 with 12 corners (the 16 glyph, the text at 16 so a phone
 * doesn't zoom) and Sort (40, surface-2, arrow-down-up) opening the sort sheet where [onSort] is given. Searching, the field's stroke is
 * focus, a 20 round clear sits at its end once something is typed, and a text Cancel (16, text) takes Sort's place: it empties the search
 * and lets the field go.
 */
@Composable
fun PhoneProjectSearch(
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String,
    sortLabel: String,
    modifier: Modifier = Modifier,
    onSort: (() -> Unit)? = null,
) {
    var focused by remember { mutableStateOf(false) }
    val requester = remember { FocusRequester() }
    val focus = LocalFocusManager.current
    val searching = focused || value.isNotEmpty()
    DsHitArea {
        Row(
            modifier.fillMaxWidth().padding(start = SearchSide, end = SearchSide, bottom = SearchBottom),
            horizontalArrangement = Arrangement.spacedBy(SearchGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier
                    .weight(FILL)
                    .height(SearchHeight)
                    .clip(DsShapes.lg)
                    .background(Ds.surface2)
                    .border(Hairline, if (focused) Ds.focus else Color.Transparent, DsShapes.lg)
                    .padding(horizontal = SearchPad),
                horizontalArrangement = Arrangement.spacedBy(SearchGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.Search, SearchGlyph, Ds.text3)
                Box(Modifier.weight(FILL), contentAlignment = Alignment.CenterStart) {
                    if (value.isEmpty()) DsText(placeholder, Ds.phone, Ds.text3, singleLine = true)
                    BasicTextField(
                        value,
                        onValueChange,
                        Modifier
                            .fillMaxWidth()
                            .focusRequester(requester)
                            .onFocusChanged { focused = it.isFocused }
                            .semantics { contentDescription = placeholder },
                        singleLine = true,
                        textStyle = Ds.phone.copy(color = Ds.text),
                        cursorBrush = SolidColor(Ds.text),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                    )
                }
                if (value.isNotEmpty()) {
                    Box(
                        Modifier
                            .size(ClearSize)
                            .clip(CircleShape)
                            .background(Ds.text3)
                            .focusProperties { canFocus = false }
                            .clickable(role = Role.Button) {
                                onValueChange("")
                                requester.requestFocus()
                            }
                            .describedAs(Res.string.ds_phoneprojects_clear_search),
                        contentAlignment = Alignment.Center,
                    ) { DsIcon(Lucide.X, ClearGlyph, Ds.surface2) }
                }
            }
            if (searching) {
                Box(
                    Modifier
                        .height(SearchHeight)
                        .focusProperties { canFocus = false }
                        .clickable(role = Role.Button) {
                            onValueChange("")
                            focus.clearFocus()
                            focused = false
                        },
                    contentAlignment = Alignment.CenterStart,
                ) { DsText(CANCEL, Ds.phone, Ds.text, singleLine = true) }
            } else if (onSort != null) {
                Box(
                    Modifier
                        .size(SearchHeight)
                        .ringed(DsShapes.lg)
                        .clip(DsShapes.lg)
                        .background(Ds.surface2)
                        .clickable(role = Role.Button, onClick = onSort)
                        .semantics { contentDescription = sortLabel },
                    contentAlignment = Alignment.Center,
                ) { DsIcon(Lucide.ArrowDownUp, SortGlyph, Ds.text2) }
            }
        }
    }
}

/** One filter: its [value], name and, when counted, how many projects it holds. */
data class PhoneFilterOption(val value: String, val label: String, val count: Int? = null)

/**
 * Mobile / Filter Chip, Active and Default: the page's filters in a row that scrolls sideways, [0,16,12,16], 8 apart (46 tall). Each chip is
 * 34 tall and round, its name at 14 / 500 and its count in mono at 12, 6 apart: the chosen one filled with text (its words in the page
 * colour), the rest stroked border-strong with the count in text-3. A radio group: the arrow keys move between them.
 */
@Composable
fun PhoneFilters(
    label: String,
    options: List<PhoneFilterOption>,
    value: String,
    onChange: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    DsHitArea {
        Row(
            modifier
                .fillMaxWidth()
                .semantics { contentDescription = label }
                .selectableGroup()
                .onPreviewKeyEvent { event ->
                    val step = when (event.key) {
                        Key.DirectionRight, Key.DirectionDown -> 1
                        Key.DirectionLeft, Key.DirectionUp -> -1
                        else -> 0
                    }
                    if (event.type != KeyEventType.KeyDown || step == 0 || options.isEmpty()) {
                        false
                    } else {
                        val at = options.indexOfFirst { it.value == value }
                        onChange(options[(at + step + options.size) % options.size].value)
                        true
                    }
                }
                .horizontalScroll(rememberScrollState())
                .padding(start = FilterSide, end = FilterSide, bottom = FilterBottom),
            horizontalArrangement = Arrangement.spacedBy(FilterGap),
        ) {
            options.forEach { option -> FilterChip(option, option.value == value) { onChange(option.value) } }
        }
    }
}

@Composable
private fun FilterChip(option: PhoneFilterOption, chosen: Boolean, onClick: () -> Unit) {
    Row(
        Modifier
            .height(FilterHeight)
            .ringed(DsShapes.full)
            .clip(DsShapes.full)
            .then(if (chosen) Modifier.background(Ds.text) else Modifier.border(Hairline, Ds.borderStrong, DsShapes.full))
            .selectable(chosen, role = Role.RadioButton, onClick = onClick)
            .padding(horizontal = FilterPad),
        horizontalArrangement = Arrangement.spacedBy(FilterInner),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsText(option.label, Ds.phoneSm, if (chosen) Ds.bg else Ds.text, singleLine = true, weight = FontWeight.Medium)
        if (option.count != null) {
            DsText(option.count.toString(), Ds.mono, if (chosen) Ds.bg else Ds.text3, singleLine = true, weight = FontWeight.Normal)
        }
    }
}

// ───────────────────────────── A sheet's list ─────────────────────────────

/** Flow / Mobile Build → the sheets' lists: rows in one card, a 14-round border, each row divided from the next. */
@Composable
fun PhoneList(modifier: Modifier = Modifier, label: String? = null, content: @Composable ColumnScope.() -> Unit) {
    Column(
        modifier
            .fillMaxWidth()
            .then(if (label != null) Modifier.semantics { contentDescription = label } else Modifier)
            .clip(DsShapes.xl)
            .border(Hairline, Ds.border, DsShapes.xl),
        content = content,
    )
}

/**
 * One row of a sheet's list: Deploy / #2 (the number in mono, the title at 15, its meta in mono, the state at the end; [12,14], 10 apart),
 * File (an 18 icon, the path in mono at 13, its meta, a chevron; 52 tall, [0,14], 12 apart). With [onClick] it opens something (the chevron
 * shows), else it's a row. [mono] is for machine output; [current] marks a row that is on (an open folder); [start] leads where an icon isn't
 * enough (a person's face).
 */
@Composable
fun PhoneListRow(
    title: String,
    modifier: Modifier = Modifier,
    meta: String? = null,
    lead: String? = null,
    icon: NomiGlyph? = null,
    mono: Boolean = false,
    current: Boolean = false,
    start: (@Composable () -> Unit)? = null,
    end: (@Composable () -> Unit)? = null,
    onClick: (() -> Unit)? = null,
    /** The last row of its list has no rule under it (web `last:border-b-0`). */
    last: Boolean = false,
) {
    val gap = if (icon != null || start != null) RowGapIcon else RowGapPlain
    val divider = Ds.border
    Row(
        modifier
            .fillMaxWidth()
            .heightIn(min = RowMin)
            .then(if (last) Modifier else Modifier.drawBehind { drawRect(divider, Offset(0f, size.height - Hairline.toPx()), androidx.compose.ui.geometry.Size(size.width, Hairline.toPx())) })
            .then(if (onClick != null) Modifier.selectable(current, role = Role.Button, onClick = onClick) else Modifier)
            .padding(horizontal = RowPadX, vertical = if (onClick != null) RowPadButtonY else RowPadPlainY),
        horizontalArrangement = Arrangement.spacedBy(gap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (lead != null) DsText(lead, monoUi(), Ds.text, Modifier.width(RowLead))
        start?.invoke()
        if (icon != null) DsIcon(icon, RowGlyph, Ds.text2)
        Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(RowLines)) {
            DsText(title, if (mono) monoUi() else Ds.body, Ds.text)
            if (meta != null) DsText(meta, Ds.label, Ds.text3)
        }
        end?.invoke()
        if (onClick != null) DsIcon(Lucide.ChevronRight, RowChevron, Ds.text3, Modifier.testTag(PHONE_LIST_ROW_CHEVRON_TAG))
    }
}

// ───────────────────────────── Empty and failed ─────────────────────────────

/** What a phone empty state offers to do. */
data class PhoneEmptyAction(val label: String, val onClick: () -> Unit, val icon: NomiGlyph? = null)

enum class PhoneEmptyTone { Plain, Danger }

/**
 * Mobile / Projects Empty (No match, Empty / Tab, Load Error): the phone's list when there's nothing to show. No box: [40,24], everything
 * centred 10 apart. A 48 tile with 14 corners (surface-2, its 22 glyph in text-2; danger-bg and danger when the list failed), the title at
 * 17 / 600, the line at 14 / 1.45 in text-3, what failed in mono at 12 where there's a reason ([code]), and the one thing to do as a 40 pill.
 */
@Composable
fun PhoneProjectEmpty(
    icon: NomiGlyph,
    title: String,
    body: String,
    modifier: Modifier = Modifier,
    code: String? = null,
    tone: PhoneEmptyTone = PhoneEmptyTone.Plain,
    action: PhoneEmptyAction? = null,
) {
    val danger = tone == PhoneEmptyTone.Danger
    Column(
        modifier
            .fillMaxWidth()
            .then(if (danger) Modifier.semantics { liveRegion = LiveRegionMode.Assertive } else Modifier)
            .padding(horizontal = EmptyPadX, vertical = EmptyPadY),
        verticalArrangement = Arrangement.spacedBy(EmptyGap),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(Modifier.size(EmptyTile).clip(DsShapes.xl).background(if (danger) Ds.dangerBg else Ds.surface2), contentAlignment = Alignment.Center) {
            DsIcon(icon, EmptyGlyph, if (danger) Ds.danger else Ds.text2)
        }
        DsText(title, Ds.phoneTitle.copy(textAlign = TextAlign.Center), Ds.text, Modifier.fillMaxWidth())
        DsText(body, Ds.phoneSm.copy(lineHeight = EmptyBodyLine, textAlign = TextAlign.Center), Ds.text3, Modifier.fillMaxWidth())
        if (code != null) DsText(code, Ds.mono.copy(textAlign = TextAlign.Center), Ds.text3)
        if (action != null) DsHitArea { DsPhonePill(action.label, action.onClick, icon = action.icon) }
    }
}

/**
 * Project / Empty (the first-project and no-workspace states) as the phone page draws it: a 240 tall box with a 1 border, 24 in, everything
 * centred 10 apart: a 20 icon, the title, a 300 wide line at 1.5 in text-3, and, when there's something to do, one secondary button 6 further down.
 */
@Composable
fun PhoneProjectBoxEmpty(
    icon: NomiGlyph,
    title: String,
    body: String,
    modifier: Modifier = Modifier,
    action: PhoneEmptyAction? = null,
) {
    Column(
        modifier.fillMaxWidth().height(BoxEmptyHeight).clip(DsShapes.md).border(Hairline, Ds.border, DsShapes.md).padding(BoxEmptyPad),
        verticalArrangement = Arrangement.spacedBy(EmptyGap, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        DsIcon(icon, BoxEmptyGlyph, Ds.text3)
        DsText(title, Ds.title, Ds.text, singleLine = true)
        DsText(body, Ds.ui.copy(lineHeight = BoxEmptyLine, textAlign = TextAlign.Center), Ds.text3, Modifier.widthIn(max = BoxEmptyBody))
        if (action != null) {
            Box(Modifier.padding(top = BoxEmptyActionTop)) {
                DsButton(action.label, action.onClick, variant = DsButtonVariant.Secondary, iconEnd = action.icon)
            }
        }
    }
}

private val LOAD_ERROR_TITLE: String

    @Composable get() = stringResource(Res.string.ds_phoneprojects_load_error_title)
private val LOAD_ERROR_BODY: String
    @Composable get() = stringResource(Res.string.ds_phoneprojects_load_error_body)
private val RETRY: String
    @Composable get() = stringResource(Res.string.ds_phoneprojects_retry)

/** Project / Load Error on a phone: [PhoneProjectEmpty] in danger, with the [reason] in mono and Retry where [onRetry] is given. */
@Composable
fun PhoneLoadError(reason: String, modifier: Modifier = Modifier, onRetry: (() -> Unit)? = null) {
    PhoneProjectEmpty(
        Lucide.CloudOff, LOAD_ERROR_TITLE, LOAD_ERROR_BODY, modifier,
        code = reason, tone = PhoneEmptyTone.Danger,
        action = onRetry?.let { PhoneEmptyAction(RETRY, it, Lucide.RotateCw) },
    )
}

// ───────────────────────────── The card sheet ─────────────────────────────

/** The actions a project can take from its menu; only the ones given show. */
data class ProjectActions(
    val onOpen: (() -> Unit)? = null,
    val onVisit: (() -> Unit)? = null,
    val onRename: (() -> Unit)? = null,
    val onDuplicate: (() -> Unit)? = null,
    val onMove: (() -> Unit)? = null,
    val onShare: (() -> Unit)? = null,
    val onExport: (() -> Unit)? = null,
    val onSettings: (() -> Unit)? = null,
    val onTakeDown: (() -> Unit)? = null,
    val onDelete: (() -> Unit)? = null,
)

/** One row of the card sheet; [more] ends in a chevron, [danger] is red. */
data class PhoneMenuRow(val label: String, val icon: NomiGlyph, val onSelect: () -> Unit, val more: Boolean = false, val danger: Boolean = false)

sealed interface PhoneMenuEntry {
    data class Row(val row: PhoneMenuRow) : PhoneMenuEntry
    data object Separator : PhoneMenuEntry
}

/**
 * The card sheet's rows in the phone pen's groups: open · change and share · remove, a separator between groups that have anything in them.
 * The rows that open something further (Move, Share, Settings) end in a chevron. Visiting and taking down only apply to a [live] project.
 * Only the actions given show.
 */
@Composable
fun phoneProjectMenu(actions: ProjectActions, live: Boolean): List<PhoneMenuEntry> = phoneProjectMenu(actions, live, projectMenuLabels())

/** The card sheet's row labels, read in the app's language. */
internal class ProjectMenuLabels(
    val open: String,
    val visit: String,
    val rename: String,
    val duplicate: String,
    val move: String,
    val share: String,
    val export: String,
    val settings: String,
    val takeDown: String,
    val delete: String,
)

private val ProjectMenuKeys = listOf(Res.string.ds_phoneprojects_menu_open, Res.string.ds_phoneprojects_menu_visit, Res.string.ds_phoneprojects_menu_rename, Res.string.ds_phoneprojects_menu_duplicate, Res.string.ds_phoneprojects_menu_move, Res.string.ds_phoneprojects_menu_share, Res.string.ds_phoneprojects_menu_export, Res.string.ds_phoneprojects_menu_settings, Res.string.ds_phoneprojects_menu_take_down, Res.string.ds_phoneprojects_menu_delete)

@Composable
private fun projectMenuLabels(): ProjectMenuLabels = ProjectMenuKeys.map { stringResource(it) }.toLabels()

/** [ProjectMenuLabels] outside composition (tests). */
internal suspend fun projectMenuLabelsNow(): ProjectMenuLabels = ProjectMenuKeys.map { getString(it) }.toLabels()

private fun List<String>.toLabels() = ProjectMenuLabels(this[0], this[1], this[2], this[3], this[4], this[5], this[6], this[7], this[8], this[9])

internal fun phoneProjectMenu(actions: ProjectActions, live: Boolean, labels: ProjectMenuLabels): List<PhoneMenuEntry> {
    fun row(label: String, icon: NomiGlyph, onSelect: (() -> Unit)?, more: Boolean = false, danger: Boolean = false): PhoneMenuRow? =
        onSelect?.let { PhoneMenuRow(label, icon, it, more, danger) }
    val groups = listOf(
        listOf(row(labels.open, Lucide.AppWindow, actions.onOpen), if (live) row(labels.visit, Lucide.ArrowUpRight, actions.onVisit) else null),
        listOf(
            row(labels.rename, Lucide.Pencil, actions.onRename),
            row(labels.duplicate, Lucide.Copy, actions.onDuplicate),
            row(labels.move, Lucide.FolderInput, actions.onMove, more = true),
            row(labels.share, Lucide.Share, actions.onShare, more = true),
            row(labels.export, Lucide.Download, actions.onExport),
            row(labels.settings, Lucide.Settings, actions.onSettings, more = true),
        ),
        listOf(if (live) row(labels.takeDown, Lucide.Power, actions.onTakeDown) else null, row(labels.delete, Lucide.Trash, actions.onDelete, danger = true)),
    ).map { group -> group.filterNotNull() }.filter { it.isNotEmpty() }
    return groups.flatMapIndexed { index, group ->
        (if (index == 0) emptyList() else listOf(PhoneMenuEntry.Separator)) + group.map { PhoneMenuEntry.Row(it) }
    }
}

/** Mobile / Sheet Row: one action in a bottom sheet, 52 tall, 16, with a note in mono or a chevron when it opens more. */
@Composable
fun PhoneSheetRow(icon: NomiGlyph, label: String, onClick: () -> Unit, modifier: Modifier = Modifier, meta: String? = null, more: Boolean = false, danger: Boolean = false) {
    Row(
        modifier
            .fillMaxWidth()
            .height(SheetRowHeight)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = SheetRowPadX),
        horizontalArrangement = Arrangement.spacedBy(SheetRowGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(icon, SheetRowGlyph, if (danger) Ds.danger else Ds.text2)
        DsText(label, Ds.phone, if (danger) Ds.danger else Ds.text, Modifier.weight(FILL), singleLine = true)
        if (meta != null) DsText(meta, Ds.label, Ds.text3)
        if (more) DsIcon(Lucide.ChevronRight, ChevronSmall, Ds.text3)
    }
}

/**
 * Mobile / Project Menu Sheet: a project's actions on a phone, inside its bottom sheet. Sheet rows in the phone's groups, each group after
 * the first under a separator 9 tall ([4,20]) whose line is inset 20 each side. [onPick] runs before the row's action, so the page can
 * close the sheet first.
 */
@Composable
fun PhoneProjectMenu(actions: ProjectActions, live: Boolean, modifier: Modifier = Modifier, onPick: () -> Unit = {}) {
    Column(modifier) {
        phoneProjectMenu(actions, live).forEach { entry ->
            when (entry) {
                PhoneMenuEntry.Separator -> Row(Modifier.fillMaxWidth().padding(horizontal = SheetRowPadX, vertical = SeparatorPadY)) { DsRule(Modifier.weight(FILL)) }
                is PhoneMenuEntry.Row -> PhoneSheetRow(entry.row.icon, entry.row.label, { onPick(); entry.row.onSelect() }, more = entry.row.more, danger = entry.row.danger)
            }
        }
    }
}
